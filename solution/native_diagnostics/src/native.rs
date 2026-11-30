use labinius::challenge::{sample_short_challenges_parallel, DEFAULT_BOUND, DEFAULT_WEIGHT};
use labinius::fields::{crossfield as cf, scalar::B128};
use labinius::params::N;
use labinius::simd::commit::sms;
use labinius::Transcript;
use std::io::Write;
use std::time::Instant;

const LOG_PACKED: usize = 24;
const LOG_VARS: usize = 31;
const COLUMNS: usize = 1024;
const COLUMN_LEN: usize = 1 << 14;
const RING_ELEMENTS: usize = COLUMN_LEN / 4;

// Exact copies of the production allocator, Table, and prefault functions.
include!("production_memory.rs");

#[repr(C, align(64))]
struct Aligned64<T>(T);
#[repr(C, align(2097152))]
struct Aligned2M<T>(T);

const SMS_PAIRS_LEN: usize = include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_PAIRS")).len();
static SMS_PAIRS: Aligned2M<[u8; SMS_PAIRS_LEN]> = Aligned2M(*include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_PAIRS")));
const SMS_MUR_LEN: usize = include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_MUR")).len();
static SMS_MUR: Aligned64<[u8; SMS_MUR_LEN]> = Aligned64(*include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_MUR")));
const SMS_MU_LEN: usize = include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_MU")).len();
static SMS_MU: Aligned64<[u8; SMS_MU_LEN]> = Aligned64(*include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_MU")));
const SMS_DIGITS_LEN: usize = include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_DIGITS")).len();
static SMS_DIGITS: Aligned64<[u8; SMS_DIGITS_LEN]> = Aligned64(*include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_DIGITS")));
const SMS_MEANS_LEN: usize = include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_MEANS")).len();
static SMS_MEANS: Aligned64<[u8; SMS_MEANS_LEN]> = Aligned64(*include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_MEANS")));
const SMS_LIMITS_LEN: usize = include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_LIMITS")).len();
static SMS_LIMITS: Aligned64<[u8; SMS_LIMITS_LEN]> = Aligned64(*include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_LIMITS")));
const SMS_PARITY_LEN: usize = include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_PARITY")).len();
static SMS_PARITY: Aligned2M<[u8; SMS_PARITY_LEN]> = Aligned2M(*include_bytes!(env!("LABINIUS_DIAGNOSTIC_SMS_PARITY")));

fn sms_keys() -> sms::SmsKeys<'static> {
    let words = (RING_ELEMENTS / (2 * sms::LOCK)) * sms::LOCK_WORDS;
    assert_eq!(SMS_PAIRS_LEN, 4 * words);
    unsafe {
        sms::SmsKeys {
            pairs: std::slice::from_raw_parts(SMS_PAIRS.0.as_ptr() as *const u32, words),
            mur: std::slice::from_raw_parts(SMS_MUR.0.as_ptr() as *const i32, sms::mur_len(RING_ELEMENTS)),
            mu: std::slice::from_raw_parts(SMS_MU.0.as_ptr() as *const u32, N),
            elements: RING_ELEMENTS,
            repair: Some(sms::RepairKeys {
                digits: std::slice::from_raw_parts(SMS_DIGITS.0.as_ptr().cast::<i8>(), SMS_DIGITS_LEN),
                means: std::slice::from_raw_parts(SMS_MEANS.0.as_ptr().cast::<i32>(), SMS_MEANS_LEN / 4),
                limits: std::slice::from_raw_parts(SMS_LIMITS.0.as_ptr().cast::<i16>(), SMS_LIMITS_LEN / 2),
            }),
            parity: Some(labinius::repair_class20_runtime::ParityKey {
                elements: RING_ELEMENTS,
                words: std::slice::from_raw_parts(SMS_PARITY.0.as_ptr().cast::<u64>(), SMS_PARITY_LEN / 8),
            }),
        }
    }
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

fn digest_i32(v: &[i32]) -> [u64; 4] {
    let mut h = [0x9e37_79b9_7f4a_7c15u64; 4];
    for (i, c) in v.chunks_exact(4).enumerate() {
        let w0 = (c[0] as u32 as u64) | ((c[1] as u32 as u64) << 32);
        let w1 = (c[2] as u32 as u64) | ((c[3] as u32 as u64) << 32);
        let k = i & 3;
        h[k] = h[k].rotate_left(11) ^ w0.wrapping_mul(0xbf58_476d_1ce4_e5b9) ^ w1;
    }
    h
}

pub fn run() {
    assert!(is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512vl")
        && is_x86_feature_detected!("avx512vbmi")
        && is_x86_feature_detected!("avx512vbmi2")
        && is_x86_feature_detected!("avx512vnni")
        && is_x86_feature_detected!("gfni"), "native diagnostic needs the scored CPU features");
    let clock = Instant::now();
    let workers = labinius::par::threads();
    assert_eq!(workers, 8, "native diagnostic needs eight available CPUs");
    let paired = labinius::par::CorePlacement::for_sibling_pairs(workers).is_some();
    println!("native-diag config workers={workers} sibling_pairs={paired} words={} columns={COLUMNS} column_words={COLUMN_LEN}", Table::WORDS);

    let path = std::env::args().nth(1).expect("fixed diagnostic input path");
    write_fixed_input(&path);
    let table = Table::load(&path);
    assert!(matches!(&table, Table::Mapped { .. }), "native diagnostic input must be mapped");
    std::fs::remove_file(&path).expect("remove fixed diagnostic input name");
    let values = table.words();
    let _ = labinius::par::pool();
    populate_words(values, &SMS_PAIRS.0, workers);
    populate_words(&[], &SMS_PARITY.0, workers);
    let keys = sms_keys();
    let columns: Vec<&[B128]> = values.chunks_exact(COLUMN_LEN).collect();
    assert_eq!(columns.len(), COLUMNS);
    println!("native-diag phase=setup elapsed_ns={}", clock.elapsed().as_nanos());

    // Case 1: Full SMS commit 2x2 factorial (fused-j x k prefetch t0/t1) on top of Candidate #1
    {
        let mut v0 = || sms::commit_columns_rows_diag::<false, false>(&keys, &columns, workers);
        let mut v1 = || sms::commit_columns_rows_diag::<true, false>(&keys, &columns, workers);
        let mut v2 = || sms::commit_columns_rows_diag::<false, true>(&keys, &columns, workers);
        let mut v3 = || sms::commit_columns_rows_diag::<true, true>(&keys, &columns, workers);
        crate::compare::run("sms-fusion-pf", &mut [
            ("w3-base", &mut v0),
            ("w3-fused-j", &mut v1),
            ("w3-sep-kt1", &mut v2),
            ("w3-fused-j-kt1", &mut v3),
        ]);
    }

    // Case 2: Isolated slice + prefix 2x2 factorial (prefix idx prefetch x k0 inline)
    {
        let mut v0 = || sms::commit_prefix_diag::<true, false>(&columns, workers);
        let mut v1 = || sms::commit_prefix_diag::<false, false>(&columns, workers);
        let mut v2 = || sms::commit_prefix_diag::<true, true>(&columns, workers);
        let mut v3 = || sms::commit_prefix_diag::<false, true>(&columns, workers);
        crate::compare::run("sms-prefix-tune", &mut [
            ("pfx-base", &mut v0),
            ("pfx-nopf", &mut v1),
            ("pfx-k0-inline", &mut v2),
            ("pfx-k0-inline-nopf", &mut v3),
        ]);
    }

    // Case 3: Bitsliced fold (PF_AHEAD = 0, 2, 4 + outlined flush_upper)
    {
        let mut t = Transcript::new(b"wave4-fold");
        t.absorb_u64(0x57415645_34000001);
        let challenges = sample_short_challenges_parallel(&mut t, COLUMNS, DEFAULT_WEIGHT, DEFAULT_BOUND, workers);
        labinius::fold::prewarm(COLUMNS, workers);
        let mut dst = vec![0i32; RING_ELEMENTS * N];
        let mut v0 = |out: &mut Vec<i32>| labinius::fold::fold_witness_bitsliced_into_diag::<0, false>(values, COLUMNS, &challenges, COLUMN_LEN / 128, workers, out);
        let mut v1 = |out: &mut Vec<i32>| labinius::fold::fold_witness_bitsliced_into_diag::<2, false>(values, COLUMNS, &challenges, COLUMN_LEN / 128, workers, out);
        let mut v2 = |out: &mut Vec<i32>| labinius::fold::fold_witness_bitsliced_into_diag::<4, false>(values, COLUMNS, &challenges, COLUMN_LEN / 128, workers, out);
        let mut v3 = |out: &mut Vec<i32>| labinius::fold::fold_witness_bitsliced_into_diag::<4, true>(values, COLUMNS, &challenges, COLUMN_LEN / 128, workers, out);
        crate::compare::run_in_place("fold-tune", &mut dst, |s| digest_i32(s), &mut [
            ("f-base", &mut v0),
            ("f-pf2", &mut v1),
            ("f-pf4", &mut v2),
            ("f-pf4-nospill", &mut v3),
        ]);
    }

    // Case 4: Partials (CHUNK=2/4 x AHEAD=2/3 x T0/T1)
    {
        let mut t = Transcript::new(b"wave4-partials");
        t.absorb_u64(0x57415645_34000002);
        let hi = t.sample_b128(b"eval-hi", LOG_PACKED);
        let mut v0 = || cf::partials_blocks_diag::<2, 2, false>(&hi, values, workers);
        let mut v1 = || cf::partials_blocks_diag::<4, 2, false>(&hi, values, workers);
        let mut v2 = || cf::partials_blocks_diag::<4, 3, false>(&hi, values, workers);
        let mut v3 = || cf::partials_blocks_diag::<2, 2, true>(&hi, values, workers);
        crate::compare::run("partials-tune", &mut [
            ("p-c2-a2-t1", &mut v0),
            ("p-c4-a2-t1", &mut v1),
            ("p-c4-a3-t1", &mut v2),
            ("p-c2-a2-t0", &mut v3),
        ]);
    }

    println!("native-diag phase=complete elapsed_ns={}", clock.elapsed().as_nanos());
}
