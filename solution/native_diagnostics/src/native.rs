use labinius::fields::scalar::{B128, F162};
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

#[allow(dead_code)]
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

    let _ = out_dir;
    let key7 = sms::diag::SyntheticKey::<7>::build(RING_ELEMENTS, 208, 64);
    let key7_bytes = unsafe {
        core::slice::from_raw_parts(key7.pairs.as_ptr().cast::<u8>(), key7.pairs.len() * 4)
    };
    populate_words(values, key7_bytes, workers);

    let columns: Vec<&[B128]> = values.chunks_exact(COLUMN_LEN).collect();
    assert_eq!(columns.len(), COLUMNS);
    println!(
        "native-diag phase=setup elapsed_ns={} input_address_mod4096={} key7_bytes={}",
        clock.elapsed().as_nanos(),
        values.as_ptr() as usize % 4096,
        key7.pairs.len() * 4,
    );

    // Case 1: Full D=6 CP=208 commitment comparing Wave 1 pft0, b37afa3d pfw_orig, and L1D-fused pair producer (all 4 bit-exact checked!).
    let mut c_pft0 = || sms::diag::bench_d6_base_pft0(&key7, &columns, workers);
    let mut c_orig = || sms::diag::bench_d6_base_pfw_orig(&key7, &columns, workers);
    let mut c_nopf = || sms::diag::bench_d6_fused_nopf(&key7, &columns, workers);
    let mut c_pfwo = || sms::diag::bench_d6_fused_pfwo(&key7, &columns, workers);
    crate::compare::run("ntt-fusion", &mut [
        ("d6-base-pft0", &mut c_pft0),
        ("d6-base-pfw-orig", &mut c_orig),
        ("d6-fused-nopf", &mut c_nopf),
        ("d6-fused-pfwo", &mut c_pfwo),
    ]);

    // Case 2: Isolated slice+prefix+tail27 (no wide16 MAC / drain) for the exact same 4 NTT variants.
    let mut n_pft0 = || sms::diag::bench_ntt_base_pft0(&key7, &columns, workers);
    let mut n_orig = || sms::diag::bench_ntt_base_pfw_orig(&key7, &columns, workers);
    let mut n_nopf = || sms::diag::bench_ntt_fused_nopf(&key7, &columns, workers);
    let mut n_pfwo = || sms::diag::bench_ntt_fused_pfwo(&key7, &columns, workers);
    crate::compare::run("ntt-only-fusion", &mut [
        ("ntt-base-pft0", &mut n_pft0),
        ("ntt-base-pfw-orig", &mut n_orig),
        ("ntt-fused-nopf", &mut n_nopf),
        ("ntt-fused-pfwo", &mut n_pfwo),
    ]);

    // Case 3: Row evaluation (all 4 bit-exact checked across all 1024 F162 column outputs).
    let mut st = 0x1234_5678_9abc_def0u64;
    let mut nxt = || {
        st ^= st << 13;
        st ^= st >> 7;
        st ^= st << 17;
        st
    };
    let p0: [F162; 14] = core::array::from_fn(|_| F162([nxt(), nxt(), nxt() & ((1u64 << 34) - 1)]));
    let mut r_base = || labinius::eval::row_evaluate_words(values, &p0, workers);
    let mut r_128_1 = || labinius::eval::row_evaluate_words_factored::<7, false>(values, &p0, workers);
    let mut r_128_2 = || labinius::eval::row_evaluate_words_factored::<7, true>(values, &p0, workers);
    let mut r_256_2 = || labinius::eval::row_evaluate_words_factored::<8, true>(values, &p0, workers);
    crate::compare::run("row-eval", &mut [
        ("row-base", &mut r_base),
        ("row-fact-128-1c", &mut r_128_1),
        ("row-fact-128-2c", &mut r_128_2),
        ("row-fact-256-2c", &mut r_256_2),
    ]);

    println!("native-diag phase=complete elapsed_ns={}", clock.elapsed().as_nanos());
}
