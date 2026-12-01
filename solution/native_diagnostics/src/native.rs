use labinius::challenge::{self, Transcript, DEFAULT_BOUND, DEFAULT_WEIGHT};
use labinius::fields::scalar::{B128, F162};
use labinius::params::N;
use labinius::repair_class20_runtime::{ParityKey, STRIDE as PARITY_STRIDE};
use labinius::simd::commit::sms::{self, RepairKeys, SmsKeys};
use std::io::Write;
use std::path::Path;
use std::time::Instant;

const LOG_PACKED: usize = 24;
const LOG_VARS: usize = 31;
const COLUMNS: usize = 1024;
const COLUMN_LEN: usize = 1 << 14;
const RING_ELEMENTS: usize = COLUMN_LEN / 4; // 4096

// Exact copies of the production allocator, Table, and prefault functions.
include!("production_memory.rs");

#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct Line([u8; 64]);

fn read_aligned(path: &Path) -> (Vec<Line>, usize) {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let len = bytes.len();
    let lines = len.div_ceil(64);
    let mut buf = vec![Line([0u8; 64]); lines];
    unsafe {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), buf.as_mut_ptr() as *mut u8, len);
    }
    (buf, len)
}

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
    let sms_dir = std::env::args().nth(2).expect("sms key dir");
    let sms_dir = Path::new(&sms_dir);

    write_fixed_input(&path);
    let table = Table::load(&path);
    assert!(matches!(&table, Table::Mapped { .. }), "native diagnostic input must be mapped");
    std::fs::remove_file(&path).expect("remove fixed diagnostic input name");
    let values = table.words();
    let _ = labinius::par::pool();

    // Load all 7 real SMS public key images built by build.rs (exact production layout & alignment).
    let (pairs_buf, pairs_len) = read_aligned(&sms_dir.join("sms-pairs.bin"));
    let (mur_buf, mur_len) = read_aligned(&sms_dir.join("sms-mur.bin"));
    let (mu_buf, mu_len) = read_aligned(&sms_dir.join("sms-mu.bin"));
    let (digits_buf, digits_len) = read_aligned(&sms_dir.join("sms-digits.bin"));
    let (means_buf, means_len) = read_aligned(&sms_dir.join("sms-means.bin"));
    let (limits_buf, limits_len) = read_aligned(&sms_dir.join("sms-limits.bin"));
    let (parity_buf, parity_len) = read_aligned(&sms_dir.join("sms-parity.bin"));

    let expected_pair_words = (RING_ELEMENTS / (2 * sms::LOCK)) * sms::LOCK_WORDS;
    assert_eq!(pairs_len, 4 * expected_pair_words, "sms-pairs.bin len");
    assert_eq!(mur_len, 4 * sms::mur_len(RING_ELEMENTS), "sms-mur.bin len");
    assert_eq!(mu_len, 4 * N, "sms-mu.bin len");
    assert_eq!(digits_len, sms::DIGITS * RING_ELEMENTS * N, "sms-digits.bin len");
    assert_eq!(means_len, 4 * sms::mur_len(RING_ELEMENTS), "sms-means.bin len");
    assert_eq!(limits_len, 2 * sms::DIGITS * sms::chunk_count(RING_ELEMENTS), "sms-limits.bin len");
    assert_eq!(parity_len, 8 * sms::DIGITS * RING_ELEMENTS * PARITY_STRIDE, "sms-parity.bin len");

    let pairs_bytes = unsafe { core::slice::from_raw_parts(pairs_buf.as_ptr() as *const u8, pairs_len) };
    populate_words(values, pairs_bytes, workers);

    let keys = unsafe {
        SmsKeys {
            pairs: core::slice::from_raw_parts(pairs_buf.as_ptr() as *const u32, expected_pair_words),
            mur: core::slice::from_raw_parts(mur_buf.as_ptr() as *const i32, mur_len / 4),
            mu: core::slice::from_raw_parts(mu_buf.as_ptr() as *const u32, N),
            elements: RING_ELEMENTS,
            repair: Some(RepairKeys {
                digits: core::slice::from_raw_parts(digits_buf.as_ptr() as *const i8, digits_len),
                means: core::slice::from_raw_parts(means_buf.as_ptr() as *const i32, means_len / 4),
                limits: core::slice::from_raw_parts(limits_buf.as_ptr() as *const i16, limits_len / 2),
            }),
            parity: Some(ParityKey {
                elements: RING_ELEMENTS,
                words: core::slice::from_raw_parts(parity_buf.as_ptr() as *const u64, parity_len / 8),
            }),
        }
    };

    let columns: Vec<&[B128]> = values.chunks_exact(COLUMN_LEN).collect();
    assert_eq!(columns.len(), COLUMNS);

    // Deterministic eval point & real folding challenges + prewarm.
    challenge::warm_diag();
    labinius::fold::prewarm(COLUMNS, workers);
    let mut t_eval = Transcript::new(b"wave8/eval");
    let p0: Vec<F162> = t_eval.sample_f162(b"p0", 14);
    let mut t_chal_base = Transcript::new(b"wave8/challenges");
    t_chal_base.absorb_bytes(b"seed-wave8-fixed");
    let challenges = challenge::sample_short_challenges_parallel(
        &mut t_chal_base.clone(),
        COLUMNS,
        DEFAULT_WEIGHT,
        DEFAULT_BOUND,
        workers,
    );

    println!(
        "native-diag phase=setup elapsed_ns={} input_address_mod4096={} key_address_mod64={} key_bytes={pairs_len}",
        clock.elapsed().as_nanos(),
        values.as_ptr() as usize % 4096,
        pairs_buf.as_ptr() as usize % 64
    );

    // Case 1: `tail27_sms_run` prefetch & branch modes inside real `commit_roles` (2 chunks x 64 groups = 1/8 commit).
    {
        let mut v0 = || sms::commit_roles_diag::<0, 1, true, false>(&keys, &columns, workers, 1, 1, 4, 2);
        let mut v1 = || sms::commit_roles_diag::<1, 1, true, false>(&keys, &columns, workers, 1, 1, 4, 2);
        let mut v2 = || sms::commit_roles_diag::<2, 1, true, false>(&keys, &columns, workers, 1, 1, 4, 2);
        let mut v3 = || sms::commit_roles_diag::<3, 1, true, false>(&keys, &columns, workers, 1, 1, 4, 2);
        crate::compare::run("roles-tail27", &mut [
            ("t27-base", &mut v0),
            ("t27-pft0", &mut v1),
            ("t27-nopf", &mut v2),
            ("t27-pf14", &mut v3),
        ]);
    }

    // Case 2: 2-slot `wide16` prefetch combos inside real `commit_roles` (2 chunks x 64 groups = 1/8 commit).
    {
        let mut v0 = || sms::commit_roles_diag::<1, 0, true, false>(&keys, &columns, workers, 1, 1, 4, 2);
        let mut v1 = || sms::commit_roles_diag::<1, 1, true, false>(&keys, &columns, workers, 1, 1, 4, 2);
        let mut v2 = || sms::commit_roles_diag::<1, 2, true, false>(&keys, &columns, workers, 1, 1, 4, 2);
        let mut v3 = || sms::commit_roles_diag::<1, 3, true, false>(&keys, &columns, workers, 1, 1, 4, 2);
        crate::compare::run("roles-wide16-pf", &mut [
            ("w16-base", &mut v0),
            ("w16-at0-kt1", &mut v1),
            ("w16-at0-kt0", &mut v2),
            ("w16-aw-kt1", &mut v3),
        ]);
    }

    // Case 3: `ipass_a` single-branch+Barrett and compact `slice` r12 unroll inside real `commit_roles`.
    {
        let mut v0 = || sms::commit_roles_diag::<1, 1, false, false>(&keys, &columns, workers, 1, 1, 4, 2);
        let mut v1 = || sms::commit_roles_diag::<1, 1, true, false>(&keys, &columns, workers, 1, 1, 4, 2);
        let mut v2 = || sms::commit_roles_diag::<1, 1, false, true>(&keys, &columns, workers, 1, 1, 4, 2);
        let mut v3 = || sms::commit_roles_diag::<1, 1, true, true>(&keys, &columns, workers, 1, 1, 4, 2);
        crate::compare::run("roles-ipassa-slice", &mut [
            ("cr-base", &mut v0),
            ("cr-ipassa", &mut v1),
            ("cr-sl-unroll", &mut v2),
            ("cr-both", &mut v3),
        ]);
    }

    // Case 4: `unit_schedule` tail granularity inside real `commit_roles` (4 chunks in half 1 x 64 groups = 1/4 commit).
    {
        let mut v0 = || sms::commit_roles_diag::<1, 1, true, false>(&keys, &columns, workers, 0, 4, 4, 2);
        let mut v1 = || sms::commit_roles_diag::<1, 1, true, false>(&keys, &columns, workers, 0, 4, 4, 1);
        let mut v2 = || sms::commit_roles_diag::<1, 1, true, false>(&keys, &columns, workers, 0, 4, 8, 1);
        let mut v3 = || sms::commit_roles_diag::<1, 1, true, false>(&keys, &columns, workers, 0, 4, 16, 1);
        crate::compare::run("roles-tail-sched", &mut [
            ("sc-4-2", &mut v0),
            ("sc-4-1", &mut v1),
            ("sc-8-1", &mut v2),
            ("sc-16-1", &mut v3),
        ]);
    }

    // Case 5: Full 256 MiB wire fold (`write_acc_v2`, `STREAM_AHEAD`, `PF_AHEAD`) into pre-faulted buffer.
    {
        let bpc = COLUMN_LEN / 128;
        let out_len = bpc * 32 * N;
        let mut dst = vec![0i32; out_len];
        let mut v0 = |d: &mut [i32]| {
            assert!(labinius::fold::fold_witness_bitsliced_into_diag::<false, 2, 0>(values, COLUMNS, &challenges, bpc, workers, d));
        };
        let mut v1 = |d: &mut [i32]| {
            assert!(labinius::fold::fold_witness_bitsliced_into_diag::<true, 2, 0>(values, COLUMNS, &challenges, bpc, workers, d));
        };
        let mut v2 = |d: &mut [i32]| {
            assert!(labinius::fold::fold_witness_bitsliced_into_diag::<true, 3, 0>(values, COLUMNS, &challenges, bpc, workers, d));
        };
        let mut v3 = |d: &mut [i32]| {
            assert!(labinius::fold::fold_witness_bitsliced_into_diag::<true, 2, 4>(values, COLUMNS, &challenges, bpc, workers, d));
        };
        crate::compare::run_in_place("fold-wacc-opt", &mut dst, &mut [
            ("fw-base", &mut v0),
            ("fw-wacc2", &mut v1),
            ("fw-wacc2-sa3", &mut v2),
            ("fw-wacc2-pfa4", &mut v3),
        ]);
    }

    // Case 6: Full 256 MiB row evaluation (`eq_packed2` vs `fact9-mac10` vs `fact9-mac4` 2-col/4-col super-combos).
    {
        let mut v0 = || labinius::eval::row_evaluate_words_diag(values, &p0, workers, 0);
        let mut v1 = || labinius::eval::row_evaluate_words_diag(values, &p0, workers, 1);
        let mut v2 = || labinius::eval::row_evaluate_words_diag(values, &p0, workers, 2);
        let mut v3 = || labinius::eval::row_evaluate_words_diag(values, &p0, workers, 3);
        crate::compare::run("row-eval-super", &mut [
            ("ev-packed2", &mut v0),
            ("ev-fact9-mac10", &mut v1),
            ("ev-fact9-mac4-2c", &mut v2),
            ("ev-fact9-mac4-4c", &mut v3),
        ]);
    }

    // Case 7: Parallel short-challenge screening (1024 challenges x 4 reps = ~1 ms/sample).
    {
        let mut v0 = || {
            let mut t = t_chal_base.clone();
            let mut last = Vec::new();
            for _ in 0..4 {
                last = challenge::sample_short_challenges_parallel_diag::<0>(&mut t, COLUMNS, DEFAULT_WEIGHT, DEFAULT_BOUND, workers);
            }
            last
        };
        let mut v1 = || {
            let mut t = t_chal_base.clone();
            let mut last = Vec::new();
            for _ in 0..4 {
                last = challenge::sample_short_challenges_parallel_diag::<1>(&mut t, COLUMNS, DEFAULT_WEIGHT, DEFAULT_BOUND, workers);
            }
            last
        };
        let mut v2 = || {
            let mut t = t_chal_base.clone();
            let mut last = Vec::new();
            for _ in 0..4 {
                last = challenge::sample_short_challenges_parallel_diag::<2>(&mut t, COLUMNS, DEFAULT_WEIGHT, DEFAULT_BOUND, workers);
            }
            last
        };
        let mut v3 = || {
            let mut t = t_chal_base.clone();
            let mut last = Vec::new();
            for _ in 0..4 {
                last = challenge::sample_short_challenges_parallel_diag::<3>(&mut t, COLUMNS, DEFAULT_WEIGHT, DEFAULT_BOUND, workers);
            }
            last
        };
        crate::compare::run("chal-screen-opt", &mut [
            ("ch-signed-248k", &mut v0),
            ("ch-unsigned-124k", &mut v1),
            ("ch-unsigned-222", &mut v2),
            ("ch-signed-222", &mut v3),
        ]);
    }

    println!("native-diag phase=complete elapsed_ns={}", clock.elapsed().as_nanos());
}
