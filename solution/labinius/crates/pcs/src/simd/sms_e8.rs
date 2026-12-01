//! E8 octet decision for the chunk reconstruction (the `E8_CODEC` switch).
//!
//! The digit codec minimises Tr(alpha r rbar)/12 (alpha = 3 + c1 + c2 + c3), whose Gram matrix
//! `GRAM` on the power basis of an octet (coefficients m + 81k) is E8. `B2 = 2B` maps the power
//! basis to the standard E8 frame (B^T B = GRAM), so the aliases P Z^8 of a digit-sum octet are
//! P E8 there.
//!
//! An octet with centered residue y is accepted iff f(B y) <= T, f(z) = max over the 240 roots r
//! of <z, r>. Any nonzero v in E8 has max_r <v, r> >= 2 (E8 is a root lattice, its Voronoi cell
//! is {x : <x, r> <= 1}), so a wrong accept needs a root projection of the true deviation of at
//! least 2P - T. [`certify`] sets T = min over octets and roots of 2P - S sigma_r from the exact
//! public moments, with S chosen so that the per-proof bound (240 one-sided root events per octet
//! test, Hoeffding e^{-S^2/2}) is no worse than the pair rule's (6 alias directions per pair test
//! at PAIR_SAFE). Two representatives cannot both pass (T < P).
//!
//! The hot path keeps emitting the centered residue (|y| <= P/2, the bounds of the weight
//! emit are unchanged). An octet whose accepted representative differs (a wrap, ~3e-3 of octets)
//! is recorded as exact corrections (`RepairFlag::delta`, multiples of P) applied after the
//! chunk; an octet that stays ambiguous is flagged coefficient by coefficient for the exact dot.
use super::*;

/// Rows: E8 coordinates; columns: power-basis coefficients y_0..y_7 (entries of 2B).
pub(super) const B2: [[i64; 8]; 8] = [
    [2, 2, 2, 2, 2, 1, 1, 0],
    [2, 0, 0, 0, 0, -1, -1, 0],
    [0, 2, 0, 0, 0, 1, -1, 0],
    [0, 0, 2, 0, 0, 1, 1, 0],
    [0, 0, 0, 2, 0, 1, 1, 2],
    [0, 0, 0, 0, 2, 1, 1, 2],
    [0, 0, 0, 0, 0, 1, 1, 0],
    [0, 0, 0, 0, 0, -1, 1, 0],
];
pub(super) const GRAM: [[i64; 8]; 8] = [
    [2, 1, 1, 1, 1, 0, 0, 0],
    [1, 2, 1, 1, 1, 1, 0, 0],
    [1, 1, 2, 1, 1, 1, 1, 0],
    [1, 1, 1, 2, 1, 1, 1, 1],
    [1, 1, 1, 1, 2, 1, 1, 1],
    [0, 1, 1, 1, 1, 2, 1, 1],
    [0, 0, 1, 1, 1, 1, 2, 1],
    [0, 0, 0, 1, 1, 1, 1, 2],
];
pub(super) const GINV: [[i64; 8]; 8] = [
    [2, 0, -1, -1, -1, 1, 1, 0],
    [0, 2, 0, -1, -1, -1, 1, 1],
    [-1, 0, 2, 0, 0, -1, -1, 1],
    [-1, -1, 0, 2, 1, 0, -1, -1],
    [-1, -1, 0, 1, 2, 0, -1, -1],
    [1, -1, -1, 0, 0, 2, 0, -1],
    [1, 1, -1, -1, -1, 0, 2, 0],
    [0, 1, 1, -1, -1, -1, 0, 2],
];
const _: () = {
    let mut i = 0;
    while i < 8 {
        let mut j = 0;
        while j < 8 {
            let mut g = 0;
            let mut e = 0;
            let mut c = 0;
            while c < 8 {
                g += B2[c][i] * B2[c][j];
                e += GRAM[i][c] * GINV[c][j];
                c += 1;
            }
            assert!(g == 4 * GRAM[i][j] && e == (i == j) as i64);
            j += 1;
        }
        i += 1;
    }
};
/// The largest admissible threshold: the vector test needs 8 T < 2^16 (its sum of |2z| cannot
/// wrap once max |2z| <= T) and T < P (uniqueness).
pub(super) const T_MAX: i32 = 8191;
const _: () = assert!(8 * T_MAX < 65536 && T_MAX < P as i32);
/// The vector unwrap moves coefficients beyond +-UNWRAP by -+P; the test needs |y| <= 6321.
pub(super) const UNWRAP: i16 = 3900;
const _: () = assert!(P as i32 - UNWRAP as i32 <= 6321 && (P as i32) / 2 <= 6321);

/// 4 f(B y), exactly (2 B y = B2 y; f is homogeneous).
pub(super) fn f4(y: &[i64; 8]) -> i64 {
    let z2: [i64; 8] = core::array::from_fn(|c| (0..8).map(|k| B2[c][k] * y[k]).sum());
    let mut a: [i64; 8] = core::array::from_fn(|c| z2[c].abs());
    let neg = z2.iter().filter(|&&v| v < 0).count();
    let sum: i64 = a.iter().sum();
    a.sort_unstable();
    (2 * (a[7] + a[6])).max(sum - if neg % 2 == 1 { 2 * a[0] } else { 0 })
}

/// Exact nearest point of P E8 (Conway-Sloane: D8 and D8 + 1/2, integer rounding) to B y, then
/// the exact test f <= t. On success `y` holds the accepted representative.
pub(super) fn decode_lane(y: &mut [i64; 8], t: i64) -> bool {
    let p = P as i64;
    let z2: [i64; 8] = core::array::from_fn(|c| (0..8).map(|k| B2[c][k] * y[k]).sum());
    let d8 = |off: i64| -> ([i64; 8], i64) {
        let mut r: [i64; 8] = core::array::from_fn(|i| (z2[i] - off + p).div_euclid(2 * p));
        if r.iter().sum::<i64>() & 1 == 1 {
            let (mut wi, mut we) = (0usize, -1i64);
            for i in 0..8 {
                let e = (z2[i] - off - 2 * p * r[i]).abs();
                if e > we {
                    we = e;
                    wi = i;
                }
            }
            let e = z2[wi] - off - 2 * p * r[wi];
            r[wi] += if e >= 0 { 1 } else { -1 };
        }
        let d = (0..8).map(|i| { let e = z2[i] - off - 2 * p * r[i]; e * e }).sum();
        (core::array::from_fn(|i| 2 * r[i] + off / p), d)
    };
    let (ua, da) = d8(0);
    let (ub, db) = d8(p);
    let u = if da <= db { ua } else { ub };
    // k = B^-1 v = G^-1 B^T v, B^T v = B2^T u / 4 (u = 2v).
    let bt: [i64; 8] = core::array::from_fn(|k| (0..8).map(|c| B2[c][k] * u[c]).sum());
    if bt.iter().any(|v| v % 4 != 0) {
        return false;
    }
    let kk: [i64; 8] = core::array::from_fn(|i| (0..8).map(|j| GINV[i][j] * bt[j] / 4).sum());
    let y2: [i64; 8] = core::array::from_fn(|i| y[i] - p * kk[i]);
    if f4(&y2) <= 4 * t {
        *y = y2;
        true
    } else {
        false
    }
}

/// Lanes failing the sufficient test `max |2z| <= T` and `sum |2z| <= 4T` (which imply
/// f(z) <= T), 2z = B2 y computed exactly (row 0 with saturating adds, which saturate only when
/// the true |2z_0| exceeds 23047 > T). Needs |y| <= 6321; `tv` = T, `t4v` = 4T per lane (u16).
#[inline(always)]
pub(super) unsafe fn fail_mask(x: &[__m512i; 8], tv: __m512i, t4v: __m512i) -> u32 {
    let p = _mm512_add_epi16(x[5], x[6]);
    let mm = _mm512_sub_epi16(x[5], x[6]);
    let s = _mm512_add_epi16(_mm512_add_epi16(x[0], x[1]), _mm512_add_epi16(_mm512_add_epi16(x[2], x[3]), x[4]));
    let z0 = _mm512_adds_epi16(_mm512_adds_epi16(s, s), p);
    let z1 = _mm512_subs_epi16(_mm512_add_epi16(x[0], x[0]), p);
    let z2 = _mm512_adds_epi16(_mm512_add_epi16(x[1], x[1]), mm);
    let z3 = _mm512_adds_epi16(_mm512_add_epi16(x[2], x[2]), p);
    let q4 = _mm512_add_epi16(x[3], x[7]);
    let z4 = _mm512_adds_epi16(_mm512_add_epi16(q4, q4), p);
    let q5 = _mm512_add_epi16(x[4], x[7]);
    let z5 = _mm512_adds_epi16(_mm512_add_epi16(q5, q5), p);
    // 2z6 = p, 2z7 = -mm.
    let a = [z0, z1, z2, z3, z4, z5, p, mm].map(|v| _mm512_abs_epi16(v));
    let mx = |u: __m512i, v: __m512i| _mm512_max_epu16(u, v);
    let top = mx(mx(mx(a[0], a[1]), mx(a[2], a[3])), mx(mx(a[4], a[5]), mx(a[6], a[7])));
    let sum = _mm512_add_epi16(
        _mm512_add_epi16(_mm512_add_epi16(a[0], a[1]), _mm512_add_epi16(a[2], a[3])),
        _mm512_add_epi16(_mm512_add_epi16(a[4], a[5]), _mm512_add_epi16(a[6], a[7])),
    );
    _mm512_cmpgt_epu16_mask(top, tv) | _mm512_cmpgt_epu16_mask(sum, t4v)
}

/// Lanes in `fail` (of octet `m`, digits `d0` and `d0 + 1` in alternate lanes): the vector
/// unwrap candidate first, then the exact scalar decode. Accepted lanes whose representative
/// differs from the emitted centered one push exact corrections; lanes that stay ambiguous push
/// one exact-dot flag per coefficient.
#[cold]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn cold(x: &[__m512i; 8], fail: u32, tv: __m512i, t4v: __m512i, t0: i32, t1: i32, m: usize, d0: usize, g: usize, flags: &mut Vec<RepairFlag>) {
    let (w, nw, pv) = (_mm512_set1_epi16(UNWRAP), _mm512_set1_epi16(-UNWRAP), _mm512_set1_epi16(P as i16));
    let mut y = *x;
    for k in 0..8 {
        let hi = _mm512_mask_cmpgt_epi16_mask(fail, y[k], w);
        let lo = _mm512_mask_cmplt_epi16_mask(fail, y[k], nw);
        y[k] = _mm512_mask_add_epi16(_mm512_mask_sub_epi16(y[k], hi, y[k], pv), lo, y[k], pv);
    }
    let still = fail_mask(&y, tv, t4v) & fail;
    let mut vx = [[0i16; 32]; 8];
    let mut vy = [[0i16; 32]; 8];
    for k in 0..8 {
        _mm512_storeu_si512(vx[k].as_mut_ptr().cast(), x[k]);
        _mm512_storeu_si512(vy[k].as_mut_ptr().cast(), y[k]);
    }
    let mut lanes = fail;
    while lanes != 0 {
        let l = lanes.trailing_zeros() as usize;
        lanes &= lanes - 1;
        let (bank, col) = (l & 1, l / 2);
        if col >= g {
            continue;
        }
        let d = d0 + bank;
        let y0: [i64; 8] = core::array::from_fn(|k| vx[k][l] as i64);
        let accepted: Option<[i64; 8]> = if still & (1 << l) == 0 {
            Some(core::array::from_fn(|k| vy[k][l] as i64))
        } else {
            let mut y2 = y0;
            if decode_lane(&mut y2, if bank == 0 { t0 } else { t1 } as i64) { Some(y2) } else { None }
        };
        match accepted {
            Some(y2) => {
                for k in 0..8 {
                    if y2[k] != y0[k] {
                        flags.push(RepairFlag { d, m: m + 81 * k, col, residue: y0[k] as i16, delta: (y2[k] - y0[k]) as i32 });
                        // Tests count a decoded correction as a resolved flag with a nonzero delta.
                        #[cfg(test)]
                        {
                            crate::repair176_runtime::FLAGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            crate::repair176_runtime::DELTAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        }
                    }
                }
            }
            None => {
                for k in 0..8 {
                    flags.push(RepairFlag { d, m: m + 81 * k, col, residue: y0[k] as i16, delta: 0 });
                    #[cfg(test)]
                    crate::repair176_runtime::FLAGS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
        }
    }
}

/// The 120 roots (one of each +-pair) as linear forms on the power basis: <B y, r> = <y, G k>.
fn root_forms() -> Vec<[i64; 8]> {
    let mut r2: Vec<[i64; 8]> = Vec::new();
    for i in 0..8 {
        for j in i + 1..8 {
            for (si, sj) in [(2, 2), (2, -2), (-2, 2), (-2, -2)] {
                let mut r = [0i64; 8];
                r[i] = si;
                r[j] = sj;
                r2.push(r);
            }
        }
    }
    for s in 0..256u32 {
        if s.count_ones() % 2 == 0 {
            r2.push(core::array::from_fn(|i| if s >> i & 1 == 1 { -1 } else { 1 }));
        }
    }
    assert_eq!(r2.len(), 240);
    let mut out = Vec::new();
    for r in r2 {
        let bt: [i64; 8] = core::array::from_fn(|k| (0..8).map(|c| B2[c][k] * r[c]).sum());
        let k: [i64; 8] = core::array::from_fn(|i| (0..8).map(|j| GINV[i][j] * bt[j]).sum::<i64>());
        assert!(k.iter().all(|v| v % 4 == 0));
        let k: [i64; 8] = core::array::from_fn(|i| k[i] / 4);
        let q: i64 = (0..8).map(|i| (0..8).map(|j| k[i] * GRAM[i][j] * k[j]).sum::<i64>()).sum();
        assert_eq!(q, 2, "root norm");
        let g: [i64; 8] = core::array::from_fn(|i| (0..8).map(|j| GRAM[i][j] * k[j]).sum());
        let lead = g.iter().find(|&&v| v != 0).copied().unwrap();
        if lead > 0 {
            out.push(g);
        }
    }
    assert_eq!(out.len(), 120);
    out
}

/// `perm[t][r]`: the root form of index r composed with multiplication by Y^t, i.e.
/// <g_r, Y^t D> = +-<g_{perm[t][r]}, D>.
fn root_perm(forms: &[[i64; 8]]) -> Vec<Vec<usize>> {
    let norm = |g: [i64; 8]| -> [i64; 8] { let lead = g.iter().find(|&&v| v != 0).copied().unwrap(); if lead < 0 { g.map(|v| -v) } else { g } };
    let index: std::collections::HashMap<[i64; 8], usize> = forms.iter().enumerate().map(|(i, &g)| (g, i)).collect();
    // (M_Y^T g)_j = g_{j+1} (j < 7), (M_Y^T g)_7 = g_4 - g_0, for (Y c)_0 = -c_7, (Y c)_4 = c_3 + c_7.
    let yt = |g: [i64; 8]| -> [i64; 8] { core::array::from_fn(|j| if j < 7 { g[j + 1] } else { g[4] - g[0] }) };
    (0..8)
        .map(|t| {
            forms
                .iter()
                .map(|&g| {
                    let mut h = g;
                    for _ in 0..t {
                        h = yt(h);
                    }
                    *index.get(&norm(h)).expect("Y permutes the roots")
                })
                .collect()
        })
        .collect()
}

/// The octet test's safety factor S for `chunks` E8 chunks per column against the pair rule's
/// `pair_chunks` chunks per column: equal per-proof wrong-accept bounds,
/// 240 * octet tests * e^{-S^2/2} = 6 * pair tests * e^{-PAIR_SAFE^2/2}.
pub(super) fn safety(chunks: usize, pair_chunks: usize) -> f64 {
    let octet_tests = (81 * DIGITS * chunks) as f64;
    let pair_tests = (324 * DIGITS * pair_chunks) as f64;
    (PAIR_SAFE * PAIR_SAFE + 2.0 * (240.0 * octet_tests / (6.0 * pair_tests)).ln()).sqrt() + 1e-9
}

/// Certified thresholds T per digit and chunk (`[d * chunks + c]`) for the public digits `dig`
/// (`dig[e * N + m][d]`), and the smallest root sigma seen. `ring(c)` gives chunk c's ring
/// elements. sigma_r(j)^2 = 1/4 sum_e sum_{i<512} <g_r, octet_j(X^i D_e)>^2, where
/// octet_j(X^i D) = Y^t D_l with l = (j - i) mod 81, t = (i + l - j) / 81.
pub(super) fn certify(dig: &[[i8; DIGITS]], chunks: usize, ring: impl Fn(usize) -> core::ops::Range<usize> + Sync, s: f64) -> Vec<i32> {
    let forms = root_forms();
    let perm = root_perm(&forms);
    let nr = forms.len();
    let mut out = vec![0i32; DIGITS * chunks];
    // window[j]: the (l, t) pairs of i = 0..512 for octet j.
    let window: Vec<Vec<(usize, usize)>> = (0..81)
        .map(|j| (0..512usize).map(|i| { let l = (j as i64 - i as i64).rem_euclid(81) as usize; (l, (i + l - j) / 81) }).collect())
        .collect();
    let jobs: Vec<(usize, usize)> = (0..DIGITS).flat_map(|d| (0..chunks).map(move |c| (d, c))).collect();
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(16);
    let results: Vec<Vec<(usize, i32)>> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..threads)
            .map(|th| {
                let (jobs, forms, perm, window, ring) = (&jobs, &forms, &perm, &window, &ring);
                sc.spawn(move || {
                    let mut res = Vec::new();
                    for (n, &(d, c)) in jobs.iter().enumerate() {
                        if n % threads != th {
                            continue;
                        }
                        let mut u = vec![vec![0i64; nr]; 81];
                        for e in ring(c) {
                            for l in 0..81 {
                                let o: [i64; 8] = core::array::from_fn(|k| dig[e * N + l + 81 * k][d] as i64);
                                for (r, g) in forms.iter().enumerate() {
                                    let v: i64 = (0..8).map(|k| g[k] * o[k]).sum();
                                    u[l][r] += v * v;
                                }
                            }
                        }
                        let mut t = T_MAX as f64;
                        for j in 0..81 {
                            for r in 0..nr {
                                let s4: i64 = window[j].iter().map(|&(l, tt)| u[l][perm[tt][r]]).sum();
                                // One unit of variance added: conservative, and defined for empty chunks.
                                let sigma = (s4 as f64 / 4.0 + 1.0).sqrt();
                                t = t.min(2.0 * P as f64 - s * sigma * (1.0 + 1e-9));
                            }
                        }
                        res.push((d * chunks + c, t.floor() as i32));
                    }
                    res
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (i, t) in results.into_iter().flatten() {
        out[i] = t;
    }
    assert!(out.iter().all(|&t| t >= 1 && t <= T_MAX), "E8 octet threshold out of range");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn xs(s: &mut u64) -> u64 { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; *s }
    fn gauss(s: &mut u64) -> f64 {
        let u1 = ((xs(s) >> 11) as f64 + 0.5) / (1u64 << 53) as f64;
        let u2 = ((xs(s) >> 11) as f64) / (1u64 << 53) as f64;
        (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos()
    }
    fn center(v: i64) -> i64 { (v + (P as i64) / 2).rem_euclid(P as i64) - (P as i64) / 2 }
    /// An E8-shaped deviation: B^-1 (c g), g ~ N(0, I).
    fn shaped(s: &mut u64, c: f64) -> [f64; 8] {
        let g: [f64; 8] = core::array::from_fn(|_| c * gauss(s));
        let bt: [f64; 8] = core::array::from_fn(|k| (0..8).map(|cc| B2[cc][k] as f64 * g[cc]).sum::<f64>() / 2.0);
        core::array::from_fn(|i| (0..8).map(|j| GINV[i][j] as f64 * bt[j]).sum::<f64>())
    }
    /// The hot test and the cold path on 32 lanes of true deviations: per lane, the accepted
    /// value (centered residue plus the recorded corrections) or None (flagged for the exact dot).
    fn decide(truth: &[[i64; 8]; 32], t0: i32, t1: i32) -> Vec<Option<[i64; 8]>> {
        let cent: Vec<[i64; 8]> = truth.iter().map(|y| y.map(center)).collect();
        let mut v = [[0i16; 32]; 8];
        for l in 0..32 { for k in 0..8 { v[k][l] = cent[l][k] as i16; } }
        let mut flags = Vec::new();
        unsafe {
            let x: [__m512i; 8] = core::array::from_fn(|k| _mm512_loadu_si512(v[k].as_ptr().cast()));
            let pack = |a: i32, b: i32| _mm512_set1_epi32((a as u16 as u32 | ((b as u16 as u32) << 16)) as i32);
            let (tv, t4v) = (pack(t0, t1), pack(4 * t0, 4 * t1));
            let fail = fail_mask(&x, tv, t4v);
            if fail != 0 { cold(&x, fail, tv, t4v, t0, t1, 0, 0, 16, &mut flags); }
        }
        (0..32).map(|l| {
            let mine: Vec<&RepairFlag> = flags.iter().filter(|f| f.col == l / 2 && f.d == l & 1).collect();
            if mine.iter().any(|f| f.delta == 0) {
                assert_eq!(mine.len(), 8, "a flagged octet flags all eight coefficients");
                assert!(mine.iter().all(|f| f.residue as i64 == cent[l][f.m / 81]));
                None
            } else {
                let mut y = cent[l];
                for f in mine { assert_eq!(f.delta % P as i32, 0); y[f.m / 81] += f.delta as i64; }
                Some(y)
            }
        }).collect()
    }

    #[test]
    fn frame_and_roots_are_e8() {
        let forms = root_forms();
        let perm = root_perm(&forms);
        for t in 0..8 { let mut p = perm[t].clone(); p.sort(); assert_eq!(p, (0..120).collect::<Vec<_>>()); }
        // f4 is the max over the 240 roots: <B y, r> = <y, g_r>.
        let mut s = 99u64;
        for _ in 0..1000 {
            let y: [i64; 8] = core::array::from_fn(|_| (xs(&mut s) % 20001) as i64 - 10000);
            let m = forms.iter().map(|g| (0..8).map(|k| g[k] * y[k]).sum::<i64>().abs()).max().unwrap();
            assert_eq!(f4(&y), 4 * m);
        }
    }

    /// Realistic octets (E8-shaped, ~3e-3 wrapped): every octet inside the certified cell is
    /// recovered exactly, and every one outside it is flagged.
    #[test]
    fn decoder_is_exact_on_random_octets() {
        let mut s = 0xe8e8_1234u64;
        for (a, t0, t1) in [(14.3, 8141, 8141), (13.0, 7000, 8191), (16.0, 8191, 5000)] {
            let c = 2.0 * P as f64 / a / 2f64.sqrt();
            let (mut wraps, mut flagged) = (0, 0);
            for _ in 0..4000 {
                let truth: [[i64; 8]; 32] = core::array::from_fn(|_| shaped(&mut s, c).map(|v| v.round() as i64));
                let got = decide(&truth, t0, t1);
                for l in 0..32 {
                    let t = if l & 1 == 0 { t0 } else { t1 } as i64;
                    if truth[l].map(center) != truth[l] { wraps += 1; }
                    if f4(&truth[l]) <= 4 * t {
                        assert_eq!(got[l], Some(truth[l]), "inside the cell: exact");
                    } else {
                        assert_eq!(got[l], None, "outside the cell: flagged");
                        flagged += 1;
                    }
                }
            }
            eprintln!("A {a}: wrapped {wraps}, flagged {flagged} of {}", 4000 * 32);
            assert!(wraps > 0);
        }
    }

    /// Adversarial octets within +-2 of the threshold, in every direction scale, centered or not.
    #[test]
    fn decoder_is_exact_at_the_threshold() {
        let mut s = 0xadd_e8u64;
        let (t0, t1) = (8141i32, 6000i32);
        let mut cases: Vec<[i64; 8]> = Vec::new();
        let mut per_bank = [Vec::new(), Vec::new()];
        for bank in 0..2 {
            let t = [t0, t1][bank] as i64;
            while per_bank[bank].len() < 4000 {
                let d = shaped(&mut s, 1.0);
                // the largest scale with f4 <= 4t, by bisection
                let at = |k: f64| -> [i64; 8] { d.map(|v| (v * k).round() as i64) };
                let (mut lo, mut hi) = (0.0, 1e5);
                for _ in 0..60 { let mid = (lo + hi) / 2.0; if f4(&at(mid)) <= 4 * t { lo = mid; } else { hi = mid; } }
                for k in [lo, hi] {
                    let mut y = at(k);
                    // a unit step in a random coefficient lands within a few units of the threshold
                    let i = (xs(&mut s) % 8) as usize;
                    y[i] += (xs(&mut s) % 3) as i64 - 1;
                    if (f4(&y) - 4 * t).abs() <= 8 { per_bank[bank].push(y); }
                }
            }
        }
        for n in 0..4000 / 16 {
            let truth: [[i64; 8]; 32] = core::array::from_fn(|l| per_bank[l & 1][16 * n + l / 2]);
            let got = decide(&truth, t0, t1);
            for l in 0..32 {
                let t = if l & 1 == 0 { t0 } else { t1 } as i64;
                if f4(&truth[l]) <= 4 * t { assert_eq!(got[l], Some(truth[l])); } else { assert_eq!(got[l], None); }
                cases.push(truth[l]);
            }
        }
        let inside = cases.iter().zip(0..).filter(|(y, i)| f4(y) <= 4 * [t0, t1][i & 1] as i64).count();
        eprintln!("threshold cases {} ({inside} inside)", cases.len());
        assert!(inside > 1000 && cases.len() - inside > 1000);
    }

    /// The safety factor gives the pair rule's per-proof bound at the public shape (8 -> 6 chunks).
    #[test]
    fn safety_matches_the_pair_rule() {
        let s = safety(6, 8);
        let e8 = 240.0 * (81 * DIGITS * 6) as f64 * (-s * s / 2.0).exp();
        let pair = 6.0 * (324 * DIGITS * 8) as f64 * (-PAIR_SAFE * PAIR_SAFE / 2.0).exp();
        assert!(e8 <= pair * (1.0 + 1e-6) && s > 8.24 && s < 8.26, "S {s}");
    }
}
