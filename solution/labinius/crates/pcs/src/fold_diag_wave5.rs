// WAVE5-DIAG: fold slice prefetch variants (T2 vs T1 vs T0 vs none).

#[inline(always)]
unsafe fn slice_w5<const PF_MODE: u8>(words: *const B128, out: *mut __m512i, next: *const B128) {
    let mut tiles = core::mem::MaybeUninit::<[[__m512i; 8]; 16]>::uninit();
    let tiles_ptr = tiles.as_mut_ptr() as *mut __m512i;
    let perm = _mm512_load_si512(PERM.0.as_ptr() as *const __m512i);
    let ident = _mm512_set1_epi64(bitmat::GF_IDENT);
    for t in 0..8 {
        if PF_MODE == 0 {
            for i in 0..16 {
                _mm_prefetch::<{ _MM_HINT_T2 }>((next as *const i8).add(1024 * t + 64 * i));
            }
        } else if PF_MODE == 1 {
            for i in 0..16 {
                _mm_prefetch::<{ _MM_HINT_T1 }>((next as *const i8).add(1024 * t + 64 * i));
            }
        } else if PF_MODE == 2 {
            for i in 0..16 {
                _mm_prefetch::<{ _MM_HINT_T0 }>((next as *const i8).add(1024 * t + 64 * i));
            }
        }
        transpose_tile(words.add(64 * t), tiles_ptr, t, perm, ident);
    }
    for b in 0..16 {
        let rows = core::array::from_fn(|t| _mm512_load_si512(tiles_ptr.add(8 * b + t)));
        let planes = transpose8x8_q(rows);
        for p in 0..8 {
            _mm512_store_si512(out.add(8 * b + p), planes[p]);
        }
    }
}

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
unsafe fn run_team_w5<const PF_MODE: u8>(team: &Team, sh: &Shared) -> (u32, bool) {
    use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
    let planes = team.planes as *mut __m512i;
    let (words, column_words, groups) = (sh.words, sh.column_words, sh.groups);
    let tasks = sh.tasks();
    let slot_split = (OUT_SLOTS / 2) & !7;
    let state = &team.state;
    let mut ran = 0u32;
    let mut last_task = TEAM_IDLE;
    let mut s = state.load(Acquire);
    let mut job: Option<(u32, usize, usize)> = None;
    loop {
        let (task, p, h) = match job.take() {
            Some(j) => j,
            None => loop {
                let (task, p, claimed, _) = team_unpack(s);
                if task == TEAM_END { return (ran, false); }
                if task == TEAM_IDLE {
                    match state.compare_exchange(s, team_pack(TEAM_FETCH, 0, 0, 0), AcqRel, Acquire) {
                        Ok(_) => {
                            let t = sh.next.fetch_add(1, Relaxed);
                            if t >= tasks {
                                state.store(team_pack(TEAM_END, 0, 0, 0), Release);
                                return (ran, false);
                            }
                            s = team_pack(t as u32, 0, 1, 0);
                            state.store(s, Release);
                            break (t as u32, 0, 0);
                        }
                        Err(x) => { s = x; continue; }
                    }
                }
                if task != TEAM_FETCH && claimed != 3 {
                    let h = (claimed & 1) as usize;
                    match state.compare_exchange(s, s | 1 << h, AcqRel, Acquire) {
                        Ok(_) => break (task, p, h),
                        Err(x) => { s = x; continue; }
                    }
                }
                let mut spins = 0u32;
                let mut since: Option<std::time::Instant> = None;
                loop {
                    core::hint::spin_loop();
                    let x = state.load(Acquire);
                    if x != s { s = x; break; }
                    spins += 1;
                    if spins % 2048 == 0 {
                        let start = *since.get_or_insert_with(std::time::Instant::now);
                        if start.elapsed() > TEAM_WAIT { return (ran, true); }
                    }
                }
            },
        };
        if task != last_task {
            last_task = task;
            ran += 1;
        }
        let (block, gr, _part) = sh.task(task as usize);
        let n = gr.len();
        let acc = team.acc.load(Relaxed) as *mut __m512i;
        let pairs = if h == 0 { 0..sh.pair_split } else { sh.pair_split..PAIRS };
        if p < 2 * n {
            let gi = gr.start + p / 2;
            let group = &groups[gi];
            if p % 2 == 0 {
                let half = group.columns / 2;
                let cols = if h == 0 { 0..half } else { half..group.columns };
                for j in cols.clone() {
                    let src = words.as_ptr().add((group.first + j) * column_words + block * LANES);
                    let next_src = if j + 1 < cols.end {
                        src.add(column_words)
                    } else if gi + 1 < gr.end {
                        let g2 = &groups[gi + 1];
                        let j2 = if h == 0 { 0 } else { g2.columns / 2 };
                        words.as_ptr().add((g2.first + j2) * column_words + block * LANES)
                    } else {
                        src
                    };
                    slice_w5::<PF_MODE>(src, planes.add(GUARD + j * STRIDE), next_src);
                }
            } else if p == 1 {
                for q in pairs.clone() {
                    accumulate_pair::<true>(planes, &group.terms[group.offsets[q]..group.mid[q]], &group.terms[group.mid[q]..group.offsets[q + 1]], acc.add(2 * q * BITS));
                }
            } else {
                for q in pairs.clone() {
                    accumulate_pair::<false>(planes, &group.terms[group.offsets[q]..group.mid[q]], &group.terms[group.mid[q]..group.offsets[q + 1]], acc.add(2 * q * BITS));
                }
            }
        } else {
            let element = block * (LANES / 4);
            let output = sh.out_addr + element * crate::params::N * core::mem::size_of::<i32>();
            let slots = if h == 0 { 0..slot_split } else { slot_split..OUT_SLOTS };
            let nt = sh.next.load(Relaxed);
            let (pf_base, pf_cols) = if nt < sh.blocks && !groups.is_empty() {
                let nblk = sh.blocks - 1 - nt;
                let g0 = &groups[0];
                let nh = g0.columns / 2;
                let (c0, c1) = if h == 0 { (0, nh) } else { (nh, g0.columns) };
                (words.as_ptr().add((g0.first + c0) * column_words + nblk * LANES), c1 - c0)
            } else {
                (core::ptr::null(), 0)
            };
            write_acc::<true>(acc, sh.bias, output, slots, pf_base, column_words, pf_cols);
        }
        let mut fetched: Option<usize> = None;
        s = state.load(Acquire);
        loop {
            let (t2, p2, claimed, done) = team_unpack(s);
            debug_assert!(t2 == task && p2 == p);
            let done = done | 1 << h;
            let (new, then) = if done == 3 {
                let q = p + 1;
                if q == 2 * n + 1 {
                    let t = *fetched.get_or_insert_with(|| sh.next.fetch_add(1, Relaxed));
                    if t >= tasks {
                        (team_pack(TEAM_END, 0, 0, 0), None)
                    } else {
                        (team_pack(t as u32, 0, 1 << h, 0), Some((t as u32, 0, h)))
                    }
                } else {
                    (team_pack(task, q, 1 << h, 0), Some((task, q, h)))
                }
            } else if claimed == 3 {
                (team_pack(task, p, 3, done), None)
            } else {
                (team_pack(task, p, 3, done), Some((task, p, h ^ 1)))
            };
            match state.compare_exchange(s, new, AcqRel, Acquire) {
                Ok(_) => { s = new; job = then; break; }
                Err(x) => s = x,
            }
        }
    }
}

pub(super) fn fold_words_into_w5_diag<const PF_MODE: u8>(
    words: &[B128],
    challenges: &[ShortChallenge],
    column_words: usize,
    workers: usize,
    dst: &mut [i32],
) {
    let (groups, bias) = plan::<COL_GROUP>(challenges, workers);
    let blocks = column_words / LANES;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out_addr = dst.as_mut_ptr() as usize;
    let placement = crate::par::CorePlacement::for_sibling_pairs(workers).expect("sibling pairs");
    let teams = workers / 2;
    let team_planes = || -> Vec<__m512i> {
        unsafe {
            let zero = _mm512_setzero_si512();
            let mut planes: Vec<__m512i> = Vec::with_capacity(GUARD + COL_GROUP * STRIDE);
            planes.as_mut_ptr().write(zero);
            planes.as_mut_ptr().add(1).write(zero);
            for j in 0..COL_GROUP {
                planes.as_mut_ptr().add(GUARD + j * STRIDE + 128).write(zero);
            }
            planes
        }
    };
    let mut planes: Vec<Vec<__m512i>> = (0..teams).map(|_| team_planes()).collect();
    let mut accs: Vec<Vec<__m512i>> = (0..teams).map(|_| Vec::with_capacity(2 * PAIRS * BITS)).collect();
    let acc_ptrs: Vec<usize> = accs.iter_mut().map(|v| v.as_mut_ptr() as usize).collect();
    let store = std::sync::Mutex::new(accs);
    let spares = std::sync::Mutex::new(Vec::new());
    let team: Vec<Team> = (0..teams)
        .map(|t| Team {
            state: std::sync::atomic::AtomicU64::new(team_pack(TEAM_IDLE, 0, 0, 0)),
            _pad: [0; 120],
            planes: planes[t].as_mut_ptr() as usize,
            acc: std::sync::atomic::AtomicUsize::new(acc_ptrs[t]),
            src: std::sync::atomic::AtomicUsize::new(0),
        })
        .collect();
    let pending: Vec<std::sync::atomic::AtomicUsize> = Vec::new();
    let sh = Shared {
        words,
        column_words,
        groups: &groups,
        bias: &bias,
        pair_split: pair_split(&groups),
        blocks,
        split: 0,
        next: &next,
        out_addr,
        pending: &pending,
        spares: &spares,
        store: &store,
    };
    let taken: Vec<std::sync::atomic::AtomicBool> = (0..workers).map(|_| std::sync::atomic::AtomicBool::new(false)).collect();
    let (sh, team, placement, taken) = (&sh, &team, &placement, &taken);
    crate::par::pool().run(workers, |_| unsafe {
        let worker = placement.claim(taken);
        let _affinity = placement.pin(worker);
        let (_, left) = run_team_w5::<PF_MODE>(&team[worker / 2], sh);
        if left {
            let mut own = team_planes();
            let solo = Team {
                state: std::sync::atomic::AtomicU64::new(team_pack(TEAM_IDLE, 0, 0, 0)),
                _pad: [0; 120],
                planes: own.as_mut_ptr() as usize,
                acc: std::sync::atomic::AtomicUsize::new(sh.spare()),
                src: std::sync::atomic::AtomicUsize::new(0),
            };
            let _ = run_team_w5::<PF_MODE>(&solo, sh);
            drop(own);
        }
    });
    drop(planes);
}
