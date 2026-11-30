use labinius::challenge::{sample_short_challenge, DEFAULT_BOUND, DEFAULT_WEIGHT};
use labinius::fields::{crossfield as cf, scalar::{B128, F162}};
use labinius::params::N;
use labinius::simd::commit::sms::{self, SmsKeys};
use labinius::Transcript;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

const LOG_PACKED: usize = 24;
const LOG_VARS: usize = 31;
const COLUMNS: usize = 1024;
const COLUMN_LEN: usize = 1 << 14;
const RING_ELEMENTS: usize = 4096;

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

fn read_bytes(dir: &PathBuf, name: &str) -> Vec<u8> {
    std::fs::read(dir.join(name)).expect("read precomputed SMS key file")
}

fn u32_vec(bytes: &[u8]) -> Vec<u32> {
    bytes.chunks_exact(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect()
}
fn i32_vec(bytes: &[u8]) -> Vec<i32> {
    bytes.chunks_exact(4).map(|c| i32::from_le_bytes(c.try_into().unwrap())).collect()
}
fn i16_vec(bytes: &[u8]) -> Vec<i16> {
    bytes.chunks_exact(2).map(|c| i16::from_le_bytes(c.try_into().unwrap())).collect()
}
fn u64_vec(bytes: &[u8]) -> Vec<u64> {
    bytes.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect()
}

pub fn run() {
    assert!(is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512vl")
        && is_x86_feature_detected!("avx512vbmi")
        && is_x86_feature_detected!("avx512vbmi2")
        && is_x86_feature_detected!("avx512vnni")
        && is_x86_feature_detected!("gfni"));
    let clock = Instant::now();
    let workers = labinius::par::threads();
    assert_eq!(workers, 8);
    let paired = labinius::par::CorePlacement::for_sibling_pairs(workers).is_some();
    println!("native-diag wave=5 workers={workers} sibling_pairs={paired} words={} columns={COLUMNS}", Table::WORDS);

    let path = std::env::args().nth(1).expect("fixed diagnostic input path");
    write_fixed_input(&path);
    let table = Table::load(&path);
    assert!(matches!(&table, Table::Mapped { .. }));
    std::fs::remove_file(&path).expect("remove fixed diagnostic input name");
    let values = table.words();
    let _ = labinius::par::pool();

    let sms_dir = PathBuf::from(std::env::var("LABINIUS_DIAGNOSTIC_SMS_DIR").expect("LABINIUS_DIAGNOSTIC_SMS_DIR"));
    let pairs = u32_vec(&read_bytes(&sms_dir, "sms-pairs.bin"));
    let mur = i32_vec(&read_bytes(&sms_dir, "sms-mur.bin"));
    let mu = u32_vec(&read_bytes(&sms_dir, "sms-mu.bin"));
    let digits_u8 = read_bytes(&sms_dir, "sms-digits.bin");
    let digits: Vec<i8> = digits_u8.into_iter().map(|b| b as i8).collect();
    let means = i32_vec(&read_bytes(&sms_dir, "sms-means.bin"));
    let limits = i16_vec(&read_bytes(&sms_dir, "sms-limits.bin"));
    let parity_words = u64_vec(&read_bytes(&sms_dir, "sms-parity.bin"));
    let keys = SmsKeys {
        pairs: &pairs,
        mur: &mur,
        mu: &mu,
        elements: RING_ELEMENTS,
        repair: Some(sms::RepairKeys { digits: &digits, means: &means, limits: &limits }),
        parity: Some(labinius::repair_class20_runtime::ParityKey { elements: RING_ELEMENTS, words: &parity_words }),
    };

    populate_words(values, &[], workers);
    let columns: Vec<&[B128]> = values.chunks_exact(COLUMN_LEN).collect();
    println!("native-diag phase=setup elapsed_ns={}", clock.elapsed().as_nanos());

    // Case 1: wide16 prefetch 2x2 factorial (a_pf in {t0, none} x k_dist in {5, 8} with prefetcht1).
    {
        let mut v0 = || sms::commit_columns_rows_w5_diag::<0, false, false>(&keys, &columns, workers);
        let mut v1 = || sms::commit_columns_rows_w5_diag::<1, false, false>(&keys, &columns, workers);
        let mut v2 = || sms::commit_columns_rows_w5_diag::<2, false, false>(&keys, &columns, workers);
        let mut v3 = || sms::commit_columns_rows_w5_diag::<3, false, false>(&keys, &columns, workers);
        crate::compare::run("sms-wide16-pf", &mut [
            ("w5-base", &mut v0),
            ("w5-nopfa-k5", &mut v1),
            ("w5-pfa-k8", &mut v2),
            ("w5-nopfa-k8", &mut v3),
        ]);
    }

    // Case 2: slice fused pack_r12_pair x source prefetch lookahead (h+2 vs h+4).
    {
        let mut v0 = || sms::commit_columns_rows_w5_diag::<0, false, false>(&keys, &columns, workers);
        let mut v1 = || sms::commit_columns_rows_w5_diag::<0, true, false>(&keys, &columns, workers);
        let mut v2 = || sms::commit_columns_rows_w5_diag::<0, false, true>(&keys, &columns, workers);
        let mut v3 = || sms::commit_columns_rows_w5_diag::<0, true, true>(&keys, &columns, workers);
        crate::compare::run("sms-slice-src", &mut [
            ("st-base", &mut v0),
            ("st-fusepack", &mut v1),
            ("st-ahead4", &mut v2),
            ("st-fusepack-a4", &mut v3),
        ]);
    }

    // Case 3: fold slice prefetch hint (T2 vs T1 vs T0 vs none).
    {
        let mut t = Transcript::new(b"wave5-fold");
        t.absorb_u64(0x1234_5678_9abc_def0);
        let challenges: Vec<_> = (0..COLUMNS)
            .map(|_| sample_short_challenge(&mut t, DEFAULT_WEIGHT, DEFAULT_BOUND).0)
            .collect();
        labinius::fold::prewarm(COLUMNS, workers);
        let dst_slot = std::cell::RefCell::new(vec![0i32; RING_ELEMENTS * N]);
        let run_f = |mode: u8| -> Vec<i32> {
            let mut dst = dst_slot.borrow_mut();
            match mode {
                0 => labinius::fold::fold_witness_bitsliced_into_w5_diag::<0>(values, COLUMNS, &challenges, COLUMN_LEN / 128, workers, &mut dst),
                1 => labinius::fold::fold_witness_bitsliced_into_w5_diag::<1>(values, COLUMNS, &challenges, COLUMN_LEN / 128, workers, &mut dst),
                2 => labinius::fold::fold_witness_bitsliced_into_w5_diag::<2>(values, COLUMNS, &challenges, COLUMN_LEN / 128, workers, &mut dst),
                _ => labinius::fold::fold_witness_bitsliced_into_w5_diag::<3>(values, COLUMNS, &challenges, COLUMN_LEN / 128, workers, &mut dst),
            }
            dst.clone()
        };
        let mut f0 = || run_f(0);
        let mut f1 = || run_f(1);
        let mut f2 = || run_f(2);
        let mut f3 = || run_f(3);
        crate::compare::run("fold-slice-pf", &mut [
            ("fs-t2", &mut f0),
            ("fs-t1", &mut f1),
            ("fs-t0", &mut f2),
            ("fs-nopf", &mut f3),
        ]);
    }

    // Shared transcript + partials setup for Cases 4 and 5.
    let mut t = Transcript::new(b"wave5-switch-partials");
    t.absorb_u64(0xdead_beef_cafe_1234);
    let hi: Vec<B128> = t.sample_b128(b"hi", LOG_PACKED);
    let batch: Vec<F162> = cf::eq_expand_f162(&t.sample_f162(b"switch-batch", 7));
    let (sets_arr, eq_factors) = cf::eq_expand_and_partials_factored_blocks::<64>(&hi, values, workers);
    let sets_vec: Vec<Vec<B128>> = sets_arr.into();
    let round_challenges: Vec<F162> = t.sample_f162(b"switch-rounds", LOG_PACKED);

    // Case 4: LeanSwitch materialize_prefix_range (BIND_WAYS x BIND_STRETCH).
    {
        let planes_slot = std::cell::RefCell::new(Some(cf::LeanSwitch::planes(1 << LOG_PACKED)));
        // Pre-fault planes cleanly once before timing.
        {
            let p = planes_slot.borrow();
            for buf in p.as_ref().unwrap() {
                let (addr, len) = buf.region();
                let mut off = 0usize;
                while off < len {
                    unsafe { core::ptr::write_volatile((addr + off) as *mut u8, 0) };
                    off += 2 << 20;
                }
            }
        }
        let run_sw = |ways: usize, stretch: usize| -> (Vec<[[u64; 3]; 2]>, [u64; 3]) {
            let planes = planes_slot.borrow_mut().take().unwrap();
            let mut sw = cf::LeanSwitch::with_sets_factored(
                values,
                eq_factors.clone(),
                &hi,
                &batch,
                workers,
                planes,
                sets_vec.clone(),
            ).expect("lean switch");
            let mut rounds = Vec::with_capacity(LOG_PACKED);
            for &r in &round_challenges {
                let m = sw.msg();
                rounds.push([m[0].0, m[1].0]);
                match (ways, stretch) {
                    (4, 2048) => sw.fold_w5_diag::<4, 2048>(r),
                    (8, 1024) => sw.fold_w5_diag::<8, 1024>(r),
                    (8, 2048) => sw.fold_w5_diag::<8, 2048>(r),
                    (16, 512) => sw.fold_w5_diag::<16, 512>(r),
                    _ => unreachable!(),
                }
            }
            let opened = sw.final_eval().0;
            *planes_slot.borrow_mut() = Some(sw.into_planes());
            (rounds, opened)
        };
        let mut s0 = || run_sw(4, 2048);
        let mut s1 = || run_sw(8, 1024);
        let mut s2 = || run_sw(8, 2048);
        let mut s3 = || run_sw(16, 512);
        crate::compare::run("switch-tune", &mut [
            ("sw-w4-s2048", &mut s0),
            ("sw-w8-s1024", &mut s1),
            ("sw-w8-s2048", &mut s2),
            ("sw-w16-s512", &mut s3),
        ]);
    }

    // Case 5: partials_blocks chunk size (4 vs 8 vs 16 vs 32).
    {
        let mut p0 = || cf::partials_blocks_w5_diag::<4>(&hi, values, workers);
        let mut p1 = || cf::partials_blocks_w5_diag::<8>(&hi, values, workers);
        let mut p2 = || cf::partials_blocks_w5_diag::<16>(&hi, values, workers);
        let mut p3 = || cf::partials_blocks_w5_diag::<32>(&hi, values, workers);
        crate::compare::run("partials-chunk", &mut [
            ("p-c4", &mut p0),
            ("p-c8", &mut p1),
            ("p-c16", &mut p2),
            ("p-c32", &mut p3),
        ]);
    }

    println!("native-diag phase=complete elapsed_ns={}", clock.elapsed().as_nanos());
}
