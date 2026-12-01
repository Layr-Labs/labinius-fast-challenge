use labinius::fields::{crossfield as cf, scalar::B128};
use std::io::Write;
use std::time::Instant;

const LOG_PACKED: usize = 24;
const LOG_VARS: usize = 31;
const COLUMNS: usize = 1024;
const COLUMN_LEN: usize = 1 << 14;

// Exact copies of the production allocator, Table, and prefault functions.
include!("production_memory.rs");

#[repr(C, align(64))]
struct Aligned64<T>(T);
const KEY_LEN: usize = include_bytes!(env!("LABINIUS_DIAGNOSTIC_PAIR_KEY")).len();
static KEY: Aligned64<[u8; KEY_LEN]> =
    Aligned64(*include_bytes!(env!("LABINIUS_DIAGNOSTIC_PAIR_KEY")));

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
    extern "C" { fn sched_getscheduler(pid: i32) -> i32; }
    let policy = unsafe { sched_getscheduler(0) };
    assert_eq!(policy, 0, "native diagnostic needs normal scheduling");
    let paired = labinius::par::CorePlacement::for_sibling_pairs(workers).is_some();
    println!("native-diag config workers={workers} sibling_pairs={paired} words={} columns={COLUMNS} column_words={COLUMN_LEN} scheduling_policy={policy} allocator=production-copy profile=release opt=3 lto=fat codegen_units=1", Table::WORDS);
    println!("native-diag config rustflags={:?} encoded_rustflags={:?}", option_env!("LABINIUS_DIAGNOSTIC_RUSTFLAGS"), option_env!("LABINIUS_DIAGNOSTIC_ENCODED_RUSTFLAGS"));

    let path = std::env::args().nth(1).expect("fixed diagnostic input path");
    write_fixed_input(&path);
    let table = Table::load(&path);
    assert!(matches!(&table, Table::Mapped { .. }), "native diagnostic input must be mapped");
    std::fs::remove_file(&path).expect("remove fixed diagnostic input name");
    let values = table.words();
    let _ = labinius::par::pool();
    let planes = cf::LeanSwitch::planes(1 << LOG_PACKED);
    populate_words(values, &KEY.0, workers);
    let key_words = (2048 / 8) * (648 * 7 * 8);
    assert_eq!(KEY_LEN, 4 * key_words, "exact production SMS pair key image length");
    assert_eq!(KEY.0.as_ptr() as usize % 64, 0, "production key alignment");
    assert!(cfg!(target_endian = "little"));
    let keys = unsafe { std::slice::from_raw_parts(KEY.0.as_ptr().cast::<u32>(), key_words) };
    let columns: Vec<&[B128]> = values.chunks_exact(COLUMN_LEN).collect();
    assert_eq!(columns.len(), COLUMNS);
    println!("native-diag phase=setup elapsed_ns={} input_address_mod4096={} key_address_mod64={} key_bytes={KEY_LEN}", clock.elapsed().as_nanos(), values.as_ptr() as usize % 4096, KEY.0.as_ptr() as usize % 64);

    // Case 1: wide_sink_rows software-pipelined 27-row asm loop (full 64x128x24x27 volume)
    {
        let mut w_base = || labinius::simd::commit::sms::diag_wide16_bench::<0>(keys, workers);
        let mut w_pipe = || labinius::simd::commit::sms::diag_wide16_bench::<1>(keys, workers);
        let mut w_pipe_a2 = || labinius::simd::commit::sms::diag_wide16_bench::<2>(keys, workers);
        let mut w_pipe_nopfa = || labinius::simd::commit::sms::diag_wide16_bench::<3>(keys, workers);
        crate::compare::run("wide16-opt", &mut [
            ("w16-base", &mut w_base),
            ("w16-pipe", &mut w_pipe),
            ("w16-pipe-a2", &mut w_pipe_a2),
            ("w16-pipe-nopfa", &mut w_pipe_nopfa),
        ]);
    }

    // Case 2: chunk reconstruction fusion (finish->ipass_d_c5, fused c4, 1-branch + barrett ipass_a)
    {
        let mut cr_base = || labinius::simd::commit::sms::diag_chunk_recon_bench::<0>(workers);
        let mut cr_fuse_fin = || labinius::simd::commit::sms::diag_chunk_recon_bench::<1>(workers);
        let mut cr_ipassa = || labinius::simd::commit::sms::diag_chunk_recon_bench::<2>(workers);
        let mut cr_all = || labinius::simd::commit::sms::diag_chunk_recon_bench::<3>(workers);
        crate::compare::run("chunk-recon-opt", &mut [
            ("cr-base", &mut cr_base),
            ("cr-fuse-fin", &mut cr_fuse_fin),
            ("cr-ipassa-opt", &mut cr_ipassa),
            ("cr-all", &mut cr_all),
        ]);
    }

    // Case 3: full end-to-end bitsliced fold (plan + run_team + write_acc into pre-faulted wire dst)
    {
        let mut t = labinius::Transcript::new(b"wave7-fold-diag");
        t.absorb_bytes(b"seed-wave7");
        let challenges = labinius::challenge::sample_short_challenges_parallel(
            &mut t,
            COLUMNS,
            labinius::challenge::DEFAULT_WEIGHT,
            labinius::challenge::DEFAULT_BOUND,
            workers,
        );
        labinius::fold::prewarm(COLUMNS, workers);
        let bpc = COLUMN_LEN / 128;
        let mut dst = vec![0i32; bpc * 32 * labinius::params::N];
        let dst_addr = dst.as_mut_ptr() as usize;
        let dst_len = dst.len();
        let hash_dst = |buf: &[i32]| -> u64 {
            let mut h0 = 0x9e37_79b9_7f4a_7c15u64;
            let mut h1 = 0xbf58_476d_1ce4_e5b9u64;
            for chunk in buf.chunks_exact(4) {
                let a = (chunk[0] as u32 as u64) | ((chunk[1] as u32 as u64) << 32);
                let b = (chunk[2] as u32 as u64) | ((chunk[3] as u32 as u64) << 32);
                h0 = h0.rotate_left(7) ^ a.wrapping_mul(0x9e37_79b9_7f4a_7c15);
                h1 = h1.rotate_left(11) ^ b.wrapping_mul(0x94d0_49bb_1331_11ebu64);
            }
            h0 ^ h1
        };
        let mut f_base = || {
            let s = unsafe { std::slice::from_raw_parts_mut(dst_addr as *mut i32, dst_len) };
            labinius::fold::diag_fold_full_bench::<0>(values, COLUMNS, &challenges, bpc, workers, s);
            hash_dst(s)
        };
        let mut f_g32_s4 = || {
            let s = unsafe { std::slice::from_raw_parts_mut(dst_addr as *mut i32, dst_len) };
            labinius::fold::diag_fold_full_bench::<1>(values, COLUMNS, &challenges, bpc, workers, s);
            hash_dst(s)
        };
        let mut f_g32_s8 = || {
            let s = unsafe { std::slice::from_raw_parts_mut(dst_addr as *mut i32, dst_len) };
            labinius::fold::diag_fold_full_bench::<2>(values, COLUMNS, &challenges, bpc, workers, s);
            hash_dst(s)
        };
        let mut f_g16_s4 = || {
            let s = unsafe { std::slice::from_raw_parts_mut(dst_addr as *mut i32, dst_len) };
            labinius::fold::diag_fold_full_bench::<3>(values, COLUMNS, &challenges, bpc, workers, s);
            hash_dst(s)
        };
        crate::compare::run("fold-full-opt", &mut [
            ("f-base-g32-s0", &mut f_base),
            ("f-g32-s4", &mut f_g32_s4),
            ("f-g32-s8", &mut f_g32_s8),
            ("f-g16-s4", &mut f_g16_s4),
        ]);
        std::hint::black_box(&dst);
    }

    // Case 4: challenge sampling exact-margin f32 fast path (8x reps of 1024 challenges)
    {
        let mut t = labinius::Transcript::new(b"wave7-challenge-diag");
        t.absorb_bytes(&KEY.0[..65536]);
        let mut c_base = || labinius::challenge::diag_challenge_bench::<0>(&t, COLUMNS, 8, workers);
        let mut c_f32_33 = || labinius::challenge::diag_challenge_bench::<1>(&t, COLUMNS, 8, workers);
        let mut c_f32_222 = || labinius::challenge::diag_challenge_bench::<2>(&t, COLUMNS, 8, workers);
        let mut c_f32_123 = || labinius::challenge::diag_challenge_bench::<3>(&t, COLUMNS, 8, workers);
        crate::compare::run("challenge-opt", &mut [
            ("ch-base-f64", &mut c_base),
            ("ch-f32-33", &mut c_f32_33),
            ("ch-f32-222", &mut c_f32_222),
            ("ch-f32-123", &mut c_f32_123),
        ]);
    }

    // Case 5: fused 512-bit batch-pair slicer (`g0` spill cut 85 -> 32 + unrolled pair merge + T0 PF)
    {
        let mut s_base = || labinius::simd::commit::sms::diag_slice_pair_bench::<0>(&columns, workers);
        let mut s_spill = || labinius::simd::commit::sms::diag_slice_pair_bench::<1>(&columns, workers);
        let mut s_unroll = || labinius::simd::commit::sms::diag_slice_pair_bench::<2>(&columns, workers);
        let mut s_unroll_t0 = || labinius::simd::commit::sms::diag_slice_pair_bench::<3>(&columns, workers);
        crate::compare::run("slice-pair-opt", &mut [
            ("sl-base", &mut s_base),
            ("sl-spill-g0", &mut s_spill),
            ("sl-unroll-g0", &mut s_unroll),
            ("sl-unroll-t0", &mut s_unroll_t0),
        ]);
    }

    std::hint::black_box(&planes);
    std::hint::black_box(&columns);
    println!("native-diag phase=complete elapsed_ns={}", clock.elapsed().as_nanos());
}
