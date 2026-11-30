use labinius::challenge::{sample_short_challenges_parallel, Transcript, DEFAULT_BOUND, DEFAULT_WEIGHT};
use labinius::fields::scalar::{B128, F162};
use std::io::Write;
use std::time::Instant;

const LOG_PACKED: usize = 24;
const LOG_VARS: usize = 31;
const COLUMNS: usize = 1024;
const COLUMN_LEN: usize = 1 << 14;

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

fn hash_i32_slice(data: &[i32]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &x in data.iter().step_by(7) {
        h ^= x as u32 as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    for &x in &data[..64.min(data.len())] {
        h ^= x as u32 as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    for &x in &data[data.len().saturating_sub(64)..] {
        h ^= x as u32 as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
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
    populate_words(values, &[], workers);
    let columns: Vec<&[B128]> = values.chunks_exact(COLUMN_LEN).collect();
    assert_eq!(columns.len(), COLUMNS);
    println!("native-diag phase=setup elapsed_ns={} input_address_mod4096={}", clock.elapsed().as_nanos(), values.as_ptr() as usize % 4096);

    // Case 1: isolated slice + pack_r12 + prefix over the full 256 MiB table
    {
        let mut sp_base = || labinius::simd::ntt::bin_asm::diag_slice_prefix_bench::<false, false>(&columns, workers);
        let mut sp_fuse512 = || labinius::simd::ntt::bin_asm::diag_slice_prefix_bench::<true, false>(&columns, workers);
        let mut sp_mouter = || labinius::simd::ntt::bin_asm::diag_slice_prefix_bench::<false, true>(&columns, workers);
        let mut sp_both = || labinius::simd::ntt::bin_asm::diag_slice_prefix_bench::<true, true>(&columns, workers);
        crate::compare::run("sms-slice-prefix", &mut [
            ("sp-base", &mut sp_base),
            ("sp-fuse512", &mut sp_fuse512),
            ("sp-mouter", &mut sp_mouter),
            ("sp-fuse512-mouter", &mut sp_both),
        ]);
    }

    // Case 2: isolated tail27_sms_run over full production volume
    {
        let mut t27_base = || labinius::simd::ntt::bin_asm::diag_tail27_bench::<0>(workers);
        let mut t27_lutbar = || labinius::simd::ntt::bin_asm::diag_tail27_bench::<1>(workers);
        let mut t27_pf14 = || labinius::simd::ntt::bin_asm::diag_tail27_bench::<2>(workers);
        let mut t27_pf2blk = || labinius::simd::ntt::bin_asm::diag_tail27_bench::<3>(workers);
        crate::compare::run("tail27-opt", &mut [
            ("t27-base", &mut t27_base),
            ("t27-lutbar", &mut t27_lutbar),
            ("t27-pf14", &mut t27_pf14),
            ("t27-pf2blk", &mut t27_pf2blk),
        ]);
    }

    // Case 3: full 32-block bitsliced fold (bpc = 128, 4096 ring elements, 256 MiB table)
    {
        let mut t = Transcript::new(b"wave6-fold-diag");
        let challenges = sample_short_challenges_parallel(&mut t, COLUMNS, DEFAULT_WEIGHT, DEFAULT_BOUND, workers);
        labinius::fold::prewarm(COLUMNS, workers);
        let bpc = COLUMN_LEN / 128;
        let mut fold_dst = vec![0i32; bpc * 32 * labinius::params::N];
        let dst_addr = fold_dst.as_mut_ptr() as usize;
        let dst_len = fold_dst.len();
        let mut f_base = || {
            let dst = unsafe { std::slice::from_raw_parts_mut(dst_addr as *mut i32, dst_len) };
            assert!(labinius::fold::diag_fold_witness_bitsliced_into::<0>(values, COLUMNS, &challenges, bpc, workers, dst));
            hash_i32_slice(dst)
        };
        let mut f_nopf = || {
            let dst = unsafe { std::slice::from_raw_parts_mut(dst_addr as *mut i32, dst_len) };
            assert!(labinius::fold::diag_fold_witness_bitsliced_into::<1>(values, COLUMNS, &challenges, bpc, workers, dst));
            hash_i32_slice(dst)
        };
        let mut f_t1 = || {
            let dst = unsafe { std::slice::from_raw_parts_mut(dst_addr as *mut i32, dst_len) };
            assert!(labinius::fold::diag_fold_witness_bitsliced_into::<2>(values, COLUMNS, &challenges, bpc, workers, dst));
            hash_i32_slice(dst)
        };
        let mut f_perm = || {
            let dst = unsafe { std::slice::from_raw_parts_mut(dst_addr as *mut i32, dst_len) };
            assert!(labinius::fold::diag_fold_witness_bitsliced_into::<3>(values, COLUMNS, &challenges, bpc, workers, dst));
            hash_i32_slice(dst)
        };
        crate::compare::run("fold-opt", &mut [
            ("fold-base", &mut f_base),
            ("fold-nopf", &mut f_nopf),
            ("fold-t1", &mut f_t1),
            ("fold-permfold", &mut f_perm),
        ]);
    }

    // Case 4: full 256 MiB row evaluation (1024 cols x 16384 B128 words)
    {
        let mut state = 0x243f_6a88_85a3_08d3u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let p0: Vec<F162> = (0..14)
            .map(|_| F162([next(), next(), next() & ((1u64 << 34) - 1)]))
            .collect();
        let mut ev_base = || labinius::eval::diag_row_evaluate_words::<0>(values, &p0, workers);
        let mut ev_pf96 = || labinius::eval::diag_row_evaluate_words::<1>(values, &p0, workers);
        let mut ev_4c = || labinius::eval::diag_row_evaluate_words::<2>(values, &p0, workers);
        let mut ev_4c_nopf = || labinius::eval::diag_row_evaluate_words::<3>(values, &p0, workers);
        crate::compare::run("row-eval-opt", &mut [
            ("ev-base-2c", &mut ev_base),
            ("ev-2c-pf96", &mut ev_pf96),
            ("ev-4c-sb", &mut ev_4c),
            ("ev-4c-sb-nopf", &mut ev_4c_nopf),
        ]);
    }

    println!("native-diag phase=complete elapsed_ns={}", clock.elapsed().as_nanos());
}
