use labinius::fields::crossfield as cf;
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

    // Case 1: Full D=6 CP=208 commitment comparing exact HEAD baseline vs Wave 1 pft0 vs wide16 pft0 vs tail27 nopf (all 4 bit-exact checked!).
    let mut c_head = || sms::diag::bench_head_exact(&key7, &columns, workers);
    let mut c_cur = || sms::diag::bench_cur_pft0(&key7, &columns, workers);
    let mut c_wide = || sms::diag::bench_wide_pft0(&key7, &columns, workers);
    let mut c_nopf = || sms::diag::bench_tail_nopf_wide_pft0(&key7, &columns, workers);
    crate::compare::run("tail27-wide16-pf", &mut [
        ("head-exact", &mut c_head),
        ("cur-pft0", &mut c_cur),
        ("wide-pft0", &mut c_wide),
        ("tail-nopf-wide-pft0", &mut c_nopf),
    ]);

    // Case 2: End-to-end partials + LeanSwitch across PREFIX_SETS = 32, 64, 128, 256 (all 4 bit-exact checked!).
    let mut tr = labinius::Transcript::new(b"diag-partials-switch-init");
    let hi = tr.sample_b128(b"hi", LOG_PACKED);
    let batch = cf::eq_expand_f162(&tr.sample_f162(b"switch-batch", 7));
    let mut planes = cf::LeanSwitch::planes(1 << LOG_PACKED);
    let prefault_bound = ((1usize << LOG_PACKED) / 32 * 8).min(planes[0].len() * 8);
    for p in &mut planes {
        let (addr, _) = p.region();
        unsafe {
            sys::madvise(addr as *mut core::ffi::c_void, prefault_bound, sys::MADV_POPULATE_WRITE);
        }
    }
    let planes_cell = std::cell::RefCell::new(Some(planes));
    let run_ps = |g: usize| -> (Vec<B128>, Vec<[[u64; 3]; 2]>, F162) {
        let pl = planes_cell.borrow_mut().take().unwrap();
        let (sets, eq): (Vec<Vec<B128>>, cf::EqFactors) = match g {
            32 => {
                let (s, e) = cf::eq_expand_and_partials_factored_blocks::<32>(&hi, values, workers);
                (s.into(), e)
            }
            64 => {
                let (s, e) = cf::eq_expand_and_partials_factored_blocks::<64>(&hi, values, workers);
                (s.into(), e)
            }
            128 => {
                let (s, e) = cf::eq_expand_and_partials_factored_blocks::<128>(&hi, values, workers);
                (s.into(), e)
            }
            _ => {
                let (s, e) = cf::eq_expand_and_partials_factored_blocks::<256>(&hi, values, workers);
                (s.into(), e)
            }
        };
        let partials = cf::partials_from_sets(&sets, &hi);
        let mut sw = cf::LeanSwitch::with_sets_factored(values, eq, &hi, &batch, workers, pl, sets).unwrap();
        let mut t = labinius::Transcript::new(b"diag-switch-rounds");
        let mut rounds = Vec::with_capacity(LOG_PACKED);
        for _ in 0..LOG_PACKED {
            let msg = sw.msg();
            t.absorb_f162(&msg);
            let r = t.sample_f162(b"switch-round", 1)[0];
            rounds.push(msg.map(|v| v.0));
            sw.fold(r);
        }
        let opened = sw.final_eval();
        *planes_cell.borrow_mut() = Some(sw.into_planes());
        (partials, rounds, opened)
    };
    let mut ps32 = || run_ps(32);
    let mut ps64 = || run_ps(64);
    let mut ps128 = || run_ps(128);
    let mut ps256 = || run_ps(256);
    crate::compare::run("partials-switch", &mut [
        ("ps-32", &mut ps32),
        ("ps-64", &mut ps64),
        ("ps-128", &mut ps128),
        ("ps-256", &mut ps256),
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
    let mut r_256 = || labinius::eval::row_evaluate_words_factored::<8, true>(values, &p0, workers);
    let mut r_512 = || labinius::eval::row_evaluate_words_factored::<9, true>(values, &p0, workers);
    let mut r_1024 = || labinius::eval::row_evaluate_words_factored::<10, true>(values, &p0, workers);
    crate::compare::run("row-eval-tune", &mut [
        ("row-base", &mut r_base),
        ("row-fact-256-2c", &mut r_256),
        ("row-fact-512-2c", &mut r_512),
        ("row-fact-1024-2c", &mut r_1024),
    ]);

    println!("native-diag phase=complete elapsed_ns={}", clock.elapsed().as_nanos());
}
