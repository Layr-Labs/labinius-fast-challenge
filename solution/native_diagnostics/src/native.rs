use labinius::challenge::{sample_short_challenge, ShortChallenge, Transcript, DEFAULT_BOUND, DEFAULT_WEIGHT};
use labinius::fields::scalar::B128;
use labinius::params::N;
use labinius::simd::commit::sms;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

const LOG_PACKED: usize = 24;
const LOG_VARS: usize = 31;
const COLUMNS: usize = 1024;
const COLUMN_LEN: usize = 1 << 14;
const RING_ELEMENTS: usize = 4096;

// Exact copies of the production allocator, Table, and prefault functions.
include!("production_memory.rs");

fn write_fixed_input(path: &str) {
    let mut file = std::fs::File::create(path).expect("create fixed diagnostic input");
    let mut block = vec![0u8; 1 << 20];
    let mut state = 0x6b65_726e_656c_6469u64;
    for _ in 0..Table::BYTES / block.len() {
        for word in block.chunks_exact_mut(8) {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            word.copy_from_slice(&state.to_le_bytes());
        }
        file.write_all(&block).expect("write fixed diagnostic input");
    }
}

fn read_typed<T: Copy>(path: &Path) -> Vec<T> {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let elem = core::mem::size_of::<T>();
    assert_eq!(bytes.len() % elem, 0, "unaligned length for {}", path.display());
    let len = bytes.len() / elem;
    let mut out = Vec::<T>::with_capacity(len);
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), out.as_mut_ptr().cast::<u8>(), bytes.len());
        out.set_len(len);
    }
    out
}

pub fn run() {
    assert!(
        is_x86_feature_detected!("avx512f")
            && is_x86_feature_detected!("avx512bw")
            && is_x86_feature_detected!("avx512vl")
            && is_x86_feature_detected!("avx512vbmi")
            && is_x86_feature_detected!("avx512vbmi2")
            && is_x86_feature_detected!("avx512vnni")
            && is_x86_feature_detected!("gfni"),
        "native diagnostic needs the scored CPU features"
    );
    let clock = Instant::now();
    let workers = labinius::par::threads();
    assert_eq!(workers, 8, "native diagnostic needs eight available CPUs");
    extern "C" {
        fn sched_getscheduler(pid: i32) -> i32;
    }
    let policy = unsafe { sched_getscheduler(0) };
    assert_eq!(policy, 0, "native diagnostic needs normal scheduling");
    let paired = labinius::par::CorePlacement::for_sibling_pairs(workers).is_some();
    println!(
        "native-diag config workers={workers} sibling_pairs={paired} words={} columns={COLUMNS} column_words={COLUMN_LEN} scheduling_policy={policy} allocator=production-copy profile=release opt=3 lto=fat codegen_units=1",
        Table::WORDS
    );
    println!(
        "native-diag config rustflags={:?} encoded_rustflags={:?}",
        option_env!("LABINIUS_DIAGNOSTIC_RUSTFLAGS"),
        option_env!("LABINIUS_DIAGNOSTIC_ENCODED_RUSTFLAGS")
    );

    let path = std::env::args().nth(1).expect("fixed diagnostic input path");
    let out_dir_str = std::env::args().nth(2).expect("OUT_DIR containing sms-*.bin");
    let out_dir = Path::new(&out_dir_str);

    write_fixed_input(&path);
    let table = Table::load(&path);
    assert!(matches!(&table, Table::Mapped { .. }), "native diagnostic input must be mapped");
    std::fs::remove_file(&path).expect("remove fixed diagnostic input name");
    let values = table.words();
    let _ = labinius::par::pool();

    let sms_pairs: Vec<u32> = read_typed(&out_dir.join("sms-pairs.bin"));
    let sms_mur: Vec<i32> = read_typed(&out_dir.join("sms-mur.bin"));
    let sms_mu: Vec<u32> = read_typed(&out_dir.join("sms-mu.bin"));
    let sms_digits: Vec<i8> = read_typed(&out_dir.join("sms-digits.bin"));
    let sms_means: Vec<i32> = read_typed(&out_dir.join("sms-means.bin"));
    let sms_limits: Vec<i16> = read_typed(&out_dir.join("sms-limits.bin"));
    let sms_parity: Vec<u64> = read_typed(&out_dir.join("sms-parity.bin"));
    let pairs_bytes = unsafe { core::slice::from_raw_parts(sms_pairs.as_ptr().cast::<u8>(), sms_pairs.len() * 4) };
    populate_words(values, pairs_bytes, workers);

    let sms_keys = sms::SmsKeys {
        pairs: &sms_pairs,
        mur: &sms_mur,
        mu: &sms_mu,
        elements: RING_ELEMENTS,
        repair: Some(sms::RepairKeys {
            digits: &sms_digits,
            means: &sms_means,
            limits: &sms_limits,
        }),
        parity: Some(labinius::repair_class20_runtime::ParityKey {
            elements: RING_ELEMENTS,
            words: &sms_parity,
        }),
    };

    let key5 = sms::diag::SyntheticKey::<5>::build(RING_ELEMENTS, 80);
    let key7 = sms::diag::SyntheticKey::<7>::build(RING_ELEMENTS, 208);

    let columns: Vec<&[B128]> = values.chunks_exact(COLUMN_LEN).collect();
    assert_eq!(columns.len(), COLUMNS);
    println!(
        "native-diag phase=setup elapsed_ns={} input_address_mod4096={} sms_pairs_bytes={} key5_bytes={} key7_bytes={}",
        clock.elapsed().as_nanos(),
        values.as_ptr() as usize % 4096,
        sms_pairs.len() * 4,
        key5.pairs.len() * 4,
        key7.pairs.len() * 4,
    );

    // Case 1: Bitsliced fold COL_GROUP & addressing A/B (with upfront full bit-exact check).
    let mut tr = Transcript::new(b"labinius-native-diag/fold-v1");
    let challenges: Vec<ShortChallenge> = (0..COLUMNS)
        .map(|_| sample_short_challenge(&mut tr, DEFAULT_WEIGHT, DEFAULT_BOUND).0)
        .collect();
    let bpc = COLUMN_LEN / 128;
    let out_len = bpc * 32 * N;
    labinius::fold::prewarm(COLUMNS, workers);
    let mut ref_out = vec![0i32; out_len];
    assert!(labinius::fold::fold_witness_bitsliced_into_group::<32, true>(values, COLUMNS, &challenges, bpc, workers, &mut ref_out));
    let mut chk_out = vec![0i32; out_len];
    assert!(labinius::fold::fold_witness_bitsliced_into_group::<62, true>(values, COLUMNS, &challenges, bpc, workers, &mut chk_out));
    assert!(chk_out == ref_out, "fold cg62-s8 mismatch");
    assert!(labinius::fold::fold_witness_bitsliced_into_group::<64, false>(values, COLUMNS, &challenges, bpc, workers, &mut chk_out));
    assert!(chk_out == ref_out, "fold cg64-vec mismatch");
    assert!(labinius::fold::fold_witness_bitsliced_into_group::<114, false>(values, COLUMNS, &challenges, bpc, workers, &mut chk_out));
    assert!(chk_out == ref_out, "fold cg114-vec mismatch");
    drop(ref_out);
    println!("native-diag case=fold full_equality_check=ok len={out_len}");

    let mut dst32 = chk_out;
    let dst_ptr = dst32.as_mut_ptr() as usize;
    let fold_tag = |p: usize| -> i64 {
        let s = unsafe { core::slice::from_raw_parts(p as *const i32, out_len) };
        (s[0] as i64) ^ ((s[out_len / 2] as i64) << 16) ^ ((s[out_len - 1] as i64) << 32)
    };
    let mut f_cg32 = || {
        let dst = unsafe { core::slice::from_raw_parts_mut(dst_ptr as *mut i32, out_len) };
        assert!(labinius::fold::fold_witness_bitsliced_into_group::<32, true>(values, COLUMNS, &challenges, bpc, workers, dst));
        fold_tag(dst_ptr)
    };
    let mut f_cg62 = || {
        let dst = unsafe { core::slice::from_raw_parts_mut(dst_ptr as *mut i32, out_len) };
        assert!(labinius::fold::fold_witness_bitsliced_into_group::<62, true>(values, COLUMNS, &challenges, bpc, workers, dst));
        fold_tag(dst_ptr)
    };
    let mut f_cg64 = || {
        let dst = unsafe { core::slice::from_raw_parts_mut(dst_ptr as *mut i32, out_len) };
        assert!(labinius::fold::fold_witness_bitsliced_into_group::<64, false>(values, COLUMNS, &challenges, bpc, workers, dst));
        fold_tag(dst_ptr)
    };
    let mut f_cg114 = || {
        let dst = unsafe { core::slice::from_raw_parts_mut(dst_ptr as *mut i32, out_len) };
        assert!(labinius::fold::fold_witness_bitsliced_into_group::<114, false>(values, COLUMNS, &challenges, bpc, workers, dst));
        fold_tag(dst_ptr)
    };
    crate::compare::run("fold", &mut [
        ("cg32-s8", &mut f_cg32),
        ("cg62-s8", &mut f_cg62),
        ("cg64-vec", &mut f_cg64),
        ("cg114-vec", &mut f_cg114),
    ]);
    drop(dst32);

    // Case 2: End-to-end SMS commitment architecture A/B (bit-exact across all D=5 variants).
    let mut c_d5_unfused = || sms::commit_columns_rows_cfg::<false, true, 0>(&sms_keys, &columns, workers);
    let mut c_d5_fused_split = || sms::commit_columns_rows_cfg::<true, true, 0>(&sms_keys, &columns, workers);
    let mut c_d5_fused_nosplit = || sms::commit_columns_rows_cfg::<true, false, 0>(&sms_keys, &columns, workers);
    let mut c_d6_cp208 = || sms::diag::bench_commit_d6_cp208(&key7, &columns, workers);
    crate::compare::run_grouped("sms-commit", &mut [
        ("d5-unfused", 0, &mut c_d5_unfused),
        ("d5-fused-split", 0, &mut c_d5_fused_split),
        ("d5-fused-nosplit", 0, &mut c_d5_fused_nosplit),
        ("d6-cp208", 1, &mut c_d6_cp208),
    ]);

    // Case 3: Subphase & stream-count (5 vs 6 vs 7 streams) MAC probe without chunk drain.
    let mut s_ntt = || sms::commit_columns_rows_cfg::<false, false, 1>(&sms_keys, &columns, workers);
    let mut s_w5 = || sms::diag::bench_wide_sink_5stream(&key5, &columns, workers);
    let mut s_w6 = || sms::commit_columns_rows_cfg::<false, false, 3>(&sms_keys, &columns, workers);
    let mut s_w7 = || sms::diag::bench_wide_sink_7stream(&key7, &columns, workers);
    crate::compare::run_grouped("sms-streams", &mut [
        ("ntt-only", 0, &mut s_ntt),
        ("wide16-5stream", 1, &mut s_w5),
        ("wide16-6stream", 2, &mut s_w6),
        ("wide16-7stream", 3, &mut s_w7),
    ]);

    println!("native-diag phase=complete elapsed_ns={}", clock.elapsed().as_nanos());
}
