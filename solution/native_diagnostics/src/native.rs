use labinius::fields::scalar::B128;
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

    let key5 = sms::diag::SyntheticKey::<5>::build(RING_ELEMENTS, 80, 80);
    let key7 = sms::diag::SyntheticKey::<7>::build(RING_ELEMENTS, 208, 64);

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

    // Case 1: Exact D=6 tuning & wide32 A/B (all 4 variants bit-exact checked against each other!).
    let mut d6_base = || sms::diag::bench_d6_base(&key7, &columns, workers);
    let mut d6_split = || sms::diag::bench_d6_split(&key7, &columns, workers);
    let mut d6_lead32_nostag = || sms::diag::bench_d6_lead32_nostag(&key7, &columns, workers);
    let mut d6_wide32_split = || sms::diag::bench_d6_wide32_split(&key7, &columns, workers);
    crate::compare::run("d6-tuning", &mut [
        ("d6-base", &mut d6_base),
        ("d6-split", &mut d6_split),
        ("d6-lead32-nostag", &mut d6_lead32_nostag),
        ("d6-wide32-split", &mut d6_wide32_split),
    ]);

    // Case 2: Exact stage-by-stage breakdown of SMS commitment (slice -> prefix -> tail27 -> full).
    let mut b_slice = || sms::commit_columns_rows_cfg::<false, false, 4>(&sms_keys, &columns, workers);
    let mut b_prefix = || sms::commit_columns_rows_cfg::<false, false, 5>(&sms_keys, &columns, workers);
    let mut b_ntt = || sms::commit_columns_rows_cfg::<false, false, 1>(&sms_keys, &columns, workers);
    let mut b_full = || sms::diag::bench_d6_base(&key7, &columns, workers);
    crate::compare::run_grouped("sms-breakdown", &mut [
        ("slice-only", 0, &mut b_slice),
        ("slice+prefix", 1, &mut b_prefix),
        ("slice+prefix+tail27", 2, &mut b_ntt),
        ("full-d6-cp208", 3, &mut b_full),
    ]);

    // Case 3: Stream-count MAC scaling (5 vs 6 vs 7 streams, no drain) vs full D=6.
    let mut s_w5 = || sms::diag::bench_wide_sink_5stream(&key5, &columns, workers);
    let mut s_w6 = || sms::commit_columns_rows_cfg::<false, false, 3>(&sms_keys, &columns, workers);
    let mut s_w7 = || sms::diag::bench_wide_sink_7stream(&key7, &columns, workers);
    let mut s_full = || sms::diag::bench_d6_base(&key7, &columns, workers);
    crate::compare::run_grouped("sms-streams", &mut [
        ("wide16-5stream", 0, &mut s_w5),
        ("wide16-6stream", 1, &mut s_w6),
        ("wide16-7stream", 2, &mut s_w7),
        ("full-d6-cp208", 3, &mut s_full),
    ]);

    println!("native-diag phase=complete elapsed_ns={}", clock.elapsed().as_nanos());
}
