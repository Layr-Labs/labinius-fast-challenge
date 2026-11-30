// WAVE4-DIAG: isolated bitsliced fold diagnostic routes (`PF_AHEAD` + outlined `flush_upper`).
// Production `fold_words_into` and `accumulate_pair` are untouched.

#[inline(never)]
#[target_feature(enable = "avx512f")]
unsafe fn flush_upper_slot(slot: *mut __m512i, h: [__m512i; 3]) {
    let p = slot.add(6);
    let m6 = _mm512_load_si512(p);
    _mm512_store_si512(p, _mm512_xor_si512(m6, h[0]));
    let mut carry = _mm512_and_si512(m6, h[0]);
    let p = slot.add(7);
    let m7 = _mm512_load_si512(p);
    let x = _mm512_ternarylogic_epi64::<0x96>(m7, h[1], carry);
    _mm512_store_si512(p, x);
    carry = _mm512_ternarylogic_epi64::<0xb2>(h[1], x, carry);
    let p = slot.add(8);
    let m8 = _mm512_load_si512(p);
    let x = _mm512_ternarylogic_epi64::<0x96>(m8, h[2], carry);
    _mm512_store_si512(p, x);
    carry = _mm512_ternarylogic_epi64::<0xb2>(h[2], x, carry);
    for b in 9..BITS - 1 {
        if _mm512_test_epi64_mask(carry, carry) == 0 {
            break;
        }
        let p = slot.add(b);
        let old = _mm512_load_si512(p);
        _mm512_store_si512(p, _mm512_xor_si512(old, carry));
        carry = _mm512_and_si512(old, carry);
    }
    if _mm512_test_epi64_mask(carry, carry) != 0 {
        let p = slot.add(BITS - 1);
        _mm512_store_si512(p, _mm512_xor_si512(_mm512_load_si512(p), carry));
    }
}

#[target_feature(enable = "avx512f")]
#[inline(never)]
unsafe fn accumulate_pair_diag<const FIRST: bool, const PF: usize, const NOSPILL: bool>(
    planes: *const __m512i,
    pos: &[u16],
    neg: &[u16],
    acc: *mut __m512i,
) {
    let planes = planes as *const u64;
    let (even, odd) = (acc, acc.add(BITS));
    let zero = _mm512_setzero_si512();
    let mut s0: [__m512i; 6] = if FIRST { [zero; 6] } else { core::array::from_fn(|b| _mm512_load_si512(even.add(b))) };
    let mut s1: [__m512i; 6] = if FIRST { [zero; 6] } else { core::array::from_fn(|b| _mm512_load_si512(odd.add(b))) };
    let (mut h0, mut h1) = ([zero; 3], [zero; 3]);
    let mut pending = 0usize;
    let mut flushed = false;
    macro_rules! flush {
        ($slot:ident, $h:ident) => {{
            if NOSPILL {
                flush_upper_slot($slot, $h);
            } else {
                let p = $slot.add(6);
                let m6 = _mm512_load_si512(p);
                _mm512_store_si512(p, _mm512_xor_si512(m6, $h[0]));
                let mut carry = _mm512_and_si512(m6, $h[0]);
                let p = $slot.add(7);
                let m7 = _mm512_load_si512(p);
                let x = _mm512_ternarylogic_epi64::<0x96>(m7, $h[1], carry);
                _mm512_store_si512(p, x);
                carry = _mm512_ternarylogic_epi64::<0xb2>($h[1], x, carry);
                let p = $slot.add(8);
                let m8 = _mm512_load_si512(p);
                let x = _mm512_ternarylogic_epi64::<0x96>(m8, $h[2], carry);
                _mm512_store_si512(p, x);
                carry = _mm512_ternarylogic_epi64::<0xb2>($h[2], x, carry);
                for b in 9..BITS - 1 {
                    if _mm512_test_epi64_mask(carry, carry) == 0 { break; }
                    let p = $slot.add(b);
                    let old = _mm512_load_si512(p);
                    _mm512_store_si512(p, _mm512_xor_si512(old, carry));
                    carry = _mm512_and_si512(old, carry);
                }
                if _mm512_test_epi64_mask(carry, carry) != 0 {
                    let p = $slot.add(BITS - 1);
                    _mm512_store_si512(p, _mm512_xor_si512(_mm512_load_si512(p), carry));
                }
            }
        }};
    }
    let mut t: *const u16;
    macro_rules! two {
        ($off:expr, $leaf:ident) => {{
            if PF > 0 {
                let fa = planes.add(*t.add($off + PF) as usize) as *const i8;
                let fb = planes.add(*t.add($off + 1 + PF) as usize) as *const i8;
                _mm_prefetch::<_MM_HINT_T0>(fa);
                _mm_prefetch::<_MM_HINT_T0>(fa.add(64));
                _mm_prefetch::<_MM_HINT_T0>(fb);
                _mm_prefetch::<_MM_HINT_T0>(fb.add(64));
            }
            let pa = planes.add(*t.add($off) as usize);
            let pb = planes.add(*t.add($off + 1) as usize);
            let a0 = _mm512_load_si512(pa as *const __m512i);
            let b0 = _mm512_load_si512(pb as *const __m512i);
            let a1 = _mm512_load_si512(pa.add(8) as *const __m512i);
            let b1 = _mm512_load_si512(pb.add(8) as *const __m512i);
            ($leaf(&mut s0[0], a0, b0), $leaf(&mut s1[0], a1, b1))
        }};
    }
    macro_rules! level {
        ($bit:literal, $lower:ident, $off:expr, $leaf:ident) => {{
            let (x0, x1) = $lower!($off, $leaf);
            let (y0, y1) = $lower!($off + (1 << $bit), $leaf);
            (csa(&mut s0[$bit], x0, y0), csa(&mut s1[$bit], x1, y1))
        }};
    }
    macro_rules! four { ($off:expr, $leaf:ident) => { level!(1, two, $off, $leaf) }; }
    macro_rules! eight { ($off:expr, $leaf:ident) => { level!(2, four, $off, $leaf) }; }
    macro_rules! sixteen { ($off:expr, $leaf:ident) => { level!(3, eight, $off, $leaf) }; }
    macro_rules! thirty_two { ($off:expr, $leaf:ident) => { level!(4, sixteen, $off, $leaf) }; }
    macro_rules! add_carry64 {
        ($c0:expr, $c1:expr) => {{
            let (c0, c1) = ($c0, $c1);
            let u0 = _mm512_and_si512(h0[0], c0);
            let v0 = _mm512_and_si512(h0[1], u0);
            h0[0] = _mm512_xor_si512(h0[0], c0);
            h0[1] = _mm512_xor_si512(h0[1], u0);
            h0[2] = _mm512_xor_si512(h0[2], v0);
            let u1 = _mm512_and_si512(h1[0], c1);
            let v1 = _mm512_and_si512(h1[1], u1);
            h1[0] = _mm512_xor_si512(h1[0], c1);
            h1[1] = _mm512_xor_si512(h1[1], u1);
            h1[2] = _mm512_xor_si512(h1[2], v1);
        }};
    }
    macro_rules! step_pending {
        () => {{
            pending += 1;
            if pending == 7 {
                if FIRST && !flushed {
                    for b in 0..3 {
                        _mm512_store_si512(even.add(6 + b), h0[b]);
                        _mm512_store_si512(odd.add(6 + b), h1[b]);
                    }
                    for b in 9..BITS {
                        _mm512_store_si512(even.add(b), zero);
                        _mm512_store_si512(odd.add(b), zero);
                    }
                    flushed = true;
                } else {
                    flush!(even, h0);
                    flush!(odd, h1);
                }
                h0 = [zero; 3];
                h1 = [zero; 3];
                pending = 0;
            }
        }};
    }
    macro_rules! entries {
        ($terms:expr, $leaf:ident) => {{
            let terms: &[u16] = $terms;
            let (mut p32_0, mut p32_1, mut has32) = (zero, zero, false);
            for input in terms.chunks_exact(32) {
                t = input.as_ptr();
                let (y0, y1) = thirty_two!(0, $leaf);
                if !has32 {
                    p32_0 = y0;
                    p32_1 = y1;
                    has32 = true;
                } else {
                    let (c0, c1) = (csa(&mut s0[5], p32_0, y0), csa(&mut s1[5], p32_1, y1));
                    has32 = false;
                    add_carry64!(c0, c1);
                    step_pending!();
                }
            }
            let rest = terms.chunks_exact(32).remainder();
            if !rest.is_empty() || has32 {
                t = rest.as_ptr();
                let n = rest.len();
                let (mut c0, mut c1, mut has) = (zero, zero, false);
                macro_rules! merge {
                    ($bit:literal, $tree:ident, $adv:literal) => {{
                        if n & (1 << $bit) != 0 {
                            let (x0, x1) = $tree!(0, $leaf);
                            if $adv != 0 { t = t.add($adv); }
                            if has {
                                c0 = csa(&mut s0[$bit], c0, x0);
                                c1 = csa(&mut s1[$bit], c1, x1);
                            } else {
                                let (u0, u1) = (_mm512_and_si512(s0[$bit], x0), _mm512_and_si512(s1[$bit], x1));
                                s0[$bit] = _mm512_xor_si512(s0[$bit], x0);
                                s1[$bit] = _mm512_xor_si512(s1[$bit], x1);
                                (c0, c1, has) = (u0, u1, true);
                            }
                        } else if has {
                            let (u0, u1) = (_mm512_and_si512(s0[$bit], c0), _mm512_and_si512(s1[$bit], c1));
                            s0[$bit] = _mm512_xor_si512(s0[$bit], c0);
                            s1[$bit] = _mm512_xor_si512(s1[$bit], c1);
                            (c0, c1) = (u0, u1);
                        }
                    }};
                }
                merge!(1, two, 2);
                merge!(2, four, 4);
                merge!(3, eight, 8);
                merge!(4, sixteen, 0);
                if has32 {
                    if has {
                        c0 = csa(&mut s0[5], c0, p32_0);
                        c1 = csa(&mut s1[5], c1, p32_1);
                    } else {
                        let (u0, u1) = (_mm512_and_si512(s0[5], p32_0), _mm512_and_si512(s1[5], p32_1));
                        s0[5] = _mm512_xor_si512(s0[5], p32_0);
                        s1[5] = _mm512_xor_si512(s1[5], p32_1);
                        (c0, c1) = (u0, u1);
                    }
                } else if has {
                    let (u0, u1) = (_mm512_and_si512(s0[5], c0), _mm512_and_si512(s1[5], c1));
                    s0[5] = _mm512_xor_si512(s0[5], c0);
                    s1[5] = _mm512_xor_si512(s1[5], c1);
                    (c0, c1) = (u0, u1);
                }
                add_carry64!(c0, c1);
                step_pending!();
            }
        }};
    }
    entries!(pos, csa);
    entries!(neg, csa_neg);
    if FIRST && !flushed {
        for b in 0..3 {
            _mm512_store_si512(even.add(6 + b), h0[b]);
            _mm512_store_si512(odd.add(6 + b), h1[b]);
        }
        for b in 9..BITS {
            _mm512_store_si512(even.add(b), zero);
            _mm512_store_si512(odd.add(b), zero);
        }
    } else if pending != 0 {
        flush!(even, h0);
        flush!(odd, h1);
    }
    for b in 0..6 {
        _mm512_store_si512(even.add(b), s0[b]);
        _mm512_store_si512(odd.add(b), s1[b]);
    }
}

#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
unsafe fn run_team_diag<const GROUP: usize, const WIRE: bool, const PF: usize, const NOSPILL: bool>(
    team: &Team,
    sh: &Shared,
) -> (u32, bool) {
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
        if task != last_task { last_task = task; ran += 1; }
        let (block, gr, part) = sh.task(task as usize);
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
                    } else { src };
                    slice(src, planes.add(GUARD + j * STRIDE), next_src);
                }
            } else if p == 1 {
                for q in pairs.clone() {
                    accumulate_pair_diag::<true, PF, NOSPILL>(
                        planes,
                        &group.terms[group.offsets[q]..group.mid[q]],
                        &group.terms[group.mid[q]..group.offsets[q + 1]],
                        acc.add(2 * q * BITS),
                    );
                }
            } else {
                for q in pairs.clone() {
                    accumulate_pair_diag::<false, PF, NOSPILL>(
                        planes,
                        &group.terms[group.offsets[q]..group.mid[q]],
                        &group.terms[group.mid[q]..group.offsets[q + 1]],
                        acc.add(2 * q * BITS),
                    );
                }
            }
        } else if part && p == 2 * n {
            add_acc(acc, team.src.load(Relaxed) as *const __m512i, pairs);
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
            } else { (core::ptr::null(), 0) };
            write_acc::<WIRE>(acc, sh.bias, output, slots, pf_base, column_words, pf_cols);
        }
        let mut fetched: Option<usize> = None;
        s = state.load(Acquire);
        loop {
            let (_t2, _p2, claimed, done) = team_unpack(s);
            let done = done | 1 << h;
            let (new, then) = if done == 3 {
                let q = p + 1;
                if q == 2 * n + 1 {
                    let t = *fetched.get_or_insert_with(|| sh.next.fetch_add(1, Relaxed));
                    if t >= tasks { (team_pack(TEAM_END, 0, 0, 0), None) }
                    else { (team_pack(t as u32, 0, 1 << h, 0), Some((t as u32, 0, h))) }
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

pub(super) fn fold_words_into_diag<const PF: usize, const NOSPILL: bool>(
    words: &[B128],
    challenges: &[ShortChallenge],
    column_words: usize,
    workers: usize,
    dst: &mut [i32],
) {
    let (mut groups, bias) = plan::<COL_GROUP>(challenges, workers);
    if PF > 0 {
        for g in &mut groups {
            let len = g.terms.len();
            assert!(g.terms.capacity() >= len + PF);
            unsafe {
                core::ptr::write_bytes(g.terms.as_mut_ptr().add(len), 0, PF);
                g.terms.set_len(len + PF);
            }
        }
    }
    let blocks = column_words / LANES;
    let tasks = blocks;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out_addr = dst.as_mut_ptr() as usize;
    let placement = crate::par::CorePlacement::for_sibling_pairs(workers).expect("paired fold diag");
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
    let team: Vec<Team> = (0..teams).map(|t| Team {
        state: std::sync::atomic::AtomicU64::new(team_pack(TEAM_IDLE, 0, 0, 0)),
        _pad: [0; 120],
        planes: planes[t].as_mut_ptr() as usize,
        acc: std::sync::atomic::AtomicUsize::new(acc_ptrs[t]),
        src: std::sync::atomic::AtomicUsize::new(0),
    }).collect();
    let pending: Vec<std::sync::atomic::AtomicUsize> = Vec::new();
    let sh = Shared {
        words, column_words, groups: &groups, bias: &bias,
        pair_split: pair_split(&groups), blocks: tasks, split: 0,
        next: &next, out_addr, pending: &pending, spares: &spares, store: &store,
    };
    let taken: Vec<std::sync::atomic::AtomicBool> = (0..workers).map(|_| std::sync::atomic::AtomicBool::new(false)).collect();
    crate::par::pool().run(workers, |_| unsafe {
        let worker = placement.claim(&taken);
        let _guard = placement.pin(worker);
        let init_t = worker / 2;
        if init_t < sh.blocks && !sh.groups.is_empty() {
            let iblk = sh.blocks - 1 - init_t;
            let g0 = &sh.groups[0];
            let nh = g0.columns / 2;
            let (c0, c1) = if worker & 1 == 0 { (0, nh) } else { (nh, g0.columns) };
            for j in c0..c1 {
                let base = sh.words.as_ptr().add((g0.first + j) * sh.column_words + iblk * LANES) as *const i8;
                for k in 0..128 { _mm_prefetch::<_MM_HINT_T1>(base.add(k * 64)); }
            }
        }
        let (_, detached) = run_team_diag::<COL_GROUP, true, PF, NOSPILL>(&team[worker / 2], &sh);
        if detached {
            let mut own = team_planes();
            let solo = Team {
                state: std::sync::atomic::AtomicU64::new(team_pack(TEAM_IDLE, 0, 0, 0)),
                _pad: [0; 120],
                planes: own.as_mut_ptr() as usize,
                acc: std::sync::atomic::AtomicUsize::new(sh.spare()),
                src: std::sync::atomic::AtomicUsize::new(0),
            };
            let _ = run_team_diag::<COL_GROUP, true, PF, NOSPILL>(&solo, &sh);
        }
    });
    drop(planes);
}
