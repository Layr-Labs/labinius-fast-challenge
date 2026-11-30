// WAVE5-DIAG: Balanced Xeon A/B helpers for wide16 prefetch tuning and slice/source tuning.

macro_rules! def_wide_sink_w5 {
    ($fn_name:ident, $mac:ident) => {
        #[inline(never)]
        #[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
        unsafe fn $fn_name<const RED: bool, const FIRST: bool>(
            kp: *const u32,
            accp: *mut i32,
            bias: *const i32,
            blk: usize,
            w0: *const i16,
            r0: usize,
            r1: usize,
        ) {
            let fold_m = if RED { _mm512_load_si512(FOLD.0.as_ptr() as *const __m512i) } else { _mm512_setzero_si512() };
            let fold_x = if RED { _mm512_load_si512(FOLD.0.as_ptr().add(16) as *const __m512i) } else { _mm512_setzero_si512() };
            for i in r0..r1 {
                let j = 27 * blk + i;
                let x: [__m512i; LOCK] = core::array::from_fn(|h| _mm512_load_si512((w0.add(32 * 27 * h) as *const __m512i).add(i)));
                let k = kp.add(j * STREAMS * LOCK);
                let a = accp.add(j * STREAMS * 16);
                if RED && FIRST {
                    core::arch::asm!(concat!($mac!(reduce_first), "/* {w} {k2} */"),
                        w = in(reg) w0.add(32*i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * STREAMS * LOCK),
                        b = in(reg) bias.add(j * DIGITS),
                        in("zmm27") fold_m, in("zmm28") fold_x,
                        x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                        x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                        out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _,
                        out("zmm26") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags));
                } else if FIRST {
                    core::arch::asm!(concat!($mac!(plain_first), "/* {f} {w} {k2} */"),
                        w = in(reg) w0.add(32*i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * STREAMS * LOCK),
                        f = in(reg) FOLD.0.as_ptr(), b = in(reg) bias.add(j * DIGITS),
                        x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                        x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                        out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _,
                        out("zmm26") _, out("zmm27") _, out("zmm28") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags));
                } else if RED {
                    core::arch::asm!(concat!($mac!(reduce), "/* {w} {k2} */"),
                        w = in(reg) w0.add(32*i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * STREAMS * LOCK),
                        in("zmm27") fold_m, in("zmm28") fold_x,
                        x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                        x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                        out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _,
                        out("zmm26") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags));
                } else {
                    core::arch::asm!(concat!($mac!(plain), "/* {f} {w} {k2} */"),
                        w = in(reg) w0.add(32*i + 10368), a = in(reg) a, k = in(reg) k, k2 = in(reg) k.add(N * STREAMS * LOCK),
                        f = in(reg) FOLD.0.as_ptr(),
                        x0 = inout(zmm_reg) x[0] => _, x1 = inout(zmm_reg) x[1] => _, x2 = inout(zmm_reg) x[2] => _, x3 = inout(zmm_reg) x[3] => _,
                        x4 = inout(zmm_reg) x[4] => _, x5 = inout(zmm_reg) x[5] => _, x6 = inout(zmm_reg) x[6] => _, x7 = inout(zmm_reg) x[7] => _,
                        out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _,
                        out("zmm26") _, out("zmm27") _, out("zmm28") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags));
                }
            }
        }
    };
}

def_wide_sink_w5!(wide_sink_rows_nopfa_k5, sms_wide16_nopfa_k5);
def_wide_sink_w5!(wide_sink_rows_pfa_k8, sms_wide16_pfa_k8);
def_wide_sink_w5!(wide_sink_rows_nopfa_k8, sms_wide16_nopfa_k8);

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn group_w5_diag<
    const WIDE_MODE: u8,
    const FUSE_PACK: bool,
    const AHEAD4: bool,
    F: FnMut(usize),
    C: FnMut(usize) -> bool,
    E: FnMut(),
>(
    cols: &[&[B128]],
    keys: &SmsKeys,
    np: usize,
    range: core::ops::Range<usize>,
    out: RowsOut,
    ws: &mut SmsWorker,
    dst: *mut [u32; N],
    mut sync: F,
    mut claim: C,
    mut ensure_dst: E,
) -> usize {
    let g = cols.len();
    let mut repair_flags = Vec::<RepairFlag>::new();
    let hl = np / 2;
    static ZERO64: [B128; 8 * 16] = [B128::ZERO; 8 * 16];
    let kbase = keys.pairs.as_ptr();
    fill_stream(&mut ws.acc[0], 0, fold_bias(folds_in_range(np, range.clone())));
    let first_chunk = chunk_at(np, range.start);
    let mut bias = keys.mur.as_ptr().add(first_chunk * N * DIGITS);
    let acc = ws.acc[0].v.as_mut_ptr() as *mut i32;
    let w = ws.w.as_mut_ptr() as *mut i16;
    let mut b = range.start;
    let mut end = range.end;
    while b < end {
        let local = b % hl;
        let ic = local % CHUNK_PAIRS;
        let limit = (FOLD_PAIRS - ic % FOLD_PAIRS).min(CHUNK_PAIRS - ic).min(hl - local).min(end - b);
        let step = if limit >= 16 { 16 } else { 8 };
        let idx = ws.idx.as_mut_ptr();
        let mut cols16: [*const B128; 16] = core::array::from_fn(|l| {
            if l < g { cols[l].as_ptr().add(8 * b) } else { ZERO64.as_ptr() }
        });
        let mut source = |h: usize, out_idx: *mut crate::simd::transpose_f162::SmsR3PairIndex32| {
            if AHEAD4 {
                if b == range.start && h == 0 {
                    for lead in 1..4usize {
                        if lead < step {
                            for l in 0..g {
                                let p = cols16[l].wrapping_add(8 * lead).cast::<i8>();
                                _mm_prefetch::<_MM_HINT_T1>(p);
                                _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                            }
                        }
                    }
                }
                if b + h + 4 < end {
                    for l in 0..g {
                        let p = cols16[l].wrapping_add(32).cast::<i8>();
                        _mm_prefetch::<_MM_HINT_T1>(p);
                        _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                    }
                }
            } else {
                if h == 0 && 1 < step {
                    for l in 0..g {
                        let p = cols16[l].wrapping_add(8).cast::<i8>();
                        _mm_prefetch::<_MM_HINT_T1>(p);
                        _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                    }
                }
                if h + 2 < step {
                    for l in 0..g {
                        let p = cols16[l].wrapping_add(16).cast::<i8>();
                        _mm_prefetch::<_MM_HINT_T1>(p);
                        _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                    }
                } else if h + 1 == step && b + step < end {
                    for l in 0..g {
                        let p = cols16[l].wrapping_add(8).cast::<i8>();
                        _mm_prefetch::<_MM_HINT_T1>(p);
                        _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                    }
                }
            }
            if FUSE_PACK && (h & 1 == 1) {
                crate::simd::transpose_f162::slice_b128_cols16_sms_r3pair_fused_pair_into(
                    &cols16,
                    &mut *out_idx.sub(1),
                    &mut *out_idx,
                );
            } else {
                crate::simd::transpose_f162::slice_b128_cols16_r3pair_into(&cols16, &mut *out_idx);
            }
            for p in &mut cols16 { *p = p.add(8); }
        };
        let k = kbase.add((b / LOCK) * LOCK_WORDS);
        let first = (b - b / hl * hl) % CHUNK_PAIRS == 0;
        let fold_now = {
            let local = b + step - (b / hl) * hl;
            let in_chunk = (b - (b / hl) * hl) % CHUNK_PAIRS + step;
            in_chunk % FOLD_PAIRS == 0 || local % CHUNK_PAIRS == 0 || local == hl
        };
        if step == 16 {
            let f: unsafe fn(*const u32, *mut i32, *const i32, usize, *const i16, usize, usize) = match (WIDE_MODE, fold_now, first) {
                (0, true, true) => wide_sink_rows::<true, true>,
                (0, false, true) => wide_sink_rows::<false, true>,
                (0, true, false) => wide_sink_rows::<true, false>,
                (0, false, false) => wide_sink_rows::<false, false>,
                (1, true, true) => wide_sink_rows_nopfa_k5::<true, true>,
                (1, false, true) => wide_sink_rows_nopfa_k5::<false, true>,
                (1, true, false) => wide_sink_rows_nopfa_k5::<true, false>,
                (1, false, false) => wide_sink_rows_nopfa_k5::<false, false>,
                (2, true, true) => wide_sink_rows_pfa_k8::<true, true>,
                (2, false, true) => wide_sink_rows_pfa_k8::<false, true>,
                (2, true, false) => wide_sink_rows_pfa_k8::<true, false>,
                (2, false, false) => wide_sink_rows_pfa_k8::<false, false>,
                (_, true, true) => wide_sink_rows_nopfa_k8::<true, true>,
                (_, false, true) => wide_sink_rows_nopfa_k8::<false, true>,
                (_, true, false) => wide_sink_rows_nopfa_k8::<true, false>,
                (_, false, false) => wide_sink_rows_nopfa_k8::<false, false>,
            };
            if FUSE_PACK {
                vb::ntt_bin_batch32_r3pair_source_prepacked::<P, 16, true, true, _, _>(idx, w, &mut WideSinkDyn { k, acc, b: bias, f }, &mut source);
            } else {
                vb::ntt_bin_batch32_r3pair_source::<P, 16, true, true, _, _>(idx, w, &mut WideSinkDyn { k, acc, b: bias, f }, &mut source);
            }
        } else if FUSE_PACK {
            if first && fold_now {
                vb::ntt_bin_batch32_r3pair_source_prepacked::<P, LOCK, true, true, _, _>(idx, w, &mut Sink::<true, true> { k, acc, b: bias }, &mut source);
            } else if first {
                vb::ntt_bin_batch32_r3pair_source_prepacked::<P, LOCK, true, true, _, _>(idx, w, &mut Sink::<false, true> { k, acc, b: bias }, &mut source);
            } else if fold_now {
                vb::ntt_bin_batch32_r3pair_source_prepacked::<P, LOCK, true, true, _, _>(idx, w, &mut Sink::<true> { k, acc, b: bias }, &mut source);
            } else {
                vb::ntt_bin_batch32_r3pair_source_prepacked::<P, LOCK, true, true, _, _>(idx, w, &mut Sink::<false> { k, acc, b: bias }, &mut source);
            }
        } else if first && fold_now {
            vb::ntt_bin_batch32_r3pair_source::<P, LOCK, true, true, _, _>(idx, w, &mut Sink::<true, true> { k, acc, b: bias }, &mut source);
        } else if first {
            vb::ntt_bin_batch32_r3pair_source::<P, LOCK, true, true, _, _>(idx, w, &mut Sink::<false, true> { k, acc, b: bias }, &mut source);
        } else if fold_now {
            vb::ntt_bin_batch32_r3pair_source::<P, LOCK, true, true, _, _>(idx, w, &mut Sink::<true> { k, acc, b: bias }, &mut source);
        } else {
            vb::ntt_bin_batch32_r3pair_source::<P, LOCK, true, true, _, _>(idx, w, &mut Sink::<false> { k, acc, b: bias }, &mut source);
        }
        sync(b + step);
        let (e, cph) = (b + step, chunks_per_half(np));
        let (eh, local) = ((e - 1) / hl, e - (e - 1) / hl * hl);
        if local % CHUNK_PAIRS == 0 || local == hl {
            let chunk = eh * cph + (local - 1) / CHUNK_PAIRS;
            bias = keys.mur.as_ptr().add((chunk + 1) * N * DIGITS);
            for d in (0..CHUNKED - 1).step_by(2) {
                let pd = &mut ws.pend[0];
                for blk in 0..4 {
                    finish_stream_pair_blk_interleaved(&mut ws.acc[0], 1 + d, 2 + d, pd, blk);
                    gen_small::intt_sms_scaled_blk_9721(pd, blk);
                }
                if d < 4 {
                    ipass_a_and_reconstruct_repair::<false>(pd, d, chunk, d + 1, keys, &mut ws.total[0], g, &mut repair_flags);
                } else {
                    ipass_a_and_reconstruct_repair::<true>(pd, d, chunk, d + 1, keys, &mut ws.total[0], g, &mut repair_flags);
                }
            }
            if !repair_flags.is_empty() {
                apply_repair_flags(&mut repair_flags, keys, cols, chunk, &mut ws.total[0]);
            }
            if e < end && !claim(e) {
                end = e;
            }
        }
        b += step;
    }
    let corr = (P as i32 - fold_bias(folds_in_range(np, end..range.end))) % P as i32;
    ensure_dst();
    match out {
        RowsOut::Full => write_rows(&mut ws.acc[0], &mut ws.total[0], keys, g, dst, RowsMode::Full, corr),
        RowsOut::Part(state) => {
            let mut done = state.lock().unwrap();
            let len = end - range.start;
            let mode = if *done == 0 { RowsMode::First } else if *done + len < np { RowsMode::Middle } else { RowsMode::Second };
            write_rows(&mut ws.acc[0], &mut ws.total[0], keys, g, dst, mode, corr);
            *done += len;
        }
    }
    end
}

pub fn commit_columns_rows_w5_diag<const WIDE_MODE: u8, const FUSE_PACK: bool, const AHEAD4: bool>(
    keys: &SmsKeys,
    columns: &[&[B128]],
    workers: usize,
) -> Vec<[u32; N]> {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let np = columns[0].len() / 8;
    let g = 16usize;
    let groups = columns.len().div_ceil(g);
    let pairs = workers / 2;
    let mut rows: Vec<[u32; N]> = Vec::with_capacity(columns.len() * 2);
    let dst = rows.as_mut_ptr() as usize;
    let total_bytes = columns.len() * 2 * core::mem::size_of::<[u32; N]>();
    let rows_pages = total_bytes.div_ceil(2 << 20);
    let placement = crate::par::CorePlacement::for_sibling_pairs(workers);
    let waitpkg = has_waitpkg();
    let parts = parts(np, &[]);
    let mut schedule: Vec<(usize, core::ops::Range<usize>)> = Vec::with_capacity(groups * parts.len() + 16);
    let cph = chunks_per_half(np);
    let tail_groups = 4usize;
    let sub_chunks = 2usize;
    let head = groups - tail_groups;
    for gi in 0..groups { schedule.push((gi, parts[0].clone())); }
    for gi in 0..head { schedule.push((gi, parts[1].clone())); }
    let hl = np / 2;
    let at = |c: usize| hl + (c * CHUNK_PAIRS).min(hl);
    let mut c = 0usize;
    while c < cph {
        let nc = (c + sub_chunks).min(cph);
        let r = at(c)..at(nc);
        for gi in head..groups { schedule.push((gi, r.clone())); }
        c = nc;
    }
    let units = schedule.len();
    let locks: Vec<std::sync::Mutex<usize>> = (0..groups).map(|_| std::sync::Mutex::new(0)).collect();
    let spans: Vec<std::sync::atomic::AtomicU64> = (0..2 * pairs).map(|_| std::sync::atomic::AtomicU64::new(0)).collect();
    let tags = std::sync::atomic::AtomicU64::new(1);
    let next = AtomicUsize::new(0);
    let pending: Vec<std::sync::Mutex<Option<usize>>> = (0..pairs).map(|_| std::sync::Mutex::new(None)).collect();
    let done: Vec<Progress> = (0..2 * pairs).map(|_| Progress(AtomicUsize::new(0))).collect();
    let coupled: Vec<AtomicBool> = (0..pairs).map(|_| AtomicBool::new(true)).collect();
    let taken: Vec<AtomicBool> = (0..2 * pairs).map(|_| AtomicBool::new(false)).collect();
    let started = AtomicUsize::new(0);
    let rows_fault_next = AtomicUsize::new(0);
    let rows_fault_done = AtomicUsize::new(0);
    let ensure_rows_faulted = || {
        if rows_fault_done.load(Ordering::Acquire) < rows_pages {
            while rows_fault_next.load(Ordering::Relaxed) < rows_pages {
                let p = rows_fault_next.fetch_add(1, Ordering::Relaxed);
                if p < rows_pages {
                    unsafe { core::ptr::write_volatile((dst + (p << 21)) as *mut u8, 0) };
                    rows_fault_done.fetch_add(1, Ordering::Release);
                }
            }
            while rows_fault_done.load(Ordering::Acquire) < rows_pages { core::hint::spin_loop(); }
        }
    };
    let ok = crate::par::pool().try_run_parallel(2 * pairs, |task| {
        let worker = placement.as_ref().map_or(task, |p| p.claim(&taken));
        let _guard = placement.as_ref().and_then(|p| p.pin(worker));
        started.fetch_add(1, Ordering::AcqRel);
        for _ in 0..4 {
            if placement.is_none() || started.load(Ordering::Acquire) == 2 * pairs { break; }
            std::thread::yield_now();
        }
        let pair = worker / 2;
        let mine = &done[worker].0;
        let other = &done[worker ^ 1].0;
        let coupled = &coupled[pair];
        let mut ws: Option<SmsWorker> = None;
        let mut progressed = 0usize;
        let run = |gi: usize, range: core::ops::Range<usize>, ws: &mut SmsWorker, sync: &mut dyn FnMut(usize)| -> usize {
            let lo = gi * g;
            let n = g.min(columns.len() - lo);
            let span = &spans[worker];
            let first = chunk_range(np, chunk_at(np, range.start)).end;
            span.store(span_pack(gi, tags.fetch_add(1, Ordering::Relaxed), first, range.end), Ordering::Release);
            let end = unsafe {
                group_w5_diag::<WIDE_MODE, FUSE_PACK, AHEAD4, _, _, _>(
                    &columns[lo..lo + n], keys, np, range.clone(), RowsOut::Part(&locks[gi]), ws,
                    (dst as *mut [u32; N]).add(2 * lo), |b| sync(b), |e| {
                        let mut s = span.load(Ordering::Acquire);
                        loop {
                            let (_, next, limit) = span_unpack(s);
                            if e >= limit { return false; }
                            let ne = chunk_range(np, chunk_at(np, e)).end;
                            match span.compare_exchange_weak(s, (s & !0xFFFF_0000) | (ne as u64) << 16, Ordering::AcqRel, Ordering::Acquire) {
                                Ok(_) => return true,
                                Err(x) => s = x,
                            }
                        }
                    }, &ensure_rows_faulted,
                )
            };
            span.store(0, Ordering::Release);
            end
        };
        loop {
            let unit = {
                let mut left = pending[pair].lock().unwrap();
                match left.take() {
                    Some(u) => Some(u),
                    None => {
                        let two = coupled.load(Ordering::Relaxed);
                        let u = next.fetch_add(if two { 2 } else { 1 }, Ordering::Relaxed);
                        if two && u + 1 < units { *left = Some(u + 1); }
                        (u < units).then_some(u)
                    }
                }
            };
            let Some(u) = unit else { break };
            let (gi, ref range) = schedule[u];
            let ws = ws.get_or_insert_with(SmsWorker::new);
            let (from, base) = (range.start, progressed);
            let end = run(gi, range.clone(), ws, &mut |b_done| {
                let d = base + (b_done - from);
                mine.store(d, Ordering::Release);
                if !coupled.load(Ordering::Relaxed) { return; }
                let o = other.load(Ordering::Acquire);
                if o + PAIR_LEAD >= d || o + 8 * PAIR_LEAD < d { return; }
                let mut start: Option<std::time::Instant> = None;
                let mut spins = 0u32;
                while other.load(Ordering::Acquire) + PAIR_LEAD < d {
                    if rows_fault_next.load(Ordering::Relaxed) < rows_pages {
                        let p = rows_fault_next.fetch_add(1, Ordering::Relaxed);
                        if p < rows_pages {
                            unsafe { core::ptr::write_volatile((dst + (p << 21)) as *mut u8, 0) };
                            rows_fault_done.fetch_add(1, Ordering::Release);
                            continue;
                        }
                    }
                    if waitpkg {
                        unsafe { umwait_on(other as *const AtomicUsize as *const u8, || other.load(Ordering::Acquire) + PAIR_LEAD >= d) };
                    } else {
                        core::hint::spin_loop();
                    }
                    spins += 1;
                    if (waitpkg || spins % 64 == 0) && start.get_or_insert_with(std::time::Instant::now).elapsed() > SIBLING_WAIT {
                        coupled.store(false, Ordering::Relaxed);
                        return;
                    }
                }
                if waitpkg {
                    unsafe {
                        core::arch::asm!(".byte 0xf3, 0x0f, 0xae, 0xf0", in("rax") mine as *const AtomicUsize as *const u8, options(nostack, preserves_flags));
                        let deadline = core::arch::x86_64::_rdtsc().wrapping_add(6 * SIBLING_UMWAIT_TSC);
                        core::arch::asm!(".byte 0xf2, 0x0f, 0xae, 0xf1", in("ecx") 1u32, in("eax") deadline as u32, in("edx") (deadline >> 32) as u32, options(nostack));
                    }
                }
            });
            progressed += end - from;
            mine.store(progressed, Ordering::Release);
        }
        mine.store(usize::MAX / 2, Ordering::Release);
        loop {
            if let Some(u) = pending.iter().find_map(|p| p.lock().unwrap().take()) {
                let ws = ws.get_or_insert_with(SmsWorker::new);
                let (gi, ref range) = schedule[u];
                run(gi, range.clone(), ws, &mut |_| {});
                continue;
            }
            let mut best: Option<(usize, usize, u64)> = None;
            for (w, sp) in spans.iter().enumerate() {
                let s = sp.load(Ordering::Acquire);
                let (_, next, limit) = span_unpack(s);
                if w != worker && next < limit && best.map_or(true, |(left, _, _)| limit - next > left) {
                    best = Some((limit - next, w, s));
                }
            }
            let Some((_, w, s)) = best else { break };
            let (gi, next, limit) = span_unpack(s);
            let mut cuts = vec![next];
            while *cuts.last().unwrap() < limit {
                cuts.push(chunk_range(np, chunk_at(np, *cuts.last().unwrap())).end);
            }
            let k = cuts.len() - 1;
            let split = cuts[k / 2];
            if spans[w].compare_exchange(s, (s & !0xFFFF) | split as u64, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                let ws = ws.get_or_insert_with(SmsWorker::new);
                run(gi, split..limit, ws, &mut |_| {});
            }
        }
    });
    assert!(ok);
    unsafe { rows.set_len(columns.len() * 2) };
    rows
}
