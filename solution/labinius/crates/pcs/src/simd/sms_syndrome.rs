// The fused final inverse pass for a digit codec whose digit polynomials vanish at two evaluations
// mod 487 in each of four coefficient classes (c mod 4). For every Eisenstein pair (c, c + 324) of
// the paired inverse it takes the hexagonal nearest representative, adds the pair weights into the
// totals, and accumulates per class and lane the two syndromes and the facet mass that decide
// which lane-classes need decoding.

/// The evaluation modulus.
const SYN_Q: i32 = 487;
/// Positions per class (162) and Eisenstein pair sites per class (81).
const SYN_POSITIONS: usize = N / 4;
const SYN_SITES: usize = N / 8;
const _: () = assert!(N == 648 && SYN_SITES * 2 == SYN_POSITIONS);

const fn syn_center(x: i32) -> i16 {
    ((x + SYN_Q / 2).rem_euclid(SYN_Q) - SYN_Q / 2) as i16
}

/// `POW[i] = ((-2)^i, (-1/2)^i) mod 487`, centered: the powers of the two evaluation points at
/// position `i` of a class (coefficient `4 i + class`).
const fn syn_powers() -> [[i16; 2]; SYN_POSITIONS] {
    let mut t = [[0; 2]; SYN_POSITIONS];
    let (mut a, mut b) = (1, 1);
    let mut i = 0;
    while i < SYN_POSITIONS {
        t[i] = [syn_center(a), syn_center(b)];
        a = a * 485 % SYN_Q;
        b = b * 243 % SYN_Q;
        i += 1;
    }
    t
}
pub(crate) static SYN_POW: [[i16; 2]; SYN_POSITIONS] = syn_powers();

/// Per site `i` and side, the dword `(POW[i][side], POW[i + 81][side])`: the weights of an
/// unpacked `(a, b)` word pair in one `vpdpwssd`.
#[repr(C, align(64))]
struct SynSiteWeights([[u32; 2]; SYN_SITES]);
static SYN_SITE_WEIGHTS: SynSiteWeights = SynSiteWeights({
    let pow = syn_powers();
    let mut w = [[0u32; 2]; SYN_SITES];
    let mut i = 0;
    while i < SYN_SITES {
        let mut side = 0;
        while side < 2 {
            w[i][side] = pow[i][side] as u16 as u32 | ((pow[i + SYN_SITES][side] as u16 as u32) << 16);
            side += 1;
        }
        i += 1;
    }
    w
});

/// One paired inverse's results per class and lane. Lanes are in the packed word order: word
/// `2 col + bank`.
#[repr(C, align(64))]
pub(crate) struct SyndromeOut {
    /// The two syndromes, centered mod 487 (0 exactly when the sum vanishes).
    pub s: [[i16; 32]; 4],
    pub t: [[i16; 32]; 4],
    /// The sum over the class's sites of `max(facet - (pivot - 3), 0) >> 2`.
    pub mass: [[u16; 32]; 4],
    /// Bit `2 col + bank`: a nonzero syndrome or a mass above the limit, within `lanes`.
    pub demand: [u32; 4],
}

/// The flagged lanes of [`ipass_a_syndrome`]'s nearest representative: the larger coordinate
/// moves by `sign(a + b) P`, and the facet is measured from the moved point. Inlined into the
/// rarely taken branch, not called: a call would clobber every vector register.
#[inline(always)]
unsafe fn syn_nearest_flagged(a: __m512i, b: __m512i, ab: __m512i, score: __m512i, diff: __m512i, flags: __mmask32) -> (__m512i, __m512i, __m512i) {
    let p = _mm512_set1_epi16(P as i16);
    let larger = _mm512_cmpge_epi16_mask(_mm512_abs_epi16(a), _mm512_abs_epi16(b));
    let positive = _mm512_cmpge_epi16_mask(ab, _mm512_setzero_si512());
    let shift = _mm512_mask_blend_epi16(positive, _mm512_sub_epi16(_mm512_setzero_si512(), p), p);
    let a = _mm512_mask_sub_epi16(a, flags & larger, a, shift);
    let b = _mm512_mask_sub_epi16(b, flags & !larger, b, shift);
    let moved = _mm512_max_epi16(_mm512_sub_epi16(_mm512_set1_epi16(2 * P as i16), score), _mm512_sub_epi16(p, diff));
    (a, b, _mm512_mask_blend_epi16(flags, _mm512_max_epi16(score, diff), moved))
}

/// Exact `x mod 487`, centered, for `|x| < 2^31`, as `i32` lanes.
#[inline(always)]
unsafe fn syn_reduce(x: __m512i) -> __m512i {
    let q = _mm512_set1_pd(SYN_Q as f64);
    let inv = _mm512_set1_pd(1.0 / SYN_Q as f64);
    let half = |v: __m256i| {
        let f = _mm512_cvtepi32_pd(v);
        let k = _mm512_roundscale_pd::<{ _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC }>(_mm512_mul_pd(f, inv));
        _mm512_cvtpd_epi32(_mm512_fnmadd_pd(k, q, f))
    };
    let lo = half(_mm512_castsi512_si256(x));
    let hi = half(_mm512_extracti64x4_epi64::<1>(x));
    _mm512_inserti64x4::<1>(_mm512_castsi256_si512(lo), hi)
}

/// `vpdpwssd acc, a, dword ptr [ptr + off]{1to16}`: keeps broadcast weights out of ZMM registers.
macro_rules! vpdpwssd_bc {
    ($acc:expr, $a:expr, $ptr:expr) => {{
        let mut r: __m512i = $acc;
        core::arch::asm!(
            "vpdpwssd {r}, {a}, dword ptr [{p}]{{1to16}}",
            r = inout(zmm_reg) r,
            a = in(zmm_reg) $a,
            p = in(reg) $ptr,
            options(pure, readonly, nostack, preserves_flags),
        );
        r
    }};
    ($acc:expr, $a:expr, $ptr:expr, $off:literal) => {{
        let mut r: __m512i = $acc;
        core::arch::asm!(
            concat!("vpdpwssd {r}, {a}, dword ptr [{p} + ", $off, "]{{1to16}}"),
            r = inout(zmm_reg) r,
            a = in(zmm_reg) $a,
            p = in(reg) $ptr,
            options(pure, readonly, nostack, preserves_flags),
        );
        r
    }};
}

/// One parity half (`parity == 0` -> classes `{0, 2}`, `parity == 1` -> classes `{1, 3}`) of
/// [`ipass_a_syndrome`]. Keeping only two classes live cuts live syndrome/mass accumulators from
/// 20 ZMMs to 10 ZMMs, and `{1to16}` broadcast operands keep pair-emit weights out of ZMMs,
/// eliminating stack spills and shrinking code size ~9x while visiting each
/// `ipass_a_sms_scaled_4` row exactly once across both halves.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni")]
unsafe fn ipass_a_syndrome_parity<const HIGH: bool>(
    b: &mut Batch32,
    weights: [(i32, i32); 2],
    mean_side: &[[[i16; 2]; 4]; 2],
    pivot: i16,
    mass_limit: u16,
    lanes: u32,
    total: &mut Total,
    out: &mut SyndromeOut,
    parity: usize,
) {
    let (q, half, nhalf, correction, zap, za, zbp, zb, kp, k) = gen_small::ipass_a_sms_consts();
    let p = b.v.as_mut_ptr() as *mut __m512i;
    let pack = |x: i32, y: i32| (x as u16 as u32 | ((y as u16 as u32) << 16)) as i32;
    let low = |x: i32| x as i16 as i32;
    let high = |x: i32| (x - x as i16 as i32) / 65536;
    let [(u0, v0), (u1, v1)] = weights;
    let (s0, s1) = (u0 + v0, u1 + v1);
    if !HIGH {
        debug_assert!([u0, v0, s0, -v0, u1, v1, s1, -v1].iter().all(|&w| low(w) == w));
    }
    // Entry 8 is the carry weight: word 0 (low half of a dword) times 0 plus word 1 (its signed
    // high half) times 1, i.e. arithmetic `x >> 16`, accumulated with wrap-around (vpdpwssd is
    // the non-saturating form), replacing a vpsrad + vpaddd pair per carry.
    let w_arr: [i32; 9] = [
        pack(low(u0), low(u1)),
        pack(low(-v0), low(-v1)),
        pack(low(v0), low(v1)),
        pack(low(s0), low(s1)),
        pack(high(u0), high(u1)),
        pack(high(-v0), high(-v1)),
        pack(high(v0), high(v1)),
        pack(high(s0), high(s1)),
        pack(0, 1),
    ];
    let wp = w_arr.as_ptr();
    let mask16 = _mm512_set1_epi32(65535);
    let pv = _mm512_set1_epi16(P as i16);
    let excess_floor = _mm512_set1_epi16(pivot - 3);
    let classes = [parity, parity + 2];
    let mut syn = [[[_mm512_setzero_si512(); 2]; 2]; 2];
    for slot in 0..2 {
        let class = classes[slot];
        for side in 0..2 {
            let x = (mean_side[0][class][side] as i32 as u32 as u64) | ((mean_side[1][class][side] as i32 as u32 as u64) << 32);
            syn[slot][side] = [_mm512_set1_epi64(x as i64); 2];
        }
    }
    let mut mass = [_mm512_setzero_si512(); 2];
    let site_w = SYN_SITE_WEIGHTS.0.as_ptr() as *const u32;
    macro_rules! pair {
        ($c:expr, $a:expr, $b:expr, $slot:literal) => {{
            let c: usize = $c;
            let site = c >> 2;
            let (a, b) = ($a, $b);
            let ab = _mm512_add_epi16(a, b);
            let sum = _mm512_abs_epi16(ab);
            let diff = _mm512_abs_epi16(_mm512_sub_epi16(a, b));
            // `sum = |a + b|` and `diff = |a - b|` always have identical parity, so `sum + diff`
            // is even and unsigned `vpavgw` computes `(sum + diff) >> 1` bit-exactly in 1 uop.
            let score = _mm512_add_epi16(sum, _mm512_avg_epu16(sum, diff));
            let flags = _mm512_cmpgt_epi16_mask(score, pv);
            let (a, b, facet) = if flags == 0 {
                (a, b, _mm512_max_epi16(score, diff))
            } else {
                syn_nearest_flagged(a, b, ab, score, diff, flags)
            };
            _mm512_store_si512(p.add(c), a);
            _mm512_store_si512(p.add(c + 324), b);
            mass[$slot] = _mm512_add_epi16(mass[$slot], _mm512_srli_epi16::<2>(_mm512_subs_epu16(facet, excess_floor)));
            let lo = _mm512_unpacklo_epi16(a, b);
            let hi = _mm512_unpackhi_epi16(a, b);
            for side in 0..2 {
                let sw = site_w.add(2 * site + side);
                syn[$slot][side][0] = vpdpwssd_bc!(syn[$slot][side][0], lo, sw);
                syn[$slot][side][1] = vpdpwssd_bc!(syn[$slot][side][1], hi, sw);
            }
            let t0 = total.t[c].as_mut_ptr().cast::<__m512i>();
            let t1 = total.t[c + 324].as_mut_ptr().cast::<__m512i>();
            if HIGH {
                let h0 = total.hi[c].as_mut_ptr().cast::<__m512i>();
                let h1 = total.hi[c + 324].as_mut_ptr().cast::<__m512i>();
                let x0 = vpdpwssd_bc!(vpdpwssd_bc!(_mm512_load_si512(t0), a, wp, 0), b, wp, 4);
                let lo0 = _mm512_and_si512(x0, mask16);
                let hi0 = vpdpwssd_bc!(vpdpwssd_bc!(vpdpwssd_bc!(_mm512_load_si512(h0), a, wp, 16), b, wp, 20), x0, wp, 32);
                _mm512_store_si512(t0, lo0);
                _mm512_store_si512(h0, hi0);
                let x1 = vpdpwssd_bc!(vpdpwssd_bc!(_mm512_load_si512(t1), a, wp, 8), b, wp, 12);
                let lo1 = _mm512_and_si512(x1, mask16);
                let hi1 = vpdpwssd_bc!(vpdpwssd_bc!(vpdpwssd_bc!(_mm512_load_si512(h1), a, wp, 24), b, wp, 28), x1, wp, 32);
                _mm512_store_si512(t1, lo1);
                _mm512_store_si512(h1, hi1);
            } else {
                _mm512_store_si512(t0, vpdpwssd_bc!(vpdpwssd_bc!(_mm512_load_si512(t0), a, wp, 0), b, wp, 4));
                _mm512_store_si512(t1, vpdpwssd_bc!(vpdpwssd_bc!(_mm512_load_si512(t1), a, wp, 8), b, wp, 12));
            }
        }};
    }
    // Software prefetch, two groups (eight pairs) ahead, of exactly the lines a group touches:
    // the read-modify-write Total rows (ownership hint: they are stored right after the load)
    // and the Batch32 rows the scaled pass reads and the pair emit overwrites. The rows of
    // group `g` are `r` and `r + 324` for `r` in `{i0, i0 + 2, i0 + 162, i0 + 164}`. Only
    // full groups are prefetched (guard `g + 2 < 40`), so every row index stays below 648;
    // pointers are formed with `wrapping_add` regardless.
    macro_rules! prefetch_group {
        ($i0:expr) => {{
            let i0: usize = $i0;
            let tt = total.t.as_ptr();
            let th = total.hi.as_ptr();
            for r in [i0, i0 + 2, i0 + 162, i0 + 164] {
                core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_ET0 }>(tt.wrapping_add(r) as *const i8);
                core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_ET0 }>(tt.wrapping_add(r + 324) as *const i8);
                if HIGH {
                    core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_ET0 }>(th.wrapping_add(r) as *const i8);
                    core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_ET0 }>(th.wrapping_add(r + 324) as *const i8);
                }
                core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_ET0 }>(p.wrapping_add(r) as *const i8);
                core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_ET0 }>(p.wrapping_add(r + 324) as *const i8);
            }
        }};
    }
    for g in 0..40 {
        let i0 = 4 * g + parity;
        if g + 2 < 40 {
            prefetch_group!(i0 + 8);
        }
        let (x0, x2, x4, x6) = gen_small::ipass_a_sms_scaled_4(p, i0, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
        pair!(i0, x0, x4, 0);
        pair!(i0 + 162, x2, x6, 1);
        let i1 = i0 + 2;
        let (y0, y2, y4, y6) = gen_small::ipass_a_sms_scaled_4(p, i1, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
        pair!(i1, y0, y4, 1);
        pair!(i1 + 162, y2, y6, 0);
    }
    let i_last = 160 + parity;
    let (x0, x2, x4, x6) = gen_small::ipass_a_sms_scaled_4(p, i_last, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
    pair!(i_last, x0, x4, 0);
    pair!(i_last + 162, x2, x6, 1);
    let limit = _mm512_set1_epi16(mass_limit as i16);
    for slot in 0..2 {
        let class = classes[slot];
        let s = _mm512_packs_epi32(syn_reduce(syn[slot][0][0]), syn_reduce(syn[slot][0][1]));
        let t = _mm512_packs_epi32(syn_reduce(syn[slot][1][0]), syn_reduce(syn[slot][1][1]));
        _mm512_store_si512(out.s[class].as_mut_ptr().cast(), s);
        _mm512_store_si512(out.t[class].as_mut_ptr().cast(), t);
        _mm512_store_si512(out.mass[class].as_mut_ptr().cast(), mass[slot]);
        let dirty = _mm512_test_epi16_mask(_mm512_or_si512(s, t), _mm512_or_si512(s, t));
        out.demand[class] = (dirty | _mm512_cmpgt_epu16_mask(mass[slot], limit)) & lanes;
    }
}

/// The final inverse pass (`ipass_a_sms_scaled`) of a paired inverse fused with, for every pair
/// `(c, c + 324)`, `c < 324`:
/// - the hexagonal nearest representative `(a, b)` of the centered residues, written back in place;
/// - the pair-weight emit with bank weights `(u, v)`: `total[c] += u a - v b` and
///   `total[c + 324] += v a + (u + v) b`, split into low and high words when `HIGH`;
/// - per class `c mod 4` and lane, the syndromes `sum a POW[c / 4] + b POW[c / 4 + 81]` per side,
///   started from `mean_side[bank][class]`, and the facet mass.
///
/// `lanes` masks the demand to the valid word lanes (columns of the group, banks in use).
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vnni")]
unsafe fn ipass_a_syndrome<const HIGH: bool>(
    b: &mut Batch32,
    weights: [(i32, i32); 2],
    mean_side: &[[[i16; 2]; 4]; 2],
    pivot: i16,
    mass_limit: u16,
    lanes: u32,
    total: &mut Total,
    out: &mut SyndromeOut,
) {
    ipass_a_syndrome_parity::<HIGH>(b, weights, mean_side, pivot, mass_limit, lanes, total, out, 0);
    ipass_a_syndrome_parity::<HIGH>(b, weights, mean_side, pivot, mass_limit, lanes, total, out, 1);
}

#[cfg(test)]
mod syndrome_tests {
    use super::*;

    /// ARM's `nearest` on one lane: the moved pair and its facet.
    fn nearest(a: i32, b: i32) -> (i32, i32, i32) {
        let (sum, diff) = ((a + b).abs(), (a - b).abs());
        let score = sum + ((sum + diff) >> 1);
        if score <= P as i32 {
            return (a, b, score.max(diff));
        }
        let shift = if a + b >= 0 { P as i32 } else { -(P as i32) };
        let moved = (2 * P as i32 - score).max(P as i32 - diff);
        if a.abs() >= b.abs() { (a - shift, b, moved) } else { (a, b - shift, moved) }
    }

    fn rng(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }

    /// The inverse's last pass alone, row by row, as the fused pass computes it.
    unsafe fn inverse_rows(b: &Batch32) -> Vec<[i16; 32]> {
        let (q, half, nhalf, correction, zap, za, zbp, zb, kp, k) = gen_small::ipass_a_sms_consts();
        let p = b.v.as_ptr() as *const __m512i;
        let mut rows = vec![[0i16; 32]; N];
        for m in 0..81 {
            let (x0, x2, x4, x6) = gen_small::ipass_a_sms_scaled_4(p, m, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
            let (x1, x3, x5, x7) = gen_small::ipass_a_sms_scaled_4(p, m + 81, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
            for (kk, x) in [x0, x1, x2, x3, x4, x5, x6, x7].into_iter().enumerate() {
                _mm512_storeu_si512(rows[m + 81 * kk].as_mut_ptr().cast(), x);
            }
        }
        rows
    }

    unsafe fn check<const HIGH: bool>(weights: [(i32, i32); 2], case: usize, state: &mut u64) {
        let mut b = zeroed_slice::<Batch32>(1);
        for row in b[0].v.iter_mut() {
            for x in row.iter_mut() {
                *x = match case {
                    0 => 0,
                    1 => 9720,
                    2 => -9720,
                    _ => (rng(state) % 19441) as i16 - 9720,
                };
            }
        }
        let mean_side: [[[i16; 2]; 4]; 2] = core::array::from_fn(|_| core::array::from_fn(|_| core::array::from_fn(|_| (rng(state) % 487) as i16 - 243)));
        let (pivot, mass_limit) = (7200i16, 2619u16);
        let lanes = (rng(state) as u32) | 0x0f0f_0f0f;
        let mut total = zeroed_slice::<Total>(1);
        for j in 0..N {
            for col in 0..16 {
                total[0].t[j][col] = (rng(state) % 1_000_000) as i32 - 500_000;
                total[0].hi[j][col] = (rng(state) % 1000) as i32 - 500;
            }
        }
        let mut want_total = zeroed_slice::<Total>(1);
        want_total[0].t = total[0].t;
        want_total[0].hi = total[0].hi;
        let rows = inverse_rows(&b[0]);
        let mut out = zeroed_slice::<SyndromeOut>(1);
        ipass_a_syndrome::<HIGH>(&mut b[0], weights, &mean_side, pivot, mass_limit, lanes, &mut total[0], &mut out[0]);
        let mut want_rows = rows.clone();
        let mut sides = [[[0i64; 32]; 2]; 4];
        let mut mass = [[0i64; 32]; 4];
        for class in 0..4 {
            for lane in 0..32 {
                for side in 0..2 {
                    sides[class][side][lane] = mean_side[lane % 2][class][side] as i64;
                }
            }
        }
        for c in 0..324 {
            let (class, site) = (c % 4, c / 4);
            for lane in 0..32 {
                let (x, y) = (rows[c][lane] as i32, rows[c + 324][lane] as i32);
                assert!(x.abs() <= 4860 && y.abs() <= 4860);
                let (a, bb, facet) = nearest(x, y);
                assert!(a.abs() <= 6480 && bb.abs() <= 6480 && facet <= P as i32);
                want_rows[c][lane] = a as i16;
                want_rows[c + 324][lane] = bb as i16;
                mass[class][lane] += ((facet - (pivot as i32 - 3)).max(0) >> 2) as i64;
                for side in 0..2 {
                    sides[class][side][lane] += a as i64 * SYN_POW[site][side] as i64 + bb as i64 * SYN_POW[site + 81][side] as i64;
                }
            }
            for col in 0..16 {
                let mut l = [0i64; 2];
                for bank in 0..2 {
                    let (u, v) = weights[bank];
                    let (a, bb) = (want_rows[c][2 * col + bank] as i64, want_rows[c + 324][2 * col + bank] as i64);
                    l[0] += a * u as i64 - bb * v as i64;
                    l[1] += a * v as i64 + bb * (u + v) as i64;
                }
                for (half, j) in [(0, c), (1, c + 324)] {
                    if HIGH {
                        let value = want_total[0].t[j][col] as i64 + 65536 * want_total[0].hi[j][col] as i64 + l[half];
                        want_total[0].t[j][col] = value.rem_euclid(65536) as i32;
                        want_total[0].hi[j][col] = value.div_euclid(65536) as i32;
                    } else {
                        want_total[0].t[j][col] = (want_total[0].t[j][col] as i64 + l[half]) as i32;
                    }
                }
            }
        }
        for j in 0..N {
            assert_eq!(b[0].v[j], want_rows[j], "row {j} high={HIGH} case={case}");
            assert_eq!(total[0].t[j], want_total[0].t[j], "total {j} high={HIGH} case={case}");
            if HIGH {
                assert_eq!(total[0].hi[j], want_total[0].hi[j], "total hi {j} case={case}");
            }
        }
        for class in 0..4 {
            let mut demand = 0u32;
            for lane in 0..32 {
                let s = syn_center(sides[class][0][lane].rem_euclid(SYN_Q as i64) as i32);
                let t = syn_center(sides[class][1][lane].rem_euclid(SYN_Q as i64) as i32);
                assert_eq!(out[0].s[class][lane], s, "s class {class} lane {lane} case={case}");
                assert_eq!(out[0].t[class][lane], t, "t class {class} lane {lane} case={case}");
                assert_eq!(out[0].mass[class][lane] as i64, mass[class][lane], "mass class {class} lane {lane}");
                if s != 0 || t != 0 || mass[class][lane] > mass_limit as i64 {
                    demand |= 1 << lane;
                }
            }
            assert_eq!(out[0].demand[class], demand & lanes, "demand class {class} case={case}");
        }
    }

    #[test]
    fn fused_syndrome_pass_matches_scalar_nearest_emit_and_sides() {
        let mut state = 0x51d0_3e7a_9b24_c681u64;
        unsafe {
            for case in 0..6 {
                check::<false>([(1234, -5678), (-321, 4321)], case, &mut state);
                check::<true>([(1_234_567, -7_654_321), (1_234_567, -7_654_321)], case, &mut state);
            }
        }
    }

    /// Cycles of the fused pass against the bare inverse pass with the pair emit (run with
    /// `--ignored --nocapture` on the target host).
    #[test]
    #[ignore]
    fn bench_fused_syndrome_pass() {
        unsafe {
            let mut state = 0x9e37_79b9_7f4a_7c15u64;
            let mut b = zeroed_slice::<Batch32>(1);
            for row in b[0].v.iter_mut() {
                for x in row.iter_mut() {
                    // Concentrated residues, as the digit sums are: few flagged pairs.
                    *x = ((rng(&mut state) % 2001) as i32 - 1000) as i16;
                }
            }
            let mean_side = [[[0i16; 2]; 4]; 2];
            let mut total = zeroed_slice::<Total>(1);
            let mut out = zeroed_slice::<SyndromeOut>(1);
            let input = b[0].v;
            let reps = 20000;
            let time = |f: &mut dyn FnMut()| {
                let t = std::time::Instant::now();
                for _ in 0..reps {
                    f();
                }
                t.elapsed().as_nanos() as f64 / reps as f64
            };
            let (q, half, nhalf, correction, zap, za, zbp, zb, kp, k) = gen_small::ipass_a_sms_consts();
            let wu = _mm512_set1_epi32(0x0001_0002);
            let bare = time(&mut || {
                b[0].v = input;
                let p = b[0].v.as_mut_ptr() as *mut __m512i;
                for m in 0..81 {
                    let (x0, x2, x4, x6) = gen_small::ipass_a_sms_scaled_4(p, m, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
                    let (x1, x3, x5, x7) = gen_small::ipass_a_sms_scaled_4(p, m + 81, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
                    let x = [x0, x1, x2, x3, x4, x5, x6, x7];
                    for kk in 0..8 {
                        let t = total[0].t[m + 81 * kk].as_mut_ptr().cast::<__m512i>();
                        _mm512_store_si512(t, _mm512_dpwssd_epi32(_mm512_dpwssd_epi32(_mm512_load_si512(t), x[kk], wu), x[(kk + 4) % 8], wu));
                    }
                }
            });
            let fused = time(&mut || {
                b[0].v = input;
                ipass_a_syndrome::<false>(&mut b[0], [(1, 2), (3, 4)], &mean_side, 7200, 2619, !0, &mut total[0], &mut out[0]);
            });
            let fused_high = time(&mut || {
                b[0].v = input;
                ipass_a_syndrome::<true>(&mut b[0], [(1 << 20, 3 << 18), (1 << 20, 3 << 18)], &mean_side, 7200, 2619, !0, &mut total[0], &mut out[0]);
            });
            println!("per pass (ns, with the 41 KB input copy), uniform residues: bare {bare:.0}, fused {fused:.0}, fused high {fused_high:.0}");
            // Zero residues: no flagged pair, the common path only (the digit sums are concentrated).
            let input = [[0i16; 32]; N];
            let bare = time(&mut || {
                b[0].v = input;
                let p = b[0].v.as_mut_ptr() as *mut __m512i;
                for m in 0..81 {
                    let (x0, x2, x4, x6) = gen_small::ipass_a_sms_scaled_4(p, m, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
                    let (x1, x3, x5, x7) = gen_small::ipass_a_sms_scaled_4(p, m + 81, q, half, nhalf, correction, zap, za, zbp, zb, kp, k);
                    let x = [x0, x1, x2, x3, x4, x5, x6, x7];
                    for kk in 0..8 {
                        let t = total[0].t[m + 81 * kk].as_mut_ptr().cast::<__m512i>();
                        _mm512_store_si512(t, _mm512_dpwssd_epi32(_mm512_dpwssd_epi32(_mm512_load_si512(t), x[kk], wu), x[(kk + 4) % 8], wu));
                    }
                }
            });
            let fused = time(&mut || {
                b[0].v = input;
                ipass_a_syndrome::<false>(&mut b[0], [(1, 2), (3, 4)], &mean_side, 7200, 2619, !0, &mut total[0], &mut out[0]);
            });
            let fused_high = time(&mut || {
                b[0].v = input;
                ipass_a_syndrome::<true>(&mut b[0], [(1 << 20, 3 << 18), (1 << 20, 3 << 18)], &mean_side, 7200, 2619, !0, &mut total[0], &mut out[0]);
            });
            println!("per pass (ns, with the 41 KB input copy), zero residues: bare {bare:.0}, fused {fused:.0}, fused high {fused_high:.0}");
        }
    }

    #[test]
    fn powers_vanish_on_the_mates_with_arm_factors() {
        // The mate of position i is position i + 81, one factor (233, 255) apart.
        for i in 0..SYN_SITES {
            for (side, f) in [(0, 233i32), (1, 255)] {
                let x = SYN_POW[i][side] as i32 * f;
                assert_eq!(syn_center(x.rem_euclid(SYN_Q)), SYN_POW[i + SYN_SITES][side]);
            }
        }
    }
}
