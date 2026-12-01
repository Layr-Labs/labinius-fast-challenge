//! Native AArch64 kernels for the field switch.
//!
//! The kernels in [`crossfield`](super::crossfield) and [`sumcheck`](super::sumcheck) are
//! written against AVX-512 GFNI and VPCLMULQDQ, which this target only emulates. These compute
//! the same field elements with NEON and, for the `F162` products, PMULL:
//!
//! - [`partial_evals_rows`]: the `128 x n` by `n x 128` bit product `v[k] = sum_j bit_k(pi0[j])
//!   eq[j]` by the method of four Russians. Per group of eight rows, a 256-entry table of the
//!   XOR combinations of the eight `eq` rows, indexed by the byte that collects bit `k` of the
//!   eight `pi0` rows (an 8 x 8 bit transpose per byte column, three masked shift rounds).
//! - [`poly_from_eq_rows`]: `a[j] = sum_k bit_k(eq[j]) batch[k]`, sixteen lookups per row in
//!   per-byte tables of `batch` combinations, written straight into the word-sliced layout.
//! - [`poly_from_b128_rows`]: the low and high words of each `B128` via de-interleaving loads.
//! - [`msg_range`] and [`fold_share`]: the sumcheck round over the word-sliced polynomials, two
//!   entries per step, Karatsuba over the three 64-bit limbs with `PMULL`/`PMULL2`. Message sums
//!   are accumulated unreduced and reduced once, as the AVX-512 kernel does.
//!
//! Everything here is GF(2)-linear bookkeeping around exact field arithmetic, so the outputs
//! are bit-identical to the emulated kernels; the tests check that against both.
use super::scalar::{B128, F162};
use core::arch::aarch64::*;

/// Whether the `F162` kernels can run: PMULL is the `aes` feature.
#[inline]
pub(super) fn pmull() -> bool {
    std::arch::is_aarch64_feature_detected!("aes")
}

// ---------------------------------------------------------------------------------------------
// partial evaluations
// ---------------------------------------------------------------------------------------------

/// Rows per table group, and groups per pass (eight 4 KiB tables).
const GROUP: usize = 8;
pub(super) const PASS: usize = 10;

/// The eight rows at `p` as byte columns: `out[16 t + b]` collects bit `8 b + t` of rows
/// `0..8` in bits `0..8`.
#[inline(always)]
unsafe fn patterns(p: *const B128, out: &mut [u8; 128]) {
    let mut v: [uint8x16_t; 8] = core::array::from_fn(|i| vld1q_u8(p.add(i) as *const u8));
    let m1 = vdupq_n_u8(0x55);
    for i in [0usize, 2, 4, 6] {
        let (x, y) = (v[i], v[i + 1]);
        v[i] = vbslq_u8(m1, x, vshlq_n_u8::<1>(y));
        v[i + 1] = vbslq_u8(m1, vshrq_n_u8::<1>(x), y);
    }
    let m2 = vdupq_n_u8(0x33);
    for i in [0usize, 1, 4, 5] {
        let (x, y) = (v[i], v[i + 2]);
        v[i] = vbslq_u8(m2, x, vshlq_n_u8::<2>(y));
        v[i + 2] = vbslq_u8(m2, vshrq_n_u8::<2>(x), y);
    }
    for i in 0..4 {
        let (x, y) = (v[i], v[i + 4]);
        v[i] = vsliq_n_u8::<4>(x, y);
        v[i + 4] = vsriq_n_u8::<4>(y, x);
    }
    for (t, vt) in v.iter().enumerate() {
        vst1q_u8(out.as_mut_ptr().add(16 * t), *vt);
    }
}

/// `t[s]` = the sum of the rows `e[i]` over the set bits `i` of `s`.
#[inline(always)]
unsafe fn combinations(e: *const B128, t: &mut [uint8x16_t; 256]) {
    let rows: [uint8x16_t; 8] = core::array::from_fn(|i| vld1q_u8(e.add(i) as *const u8));
    let mut lo = [vdupq_n_u8(0); 16];
    let mut hi = [vdupq_n_u8(0); 16];
    for s in 1..16usize {
        let b = s.trailing_zeros() as usize;
        lo[s] = veorq_u8(lo[s & (s - 1)], rows[b]);
        hi[s] = veorq_u8(hi[s & (s - 1)], rows[4 + b]);
    }
    for h in 0..16 {
        for l in 0..16 {
            t[16 * h + l] = veorq_u8(hi[h], lo[l]);
        }
    }
}

/// `v[k] = sum_j bit_k(pi0[j]) eq[j]` over all rows of the slices.
pub(super) fn partial_evals_rows(pi0: &[B128], eq: &[B128]) -> Vec<B128> {
    assert_eq!(pi0.len(), eq.len());
    let n = pi0.len();
    let groups = n / GROUP;
    // acc[16 t + b] sums v[8 b + t], the order `patterns` emits.
    let mut acc = [0u128; 128];
    unsafe {
        let mut tabs: Vec<[uint8x16_t; 256]> = vec![[vdupq_n_u8(0); 256]; PASS];
        let mut pats = [[0u8; 128]; PASS];
        let mut sums = [vdupq_n_u8(0); 128];
        let mut g = 0;
        while g < groups {
            let count = (groups - g).min(PASS);
            for x in 0..count {
                let j = GROUP * (g + x);
                combinations(eq.as_ptr().add(j), &mut tabs[x]);
                patterns(pi0.as_ptr().add(j), &mut pats[x]);
            }
            let tabs = &tabs[..count];
            let pats = &pats[..count];
            for (q, sum) in sums.iter_mut().enumerate() {
                let mut a = vdupq_n_u8(0);
                for (t, p) in tabs.iter().zip(pats) {
                    a = veorq_u8(a, t[p[q] as usize]);
                }
                *sum = veorq_u8(*sum, a);
            }
            g += count;
        }
        for (q, s) in sums.iter().enumerate() {
            vst1q_u8(&mut acc[q] as *mut u128 as *mut u8, *s);
        }
    }
    let mut v = vec![B128::ZERO; 128];
    for (q, &a) in acc.iter().enumerate() {
        v[8 * (q % 16) + q / 16] = B128(a);
    }
    for (&p, &e) in pi0[GROUP * groups..].iter().zip(&eq[GROUP * groups..]) {
        for (k, vk) in v.iter_mut().enumerate() {
            if p.bit(k) {
                *vk = *vk + e;
            }
        }
    }
    v
}

// ---------------------------------------------------------------------------------------------
// the sumcheck's polynomials
// ---------------------------------------------------------------------------------------------

/// Per-byte tables of `sum_k bit_k(x) batch[k]`, summed over the claims: entry `256 b + s` is
/// the image of byte value `s` at byte `b`, its low limbs in `lo` and its top limb in `top`.
pub(super) struct ByteTables {
    lo: Vec<u128>,
    top: Vec<u64>,
}

impl ByteTables {
    pub(super) fn new(batch: &[F162]) -> Self {
        assert_eq!(batch.len(), 128);
        // Every entry is written below (entry 0 of each byte explicitly), so no zero fill.
        let mut lo: Vec<u128> = Vec::with_capacity(16 * 256);
        let mut top: Vec<u64> = Vec::with_capacity(16 * 256);
        unsafe {
            lo.set_len(16 * 256);
            top.set_len(16 * 256);
        }
        for b in 0..16 {
            lo[256 * b] = 0;
            top[256 * b] = 0;
        }
        // Entry `s` is the sum of `batch[8 b + i]` over the set bits `i` of `s`: each doubling
        // step XORs one more batch element into a copy of the entries built so far, using 128-bit
        // NEON XORs for both `lo` and paired `top` entries.
        unsafe {
            let lbase = lo.as_mut_ptr() as *mut u64;
            let tbase = top.as_mut_ptr();
            for b in 0..16 {
                let lp = lbase.add(512 * b);
                let tp = tbase.add(256 * b);
                let x0 = *batch.get_unchecked(8 * b);
                let vl0 = vld1q_u64(x0.0.as_ptr());
                vst1q_u64(lp.add(2), vl0);
                *tp.add(1) = x0.0[2];

                let x1 = *batch.get_unchecked(8 * b + 1);
                let vl1 = vld1q_u64(x1.0.as_ptr());
                vst1q_u64(lp.add(4), vl1);
                vst1q_u64(lp.add(6), veorq_u64(vl0, vl1));
                let xt1 = x1.0[2];
                *tp.add(2) = xt1;
                *tp.add(3) = x0.0[2] ^ xt1;

                for i in 2..8 {
                    let x = *batch.get_unchecked(8 * b + i);
                    let vl = vld1q_u64(x.0.as_ptr());
                    let vt = vdupq_n_u64(x.0[2]);
                    let n = 1usize << i;
                    let mut s = 0usize;
                    while s < n {
                        let a0 = vld1q_u64(lp.add(2 * s));
                        let a1 = vld1q_u64(lp.add(2 * s + 2));
                        let t0 = vld1q_u64(tp.add(s));
                        vst1q_u64(lp.add(2 * (n + s)), veorq_u64(a0, vl));
                        vst1q_u64(lp.add(2 * (n + s) + 2), veorq_u64(a1, vl));
                        vst1q_u64(tp.add(n + s), veorq_u64(t0, vt));
                        s += 2;
                    }
                }
            }
        }
        Self { lo, top }
    }
}

/// `w[.][j] = sum_c sum_k bit_k(eqs[c][j]) batch_c[k]`, each claim through its [`ByteTables`].
pub(super) fn poly_from_eq_rows(eqs: &[&[B128]], tabs: &[ByteTables], w: [&mut [u64]; 3]) {
    let n = eqs[0].len();
    let [w0, w1, w2] = w;
    assert!(w0.len() == n && w1.len() == n && w2.len() == n);
    assert_eq!(eqs.len(), tabs.len());
    unsafe {
        for j in 0..n {
            let mut lo = vdupq_n_u64(0);
            let mut top = 0u64;
            for (eq, tab) in eqs.iter().zip(tabs) {
                let x = eq.get_unchecked(j).0;
                let (l, t) = (tab.lo.as_ptr(), tab.top.as_ptr());
                for b in (0..16).step_by(2) {
                    let s0 = 256 * b + ((x >> (8 * b)) & 0xff) as usize;
                    let s1 = 256 * (b + 1) + ((x >> (8 * (b + 1))) & 0xff) as usize;
                    lo = veor3q_u64(lo, vld1q_u64(l.add(s0) as *const u64), vld1q_u64(l.add(s1) as *const u64));
                    top ^= *t.add(s0) ^ *t.add(s1);
                }
            }
            *w0.get_unchecked_mut(j) = vgetq_lane_u64::<0>(lo);
            *w1.get_unchecked_mut(j) = vgetq_lane_u64::<1>(lo);
            *w2.get_unchecked_mut(j) = top;
        }
    }
}

/// `pi0` lifted: low words, high words, and a zero top limb.
pub(super) fn poly_from_b128_rows(pi0: &[B128], w: [&mut [u64]; 3]) {
    let n = pi0.len();
    let [w0, w1, w2] = w;
    assert!(w0.len() == n && w1.len() == n && w2.len() == n);
    w2.fill(0);
    let pairs = n / 2;
    unsafe {
        let src = pi0.as_ptr() as *const u64;
        for i in 0..pairs {
            let x = vld2q_u64(src.add(4 * i));
            vst1q_u64(w0.as_mut_ptr().add(2 * i), x.0);
            vst1q_u64(w1.as_mut_ptr().add(2 * i), x.1);
        }
    }
    for j in 2 * pairs..n {
        w0[j] = pi0[j].0 as u64;
        w1[j] = (pi0[j].0 >> 64) as u64;
    }
}

// ---------------------------------------------------------------------------------------------
// F162 with PMULL
// ---------------------------------------------------------------------------------------------

/// The limb products of lane 0 and of lane 1.
#[inline(always)]
unsafe fn pmul_lo(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
    vreinterpretq_u64_p128(vmull_p64(vgetq_lane_u64::<0>(a), vgetq_lane_u64::<0>(b)))
}

#[inline(always)]
unsafe fn pmul_hi(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
    vreinterpretq_u64_p128(vmull_high_p64(
        vreinterpretq_p64_u64(a),
        vreinterpretq_p64_u64(b),
    ))
}

#[inline(always)]
unsafe fn x2(a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
    veorq_u64(a, b)
}

#[inline(always)]
unsafe fn x3(a: uint64x2_t, b: uint64x2_t, c: uint64x2_t) -> uint64x2_t {
    veorq_u64(veorq_u64(a, b), c)
}

/// Two entries' limbs from `j`.
#[inline(always)]
unsafe fn load2(w: [&[u64]; 3], j: usize) -> [uint64x2_t; 3] {
    [
        vld1q_u64(w[0].as_ptr().add(j)),
        vld1q_u64(w[1].as_ptr().add(j)),
        vld1q_u64(w[2].as_ptr().add(j)),
    ]
}

/// The Karatsuba operands of a limb triple: `[x0, x1, x2, x0 + x1, x0 + x2, x1 + x2]`.
#[inline(always)]
unsafe fn kara(x: [uint64x2_t; 3]) -> [uint64x2_t; 6] {
    [x[0], x[1], x[2], x2(x[0], x[1]), x2(x[0], x[2]), x2(x[1], x[2])]
}

/// `acc[i] += a_i b_i` for both lanes, unreduced: each `acc[i]` is one 128-bit sum.
#[inline(always)]
unsafe fn mac2(acc: &mut [uint64x2_t; 6], a: [uint64x2_t; 3], b: [uint64x2_t; 3]) {
    let (ka, kb) = (kara(a), kara(b));
    for i in 0..6 {
        acc[i] = x3(acc[i], pmul_lo(ka[i], kb[i]), pmul_hi(ka[i], kb[i]));
    }
}

/// Six unreduced Karatsuba products of one element as limbs `p0..p5` of the 323-bit product.
#[inline(always)]
fn assemble(m: [u128; 6]) -> [u64; 6] {
    let [m0, m1, m2, k01, k02, k12] = m;
    let d1 = k01 ^ m0 ^ m1;
    let d2 = k02 ^ m0 ^ m2 ^ m1;
    let d3 = k12 ^ m1 ^ m2;
    let lo = |x: u128| x as u64;
    let hi = |x: u128| (x >> 64) as u64;
    [
        lo(m0),
        hi(m0) ^ lo(d1),
        hi(d1) ^ lo(d2),
        hi(d2) ^ lo(d3),
        hi(d3) ^ lo(m2),
        hi(m2),
    ]
}

/// The reduction modulo `x^162 + x^81 + 1` of [`F162`]'s product, on limbs `p0..p5`.
#[inline(always)]
fn reduce(p: [u64; 6]) -> F162 {
    const M34: u64 = (1 << 34) - 1;
    let h00 = (p[2] >> 34) | (p[3] << 30);
    let h01 = (p[3] >> 34) & ((1 << 17) - 1);
    let h10 = (p[3] >> 51) | (p[4] << 13);
    let h11 = (p[4] >> 51) | (p[5] << 13);
    F162([
        p[0] ^ h00 ^ h10,
        p[1] ^ h01 ^ h11 ^ (h00 << 17),
        (p[2] & M34) ^ (h01 << 17) ^ (h00 >> 47),
    ])
}

pub(super) fn dot_lifted(a: &[F162], b: &[B128]) -> F162 {
    assert_eq!(a.len(), b.len());
    unsafe {
        let mut acc = [vdupq_n_u64(0); 6];
        let pairs = a.len() / 2;
        for i in 0..pairs {
            let aa = vld3q_u64(a.as_ptr().add(2 * i) as *const u64);
            let bb = vld2q_u64(b.as_ptr().add(2 * i) as *const u64);
            let ka = [aa.0, aa.1, vdupq_n_u64(0), x2(aa.0, aa.1), x2(aa.0, aa.2), x2(aa.1, aa.2)];
            let kb = [bb.0, bb.1, vdupq_n_u64(0), x2(bb.0, bb.1), bb.0, bb.1];
            for k in [0usize, 1, 3, 4, 5] {
                acc[k] = x2(acc[k], pmul_lo(ka[k], kb[k]));
                acc[k] = x2(acc[k], pmul_hi(ka[k], kb[k]));
            }
        }
        let mut out = reduce(assemble(acc.map(|x| to_u128(x))));
        if pairs * 2 < a.len() { out += a[2 * pairs] * F162::from_b128(b[2 * pairs]); }
        out
    }
}

/// [`dot_lifted`] of `a` against two columns at once: `a` (the eq table) is loaded once per pair
/// for both, halving its L2 traffic. Each column's products are summed in the same order as
/// [`dot_lifted`]'s, so each result is the same field element.
pub(super) fn dot_lifted2(a: &[F162], b0: &[B128], b1: &[B128]) -> [F162; 2] {
    assert!(a.len() == b0.len() && a.len() == b1.len());
    unsafe {
        let mut acc0 = [vdupq_n_u64(0); 6];
        let mut acc1 = [vdupq_n_u64(0); 6];
        let pairs = a.len() / 2;
        for i in 0..pairs {
            let aa = vld3q_u64(a.as_ptr().add(2 * i) as *const u64);
            let ka = [aa.0, aa.1, vdupq_n_u64(0), x2(aa.0, aa.1), x2(aa.0, aa.2), x2(aa.1, aa.2)];
            let bb = vld2q_u64(b0.as_ptr().add(2 * i) as *const u64);
            let kb = [bb.0, bb.1, vdupq_n_u64(0), x2(bb.0, bb.1), bb.0, bb.1];
            let cc = vld2q_u64(b1.as_ptr().add(2 * i) as *const u64);
            let kc = [cc.0, cc.1, vdupq_n_u64(0), x2(cc.0, cc.1), cc.0, cc.1];
            for k in [0usize, 1, 3, 4, 5] {
                acc0[k] = x2(acc0[k], pmul_lo(ka[k], kb[k]));
                acc0[k] = x2(acc0[k], pmul_hi(ka[k], kb[k]));
                acc1[k] = x2(acc1[k], pmul_lo(ka[k], kc[k]));
                acc1[k] = x2(acc1[k], pmul_hi(ka[k], kc[k]));
            }
        }
        let mut out0 = reduce(assemble(acc0.map(|x| to_u128(x))));
        let mut out1 = reduce(assemble(acc1.map(|x| to_u128(x))));
        if pairs * 2 < a.len() {
            out0 += a[2 * pairs] * F162::from_b128(b0[2 * pairs]);
            out1 += a[2 * pairs] * F162::from_b128(b1[2 * pairs]);
        }
        [out0, out1]
    }
}

/// Pre-expanded Karatsuba pairs `[a0, a1, a0^a1, a0^a2, a1^a2]` of an `F162` eq table,
/// avoiding repeated `vld3q_u64` permutes and Karatsuba XORs across all 1,024 witness columns.
#[repr(C, align(16))]
pub struct LiftedPair(pub [[u64; 2]; 5]);

pub struct LiftedEq {
    pub pairs: Vec<LiftedPair>,
    pub tail: Option<F162>,
}

impl LiftedEq {
    pub fn new(a: &[F162]) -> Self {
        let n = a.len() / 2;
        let mut pairs = Vec::with_capacity(n);
        for i in 0..n {
            let e0 = a[2 * i].0;
            let e1 = a[2 * i + 1].0;
            pairs.push(LiftedPair([
                [e0[0], e1[0]],
                [e0[1], e1[1]],
                [e0[0] ^ e0[1], e1[0] ^ e1[1]],
                [e0[0] ^ e0[2], e1[0] ^ e1[2]],
                [e0[1] ^ e0[2], e1[1] ^ e1[2]],
            ]));
        }
        let tail = (2 * n < a.len()).then(|| a[2 * n]);
        Self { pairs, tail }
    }
    /// Parallel fused `eq_table(ps)` + Karatsuba pair expansion directly into `LiftedPair`s,
    /// eliminating the intermediate `393 KiB` `eq` buffer and single-threaded `655 KiB` fill.
    pub fn from_point_par(ps: &[F162]) -> Self {
        fn eq_doubling_local(ps: &[F162]) -> Vec<F162> {
            let mut t = vec![F162::ZERO; 1 << ps.len()];
            t[0] = F162::ONE;
            let mut n = 1;
            for &p in ps {
                let (lo, hi) = t[..2 * n].split_at_mut(n);
                for (x, y) in lo.iter_mut().zip(hi.iter_mut()) {
                    let xp = *x * p;
                    *y = xp;
                    *x += xp;
                }
                n *= 2;
            }
            t
        }
        if ps.len() < 8 {
            return Self::new(&eq_doubling_local(ps));
        }
        let h = ps.len() / 2;
        let low = eq_doubling_local(&ps[..h]);
        let high = eq_doubling_local(&ps[h..]);
        let total_pairs = 1usize << (ps.len() - 1);
        let mut pairs: Vec<LiftedPair> = Vec::with_capacity(total_pairs);
        let pairs_addr = pairs.as_mut_ptr() as usize;
        let mask = (1usize << h) - 1;
        let (low, high) = (&low, &high);
        let pieces = crate::par::threads().max(1) * 2;
        let per = total_pairs.div_ceil(pieces);
        crate::par::pool().run(pieces, |c| {
            let start = c * per;
            let end = (start + per).min(total_pairs);
            if start >= end { return; }
            unsafe {
                let out = (pairs_addr as *mut LiftedPair).add(start);
                for idx in 0..(end - start) {
                    let i = start + idx;
                    let b0 = 2 * i;
                    let hi = *high.get_unchecked(b0 >> h);
                    let e0 = (*low.get_unchecked(b0 & mask) * hi).0;
                    let e1 = (*low.get_unchecked((b0 + 1) & mask) * hi).0;
                    out.add(idx).write(LiftedPair([
                        [e0[0], e1[0]],
                        [e0[1], e1[1]],
                        [e0[0] ^ e0[1], e1[0] ^ e1[1]],
                        [e0[0] ^ e0[2], e1[0] ^ e1[2]],
                        [e0[1] ^ e0[2], e1[1] ^ e1[2]],
                    ]));
                }
            }
        });
        unsafe { pairs.set_len(total_pairs); }
        Self { pairs, tail: None }
    }
}

#[inline(never)]
pub(super) fn dot_lifted2_pre(eq: &LiftedEq, b0: &[B128], b1: &[B128]) -> [F162; 2] {
    let pairs = eq.pairs.len();
    debug_assert_eq!(b0.len(), 2 * pairs + usize::from(eq.tail.is_some()));
    debug_assert_eq!(b1.len(), b0.len());
    unsafe {
        let mut acc0 = [vdupq_n_u64(0); 5];
        let mut acc1 = [vdupq_n_u64(0); 5];
        let mut ep = eq.pairs.as_ptr() as *const u64;
        let mut p0 = b0.as_ptr() as *const u64;
        let mut p1 = b1.as_ptr() as *const u64;
        for _ in 0..pairs {
            let ka: [uint64x2_t; 5] = core::array::from_fn(|k| vld1q_u64(ep.add(2 * k)));
            ep = ep.add(10);
            let bb = vld2q_u64(p0);
            p0 = p0.add(4);
            let kb = [bb.0, bb.1, x2(bb.0, bb.1), bb.0, bb.1];
            let cc = vld2q_u64(p1);
            p1 = p1.add(4);
            let kc = [cc.0, cc.1, x2(cc.0, cc.1), cc.0, cc.1];
            for k in 0..5 {
                acc0[k] = x2(acc0[k], pmul_lo(ka[k], kb[k]));
                acc0[k] = x2(acc0[k], pmul_hi(ka[k], kb[k]));
                acc1[k] = x2(acc1[k], pmul_lo(ka[k], kc[k]));
                acc1[k] = x2(acc1[k], pmul_hi(ka[k], kc[k]));
            }
        }
        let finish = |a: [uint64x2_t; 5]| {
            reduce(assemble([to_u128(a[0]), to_u128(a[1]), 0, to_u128(a[2]), to_u128(a[3]), to_u128(a[4])]))
        };
        let mut out0 = finish(acc0);
        let mut out1 = finish(acc1);
        if let Some(t) = eq.tail {
            out0 += t * F162::from_b128(b0[2 * pairs]);
            out1 += t * F162::from_b128(b1[2 * pairs]);
        }
        [out0, out1]
    }
}

#[inline(never)]
pub(super) fn dot_lifted4_pre(eq: &LiftedEq, b: [&[B128]; 4]) -> [F162; 4] {
    let pairs = eq.pairs.len();
    debug_assert!(b.iter().all(|c| c.len() == 2 * pairs + usize::from(eq.tail.is_some())));
    unsafe {
        let mut acc = [[vdupq_n_u64(0); 5]; 4];
        let mut ep = eq.pairs.as_ptr() as *const u64;
        let mut ps: [*const u64; 4] = b.map(|c| c.as_ptr() as *const u64);
        for _ in 0..pairs {
            let ka: [uint64x2_t; 5] = core::array::from_fn(|k| whole(vld1q_u64(ep.add(2 * k))));
            ep = ep.add(10);
            for c in 0..4 {
                let bb = vld2q_u64(ps[c]);
                ps[c] = ps[c].add(4);
                let kb = [bb.0, bb.1, x2(bb.0, bb.1), bb.0, bb.1];
                for k in 0..5 {
                    acc[c][k] = x2(acc[c][k], pmul_lo(ka[k], kb[k]));
                    acc[c][k] = x2(acc[c][k], pmul_hi(ka[k], kb[k]));
                }
            }
        }
        core::array::from_fn(|c| {
            let a = acc[c];
            let mut out = reduce(assemble([to_u128(a[0]), to_u128(a[1]), 0, to_u128(a[2]), to_u128(a[3]), to_u128(a[4])]));
            if let Some(t) = eq.tail {
                out += t * F162::from_b128(b[c][2 * pairs]);
            }
            out
        })
    }
}

pub(super) fn dot_lifted4(a: &[F162], b: [&[B128]; 4]) -> [F162; 4] {
    assert!(b.iter().all(|c| c.len() == a.len()));
    unsafe {
        let mut acc = [[vdupq_n_u64(0); 6]; 4];
        let pairs = a.len() / 2;
        for i in 0..pairs {
            let aa = vld3q_u64(a.as_ptr().add(2 * i) as *const u64);
            let ka = [aa.0, aa.1, vdupq_n_u64(0), x2(aa.0, aa.1), x2(aa.0, aa.2), x2(aa.1, aa.2)];
            for c in 0..4 {
                let bb = vld2q_u64(b[c].as_ptr().add(2 * i) as *const u64);
                let kb = [bb.0, bb.1, vdupq_n_u64(0), x2(bb.0, bb.1), bb.0, bb.1];
                for k in [0usize, 1, 3, 4, 5] {
                    acc[c][k] = x2(acc[c][k], pmul_lo(ka[k], kb[k]));
                    acc[c][k] = x2(acc[c][k], pmul_hi(ka[k], kb[k]));
                }
            }
        }
        core::array::from_fn(|c| {
            let mut out = reduce(assemble(acc[c].map(|x| to_u128(x))));
            if pairs * 2 < a.len() {
                out += a[2 * pairs] * F162::from_b128(b[c][2 * pairs]);
            }
            out
        })
    }
}


/// Compute `dst[i] = s0[i] + ratio * s1[i]` in GF(2^128) (`x^128 + x^7 + x^2 + x + 1`) for all
/// 128 bit slots of a prefix-tree node, hoisting `(ratio, ratio * x^64 mod P)` once for the
/// entire node (5 `pmull` + 5 plain vector ALU ops per slot, 2x unrolled, keeping XORs on V2/V3
/// off the V0/V1 `pmull` pipes).
///
/// # Safety
/// The CPU must support PMULL (`aes`).
#[inline(never)]
#[target_feature(enable = "aes")]
pub(super) unsafe fn fold_b128_node(
    s0: &[B128; 128],
    s1: &[B128; 128],
    ratio: B128,
    dst: &mut [B128; 128],
) {
    let zero = whole(vdupq_n_u64(0));
    let r = whole(vdupq_n_u64(0x87));
    let h = whole(vld1q_u64(&ratio.0 as *const u128 as *const u64));
    // g = ratio * x^64 mod (x^128 + 0x87) = (h0 << 64) ^ pmull(h1, 0x87).
    let g = veorq_u64(vextq_u64::<1>(zero, h), pmul_hi(h, r));
    let v_lo = whole(vtrn1q_u64(h, g));
    let v_hi = whole(vtrn2q_u64(h, g));
    let p0 = s0.as_ptr() as *const u64;
    let p1 = s1.as_ptr() as *const u64;
    let out = dst.as_mut_ptr() as *mut u64;
    macro_rules! mul_add {
        ($a:expr, $b:expr) => {{
            let b = whole($b);
            let q0 = pmul_lo(v_lo, b);
            let q1 = pmul_hi(v_lo, b);
            let m0 = pmul_lo(v_hi, b);
            let m1 = pmul_hi(v_hi, b);
            let mid = veorq_u64(m0, m1);
            let red = pmul_hi(mid, r);
            let shift_mid = vextq_u64::<1>(zero, mid);
            // Plain EORs keep V0/V1 dedicated to the 5 PMULLs while V2/V3 absorb the XOR tree.
            let t0 = vreinterpretq_u64_u8(eor_plain(vreinterpretq_u8_u64($a), vreinterpretq_u8_u64(q0)));
            let t1 = vreinterpretq_u64_u8(eor_plain(vreinterpretq_u8_u64(q1), vreinterpretq_u8_u64(red)));
            let t2 = vreinterpretq_u64_u8(eor_plain(vreinterpretq_u8_u64(t0), vreinterpretq_u8_u64(t1)));
            vreinterpretq_u64_u8(eor_plain(vreinterpretq_u8_u64(t2), vreinterpretq_u8_u64(shift_mid)))
        }};
    }
    for i in (0..128).step_by(2) {
        let a0 = vld1q_u64(p0.add(2 * i));
        let a1 = vld1q_u64(p0.add(2 * i + 2));
        let b0 = vld1q_u64(p1.add(2 * i));
        let b1 = vld1q_u64(p1.add(2 * i + 2));
        vst1q_u64(out.add(2 * i), mul_add!(a0, b0));
        vst1q_u64(out.add(2 * i + 2), mul_add!(a1, b1));
    }
}

/// Two 64 x 64 bit transposes at once, one per lane: afterwards bit `j` of lane `h` of `x[b]` is
/// bit `b` of lane `h` of the input `x[j]` (two register-blocked 8-row passes covering stages
/// 32/16/8 and 4/2/1, cutting memory traffic 3x with zero register spills).
#[inline(never)]
unsafe fn transpose64x2(x: &mut [uint64x2_t; 64]) {
    macro_rules! swap {
        ($a:expr, $b:expr, $s:literal, $m:expr) => {{
            let t = vandq_u64(veorq_u64(vshrq_n_u64::<$s>($a), $b), $m);
            $b = veorq_u64($b, t);
            $a = veorq_u64($a, vshlq_n_u64::<$s>(t));
        }};
    }
    let m32 = vdupq_n_u64(0x0000_0000_FFFF_FFFF);
    let m16 = vdupq_n_u64(0x0000_FFFF_0000_FFFF);
    let m8 = vdupq_n_u64(0x00FF_00FF_00FF_00FF);
    for i in 0..8 {
        let (mut r0, mut r1, mut r2, mut r3, mut r4, mut r5, mut r6, mut r7) = (
            x[i], x[i + 8], x[i + 16], x[i + 24], x[i + 32], x[i + 40], x[i + 48], x[i + 56],
        );
        swap!(r0, r4, 32, m32); swap!(r1, r5, 32, m32); swap!(r2, r6, 32, m32); swap!(r3, r7, 32, m32);
        swap!(r0, r2, 16, m16); swap!(r1, r3, 16, m16); swap!(r4, r6, 16, m16); swap!(r5, r7, 16, m16);
        swap!(r0, r1, 8, m8);   swap!(r2, r3, 8, m8);   swap!(r4, r5, 8, m8);   swap!(r6, r7, 8, m8);
        x[i] = r0; x[i + 8] = r1; x[i + 16] = r2; x[i + 24] = r3;
        x[i + 32] = r4; x[i + 40] = r5; x[i + 48] = r6; x[i + 56] = r7;
    }
    let m4 = vdupq_n_u64(0x0F0F_0F0F_0F0F_0F0F);
    let m2 = vdupq_n_u64(0x3333_3333_3333_3333);
    let m1 = vdupq_n_u64(0x5555_5555_5555_5555);
    for blk in (0..64).step_by(8) {
        let (mut r0, mut r1, mut r2, mut r3, mut r4, mut r5, mut r6, mut r7) = (
            x[blk], x[blk + 1], x[blk + 2], x[blk + 3], x[blk + 4], x[blk + 5], x[blk + 6], x[blk + 7],
        );
        swap!(r0, r4, 4, m4); swap!(r1, r5, 4, m4); swap!(r2, r6, 4, m4); swap!(r3, r7, 4, m4);
        swap!(r0, r2, 2, m2); swap!(r1, r3, 2, m2); swap!(r4, r6, 2, m2); swap!(r5, r7, 2, m2);
        swap!(r0, r1, 1, m1); swap!(r2, r3, 1, m1); swap!(r4, r5, 1, m1); swap!(r6, r7, 1, m1);
        x[blk] = r0; x[blk + 1] = r1; x[blk + 2] = r2; x[blk + 3] = r3;
        x[blk + 4] = r4; x[blk + 5] = r5; x[blk + 6] = r6; x[blk + 7] = r7;
    }
}

/// The 128 x 128 bit transpose written directly into `out`: bit `j` of `out[b]` is bit `b` of
/// `rows[j]`. Zips directly into `out[0..64]` and `out[64..128]` and transposes in place with
/// zero intermediate buffer, zero `memset`, and zero by-value `memcpy`.
pub(super) unsafe fn transpose128_into<'a>(
    rows: &[B128; 128],
    out: &'a mut core::mem::MaybeUninit<[B128; 128]>,
) -> &'a [B128; 128] {
    const { assert!(core::mem::size_of::<B128>() == 16 && core::mem::align_of::<B128>() == 16); }
    let r = rows.as_ptr() as *const u64;
    let dst = out.as_mut_ptr() as *mut uint64x2_t;
    for j in 0..64 {
        let a = vld1q_u64(r.add(2 * j));
        let c = vld1q_u64(r.add(2 * (64 + j)));
        dst.add(j).write(vzip1q_u64(a, c));
        dst.add(64 + j).write(vzip2q_u64(a, c));
    }
    transpose64x2(&mut *(dst as *mut [uint64x2_t; 64]));
    transpose64x2(&mut *(dst.add(64) as *mut [uint64x2_t; 64]));
    out.assume_init_ref()
}

/// [`transpose128_into`] of `a ^ b` directly into `out` without an intermediate XOR buffer,
/// `memset`, or by-value `memcpy`.
pub(super) unsafe fn transpose128_xor_into<'a>(
    a: &[B128; 128],
    b: &[B128; 128],
    out: &'a mut core::mem::MaybeUninit<[B128; 128]>,
) -> &'a [B128; 128] {
    const { assert!(core::mem::size_of::<B128>() == 16 && core::mem::align_of::<B128>() == 16); }
    let pa = a.as_ptr() as *const u64;
    let pb = b.as_ptr() as *const u64;
    let dst = out.as_mut_ptr() as *mut uint64x2_t;
    for j in 0..64 {
        let r0 = veorq_u64(vld1q_u64(pa.add(2 * j)), vld1q_u64(pb.add(2 * j)));
        let r1 = veorq_u64(vld1q_u64(pa.add(2 * (64 + j))), vld1q_u64(pb.add(2 * (64 + j))));
        dst.add(j).write(vzip1q_u64(r0, r1));
        dst.add(64 + j).write(vzip2q_u64(r0, r1));
    }
    transpose64x2(&mut *(dst as *mut [uint64x2_t; 64]));
    transpose64x2(&mut *(dst.add(64) as *mut [uint64x2_t; 64]));
    out.assume_init_ref()
}

#[cfg(test)]
pub(super) unsafe fn transpose128(rows: &[B128; 128]) -> [B128; 128] {
    let mut out = core::mem::MaybeUninit::<[B128; 128]>::uninit();
    *transpose128_into(rows, &mut out)
}

#[inline(always)]
unsafe fn to_u128(x: uint64x2_t) -> u128 {
    vgetq_lane_u64::<0>(x) as u128 | (vgetq_lane_u64::<1>(x) as u128) << 64
}

/// The round message over one range: `[sum a0 p0, sum (a0 + a1)(p0 + p1)]`.
///
/// # Safety
/// The CPU must have PMULL ([`pmull`]).
#[target_feature(enable = "aes")]
pub(super) unsafe fn msg_range(
    a0s: [&[u64]; 3],
    a1s: [&[u64]; 3],
    p0s: [&[u64]; 3],
    p1s: [&[u64]; 3],
) -> [F162; 2] {
    let m = a0s[0].len();
    for w in [a0s, a1s, p0s, p1s] {
        assert!(w.iter().all(|x| x.len() == m));
    }
    let mut acc0 = [vdupq_n_u64(0); 6];
    let mut acci = [vdupq_n_u64(0); 6];
    let pairs = m / 2;
    for i in 0..pairs {
        let j = 2 * i;
        let a0 = load2(a0s, j);
        let a1 = load2(a1s, j);
        let p0 = load2(p0s, j);
        let p1 = load2(p1s, j);
        mac2(&mut acc0, a0, p0);
        let sa = [x2(a0[0], a1[0]), x2(a0[1], a1[1]), x2(a0[2], a1[2])];
        let sp = [x2(p0[0], p1[0]), x2(p0[1], p1[1]), x2(p0[2], p1[2])];
        mac2(&mut acci, sa, sp);
    }
    let mut e0 = reduce(assemble(acc0.map(|x| to_u128(x))));
    let mut einf = reduce(assemble(acci.map(|x| to_u128(x))));
    for j in 2 * pairs..m {
        let get = |w: [&[u64]; 3]| F162([w[0][j], w[1][j], w[2][j]]);
        let (a0, a1, p0, p1) = (get(a0s), get(a1s), get(p0s), get(p1s));
        e0 += a0 * p0;
        einf += (a0 + a1) * (p0 + p1);
    }
    [e0, einf]
}

#[inline(always)]
unsafe fn fold2(x0: [uint64x2_t; 3], x1: [uint64x2_t; 3], rk: [uint64x2_t; 6]) -> [uint64x2_t; 3] {
    let m17 = vdupq_n_u64((1 << 17) - 1);
    let m34 = vdupq_n_u64((1 << 34) - 1);
    let d = kara([x2(x0[0], x1[0]), x2(x0[1], x1[1]), x2(x0[2], x1[2])]);
    // Products of lane 0 and lane 1, then their low and high words gathered across lanes.
    let mut plo = [vdupq_n_u64(0); 6];
    let mut phi = [vdupq_n_u64(0); 6];
    for k in 0..6 {
        let r = whole(rk[k]);
        let (a, b) = (pmul_lo(d[k], r), pmul_hi(d[k], r));
        plo[k] = vzip1q_u64(a, b);
        phi[k] = vzip2q_u64(a, b);
    }
    let [m0l, m1l, m2l, k01l, k02l, k12l] = plo;
    let [m0h, m1h, m2h, k01h, k02h, k12h] = phi;
    let d1l = x3(k01l, m0l, m1l);
    let d1h = x3(k01h, m0h, m1h);
    let d2l = x2(x3(k02l, m0l, m2l), m1l);
    let d2h = x2(x3(k02h, m0h, m2h), m1h);
    let d3l = x3(k12l, m1l, m2l);
    let d3h = x3(k12h, m1h, m2h);
    let p0 = m0l;
    let p1 = x2(m0h, d1l);
    let p2 = x2(d1h, d2l);
    let p3 = x2(d2h, d3l);
    let p4 = x2(d3h, m2l);
    let p5 = m2h;
    let h00 = vsliq_n_u64::<30>(vshrq_n_u64::<34>(p2), p3);
    let h01 = vandq_u64(vshrq_n_u64::<34>(p3), m17);
    let h10 = vsliq_n_u64::<13>(vshrq_n_u64::<51>(p3), p4);
    let h11 = vsliq_n_u64::<13>(vshrq_n_u64::<51>(p4), p5);
    let r0 = x3(p0, h00, h10);
    let r1 = x2(x3(p1, h01, h11), vshlq_n_u64::<17>(h00));
    let r2 = x3(
        vandq_u64(p2, m34),
        vshlq_n_u64::<17>(h01),
        vshrq_n_u64::<47>(h00),
    );
    [x2(x0[0], r0), x2(x0[1], r1), x2(x0[2], r2)]
}

/// `lo[j] <- lo[j] + r (lo[j] + hi[j])` over one share.
///
/// # Safety
/// The CPU must have PMULL ([`pmull`]).
#[target_feature(enable = "aes")]
pub(super) unsafe fn fold_share(lo: [&mut [u64]; 3], hi: [&[u64]; 3], r: F162) {
    let m = hi[0].len();
    assert!(lo.iter().all(|x| x.len() == m) && hi.iter().all(|x| x.len() == m));
    let [l0, l1, l2] = lo;
    let rk = kara([
        vdupq_n_u64(r.0[0]),
        vdupq_n_u64(r.0[1]),
        vdupq_n_u64(r.0[2]),
    ]);
    let pairs = m / 2;
    for i in 0..pairs {
        let j = 2 * i;
        let x0 = [
            vld1q_u64(l0.as_ptr().add(j)),
            vld1q_u64(l1.as_ptr().add(j)),
            vld1q_u64(l2.as_ptr().add(j)),
        ];
        let x1 = load2(hi, j);
        let y = fold2(x0, x1, rk);
        vst1q_u64(l0.as_mut_ptr().add(j), y[0]);
        vst1q_u64(l1.as_mut_ptr().add(j), y[1]);
        vst1q_u64(l2.as_mut_ptr().add(j), y[2]);
    }
    for j in 2 * pairs..m {
        let x0 = F162([l0[j], l1[j], l2[j]]);
        let x1 = F162([hi[0][j], hi[1][j], hi[2][j]]);
        let y = x0 + r * (x0 + x1);
        l0[j] = y.0[0];
        l1[j] = y.0[1];
        l2[j] = y.0[2];
    }
}

/// `sum[k] += sum_x tabs[x][pats[x][k]]` for a full pass of [`PASS`] tables, eight entries `k`
/// at a time: one 64-bit load per table brings that table's eight index bytes (instead of one
/// `ldrb` per lookup, which made the loop load-bound on Neoverse V2's three load pipes). The
/// XOR tree uses plain `EOR`s: as `EOR3`s it would bind V0, the only pipe that runs `EOR3` on V2.
#[inline(always)]
unsafe fn lookup_pass(tabs: &[[uint8x16_t; 256]], pats: &[[u8; 128]; PASS], sum: &mut [uint8x16_t; 128]) {
    debug_assert!(tabs.len() >= PASS);
    let t: [*const uint8x16_t; PASS] = core::array::from_fn(|x| tabs.get_unchecked(x).as_ptr());
    let p = pats.as_ptr() as *const u8;
    for kb in (0..128).step_by(8) {
        let idx: [u64; PASS] = core::array::from_fn(|x| u64::from_le((p.add(128 * x + kb) as *const u64).read_unaligned()));
        // Constant byte positions (one `ubfx` per index), unrolled by hand: LLVM keeps a `for` over
        // the eight positions rolled, with a variable shift and a mask per index.
        let s = sum.as_mut_ptr().add(kb);
        lookup_one::<0>(&t, &idx, &mut *s);
        lookup_one::<1>(&t, &idx, &mut *s.add(1));
        lookup_one::<2>(&t, &idx, &mut *s.add(2));
        lookup_one::<3>(&t, &idx, &mut *s.add(3));
        lookup_one::<4>(&t, &idx, &mut *s.add(4));
        lookup_one::<5>(&t, &idx, &mut *s.add(5));
        lookup_one::<6>(&t, &idx, &mut *s.add(6));
        lookup_one::<7>(&t, &idx, &mut *s.add(7));
    }
}

/// One entry of [`lookup_pass`]: byte `KK` of every table's index word.
#[inline(always)]
unsafe fn lookup_one<const KK: u32>(t: &[*const uint8x16_t; PASS], idx: &[u64; PASS], s: &mut uint8x16_t) {
    let v = |x: usize| *t[x].add(((idx[x] >> (8 * KK)) & 0xff) as usize);
    // Two three-input `EOR3`s (one per cycle on Neoverse V2, on one pipe) and four plain `EOR`s
    // instead of eight `EOR`s: fewer instructions in a loop that is issue-bound.
    let a = eor3(v(0), v(1), v(2));
    let b = eor3(v(3), v(4), v(5));
    let c = eor3(v(6), v(7), v(8));
    let w = eor3(eor_plain(a, b), c, v(9));
    *s = eor_plain(*s, w);
}

/// `a ^ b ^ c` as one `EOR3`.
#[inline(always)]
unsafe fn eor3(mut a: uint8x16_t, b: uint8x16_t, c: uint8x16_t) -> uint8x16_t {
    core::arch::asm!(
        "eor3 {a:v}.16b, {a:v}.16b, {b:v}.16b, {c:v}.16b",
        a = inout(vreg) a, b = in(vreg) b, c = in(vreg) c,
        options(pure, nomem, nostack, preserves_flags)
    );
    a
}

/// `a ^ b` as one plain `EOR` that LLVM cannot fuse into `EOR3` (V0-only on Neoverse V2).
#[inline(always)]
unsafe fn eor_plain(mut a: uint8x16_t, b: uint8x16_t) -> uint8x16_t {
    core::arch::asm!(
        "eor {a:v}.16b, {a:v}.16b, {b:v}.16b",
        a = inout(vreg) a, b = in(vreg) b,
        options(pure, nomem, nostack, preserves_flags)
    );
    a
}

/// `prfm pldl2keep` on every 64-byte line of `[p, p + bytes)` (a hint: no fault, no effect on results).
#[inline(always)]
unsafe fn prefetch_l2(p: *const u8, bytes: usize) {
    for off in (0..bytes).step_by(64) {
        core::arch::asm!("prfm pldl2keep, [{p}]", p = in(reg) p.wrapping_add(off), options(nostack, preserves_flags, readonly));
    }
}

#[cfg(test)]
pub(super) fn partial_evals_sets(words: &[B128], eq: &[B128], start: usize, end: usize) -> Vec<Vec<B128>> {
    partial_evals_sets_tiled(words, eq.len(), start, end, |base, tile| {
        tile.copy_from_slice(&eq[base..base + tile.len()]);
    })
}

/// The first 64-byte boundary at or after `p` (the buffers carry one spare 64-byte line).
fn align64(p: *mut [uint8x16_t; 4]) -> *mut [uint8x16_t; 4] {
    p.wrapping_byte_add((64 - (p as usize & 63)) & 63)
}

#[cfg(target_os = "linux")]
core::arch::global_asm!(include_str!("partials_blocks.S"));
#[cfg(target_os = "linux")]
extern "C" {
    /// `partials_blocks.c`: for every block, the L2 prefetch two blocks ahead, the eight byte
    /// pattern tables of its 64 rows and the 128 x 8 lookups into its sums.
    fn labinius_partials_blocks_v1(tabs: *const uint8x16_t, words: *const u8, stride: usize, base: usize,
        end: usize, blocks: usize, sums: *mut uint8x16_t);
}

pub(super) fn partial_evals_sets_tiled(
    words: &[B128], stride: usize, start: usize, end: usize,
    fill: impl FnMut(usize, &mut [B128]),
) -> Vec<Vec<B128>> {
    assert!(start <= end && start % GROUP == 0);
    let mut at = start;
    let sums = partial_evals_sums(words, stride, end, || {
        let base = at;
        at += GROUP * PASS;
        (base < end).then_some(base)
    }, fill);
    (0..sums.blocks).map(|g| {
        let mut out = [B128::ZERO; 128];
        reduce_sums_into(core::slice::from_ref(&sums), g, &mut out);
        out.to_vec()
    }).collect()
}

/// One worker's partial sums of every block: `blocks` runs of 128 vectors, in the byte-column
/// order the lookup pass leaves them (vector `q` holds sum `8 (q % 16) + q / 16`).
pub(super) struct Sums {
    buf: Vec<[uint8x16_t; 4]>,
    at: usize,
    blocks: usize,
}

unsafe impl Send for Sums {}
unsafe impl Sync for Sums {}

impl Sums {
    fn block(&self, g: usize) -> *const uint8x16_t {
        (self.buf.as_ptr() as *const uint8x16_t).wrapping_add(self.at + 128 * g)
    }
}

/// Reduce block `g` across `parts` directly into `dst` (in bit order), with zero heap
/// allocations for `parts.len() <= 16` and a balanced 3-level XOR tree on the 8-worker fast path.
pub(super) fn reduce_sums_into(parts: &[Sums], g: usize, dst: &mut [B128; 128]) {
    unsafe {
        let out = dst.as_mut_ptr();
        if parts.len() == 8 {
            let p0 = parts[0].block(g);
            let p1 = parts[1].block(g);
            let p2 = parts[2].block(g);
            let p3 = parts[3].block(g);
            let p4 = parts[4].block(g);
            let p5 = parts[5].block(g);
            let p6 = parts[6].block(g);
            let p7 = parts[7].block(g);
            for q in 0..128 {
                let a = veorq_u8(*p0.add(q), *p1.add(q));
                let b = veorq_u8(*p2.add(q), *p3.add(q));
                let c = veorq_u8(*p4.add(q), *p5.add(q));
                let d = veorq_u8(*p6.add(q), *p7.add(q));
                let x = veorq_u8(veorq_u8(a, b), veorq_u8(c, d));
                vst1q_u8(&mut (*out.add(8 * (q % 16) + q / 16)).0 as *mut u128 as *mut u8, x);
            }
            return;
        }
        if parts.len() == 1 {
            let p0 = parts[0].block(g);
            for q in 0..128 {
                vst1q_u8(&mut (*out.add(8 * (q % 16) + q / 16)).0 as *mut u128 as *mut u8, *p0.add(q));
            }
            return;
        }
        let mut stack = [core::ptr::null::<uint8x16_t>(); 16];
        let heap: Vec<*const uint8x16_t>;
        let ps: &[*const uint8x16_t] = if parts.len() <= stack.len() {
            for (slot, p) in stack.iter_mut().zip(parts) {
                *slot = p.block(g);
            }
            &stack[..parts.len()]
        } else {
            heap = parts.iter().map(|p| p.block(g)).collect();
            &heap
        };
        for q in 0..128 {
            let mut x = vdupq_n_u8(0);
            for &p in ps {
                x = veorq_u8(x, *p.add(q));
            }
            vst1q_u8(&mut (*out.add(8 * (q % 16) + q / 16)).0 as *mut u128 as *mut u8, x);
        }
    }
}

/// The partial sums of the tiles that `next` hands out (the first row of each, a multiple of
/// [`GROUP`]; a tile covers `GROUP * PASS` rows or up to `end`), for every block.
pub(super) fn partial_evals_sums(
    words: &[B128], stride: usize, end: usize,
    mut next: impl FnMut() -> Option<usize>,
    mut fill: impl FnMut(usize, &mut [B128]),
) -> Sums {
    assert_eq!(words.len() % stride, 0);
    assert!(end <= stride && end % GROUP == 0);
    let blocks = words.len() / stride;
    unsafe {
        // Both on 64-byte boundaries (a few tenths of a millisecond per pass on Neoverse V2 against
        // the allocator's 16-byte alignment).
        let mut sums_buf = vec![[vdupq_n_u8(0); 4]; 32 * blocks + 1];
        let sums_at = (align64(sums_buf.as_mut_ptr()) as usize - sums_buf.as_ptr() as usize) / 16;
        let mut tabs_buf = vec![[vdupq_n_u8(0); 4]; 64 * PASS + 1];
        let sums: &mut [[uint8x16_t; 128]] = core::slice::from_raw_parts_mut(align64(sums_buf.as_mut_ptr()) as *mut [uint8x16_t; 128], blocks);
        let tabs: &mut [[uint8x16_t; 256]] = core::slice::from_raw_parts_mut(align64(tabs_buf.as_mut_ptr()) as *mut [uint8x16_t; 256], PASS);
        let mut pats = [[0u8; 128]; PASS];
        let mut tile = [B128::ZERO; GROUP * PASS];
        while let Some(base) = next() {
            debug_assert!(base % GROUP == 0 && base < end);
            let count = ((end - base) / GROUP).min(PASS);
            fill(base, &mut tile[..GROUP * count]);
            for x in 0..count {
                combinations(tile.as_ptr().add(GROUP * x), &mut tabs[x]);
            }
            #[cfg(target_os = "linux")]
            if count == PASS {
                // The same block loop as below (prefetch, patterns, lookup pass), compiled by GCC:
                // its schedule runs this pass about 4% faster on Neoverse V2.
                labinius_partials_blocks_v1(tabs.as_ptr() as *const uint8x16_t, words.as_ptr() as *const u8,
                    stride, base, end, blocks, sums.as_mut_ptr() as *mut uint8x16_t);
                continue;
            }
            for (q, sum) in sums.iter_mut().enumerate() {
                // Block `q + 2`'s current tile into L2 (past the last block, the next tile of block
                // `q + 2 - blocks`). The blocks sit a power of two apart, and on 2 MiB pages each
                // tile offset of every block maps to the same L2 sets: a whole next tile of every
                // block cannot stay in their eight ways until it is used, two blocks ahead can.
                // Measured on the grader in one process (diagnostic 99d228aa): 13.7-13.9 ms per
                // pass against 14.1-15.2 for the next-tile prefetch and 15.6 for none.
                let (ahead, at) = if q + 2 < blocks { (q + 2, base) } else { (q + 2 - blocks, base + GROUP * PASS) };
                if ahead < blocks && ahead != q && at + GROUP * PASS <= end {
                    prefetch_l2(words.as_ptr().wrapping_add(ahead * stride + at) as *const u8, 16 * GROUP * PASS);
                }
                for x in 0..count {
                    patterns(words.as_ptr().add(q * stride + base + GROUP * x), &mut pats[x]);
                }
                if count == PASS {
                    lookup_pass(&tabs, &pats, sum);
                    continue;
                }
                for k in 0..128 {
                    let mut a = sum[k];
                    for x in 0..count {
                        a = veorq_u8(a, tabs[x][pats[x][k] as usize]);
                    }
                    sum[k] = a;
                }
            }
        }
        let _ = sums;
        Sums { buf: sums_buf, at: sums_at, blocks }
    }
}

impl ByteTables {
    #[inline(always)]
    pub(super) fn apply(&self, x: B128) -> F162 {
        unsafe {
            let lo: uint64x2_t;
            let top: u64;
            let w = x.0 as u64;
            let w1 = (x.0 >> 64) as u64;
            // Peeled bytes 0..1 + rolled 2-byte lookup with `add idx, off, w, uxtb`:
            // zero `bfxil`, zero hoisted table-offset spills, 10 X-regs + 3 V-regs total.
            core::arch::asm!(
                "and {i0}, {w}, #0xff",
                "lsr {w}, {w}, #8",
                "mov {off}, #256",
                "ldr {lo:q}, [{lp}, {i0}, lsl #4]",
                "ldr {top}, [{tp}, {i0}, lsl #3]",
                "add {i1}, {off}, {w:w}, uxtb",
                "lsr {w}, {w}, #8",
                "add {off}, {off}, #256",
                "ldr {v1:q}, [{lp}, {i1}, lsl #4]",
                "ldr {t1}, [{tp}, {i1}, lsl #3]",
                "eor {lo:v}.16b, {lo:v}.16b, {v1:v}.16b",
                "eor {top}, {top}, {t1}",
                "2:",
                "add {i0}, {off}, {w:w}, uxtb",
                "lsr {w}, {w}, #8",
                "add {off}, {off}, #256",
                "ldr {v0:q}, [{lp}, {i0}, lsl #4]",
                "ldr {t0}, [{tp}, {i0}, lsl #3]",
                "add {i1}, {off}, {w:w}, uxtb",
                "lsr {w}, {w}, #8",
                "add {off}, {off}, #256",
                "ldr {v1:q}, [{lp}, {i1}, lsl #4]",
                "ldr {t1}, [{tp}, {i1}, lsl #3]",
                "eor3 {lo:v}.16b, {lo:v}.16b, {v0:v}.16b, {v1:v}.16b",
                "eor {top}, {top}, {t0}",
                "eor {top}, {top}, {t1}",
                "cmp {off}, #2048",
                "b.ne 2b",
                "mov {w}, {w1}",
                "3:",
                "add {i0}, {off}, {w:w}, uxtb",
                "lsr {w}, {w}, #8",
                "add {off}, {off}, #256",
                "ldr {v0:q}, [{lp}, {i0}, lsl #4]",
                "ldr {t0}, [{tp}, {i0}, lsl #3]",
                "add {i1}, {off}, {w:w}, uxtb",
                "lsr {w}, {w}, #8",
                "add {off}, {off}, #256",
                "ldr {v1:q}, [{lp}, {i1}, lsl #4]",
                "ldr {t1}, [{tp}, {i1}, lsl #3]",
                "eor3 {lo:v}.16b, {lo:v}.16b, {v0:v}.16b, {v1:v}.16b",
                "eor {top}, {top}, {t0}",
                "eor {top}, {top}, {t1}",
                "cmp {off}, #4096",
                "b.ne 3b",
                lp = in(reg) self.lo.as_ptr(),
                tp = in(reg) self.top.as_ptr(),
                w = inout(reg) w => _,
                w1 = in(reg) w1,
                lo = out(vreg) lo,
                top = out(reg) top,
                off = out(reg) _,
                i0 = out(reg) _,
                i1 = out(reg) _,
                t0 = out(reg) _,
                t1 = out(reg) _,
                v0 = out(vreg) _,
                v1 = out(vreg) _,
                options(readonly, nostack),
            );
            F162([vgetq_lane_u64::<0>(lo), vgetq_lane_u64::<1>(lo), top])
        }
    }
}

/// `v` as a whole register. The PMULLs read one lane each, so LLVM otherwise loads every
/// broadcast weight as its two lanes (`LDR d`, and `ADD` + `LD1R` for lane 1): three
/// instructions per weight where one `LDR q` does.
#[inline(always)]
unsafe fn whole(mut v: uint64x2_t) -> uint64x2_t {
    core::arch::asm!("/* {0:v} */", inout(vreg) v, options(pure, nomem, nostack, preserves_flags));
    v
}

/// `acc[lane] += w * (the word in that lane)` for two rows (`w` with `p`, `v` with `q`), unreduced and
/// schoolbook: limb sums `c0 = w0 p0`, `c1 = w0 p1 + w1 p0`, `c2 = w1 p1 + w2 p0`, `c3 = w2 p1` (B128
/// has two limbs). Six PMULLs per word and row, against Karatsuba's five, but every `EOR3` adds two
/// products: three plain vector ops per word and row instead of five and a half. Plain vector ops
/// are what slow every core down when all eight run them.
#[inline(always)]
unsafe fn mat_step2(acc: &mut [[uint64x2_t; 4]; 2], w: &[uint64x2_t; 3], p: uint64x2x2_t, v: &[uint64x2_t; 3], q: uint64x2x2_t) {
    let a = &mut acc[0];
    a[0] = veor3q_u64(a[0], pmul_lo(w[0], p.0), pmul_lo(v[0], q.0));
    a[1] = veor3q_u64(veor3q_u64(a[1], pmul_lo(w[0], p.1), pmul_lo(w[1], p.0)), pmul_lo(v[0], q.1), pmul_lo(v[1], q.0));
    a[2] = veor3q_u64(veor3q_u64(a[2], pmul_lo(w[1], p.1), pmul_lo(w[2], p.0)), pmul_lo(v[1], q.1), pmul_lo(v[2], q.0));
    a[3] = veor3q_u64(a[3], pmul_lo(w[2], p.1), pmul_lo(v[2], q.1));
    let b = &mut acc[1];
    b[0] = veor3q_u64(b[0], pmul_hi(w[0], p.0), pmul_hi(v[0], q.0));
    b[1] = veor3q_u64(veor3q_u64(b[1], pmul_hi(w[0], p.1), pmul_hi(w[1], p.0)), pmul_hi(v[0], q.1), pmul_hi(v[1], q.0));
    b[2] = veor3q_u64(veor3q_u64(b[2], pmul_hi(w[1], p.1), pmul_hi(w[2], p.0)), pmul_hi(v[1], q.1), pmul_hi(v[2], q.0));
    b[3] = veor3q_u64(b[3], pmul_hi(w[2], p.1), pmul_hi(v[2], q.1));
}

/// [`mat_step2`] for one row.
#[inline(always)]
unsafe fn mat_step1(acc: &mut [[uint64x2_t; 4]; 2], w: &[uint64x2_t; 3], p: uint64x2x2_t) {
    let a = &mut acc[0];
    a[0] = veorq_u64(a[0], pmul_lo(w[0], p.0));
    a[1] = veor3q_u64(a[1], pmul_lo(w[0], p.1), pmul_lo(w[1], p.0));
    a[2] = veor3q_u64(a[2], pmul_lo(w[1], p.1), pmul_lo(w[2], p.0));
    a[3] = veorq_u64(a[3], pmul_lo(w[2], p.1));
    let b = &mut acc[1];
    b[0] = veorq_u64(b[0], pmul_hi(w[0], p.0));
    b[1] = veor3q_u64(b[1], pmul_hi(w[0], p.1), pmul_hi(w[1], p.0));
    b[2] = veor3q_u64(b[2], pmul_hi(w[1], p.1), pmul_hi(w[2], p.0));
    b[3] = veorq_u64(b[3], pmul_hi(w[2], p.1));
}

/// The limbs `p0..p5` of a schoolbook accumulator `c0 .. c3` (64-bit steps).
#[inline(always)]
fn assemble_sb(c: [u128; 4]) -> [u64; 6] {
    let lo = |x: u128| x as u64;
    let hi = |x: u128| (x >> 64) as u64;
    [lo(c[0]), hi(c[0]) ^ lo(c[1]), hi(c[1]) ^ lo(c[2]), hi(c[2]) ^ lo(c[3]), hi(c[3]), 0]
}

/// Rows per group: the group's partial sums of a chunk stay in `scratch` between groups.
const MAT_GROUP: usize = 32;
/// L2 prefetch distance, in 64-byte lines along each row of the group.
const MAT_AHEAD: usize = 6;

#[inline(always)]
unsafe fn mat_step2_ldp_all12(a: &mut [uint64x2_t; 4], w: &[uint64x2_t; 3], x: uint64x2_t, v: &[uint64x2_t; 3], y: uint64x2_t) {
    a[0] = veor3q_u64(a[0], pmul_lo(w[0], x), pmul_lo(v[0], y));
    a[1] = veor3q_u64(veor3q_u64(a[1], pmul_hi(w[0], x), pmul_lo(w[1], x)), pmul_hi(v[0], y), pmul_lo(v[1], y));
    a[2] = veor3q_u64(veor3q_u64(a[2], pmul_hi(w[1], x), pmul_lo(w[2], x)), pmul_hi(v[1], y), pmul_lo(v[2], y));
    a[3] = veor3q_u64(a[3], pmul_hi(w[2], x), pmul_hi(v[2], y));
}

#[target_feature(enable = "aes,sha3")]
unsafe fn materialize_prefix_chunk(
    words: &[B128],
    wk: &[[uint64x2_t; 3]],
    scratch: &mut [[[uint64x2_t; 4]; 2]],
    start: usize,
    out: [&mut [u64]; 3],
) {
    let stride = words.len() / wk.len();
    let row_u64 = 2 * stride;
    let [o0, o1, o2] = out;
    let len = o0.len();
    assert!(o1.len() == len && o2.len() == len && start + len <= stride && len % 2 == 0);
    let max_pairs = scratch.len();
    let z = vdupq_n_u64(0);
    for first in (0..len).step_by(2 * max_pairs) {
        let pairs = ((len - first) / 2).min(max_pairs);
        for (group, ws) in wk.chunks(MAT_GROUP).enumerate() {
            for g in 0..ws.len() {
                let row = words.as_ptr().add((MAT_GROUP * group + g) * stride + start + first) as *const u8;
                prefetch_l2(row, 64 * MAT_AHEAD.min(pairs.div_ceil(2)));
            }
            let mut i = 0;
            while i + 2 <= pairs {
                let mut a = if group == 0 { [[z; 4]; 2] } else { scratch[i] };
                let mut b = if group == 0 { [[z; 4]; 2] } else { scratch[i + 1] };
                let mut row = words.as_ptr().add(MAT_GROUP * group * stride + start + first + 2 * i) as *const u64;
                let do_pf = i + 2 * MAT_AHEAD + 2 <= pairs;
                macro_rules! two_rows_ldp {
                    ($g:expr) => {{
                        let g = $g;
                        let w: [uint64x2_t; 3] = core::array::from_fn(|j| whole(*ws.get_unchecked(g).get_unchecked(j)));
                        let v: [uint64x2_t; 3] = core::array::from_fn(|j| whole(*ws.get_unchecked(g + 1).get_unchecked(j)));
                        let next = row.add(row_u64);
                        if do_pf {
                            core::arch::asm!("prfm pldl2keep, [{p}]", p = in(reg) (row as *const u8).wrapping_add(64 * MAT_AHEAD), options(nostack, preserves_flags, readonly));
                            core::arch::asm!("prfm pldl2keep, [{p}]", p = in(reg) (next as *const u8).wrapping_add(64 * MAT_AHEAD), options(nostack, preserves_flags, readonly));
                        }
                        let x0 = whole(vld1q_u64(row));
                        let x1 = whole(vld1q_u64(row.add(2)));
                        let y0 = whole(vld1q_u64(next));
                        let y1 = whole(vld1q_u64(next.add(2)));
                        mat_step2_ldp_all12(&mut a[0], &w, x0, &v, y0);
                        mat_step2_ldp_all12(&mut a[1], &w, x1, &v, y1);
                        let x2 = whole(vld1q_u64(row.add(4)));
                        let x3 = whole(vld1q_u64(row.add(6)));
                        let y2 = whole(vld1q_u64(next.add(4)));
                        let y3 = whole(vld1q_u64(next.add(6)));
                        mat_step2_ldp_all12(&mut b[0], &w, x2, &v, y2);
                        mat_step2_ldp_all12(&mut b[1], &w, x3, &v, y3);
                        row = next.add(row_u64);
                    }};
                }
                if ws.len() == MAT_GROUP {
                    for g in (0..MAT_GROUP).step_by(2) { two_rows_ldp!(g); }
                } else {
                    let even = ws.len() & !1;
                    for g in (0..even).step_by(2) { two_rows_ldp!(g); }
                    if even < ws.len() {
                        mat_step1(&mut a, &ws[even], vld2q_u64(row));
                        mat_step1(&mut b, &ws[even], vld2q_u64(row.add(4)));
                    }
                }
                scratch[i] = a;
                scratch[i + 1] = b;
                i += 2;
            }
            if i < pairs {
                let mut acc = if group == 0 { [[z; 4]; 2] } else { scratch[i] };
                for (g, w) in ws.iter().enumerate() {
                    let q = MAT_GROUP * group + g;
                    mat_step1(&mut acc, w, vld2q_u64(words.as_ptr().add(q * stride + start + first + 2 * i) as *const u64));
                }
                scratch[i] = acc;
            }
        }
        for (i, acc) in scratch[..pairs].iter().enumerate() {
            let a = reduce(assemble_sb(acc[0].map(|v| to_u128(v))));
            let b = reduce(assemble_sb(acc[1].map(|v| to_u128(v))));
            let j = first + 2 * i;
            for (dst, k) in [(&mut *o0, 0), (&mut *o1, 1), (&mut *o2, 2)] {
                *dst.get_unchecked_mut(j) = a.0[k];
                *dst.get_unchecked_mut(j + 1) = b.0[k];
            }
        }
    }
}

#[target_feature(enable = "aes,sha3")]
pub(super) unsafe fn materialize_prefix(words: &[B128], weights: &[F162], start: usize, out: [&mut [u64]; 3]) {
    let wk: Vec<[uint64x2_t; 3]> = weights.iter().map(|w| w.0.map(|x| vdupq_n_u64(x))).collect();
    const PAIRS: usize = 128;
    let z = vdupq_n_u64(0);
    let mut scratch = vec![[[z; 4]; 2]; PAIRS];
    materialize_prefix_chunk(words, &wk, &mut scratch, start, out);
}

/// Fused prefix materialization + first dense round equality expansion and message accumulation.
/// Materializes `p0[base..base+count]` and `p1[base..base+count]` in L1D-hot 256-element tiles
/// (12 KiB total across all 3 planes for both halves), then immediately expands `e0`/`e1` and
/// accumulates the round message before moving to the next tile.
#[target_feature(enable = "aes,sha3")]
pub(super) unsafe fn materialize_and_dense_eq_message(
    words: &[B128],
    weights: &[F162],
    paired: &PairedByteTables,
    half: usize,
    start: usize,
    end: usize,
    p0_base: [*mut u64; 3],
    p1_base: [*mut u64; 3],
    e0_base: [*mut u64; 3],
    e1_base: [*mut u64; 3],
    fill_eq: impl Fn(usize, &mut [B128]),
) -> [F162; 2] {
    let wk: Vec<[uint64x2_t; 3]> = weights.iter().map(|w| w.0.map(|x| vdupq_n_u64(x))).collect();
    const PAIRS: usize = 128;
    const TILE: usize = 2 * PAIRS;
    let z = vdupq_n_u64(0);
    let mut scratch = vec![[[z; 4]; 2]; PAIRS];
    let mut eq = [B128::ZERO; TILE];
    let mut out = [F162::ZERO; 2];
    for base in (start..end).step_by(TILE) {
        let count = (end - base).min(TILE);
        materialize_prefix_chunk(
            words,
            &wk,
            &mut scratch,
            base,
            core::array::from_fn(|k| core::slice::from_raw_parts_mut(p0_base[k].add(base), count)),
        );
        materialize_prefix_chunk(
            words,
            &wk,
            &mut scratch,
            half + base,
            core::array::from_fn(|k| core::slice::from_raw_parts_mut(p1_base[k].add(base), count)),
        );
        fill_eq(base, &mut eq[..count]);
        let m = dense_eq_and_message(
            &eq[..count],
            core::array::from_fn(|k| core::slice::from_raw_parts(p0_base[k].add(base) as *const u64, count)),
            core::array::from_fn(|k| core::slice::from_raw_parts(p1_base[k].add(base) as *const u64, count)),
            core::array::from_fn(|k| e0_base[k].add(base)),
            core::array::from_fn(|k| e1_base[k].add(base)),
            paired,
        );
        out[0] += m[0];
        out[1] += m[1];
    }
    out
}


const SWITCH_TILE: usize = 64;

/// Evaluate `(l(x), lp(x))` for one `B128`, computing each byte offset `256 * b + byte` ONCE
/// via `add idx, off, w, uxtb` and indexing both `l` and `lp` (peeled bytes 0..1, zero `bfxil`,
/// zero register spills).
#[inline(always)]
unsafe fn apply_pair_one(x: B128, l: &ByteTables, lp: &ByteTables) -> (uint64x2_t, u64, uint64x2_t, u64) {
    let alo: uint64x2_t;
    let dlo: uint64x2_t;
    let atop: u64;
    let dtop: u64;
    let w = x.0 as u64;
    let w1 = (x.0 >> 64) as u64;
    core::arch::asm!(
        "and {i0}, {w}, #0xff",
        "lsr {w}, {w}, #8",
        "mov {off}, #256",
        "ldr {alo:q}, [{ll}, {i0}, lsl #4]",
        "ldr {dlo:q}, [{pl}, {i0}, lsl #4]",
        "ldr {atop}, [{lt}, {i0}, lsl #3]",
        "ldr {dtop}, [{pt}, {i0}, lsl #3]",
        "add {i1}, {off}, {w:w}, uxtb",
        "lsr {w}, {w}, #8",
        "add {off}, {off}, #256",
        "ldr {va1:q}, [{ll}, {i1}, lsl #4]",
        "ldr {vd1:q}, [{pl}, {i1}, lsl #4]",
        "ldr {t1}, [{lt}, {i1}, lsl #3]",
        "ldr {t3}, [{pt}, {i1}, lsl #3]",
        "eor {alo:v}.16b, {alo:v}.16b, {va1:v}.16b",
        "eor {dlo:v}.16b, {dlo:v}.16b, {vd1:v}.16b",
        "eor {atop}, {atop}, {t1}",
        "eor {dtop}, {dtop}, {t3}",
        "2:",
        "add {i0}, {off}, {w:w}, uxtb",
        "lsr {w}, {w}, #8",
        "add {off}, {off}, #256",
        "ldr {va0:q}, [{ll}, {i0}, lsl #4]",
        "ldr {vd0:q}, [{pl}, {i0}, lsl #4]",
        "ldr {t0}, [{lt}, {i0}, lsl #3]",
        "ldr {t2}, [{pt}, {i0}, lsl #3]",
        "add {i1}, {off}, {w:w}, uxtb",
        "lsr {w}, {w}, #8",
        "add {off}, {off}, #256",
        "ldr {va1:q}, [{ll}, {i1}, lsl #4]",
        "ldr {vd1:q}, [{pl}, {i1}, lsl #4]",
        "ldr {t1}, [{lt}, {i1}, lsl #3]",
        "ldr {t3}, [{pt}, {i1}, lsl #3]",
        "eor3 {alo:v}.16b, {alo:v}.16b, {va0:v}.16b, {va1:v}.16b",
        "eor3 {dlo:v}.16b, {dlo:v}.16b, {vd0:v}.16b, {vd1:v}.16b",
        "eor {atop}, {atop}, {t0}",
        "eor {dtop}, {dtop}, {t2}",
        "eor {atop}, {atop}, {t1}",
        "eor {dtop}, {dtop}, {t3}",
        "cmp {off}, #2048",
        "b.ne 2b",
        "mov {w}, {w1}",
        "3:",
        "add {i0}, {off}, {w:w}, uxtb",
        "lsr {w}, {w}, #8",
        "add {off}, {off}, #256",
        "ldr {va0:q}, [{ll}, {i0}, lsl #4]",
        "ldr {vd0:q}, [{pl}, {i0}, lsl #4]",
        "ldr {t0}, [{lt}, {i0}, lsl #3]",
        "ldr {t2}, [{pt}, {i0}, lsl #3]",
        "add {i1}, {off}, {w:w}, uxtb",
        "lsr {w}, {w}, #8",
        "add {off}, {off}, #256",
        "ldr {va1:q}, [{ll}, {i1}, lsl #4]",
        "ldr {vd1:q}, [{pl}, {i1}, lsl #4]",
        "ldr {t1}, [{lt}, {i1}, lsl #3]",
        "ldr {t3}, [{pt}, {i1}, lsl #3]",
        "eor3 {alo:v}.16b, {alo:v}.16b, {va0:v}.16b, {va1:v}.16b",
        "eor3 {dlo:v}.16b, {dlo:v}.16b, {vd0:v}.16b, {vd1:v}.16b",
        "eor {atop}, {atop}, {t0}",
        "eor {dtop}, {dtop}, {t2}",
        "eor {atop}, {atop}, {t1}",
        "eor {dtop}, {dtop}, {t3}",
        "add {i0}, {off}, {w:w}, uxtb",
        "lsr {w}, {w}, #8",
        "add {off}, {off}, #256",
        "ldr {va0:q}, [{ll}, {i0}, lsl #4]",
        "ldr {vd0:q}, [{pl}, {i0}, lsl #4]",
        "ldr {t0}, [{lt}, {i0}, lsl #3]",
        "ldr {t2}, [{pt}, {i0}, lsl #3]",
        "add {i1}, {off}, {w:w}, uxtb",
        "lsr {w}, {w}, #8",
        "add {off}, {off}, #256",
        "ldr {va1:q}, [{ll}, {i1}, lsl #4]",
        "ldr {vd1:q}, [{pl}, {i1}, lsl #4]",
        "ldr {t1}, [{lt}, {i1}, lsl #3]",
        "ldr {t3}, [{pt}, {i1}, lsl #3]",
        "eor3 {alo:v}.16b, {alo:v}.16b, {va0:v}.16b, {va1:v}.16b",
        "eor3 {dlo:v}.16b, {dlo:v}.16b, {vd0:v}.16b, {vd1:v}.16b",
        "eor {atop}, {atop}, {t0}",
        "eor {dtop}, {dtop}, {t2}",
        "eor {atop}, {atop}, {t1}",
        "eor {dtop}, {dtop}, {t3}",
        "cmp {off}, #4096",
        "b.ne 3b",
        ll = in(reg) l.lo.as_ptr(),
        lt = in(reg) l.top.as_ptr(),
        pl = in(reg) lp.lo.as_ptr(),
        pt = in(reg) lp.top.as_ptr(),
        w = inout(reg) w => _,
        w1 = in(reg) w1,
        alo = out(vreg) alo,
        dlo = out(vreg) dlo,
        atop = out(reg) atop,
        dtop = out(reg) dtop,
        off = out(reg) _,
        i0 = out(reg) _,
        i1 = out(reg) _,
        t0 = out(reg) _,
        t1 = out(reg) _,
        t2 = out(reg) _,
        t3 = out(reg) _,
        va0 = out(vreg) _,
        va1 = out(vreg) _,
        vd0 = out(vreg) _,
        vd1 = out(vreg) _,
        options(readonly, nostack),
    );
    (alo, atop, dlo, dtop)
}

/// Zero-spill paired `ByteTables` pass over `count` entries: writes word-sliced `a = l(eq)` and
/// `d = lp(eq)` (or `l(eq) ^ lp(eq)` when `SUM_HI`), transposing pairs directly in NEON via
/// `trn1`/`trn2` (zero X<->V transfers, zero spills, zero bounds checks).
#[inline(never)]
unsafe fn apply_pair_tile<const SUM_HI: bool>(
    eq: *const B128,
    count: usize,
    l: &ByteTables,
    lp: &ByteTables,
    a: [*mut u64; 3],
    d: [*mut u64; 3],
) {
    let even = count & !1;
    let mut j = 0usize;
    while j < even {
        let (a0, at0, mut d0, mut dt0) = apply_pair_one(*eq.add(j), l, lp);
        let (a1, at1, mut d1, mut dt1) = apply_pair_one(*eq.add(j + 1), l, lp);
        if SUM_HI {
            d0 = veorq_u64(d0, a0);
            d1 = veorq_u64(d1, a1);
            dt0 ^= at0;
            dt1 ^= at1;
        }
        vst1q_u64(a[0].add(j), vtrn1q_u64(a0, a1));
        vst1q_u64(a[1].add(j), vtrn2q_u64(a0, a1));
        *a[2].add(j) = at0;
        *a[2].add(j + 1) = at1;
        vst1q_u64(d[0].add(j), vtrn1q_u64(d0, d1));
        vst1q_u64(d[1].add(j), vtrn2q_u64(d0, d1));
        *d[2].add(j) = dt0;
        *d[2].add(j + 1) = dt1;
        j += 2;
    }
    if even < count {
        let (a0, at0, mut d0, mut dt0) = apply_pair_one(*eq.add(even), l, lp);
        if SUM_HI {
            d0 = veorq_u64(d0, a0);
            dt0 ^= at0;
        }
        *a[0].add(even) = vgetq_lane_u64::<0>(a0);
        *a[1].add(even) = vgetq_lane_u64::<1>(a0);
        *a[2].add(even) = at0;
        *d[0].add(even) = vgetq_lane_u64::<0>(d0);
        *d[1].add(even) = vgetq_lane_u64::<1>(d0);
        *d[2].add(even) = dt0;
    }
}

/// Zero-spill in-place fold over `pairs` vector pairs: `q <- q + r (q + h)`.
#[inline(never)]
#[target_feature(enable = "aes")]
unsafe fn fold_tile(q: [*mut u64; 3], h: [*const u64; 3], rk: &[uint64x2_t; 6], pairs: usize) {
    let rk = core::array::from_fn(|k| whole(rk[k]));
    for i in 0..pairs {
        let j = 2 * i;
        let x0 = [vld1q_u64(q[0].add(j)), vld1q_u64(q[1].add(j)), vld1q_u64(q[2].add(j))];
        let x1 = [vld1q_u64(h[0].add(j)), vld1q_u64(h[1].add(j)), vld1q_u64(h[2].add(j))];
        let y = fold2(x0, x1, rk);
        vst1q_u64(q[0].add(j), y[0]);
        vst1q_u64(q[1].add(j), y[1]);
        vst1q_u64(q[2].add(j), y[2]);
    }
}

/// Zero-spill MAC pass over `pairs` vector pairs:
/// - `DIFF_A == false`: `acc0 += a0 * p0`, `acci += a1 * (p0 ^ p1)` (linear rounds)
/// - `DIFF_A == true`:  `acc0 += a0 * p0`, `acci += (a0 ^ a1) * (p0 ^ p1)` (dense rounds)
#[inline(never)]
#[target_feature(enable = "aes")]
unsafe fn mac_tile<const DIFF_A: bool>(
    acc0: &mut [uint64x2_t; 6],
    acci: &mut [uint64x2_t; 6],
    a0p: [*const u64; 3],
    a1p: [*const u64; 3],
    p0p: [*const u64; 3],
    p1p: [*const u64; 3],
    pairs: usize,
) {
    let mut c0 = *acc0;
    let mut ci = *acci;
    for i in 0..pairs {
        let j = 2 * i;
        let a0 = [vld1q_u64(a0p[0].add(j)), vld1q_u64(a0p[1].add(j)), vld1q_u64(a0p[2].add(j))];
        let a1 = [vld1q_u64(a1p[0].add(j)), vld1q_u64(a1p[1].add(j)), vld1q_u64(a1p[2].add(j))];
        let p0 = [vld1q_u64(p0p[0].add(j)), vld1q_u64(p0p[1].add(j)), vld1q_u64(p0p[2].add(j))];
        let p1 = [vld1q_u64(p1p[0].add(j)), vld1q_u64(p1p[1].add(j)), vld1q_u64(p1p[2].add(j))];
        mac2(&mut c0, a0, p0);
        let da = if DIFF_A { [x2(a0[0], a1[0]), x2(a0[1], a1[1]), x2(a0[2], a1[2])] } else { a1 };
        let sp = [x2(p0[0], p1[0]), x2(p0[1], p1[1]), x2(p0[2], p1[2])];
        mac2(&mut ci, da, sp);
    }
    *acc0 = c0;
    *acci = ci;
}

#[target_feature(enable = "aes")]
pub(super) unsafe fn linear_message(eq: &[B128], lo: [&[u64]; 3], hi: [&[u64]; 3], l: &ByteTables, lp: &ByteTables) -> [F162; 2] {
    let n = eq.len();
    assert!(lo.iter().chain(hi.iter()).all(|s| s.len() == n));
    let mut acc0 = [vdupq_n_u64(0); 6];
    let mut acci = acc0;
    let mut abuf = [[0u64; SWITCH_TILE]; 3];
    let mut dbuf = [[0u64; SWITCH_TILE]; 3];
    let even = n & !1;
    let mut off = 0usize;
    while off < even {
        let cnt = (even - off).min(SWITCH_TILE);
        let a_mut = [abuf[0].as_mut_ptr(), abuf[1].as_mut_ptr(), abuf[2].as_mut_ptr()];
        let d_mut = [dbuf[0].as_mut_ptr(), dbuf[1].as_mut_ptr(), dbuf[2].as_mut_ptr()];
        apply_pair_tile::<false>(eq.as_ptr().add(off), cnt, l, lp, a_mut, d_mut);
        let a_ptr = [abuf[0].as_ptr(), abuf[1].as_ptr(), abuf[2].as_ptr()];
        let d_ptr = [dbuf[0].as_ptr(), dbuf[1].as_ptr(), dbuf[2].as_ptr()];
        let p0_ptr = [lo[0].as_ptr().add(off), lo[1].as_ptr().add(off), lo[2].as_ptr().add(off)];
        let p1_ptr = [hi[0].as_ptr().add(off), hi[1].as_ptr().add(off), hi[2].as_ptr().add(off)];
        mac_tile::<false>(&mut acc0, &mut acci, a_ptr, d_ptr, p0_ptr, p1_ptr, cnt / 2);
        off += cnt;
    }
    let mut out = [reduce(assemble(acc0.map(|v| to_u128(v)))), reduce(assemble(acci.map(|v| to_u128(v))))];
    if n % 2 != 0 {
        let j = n - 1;
        let p0 = F162(core::array::from_fn(|k| lo[k][j]));
        let p1 = F162(core::array::from_fn(|k| hi[k][j]));
        out[0] += l.apply(eq[j]) * p0;
        out[1] += lp.apply(eq[j]) * (p0 + p1);
    }
    out
}

#[target_feature(enable = "aes")]
pub(super) unsafe fn fold_linear_message(
    eq: &[B128], q0: [&mut [u64]; 3], q1: [&mut [u64]; 3],
    h0: [&[u64]; 3], h1: [&[u64]; 3], r: F162, l: &ByteTables, lp: &ByteTables,
) -> [F162; 2] {
    let n = eq.len();
    assert!(q0.iter().chain(q1.iter()).all(|s| s.len() == n));
    assert!(h0.iter().chain(h1.iter()).all(|s| s.len() == n));
    let rk = kara(r.0.map(|x| vdupq_n_u64(x)));
    let mut acc0 = [vdupq_n_u64(0); 6];
    let mut acci = acc0;
    let mut abuf = [[0u64; SWITCH_TILE]; 3];
    let mut dbuf = [[0u64; SWITCH_TILE]; 3];
    let even = n & !1;
    let mut off = 0usize;
    while off < even {
        let cnt = (even - off).min(SWITCH_TILE);
        let pairs = cnt / 2;
        let q0_mut = [q0[0].as_mut_ptr().add(off), q0[1].as_mut_ptr().add(off), q0[2].as_mut_ptr().add(off)];
        let q1_mut = [q1[0].as_mut_ptr().add(off), q1[1].as_mut_ptr().add(off), q1[2].as_mut_ptr().add(off)];
        let h0_ptr = [h0[0].as_ptr().add(off), h0[1].as_ptr().add(off), h0[2].as_ptr().add(off)];
        let h1_ptr = [h1[0].as_ptr().add(off), h1[1].as_ptr().add(off), h1[2].as_ptr().add(off)];
        fold_tile(q0_mut, h0_ptr, &rk, pairs);
        fold_tile(q1_mut, h1_ptr, &rk, pairs);
        let a_mut = [abuf[0].as_mut_ptr(), abuf[1].as_mut_ptr(), abuf[2].as_mut_ptr()];
        let d_mut = [dbuf[0].as_mut_ptr(), dbuf[1].as_mut_ptr(), dbuf[2].as_mut_ptr()];
        apply_pair_tile::<false>(eq.as_ptr().add(off), cnt, l, lp, a_mut, d_mut);
        let a_ptr = [abuf[0].as_ptr(), abuf[1].as_ptr(), abuf[2].as_ptr()];
        let d_ptr = [dbuf[0].as_ptr(), dbuf[1].as_ptr(), dbuf[2].as_ptr()];
        let q0_ptr = [q0_mut[0] as *const u64, q0_mut[1] as *const u64, q0_mut[2] as *const u64];
        let q1_ptr = [q1_mut[0] as *const u64, q1_mut[1] as *const u64, q1_mut[2] as *const u64];
        mac_tile::<false>(&mut acc0, &mut acci, a_ptr, d_ptr, q0_ptr, q1_ptr, pairs);
        off += cnt;
    }
    let mut out = [reduce(assemble(acc0.map(|v| to_u128(v)))), reduce(assemble(acci.map(|v| to_u128(v))))];
    if n % 2 != 0 {
        let j = n - 1;
        let get = |q: &[&mut [u64]; 3]| F162(core::array::from_fn(|k| q[k][j]));
        let (a, b) = (get(&q0), get(&q1));
        let p0 = a + r * (a + F162(core::array::from_fn(|k| h0[k][j])));
        let p1 = b + r * (b + F162(core::array::from_fn(|k| h1[k][j])));
        for k in 0..3 { q0[k][j] = p0.0[k]; q1[k][j] = p1.0[k]; }
        out[0] += l.apply(eq[j]) * p0;
        out[1] += lp.apply(eq[j]) * (p0 + p1);
    }
    out
}

/// The dense tail round: both the explicit equality limbs `e` and the witness limbs `p` are folded
/// at `r` over one quarter split (`q0 <- q0 + r (q0 + h0)`, `q1 <- q1 + r (q1 + h1)`), and the next
/// message `[sum e0 p0, sum (e0 + e1)(p0 + p1)]` of the folded halves is accumulated.
///
/// # Safety
/// The CPU must have PMULL ([`pmull`]).
#[target_feature(enable = "aes")]
pub(super) unsafe fn fold_dense_message(
    eq0: [&mut [u64]; 3], eq1: [&mut [u64]; 3], eh0: [&[u64]; 3], eh1: [&[u64]; 3],
    q0: [&mut [u64]; 3], q1: [&mut [u64]; 3], h0: [&[u64]; 3], h1: [&[u64]; 3], r: F162,
) -> [F162; 2] {
    let n = q0[0].len();
    for w in [&eq0, &eq1, &q0, &q1] {
        assert!(w.iter().all(|s| s.len() == n));
    }
    for w in [eh0, eh1, h0, h1] {
        assert!(w.iter().all(|s| s.len() == n));
    }
    let rk = kara(r.0.map(|x| vdupq_n_u64(x)));
    let mut acc0 = [vdupq_n_u64(0); 6];
    let mut acci = acc0;
    let even = n & !1;
    let mut off = 0usize;
    while off < even {
        let cnt = (even - off).min(SWITCH_TILE);
        let pairs = cnt / 2;
        let e0_mut = [eq0[0].as_mut_ptr().add(off), eq0[1].as_mut_ptr().add(off), eq0[2].as_mut_ptr().add(off)];
        let e1_mut = [eq1[0].as_mut_ptr().add(off), eq1[1].as_mut_ptr().add(off), eq1[2].as_mut_ptr().add(off)];
        let eh0_ptr = [eh0[0].as_ptr().add(off), eh0[1].as_ptr().add(off), eh0[2].as_ptr().add(off)];
        let eh1_ptr = [eh1[0].as_ptr().add(off), eh1[1].as_ptr().add(off), eh1[2].as_ptr().add(off)];
        let q0_mut = [q0[0].as_mut_ptr().add(off), q0[1].as_mut_ptr().add(off), q0[2].as_mut_ptr().add(off)];
        let q1_mut = [q1[0].as_mut_ptr().add(off), q1[1].as_mut_ptr().add(off), q1[2].as_mut_ptr().add(off)];
        let h0_ptr = [h0[0].as_ptr().add(off), h0[1].as_ptr().add(off), h0[2].as_ptr().add(off)];
        let h1_ptr = [h1[0].as_ptr().add(off), h1[1].as_ptr().add(off), h1[2].as_ptr().add(off)];
        fold_tile(e0_mut, eh0_ptr, &rk, pairs);
        fold_tile(e1_mut, eh1_ptr, &rk, pairs);
        fold_tile(q0_mut, h0_ptr, &rk, pairs);
        fold_tile(q1_mut, h1_ptr, &rk, pairs);
        let e0_ptr = [e0_mut[0] as *const u64, e0_mut[1] as *const u64, e0_mut[2] as *const u64];
        let e1_ptr = [e1_mut[0] as *const u64, e1_mut[1] as *const u64, e1_mut[2] as *const u64];
        let q0_ptr = [q0_mut[0] as *const u64, q0_mut[1] as *const u64, q0_mut[2] as *const u64];
        let q1_ptr = [q1_mut[0] as *const u64, q1_mut[1] as *const u64, q1_mut[2] as *const u64];
        mac_tile::<true>(&mut acc0, &mut acci, e0_ptr, e1_ptr, q0_ptr, q1_ptr, pairs);
        off += cnt;
    }
    let mut out = [reduce(assemble(acc0.map(|v| to_u128(v)))), reduce(assemble(acci.map(|v| to_u128(v))))];
    if n % 2 != 0 {
        let j = n - 1;
        let f = |x: &[&mut [u64]; 3], h: [&[u64]; 3]| {
            let a = F162(core::array::from_fn(|k| x[k][j]));
            a + r * (a + F162(core::array::from_fn(|k| h[k][j])))
        };
        let (a0, a1, p0, p1) = (f(&eq0, eh0), f(&eq1, eh1), f(&q0, h0), f(&q1, h1));
        out[0] += a0 * p0;
        out[1] += (a0 + a1) * (p0 + p1);
        for k in 0..3 {
            eq0[k][j] = a0.0[k]; eq1[k][j] = a1.0[k]; q0[k][j] = p0.0[k]; q1[k][j] = p1.0[k];
        }
    }
    out
}

/// Fill `out[i] = high[(start + i) >> shift] * low[(start + i) & mask]` in GF(2^128)
/// (`x^128 + x^7 + x^2 + x + 1`) using pure NEON `pmull`/`pmull2` with hoisted
/// `(h, h * x^64 mod P)` per contiguous `low` run: 5 `pmull` + 4 vector ALU ops per element,
/// zero GPR<->FPR transfers, and zero inner-loop bounds checks.
///
/// # Safety
/// The CPU must support PMULL (`aes`). `low.len()` must be a nonzero power of two, and
/// `start + out.len() <= high.len() * low.len()`.
#[target_feature(enable = "aes")]
pub(super) unsafe fn eq_fill(high: &[B128], low: &[B128], start: usize, out: &mut [B128]) {
    let low_len = low.len();
    assert!(low_len.is_power_of_two(), "low.len() must be a power of two");
    let mask = low_len - 1;
    let shift = low_len.trailing_zeros();
    let n = out.len();
    assert!(start.checked_add(n).is_some_and(|e| e <= high.len() * low_len));
    let zero = whole(vdupq_n_u64(0));
    let r = whole(vdupq_n_u64(0x87));
    let mut done = 0usize;
    while done < n {
        let j = start + done;
        let hi_idx = j >> shift;
        let lo_idx = j & mask;
        let run = (low_len - lo_idx).min(n - done);
        let h = whole(vld1q_u64(high.as_ptr().add(hi_idx) as *const u64));
        // g = h * x^64 mod (x^128 + 0x87) = (h0 << 64) ^ pmull(h1, 0x87).
        let g = veorq_u64(vextq_u64::<1>(zero, h), pmul_hi(h, r));
        // Pack v_lo = [h0, g0] and v_hi = [h1, g1] so pmul_lo reads lane 0 and pmul_hi lane 1.
        let v_lo = whole(vtrn1q_u64(h, g));
        let v_hi = whole(vtrn2q_u64(h, g));
        let mut src = low.as_ptr().add(lo_idx) as *const u64;
        let mut dst = out.as_mut_ptr().add(done) as *mut u64;
        let mut rem = run;
        macro_rules! mul_one {
            ($b:expr) => {{
                let b = whole($b);
                let p0 = pmul_lo(v_lo, b);
                let p1 = pmul_hi(v_lo, b);
                let m0 = pmul_lo(v_hi, b);
                let m1 = pmul_hi(v_hi, b);
                let mid = veorq_u64(m0, m1);
                let red = pmul_hi(mid, r);
                let shift_mid = vextq_u64::<1>(zero, mid);
                let t = {
                    #[cfg(target_feature = "sha3")]
                    { veor3q_u64(p0, p1, red) }
                    #[cfg(not(target_feature = "sha3"))]
                    { veorq_u64(veorq_u64(p0, p1), red) }
                };
                veorq_u64(t, shift_mid)
            }};
        }
        while rem >= 2 {
            let b0 = vld1q_u64(src);
            let b1 = vld1q_u64(src.add(2));
            let o0 = mul_one!(b0);
            let o1 = mul_one!(b1);
            vst1q_u64(dst, o0);
            vst1q_u64(dst.add(2), o1);
            src = src.add(4);
            dst = dst.add(4);
            rem -= 2;
        }
        if rem != 0 {
            let b0 = vld1q_u64(src);
            vst1q_u64(dst, mul_one!(b0));
        }
        done += run;
    }
}

/// The explicit equality limbs of the current round: `lo[j] = l(eq[j])`, `hi[j] = l(eq[j]) + lp(eq[j])`.
pub(super) fn dense_eq(eq: &[B128], l: &ByteTables, lp: &ByteTables, lo: [&mut [u64]; 3], hi: [&mut [u64]; 3]) {
    let n = eq.len();
    assert!(lo.iter().chain(hi.iter()).all(|s| s.len() == n));
    unsafe {
        apply_pair_tile::<true>(
            eq.as_ptr(),
            n,
            l,
            lp,
            [lo[0].as_mut_ptr(), lo[1].as_mut_ptr(), lo[2].as_mut_ptr()],
            [hi[0].as_mut_ptr(), hi[1].as_mut_ptr(), hi[2].as_mut_ptr()],
        );
    }
}

/// One 64-byte cache-line-aligned entry for `(byte, val)` combining both `l` and `lp`:
/// `[l.lo0, l.lo1, lp.lo0, lp.lo1, l.top, lp.top, 0, 0]`.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct PairedEntry([u64; 8]);

/// Cache-line-packed per-byte tables for a `(l, lp)` pair of `F162` linear maps.
/// Stored as four 64 KiB (4-byte × 256 × 64 B) 64B-aligned chunks (`chunks[c]` holds bytes
/// `4*c .. 4*c + 4`) so every allocation stays below glibc's 128 KiB mmap threshold while every
/// `(byte, val)` lookup hits a single 64-byte cache line (4× fewer L2 cache lines than two
/// split `ByteTables`).
pub(super) struct PairedByteTables {
    chunks: [Vec<PairedEntry>; 4],
}

impl PairedByteTables {
    pub(super) fn new_par(l: &[F162], lp: &[F162]) -> Self {
        assert_eq!(l.len(), 128);
        assert_eq!(lp.len(), 128);
        let mut chunks: [Vec<PairedEntry>; 4] = core::array::from_fn(|_| {
            let mut v = Vec::with_capacity(4 * 256);
            unsafe { v.set_len(4 * 256) };
            v
        });
        let addrs: [usize; 4] = core::array::from_fn(|c| chunks[c].as_mut_ptr() as usize);
        let workers = crate::par::workers(16, 2);
        crate::par::for_blocks(16, workers, 1, |_, start_b, end_b| {
            for b in start_b..end_b {
                unsafe {
                    let base = (addrs[b >> 2] as *mut u64).add((b & 3) * 256 * 8);
                    let z = vdupq_n_u64(0);
                    // Full 64B cache-line write for entry 0.
                    vst1q_u64(base, z);
                    vst1q_u64(base.add(2), z);
                    vst1q_u64(base.add(4), z);
                    vst1q_u64(base.add(6), z);
                    // Entry 1 = bit 0 of byte `b`.
                    let a0 = *l.get_unchecked(8 * b);
                    let d0 = *lp.get_unchecked(8 * b);
                    let va0 = vld1q_u64(a0.0.as_ptr());
                    let vd0 = vld1q_u64(d0.0.as_ptr());
                    let top0 = [a0.0[2], d0.0[2]];
                    let vt0 = vld1q_u64(top0.as_ptr());
                    vst1q_u64(base.add(8), va0);
                    vst1q_u64(base.add(10), vd0);
                    vst1q_u64(base.add(12), vt0);
                    vst1q_u64(base.add(14), z);
                    // Doubling steps `i = 1..8`: entry `(n + s) = entry s ^ bit_i`.
                    for i in 1..8usize {
                        let a = *l.get_unchecked(8 * b + i);
                        let d = *lp.get_unchecked(8 * b + i);
                        let va = vld1q_u64(a.0.as_ptr());
                        let vd = vld1q_u64(d.0.as_ptr());
                        let top = [a.0[2], d.0[2]];
                        let vt = vld1q_u64(top.as_ptr());
                        let n = 1usize << i;
                        for s in 0..n {
                            let src = base.add(8 * s);
                            let dst = base.add(8 * (n + s));
                            vst1q_u64(dst, veorq_u64(vld1q_u64(src), va));
                            vst1q_u64(dst.add(2), veorq_u64(vld1q_u64(src.add(2)), vd));
                            vst1q_u64(dst.add(4), veorq_u64(vld1q_u64(src.add(4)), vt));
                            vst1q_u64(dst.add(6), z);
                        }
                    }
                }
            }
        });
        Self { chunks }
    }

    #[inline]
    fn apply_pair_scalar(&self, x: B128) -> (F162, F162) {
        let (mut a0, mut a1, mut a2) = (0u64, 0u64, 0u64);
        let (mut d0, mut d1, mut d2) = (0u64, 0u64, 0u64);
        let mut v = x.0;
        for b in 0..16usize {
            let s = (v & 0xff) as usize;
            v >>= 8;
            let e = self.chunks[b >> 2][((b & 3) << 8) | s].0;
            a0 ^= e[0];
            a1 ^= e[1];
            a2 ^= e[4];
            d0 ^= e[2];
            d1 ^= e[3];
            d2 ^= e[5];
        }
        (F162([a0, a1, a2]), F162([d0, d1, d2]))
    }
}

/// Evaluate `(l(x).lo, lp(x).lo, [l(x).top, lp(x).top])` for one `B128` using cache-line-packed
/// [`PairedByteTables`]: 16 single-line lookups (`ldp q, q` + `ldr q`), independent `ubfx`
/// byte extractions, zero loop branches, and zero spills (`11` GPRs + `9` V-regs).
#[inline(always)]
unsafe fn apply_paired_one(x: B128, p: &[*const u8; 4]) -> (uint64x2_t, uint64x2_t, uint64x2_t) {
    let alo: uint64x2_t;
    let dlo: uint64x2_t;
    let top: uint64x2_t;
    let w0 = x.0 as u64;
    let w1 = (x.0 >> 64) as u64;
    macro_rules! pair01 {
        ($p:literal, $w:literal, $s0:literal, $s1:literal) => {
            concat!(
                "ubfx {i0}, {", $w, "}, #", $s0, ", #8\n",
                "ubfx {i1}, {", $w, "}, #", $s1, ", #8\n",
                "add  {ptr0}, {", $p, "}, {i0}, lsl #6\n",
                "add  {b}, {", $p, "}, #0x4000\n",
                "add  {ptr1}, {b}, {i1}, lsl #6\n",
                "ldp  {va0:q}, {vd0:q}, [{ptr0}]\n",
                "ldr  {vt0:q}, [{ptr0}, #32]\n",
                "ldp  {va1:q}, {vd1:q}, [{ptr1}]\n",
                "ldr  {vt1:q}, [{ptr1}, #32]\n",
            )
        };
    }
    macro_rules! pair23 {
        ($p:literal, $w:literal, $s2:literal, $s3:literal) => {
            concat!(
                "ubfx {i0}, {", $w, "}, #", $s2, ", #8\n",
                "ubfx {i1}, {", $w, "}, #", $s3, ", #8\n",
                "add  {b}, {", $p, "}, #0x8000\n",
                "add  {ptr0}, {b}, {i0}, lsl #6\n",
                "add  {b}, {", $p, "}, #0xc000\n",
                "add  {ptr1}, {b}, {i1}, lsl #6\n",
                "ldp  {va0:q}, {vd0:q}, [{ptr0}]\n",
                "ldr  {vt0:q}, [{ptr0}, #32]\n",
                "ldp  {va1:q}, {vd1:q}, [{ptr1}]\n",
                "ldr  {vt1:q}, [{ptr1}, #32]\n",
            )
        };
    }
    macro_rules! run_asm {
        ($xor_pair:expr) => {
            core::arch::asm!(
                concat!(
                    pair01!("p0", "w0", "0", "8"),
                    "eor  {alo:v}.16b, {va0:v}.16b, {va1:v}.16b\n",
                    "eor  {dlo:v}.16b, {vd0:v}.16b, {vd1:v}.16b\n",
                    "eor  {top:v}.16b, {vt0:v}.16b, {vt1:v}.16b\n",
                    pair23!("p0", "w0", "16", "24"),
                    $xor_pair,
                    pair01!("p1", "w0", "32", "40"),
                    $xor_pair,
                    pair23!("p1", "w0", "48", "56"),
                    $xor_pair,
                    pair01!("p2", "w1", "0", "8"),
                    $xor_pair,
                    pair23!("p2", "w1", "16", "24"),
                    $xor_pair,
                    pair01!("p3", "w1", "32", "40"),
                    $xor_pair,
                    pair23!("p3", "w1", "48", "56"),
                    $xor_pair,
                ),
                p0 = in(reg) p[0],
                p1 = in(reg) p[1],
                p2 = in(reg) p[2],
                p3 = in(reg) p[3],
                w0 = in(reg) w0,
                w1 = in(reg) w1,
                alo = out(vreg) alo,
                dlo = out(vreg) dlo,
                top = out(vreg) top,
                b = out(reg) _,
                i0 = out(reg) _,
                i1 = out(reg) _,
                ptr0 = out(reg) _,
                ptr1 = out(reg) _,
                va0 = out(vreg) _,
                vd0 = out(vreg) _,
                vt0 = out(vreg) _,
                va1 = out(vreg) _,
                vd1 = out(vreg) _,
                vt1 = out(vreg) _,
                options(readonly, nostack, preserves_flags),
            );
        };
    }
    #[cfg(target_feature = "sha3")]
    run_asm!(concat!(
        "eor3 {alo:v}.16b, {alo:v}.16b, {va0:v}.16b, {va1:v}.16b\n",
        "eor3 {dlo:v}.16b, {dlo:v}.16b, {vd0:v}.16b, {vd1:v}.16b\n",
        "eor  {vt0:v}.16b, {vt0:v}.16b, {vt1:v}.16b\n",
        "eor  {top:v}.16b, {top:v}.16b, {vt0:v}.16b\n",
    ));
    #[cfg(not(target_feature = "sha3"))]
    run_asm!(concat!(
        "eor  {va0:v}.16b, {va0:v}.16b, {va1:v}.16b\n",
        "eor  {vd0:v}.16b, {vd0:v}.16b, {vd1:v}.16b\n",
        "eor  {vt0:v}.16b, {vt0:v}.16b, {vt1:v}.16b\n",
        "eor  {alo:v}.16b, {alo:v}.16b, {va0:v}.16b\n",
        "eor  {dlo:v}.16b, {dlo:v}.16b, {vd0:v}.16b\n",
        "eor  {top:v}.16b, {top:v}.16b, {vt0:v}.16b\n",
    ));
    (alo, dlo, top)
}

/// Zero-spill paired tile evaluation writing word-sliced `e0 = l(eq)` and `e1 = l(eq) + lp(eq)`
/// with six 128-bit `str q` stores per element pair and zero GPR<->FPR transfers.
#[inline(never)]
unsafe fn apply_paired_tile(
    eq: *const B128,
    count: usize,
    paired: &PairedByteTables,
    e0: [*mut u64; 3],
    e1: [*mut u64; 3],
) {
    let ptrs: [*const u8; 4] = core::array::from_fn(|c| paired.chunks[c].as_ptr() as *const u8);
    let even = count & !1;
    let mut j = 0usize;
    while j < even {
        let (a0, d0, t0) = apply_paired_one(*eq.add(j), &ptrs);
        let (a1, d1, t1) = apply_paired_one(*eq.add(j + 1), &ptrs);
        let b0 = veorq_u64(a0, d0);
        let b1 = veorq_u64(a1, d1);
        let at = vtrn1q_u64(t0, t1);
        let dt = vtrn2q_u64(t0, t1);
        vst1q_u64(e0[0].add(j), vtrn1q_u64(a0, a1));
        vst1q_u64(e0[1].add(j), vtrn2q_u64(a0, a1));
        vst1q_u64(e0[2].add(j), at);
        vst1q_u64(e1[0].add(j), vtrn1q_u64(b0, b1));
        vst1q_u64(e1[1].add(j), vtrn2q_u64(b0, b1));
        vst1q_u64(e1[2].add(j), veorq_u64(at, dt));
        j += 2;
    }
    if even < count {
        let (a, d) = paired.apply_pair_scalar(*eq.add(even));
        let b = a + d;
        for k in 0..3 {
            *e0[k].add(even) = a.0[k];
            *e1[k].add(even) = b.0[k];
        }
    }
}

/// Fused first dense round: materializes explicit equality halves
/// `e0[j] = l(eq[j])`, `e1[j] = l(eq[j]) + lp(eq[j])` via cache-line-packed
/// [`PairedByteTables`] and immediately accumulates `[sum e0 * p0, sum (e0 + e1) * (p0 + p1)]`
/// while each tile is L1D-hot.
///
/// # Safety
/// The CPU must have PMULL ([`pmull`]), and `e0[k]` / `e1[k]` must each be valid for `eq.len()`
/// writable `u64`s disjoint from `p0`/`p1` and each other.
#[target_feature(enable = "aes")]
pub(super) unsafe fn dense_eq_and_message(
    eq: &[B128],
    p0: [&[u64]; 3],
    p1: [&[u64]; 3],
    e0: [*mut u64; 3],
    e1: [*mut u64; 3],
    paired: &PairedByteTables,
) -> [F162; 2] {
    let n = eq.len();
    assert!(p0.iter().chain(p1.iter()).all(|s| s.len() == n));
    let mut acc0 = [vdupq_n_u64(0); 6];
    let mut acci = acc0;
    let even = n & !1;
    let mut off = 0usize;
    while off < even {
        let cnt = (even - off).min(SWITCH_TILE);
        let e0_mut = [e0[0].add(off), e0[1].add(off), e0[2].add(off)];
        let e1_mut = [e1[0].add(off), e1[1].add(off), e1[2].add(off)];
        apply_paired_tile(eq.as_ptr().add(off), cnt, paired, e0_mut, e1_mut);
        let e0_ptr = [e0_mut[0] as *const u64, e0_mut[1] as *const u64, e0_mut[2] as *const u64];
        let e1_ptr = [e1_mut[0] as *const u64, e1_mut[1] as *const u64, e1_mut[2] as *const u64];
        let p0_ptr = [p0[0].as_ptr().add(off), p0[1].as_ptr().add(off), p0[2].as_ptr().add(off)];
        let p1_ptr = [p1[0].as_ptr().add(off), p1[1].as_ptr().add(off), p1[2].as_ptr().add(off)];
        mac_tile::<true>(&mut acc0, &mut acci, e0_ptr, e1_ptr, p0_ptr, p1_ptr, cnt / 2);
        off += cnt;
    }
    let mut out = [reduce(assemble(acc0.map(|v| to_u128(v)))), reduce(assemble(acci.map(|v| to_u128(v))))];
    if even < n {
        let (a, d) = paired.apply_pair_scalar(eq[even]);
        let b = a + d;
        for k in 0..3 {
            *e0[k].add(even) = a.0[k];
            *e1[k].add(even) = b.0[k];
        }
        let w0 = F162(core::array::from_fn(|k| p0[k][even]));
        let w1 = F162(core::array::from_fn(|k| p1[k][even]));
        out[0] += a * w0;
        out[1] += d * (w0 + w1);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Rng(u128);
    impl Rng {
        fn next(&mut self) -> u128 {
            let mut x = self.0;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            self.0 = x;
            x.wrapping_mul(0x2545F4914F6CDD1D_9E3779B97F4A7C15) ^ (x >> 64)
        }
        fn f162(&mut self) -> F162 {
            let (a, b) = (self.next(), self.next());
            F162([a as u64, (a >> 64) as u64, (b as u64) & ((1 << 34) - 1)])
        }
    }

    #[test]
    fn patterns_transpose_bytes() {
        let mut rng = Rng(0x1234_5678_9abc_def0_0fed_cba9_8765_4321);
        let rows: Vec<B128> = (0..8).map(|_| B128(rng.next())).collect();
        let mut out = [0u8; 128];
        unsafe { patterns(rows.as_ptr(), &mut out) };
        for t in 0..8 {
            for b in 0..16 {
                let k = 8 * b + t;
                let want = (0..8).fold(0u8, |s, i| s | ((rows[i].bit(k) as u8) << i));
                assert_eq!(out[16 * t + b], want, "t {t} b {b}");
            }
        }
    }

    #[test]
    fn partial_evals_match_the_bitwise_sum() {
        let mut rng = Rng(0x9E3779B97F4A7C15_0123_4567_89AB_CDEF);
        for n in [0usize, 1, 7, 8, 9, 63, 64, 65, 127, 1000, 4103] {
            let pi0: Vec<B128> = (0..n).map(|_| B128(rng.next())).collect();
            let eq: Vec<B128> = (0..n).map(|_| B128(rng.next())).collect();
            let mut want = vec![B128::ZERO; 128];
            for (&p, &e) in pi0.iter().zip(&eq) {
                for (k, w) in want.iter_mut().enumerate() {
                    if p.bit(k) {
                        *w = *w + e;
                    }
                }
            }
            assert_eq!(partial_evals_rows(&pi0, &eq), want, "n {n}");
        }
    }

    /// `lookup_pass` before the 64-bit index loads: the reference for the regression test.
    unsafe fn lookup_pass_ref(tabs: &[[uint8x16_t; 256]], pats: &[[u8; 128]; PASS], sum: &mut [uint8x16_t; 128]) {
        let t: [*const uint8x16_t; PASS] = core::array::from_fn(|x| tabs.get_unchecked(x).as_ptr());
        let p = pats.as_ptr() as *const u8;
        for k in 0..128 {
            let mut acc = *sum.get_unchecked(k);
            for x in 0..PASS {
                acc = veorq_u8(acc, *t[x].add(*p.add(128 * x + k) as usize));
            }
            *sum.get_unchecked_mut(k) = acc;
        }
    }

    #[test]
    fn lookup_pass_matches_the_byte_index_version() {
        let mut rng = Rng(0xA303_0002_7AB1_E5ED_0123_4567_89AB_CDEF);
        let rand_v = |rng: &mut Rng| unsafe { vld1q_u8(rng.next().to_le_bytes().as_ptr()) };
        let eq_bytes = |v: uint8x16_t| unsafe { let mut b = [0u8; 16]; vst1q_u8(b.as_mut_ptr(), v); b };
        for round in 0..20 {
            let tabs: Vec<[uint8x16_t; 256]> = (0..PASS).map(|_| core::array::from_fn(|_| rand_v(&mut rng))).collect();
            let mut pats = [[0u8; 128]; PASS];
            for row in pats.iter_mut() {
                for b in row.iter_mut() {
                    // Extremes too: index 0 and 255 in every entry of rounds 0 and 1.
                    *b = match round { 0 => 0, 1 => 255, _ => rng.next() as u8 };
                }
            }
            let init: [uint8x16_t; 128] = core::array::from_fn(|_| rand_v(&mut rng));
            let (mut got, mut want) = (init, init);
            unsafe {
                lookup_pass(&tabs, &pats, &mut got);
                lookup_pass_ref(&tabs, &pats, &mut want);
            }
            for k in 0..128 {
                assert_eq!(eq_bytes(got[k]), eq_bytes(want[k]), "round {round} k {k}");
            }
        }
    }


    #[test]
    fn transpose128_is_the_bit_transpose() {
        let mut state = 0x9e37_79b9_7f4a_7c15u128;
        for _ in 0..4 {
            let rows: [B128; 128] = core::array::from_fn(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                B128(state)
            });
            let t = unsafe { transpose128(&rows) };
            for b in 0..128 {
                for j in 0..128 {
                    assert_eq!((t[b].0 >> j) & 1, (rows[j].0 >> b) & 1, "b={b} j={j}");
                }
            }
        }
    }

    #[test]
    fn lifted_eq_from_point_par_matches_eq_table() {
        let mut rng = Rng(0x2468_ace0_1357_9bdf_fedc_ba98_7654_3210);
        for vars in [1usize, 4, 8, 10, 14] {
            let ps: Vec<F162> = (0..vars).map(|_| rng.f162()).collect();
            let eq = crate::eval::eq_table(&ps);
            let want = LiftedEq::new(&eq);
            let got = LiftedEq::from_point_par(&ps);
            assert_eq!(got.pairs.len(), want.pairs.len(), "vars={vars}");
            assert_eq!(got.tail, want.tail, "vars={vars}");
            for (i, (a, b)) in got.pairs.iter().zip(&want.pairs).enumerate() {
                assert_eq!(a.0, b.0, "vars={vars} pair={i}");
            }
        }
    }

    #[test]
    fn dot_lifted_pre_matches_reference() {
        let mut rng = Rng(0x1357_9bdf_2468_ace0_fedc_ba98_7654_3210);
        for n in [0usize, 1, 2, 3, 7, 16, 63, 64, 257] {
            let eq: Vec<F162> = (0..n).map(|_| rng.f162()).collect();
            let cols: [Vec<B128>; 4] = core::array::from_fn(|_| (0..n).map(|_| B128(rng.next())).collect());
            let pre = LiftedEq::new(&eq);
            let want: [F162; 4] = core::array::from_fn(|c| dot_lifted(&eq, &cols[c]));
            assert_eq!(dot_lifted2_pre(&pre, &cols[0], &cols[1]), [want[0], want[1]], "k2 n={n}");
            assert_eq!(dot_lifted4_pre(&pre, [&cols[0], &cols[1], &cols[2], &cols[3]]), want, "k4 n={n}");
        }
    }

    #[test]
    fn partial_sets_match_the_bitwise_sum() {
        let mut rng = Rng(0x0A03_0A03_1357_9BDF_2468_ACE0_FDB9_7531);
        for (stride, blocks, start, end) in [(64usize, 1usize, 0usize, 64usize), (128, 3, 0, 128), (200, 2, 64, 200), (1024, 4, 512, 1024), (72, 2, 0, 72)] {
            let words: Vec<B128> = (0..stride * blocks).map(|_| B128(rng.next())).collect();
            let eq: Vec<B128> = (0..stride).map(|_| B128(rng.next())).collect();
            let (start, end) = (start / GROUP * GROUP, end / GROUP * GROUP);
            let got = partial_evals_sets(&words, &eq, start, end);
            for q in 0..blocks {
                let mut want = vec![B128::ZERO; 128];
                for j in start..end {
                    let p = words[q * stride + j];
                    for (k, w) in want.iter_mut().enumerate() {
                        if p.bit(k) {
                            *w = *w + eq[j];
                        }
                    }
                }
                assert_eq!(got[q], want, "stride {stride} block {q}");
            }
        }
    }

    #[test]
    fn fold_b128_node_transpose_xor_and_reduce_into_match_reference() {
        if !pmull() {
            return;
        }
        let mut rng = Rng(0xF01D_B128_7733_5511_99BB_DDEE_1020_3040);
        let s0: [B128; 128] = core::array::from_fn(|_| B128(rng.next()));
        let s1: [B128; 128] = core::array::from_fn(|_| B128(rng.next()));
        let ratios = [
            B128::ZERO,
            B128::ONE,
            B128(1 << 63),
            B128((1 << 64) - 1),
            B128(1 << 64),
            B128(1 << 127),
            B128(u128::MAX),
            B128(rng.next()),
        ];
        for ratio in ratios {
            let mut got = [B128::ZERO; 128];
            unsafe { fold_b128_node(&s0, &s1, ratio, &mut got) };
            for i in 0..128 {
                assert_eq!(got[i], s0[i] + ratio * s1[i], "ratio={:#x} i={i}", ratio.0);
            }
        }
        let xor_arr: [B128; 128] = core::array::from_fn(|i| s0[i] + s1[i]);
        let want_t = unsafe { transpose128(&xor_arr) };
        let mut got_buf = core::mem::MaybeUninit::<[B128; 128]>::uninit();
        let got_t = unsafe { *transpose128_xor_into(&s0, &s1, &mut got_buf) };
        assert_eq!(got_t, want_t);

        // Verify reduce_sums_into across 1, 2, 7, 8, and 9 parts (covering all fast and fallback paths).
        let stride = 64usize;
        let blocks = 4usize;
        let words: Vec<B128> = (0..stride * blocks).map(|_| B128(rng.next())).collect();
        let eq: Vec<B128> = (0..stride).map(|_| B128(rng.next())).collect();
        for nparts in [1usize, 2, 7, 8, 9] {
            let parts: Vec<Sums> = (0..nparts)
                .map(|p| {
                    let mut done = false;
                    partial_evals_sums(
                        &words,
                        stride,
                        stride,
                        || {
                            if done {
                                None
                            } else {
                                done = true;
                                Some((p % (stride / GROUP)) * GROUP)
                            }
                        },
                        |base, tile| {
                            let cnt = tile.len().min(stride - base);
                            tile[..cnt].copy_from_slice(&eq[base..base + cnt]);
                        },
                    )
                })
                .collect();
            for g in 0..blocks {
                let mut got = [B128::ZERO; 128];
                reduce_sums_into(&parts, g, &mut got);
                let mut want = [B128::ZERO; 128];
                for part in &parts {
                    let mut single = [B128::ZERO; 128];
                    reduce_sums_into(core::slice::from_ref(part), g, &mut single);
                    for i in 0..128 {
                        want[i] = want[i] + single[i];
                    }
                }
                assert_eq!(got, want, "nparts={nparts} g={g}");
            }
        }
    }

    #[test]
    fn byte_tables_match_the_bitwise_sum() {
        let mut rng = Rng(0x0BAD_F00D_DEAD_BEEF_0123_4567_89AB_CDEF);
        let batches: Vec<Vec<F162>> = (0..2).map(|_| (0..128).map(|_| rng.f162()).collect()).collect();
        let tabs: Vec<ByteTables> = batches.iter().map(|b| ByteTables::new(b)).collect();
        for claims in [1usize, 2] {
            for n in [0usize, 1, 2, 3, 17, 64, 130] {
                let eqs: Vec<Vec<B128>> = (0..claims)
                    .map(|_| (0..n).map(|_| B128(rng.next())).collect())
                    .collect();
                let views: Vec<&[B128]> = eqs.iter().map(|e| e.as_slice()).collect();
                let mut w = [vec![7u64; n], vec![7u64; n], vec![7u64; n]];
                let [w0, w1, w2] = &mut w;
                poly_from_eq_rows(&views, &tabs[..claims], [&mut w0[..], &mut w1[..], &mut w2[..]]);
                for j in 0..n {
                    let mut want = F162::ZERO;
                    for c in 0..claims {
                        for k in 0..128 {
                            if eqs[c][j].bit(k) {
                                want += batches[c][k];
                            }
                        }
                    }
                    assert_eq!(F162([w[0][j], w[1][j], w[2][j]]), want, "n {n} j {j}");
                }
                let p: Vec<B128> = (0..n).map(|_| B128(rng.next())).collect();
                let [w0, w1, w2] = &mut w;
                poly_from_b128_rows(&p, [&mut w0[..], &mut w1[..], &mut w2[..]]);
                for j in 0..n {
                    assert_eq!(F162([w[0][j], w[1][j], w[2][j]]), F162::from_b128(p[j]));
                }
            }
        }
    }

    fn view(w: &[Vec<u64>; 3]) -> [&[u64]; 3] {
        [&w[0][..], &w[1][..], &w[2][..]]
    }

    #[test]
    fn tiled_prefix_binding_matches_scalar_products() {
        if !pmull() { return; }
        let mut rng = Rng(0xCA03_B10C_6F12_ABCD_0123_4567_89AB_CDEF);
        for blocks in [1usize, 2, 8, 16, 64] {
            let weights: Vec<_> = (0..blocks).map(|_| rng.f162()).collect();
            for (start, n) in [(0, 2usize), (2, 8), (0, 64), (4, 70), (6, 130)] {
                let words: Vec<_> = (0..blocks * (start + n)).map(|_| B128(rng.next())).collect();
                let mut got = [vec![0; n], vec![0; n], vec![0; n]];
                unsafe {
                    let [a, b, c] = &mut got;
                    materialize_prefix(&words, &weights, start, [a, b, c]);
                }
                let stride = start + n;
                for j in 0..n {
                    let want = weights.iter().enumerate().fold(F162::ZERO, |a, (q, &w)| {
                        a + w * F162::from_b128(words[q * stride + start + j])
                    });
                    assert_eq!(F162(core::array::from_fn(|k| got[k][j])), want,
                        "blocks={blocks} start={start} n={n} j={j}");
                }
            }
        }
    }

    #[test]
    fn five_product_dot_matches_scalar_products() {
        let mut rng = Rng(0x50A1_1280_F162_ABCD_9876_0011_A9E0_FEDC);
        for n in [0usize, 1, 2, 3, 16, 129, 1025] {
            let a: Vec<_> = (0..n).map(|_| rng.f162()).collect();
            let b: Vec<_> = (0..n).map(|_| B128(rng.next())).collect();
            let want = a.iter().zip(&b).fold(F162::ZERO, |sum, (&x, &y)| sum + x * F162::from_b128(y));
            assert_eq!(dot_lifted(&a, &b), want, "n={n}");
            let c: Vec<_> = (0..n).map(|_| B128(rng.next())).collect();
            assert_eq!(dot_lifted2(&a, &b, &c), [dot_lifted(&a, &b), dot_lifted(&a, &c)], "n={n}");
        }
    }

    #[test]
    fn fused_fold_message_matches_separate_passes() {
        if !pmull() { return; }
        let mut rng = Rng(0xF053_DF01_D135_1A9E_6754_3210_ABCD_EF01);
        let batch: Vec<_> = (0..128).map(|_| rng.f162()).collect();
        let batch_p: Vec<_> = (0..128).map(|_| rng.f162()).collect();
        let (l, lp) = (ByteTables::new(&batch), ByteTables::new(&batch_p));
        for n in [0usize, 1, 2, 3, 8, 13, 64, 257] {
            let mut q0: [Vec<u64>; 3] = core::array::from_fn(|k| (0..n).map(|_| rng.f162().0[k]).collect());
            let mut q1: [Vec<u64>; 3] = core::array::from_fn(|k| (0..n).map(|_| rng.f162().0[k]).collect());
            let h0: [Vec<u64>; 3] = core::array::from_fn(|k| (0..n).map(|_| rng.f162().0[k]).collect());
            let h1: [Vec<u64>; 3] = core::array::from_fn(|k| (0..n).map(|_| rng.f162().0[k]).collect());
            let eq: Vec<_> = (0..n).map(|_| B128(rng.next())).collect();
            let (mut want0, mut want1) = (q0.clone(), q1.clone());
            let r = rng.f162();
            let got = unsafe {
                let [a, b, c] = &mut want0;
                fold_share([a, b, c], view(&h0), r);
                let [a, b, c] = &mut want1;
                fold_share([a, b, c], view(&h1), r);
                let [a, b, c] = &mut q0;
                let [d, e, f] = &mut q1;
                fold_linear_message(&eq, [a, b, c], [d, e, f], view(&h0), view(&h1), r, &l, &lp)
            };
            assert_eq!(q0, want0, "lower n={n}");
            assert_eq!(q1, want1, "upper n={n}");
            let want = unsafe { linear_message(&eq, view(&want0), view(&want1), &l, &lp) };
            assert_eq!(got, want, "message n={n}");
        }
    }

    #[test]
    fn eq_fill_matches_scalar_products() {
        if !pmull() {
            return;
        }
        let mut rng = Rng(0xE0F1_1128_9876_5432_10FE_DCBA_8765_4321);
        for &(hi_n, lo_n) in &[(1usize, 1usize), (4, 4), (16, 16), (16, 256)] {
            let mut high: Vec<B128> = (0..hi_n).map(|_| B128(rng.next())).collect();
            let mut low: Vec<B128> = (0..lo_n).map(|_| B128(rng.next())).collect();
            // Inject extreme bit patterns (0, 1, 2^63, 2^64-1, 2^127, 2^128-1).
            let edges = [0u128, 1, 1 << 63, (1 << 64) - 1, 1 << 64, 1 << 127, u128::MAX];
            for (i, &e) in edges.iter().enumerate() {
                if i < high.len() { high[i] = B128(e); }
                if i < low.len() { low[i] = B128(e); }
            }
            let total = hi_n * lo_n;
            let mask = lo_n - 1;
            let shift = lo_n.trailing_zeros();
            for &(start, count) in &[
                (0usize, 0usize),
                (0, 1),
                (0, 2),
                (0, 3),
                (1, 3),
                (0, 64),
                (0, 80),
                (lo_n.saturating_sub(1), 5),
                (lo_n.saturating_sub(3), 80),
                (total.saturating_sub(7), 7),
                (0, total.min(300)),
            ] {
                if start + count > total {
                    continue;
                }
                let mut got = vec![B128::ZERO; count];
                unsafe { eq_fill(&high, &low, start, &mut got) };
                for i in 0..count {
                    let j = start + i;
                    let want = high[j >> shift] * low[j & mask];
                    assert_eq!(got[i], want, "hi={hi_n} lo={lo_n} start={start} count={count} i={i}");
                }
            }
        }
    }

    #[test]
    fn sumcheck_round_matches_the_scalar_field() {
        if !pmull() {
            return;
        }
        let mut rng = Rng(0x5555_AAAA_1234_9876_FEDC_BA98_7654_3210);
        for m in [0usize, 1, 2, 3, 8, 13, 100, 257] {
            let poly = |rng: &mut Rng| -> [Vec<u64>; 3] {
                let v: Vec<F162> = (0..m).map(|_| rng.f162()).collect();
                [
                    v.iter().map(|x| x.0[0]).collect(),
                    v.iter().map(|x| x.0[1]).collect(),
                    v.iter().map(|x| x.0[2]).collect(),
                ]
            };
            let (a0, a1, p0, p1) = (poly(&mut rng), poly(&mut rng), poly(&mut rng), poly(&mut rng));
            let got = unsafe { msg_range(view(&a0), view(&a1), view(&p0), view(&p1)) };
            let get = |w: &[Vec<u64>; 3], j: usize| F162([w[0][j], w[1][j], w[2][j]]);
            let mut want = [F162::ZERO; 2];
            for j in 0..m {
                want[0] += get(&a0, j) * get(&p0, j);
                want[1] += (get(&a0, j) + get(&a1, j)) * (get(&p0, j) + get(&p1, j));
            }
            assert_eq!(got, want, "m {m}");
            let r = rng.f162();
            let mut lo = a0.clone();
            {
                let [x, y, z] = &mut lo;
                unsafe { fold_share([&mut x[..], &mut y[..], &mut z[..]], view(&a1), r) };
            }
            for j in 0..m {
                let (x0, x1) = (get(&a0, j), get(&a1, j));
                assert_eq!(get(&lo, j), x0 + r * (x0 + x1), "m {m} j {j}");
            }
        }
    }

    #[test]
    fn paired_byte_tables_and_dense_eq_and_message_match_reference() {
        if !pmull() {
            return;
        }
        let mut rng = Rng(0xD35E_E0A1_7123_4567_89AB_CDEF_0123_4567);
        let l_map: Vec<F162> = (0..128).map(|_| rng.f162()).collect();
        let lp_map: Vec<F162> = (0..128).map(|_| rng.f162()).collect();
        let l_ref = ByteTables::new(&l_map);
        let lp_ref = ByteTables::new(&lp_map);
        let paired = PairedByteTables::new_par(&l_map, &lp_map);
        for n in [0usize, 1, 2, 3, 17, 63, 64, 65, 130, 257] {
            let mut eq: Vec<B128> = (0..n).map(|_| B128(rng.next())).collect();
            if n >= 4 {
                eq[0] = B128::ZERO;
                eq[1] = B128(u128::MAX);
                eq[2] = B128(0x0102_0304_0506_0708_090a_0b0c_0d0e_0f10);
                eq[3] = B128(0x8040_2010_0804_0201_fffe_fdfc_fbfa_f9f8);
            }
            let p0: [Vec<u64>; 3] = core::array::from_fn(|k| (0..n).map(|_| rng.f162().0[k]).collect());
            let p1: [Vec<u64>; 3] = core::array::from_fn(|k| (0..n).map(|_| rng.f162().0[k]).collect());
            let mut want_e0 = [vec![0u64; n], vec![0u64; n], vec![0u64; n]];
            let mut want_e1 = [vec![0u64; n], vec![0u64; n], vec![0u64; n]];
            {
                let [a0, a1, a2] = &mut want_e0;
                let [b0, b1, b2] = &mut want_e1;
                dense_eq(&eq, &l_ref, &lp_ref, [a0, a1, a2], [b0, b1, b2]);
            }
            let want_msg = unsafe { linear_message(&eq, view(&p0), view(&p1), &l_ref, &lp_ref) };
            let mut got_e0 = [vec![0xdead_beefu64; n], vec![0xdead_beefu64; n], vec![0xdead_beefu64; n]];
            let mut got_e1 = [vec![0xcafe_babeu64; n], vec![0xcafe_babeu64; n], vec![0xcafe_babeu64; n]];
            let got_msg = unsafe {
                dense_eq_and_message(
                    &eq,
                    view(&p0),
                    view(&p1),
                    [got_e0[0].as_mut_ptr(), got_e0[1].as_mut_ptr(), got_e0[2].as_mut_ptr()],
                    [got_e1[0].as_mut_ptr(), got_e1[1].as_mut_ptr(), got_e1[2].as_mut_ptr()],
                    &paired,
                )
            };
            assert_eq!(got_e0, want_e0, "e0 n={n}");
            assert_eq!(got_e1, want_e1, "e1 n={n}");
            assert_eq!(got_msg, want_msg, "msg n={n}");
        }
    }
}
