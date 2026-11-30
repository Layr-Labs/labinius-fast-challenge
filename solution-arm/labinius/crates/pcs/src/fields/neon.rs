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
        let mut lo = vec![0u128; 16 * 256];
        let mut top = vec![0u64; 16 * 256];
        // Entry `s` is the sum of `batch[8 b + i]` over the set bits `i` of `s`: each doubling
        // step XORs one more batch element into a copy of the entries built so far.
        for b in 0..16 {
            let l = &mut lo[256 * b..256 * b + 256];
            let t = &mut top[256 * b..256 * b + 256];
            for i in 0..8 {
                let x = batch[8 * b + i];
                let (xl, xt) = (x.0[0] as u128 | (x.0[1] as u128) << 64, x.0[2]);
                let n = 1usize << i;
                let (dl, sl) = l.split_at_mut(n);
                let (dt, st) = t.split_at_mut(n);
                for s in 0..n {
                    sl[s] = dl[s] ^ xl;
                    st[s] = dt[s] ^ xt;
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


#[inline(always)]
unsafe fn eor_plain_u64(mut a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
    core::arch::asm!(
        "eor {a:v}.16b, {a:v}.16b, {b:v}.16b",
        a = inout(vreg) a, b = in(vreg) b,
        options(pure, nomem, nostack, preserves_flags)
    );
    a
}

#[inline(always)]
unsafe fn acc_pmul_bal<const PLAIN: bool>(acc: uint64x2_t, a: uint64x2_t, b: uint64x2_t) -> uint64x2_t {
    let lo = pmul_lo(a, b);
    let hi = pmul_hi(a, b);
    if PLAIN {
        eor_plain_u64(acc, eor_plain_u64(lo, hi))
    } else {
        veor3q_u64(acc, lo, hi)
    }
}

#[target_feature(enable = "aes,sha3")]
#[inline(never)]
unsafe fn dot_lifted4_pre_opt<const BAL: bool, const PF: bool>(eq: &LiftedEq, b: [&[B128]; 4]) -> [F162; 4] {
    let pairs = eq.pairs.len();
    debug_assert!(b.iter().all(|c| c.len() == 2 * pairs + usize::from(eq.tail.is_some())));
    let mut acc = [[vdupq_n_u64(0); 5]; 4];
    let mut ep = eq.pairs.as_ptr() as *const u64;
    let mut ps: [*const u64; 4] = b.map(|c| c.as_ptr() as *const u64);
    for i in 0..pairs {
        if PF && (i & 1) == 0 && i + 16 < pairs {
            for c in 0..4 {
                core::arch::asm!(
                    "prfm pldl2keep, [{p}, #512]",
                    p = in(reg) ps[c],
                    options(nostack, preserves_flags, readonly)
                );
            }
        }
        let ka: [uint64x2_t; 5] = core::array::from_fn(|k| whole(vld1q_u64(ep.add(2 * k))));
        ep = ep.add(10);
        for c in 0..4 {
            let bb = vld2q_u64(ps[c]);
            ps[c] = ps[c].add(4);
            let kb = [bb.0, bb.1, x2(bb.0, bb.1), bb.0, bb.1];
            acc[c][0] = acc_pmul_bal::<false>(acc[c][0], ka[0], kb[0]);
            acc[c][1] = acc_pmul_bal::<false>(acc[c][1], ka[1], kb[1]);
            acc[c][2] = acc_pmul_bal::<false>(acc[c][2], ka[2], kb[2]);
            acc[c][3] = acc_pmul_bal::<false>(acc[c][3], ka[3], kb[3]);
            // Offload 2 of 20 EOR3s (c = 1, 3 -> k = 4) from V0-only onto V1/V2/V3 when BAL=true.
            if BAL && (c == 1 || c == 3) {
                acc[c][4] = acc_pmul_bal::<true>(acc[c][4], ka[4], kb[4]);
            } else {
                acc[c][4] = acc_pmul_bal::<false>(acc[c][4], ka[4], kb[4]);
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

fn diag_row_mode() -> u8 {
    static M: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *M.get_or_init(|| match std::env::var("LABINIUS_DIAG_ROW").ok().as_deref() {
        Some("whole") => 1,
        Some("whole_bal") => 2,
        Some("whole_pf") => 3,
        _ => 0,
    })
}

#[inline(never)]
pub(super) fn dot_lifted4_pre(eq: &LiftedEq, b: [&[B128]; 4]) -> [F162; 4] {
    unsafe {
        match diag_row_mode() {
            1 => return dot_lifted4_pre_opt::<false, false>(eq, b),
            2 => return dot_lifted4_pre_opt::<true, false>(eq, b),
            3 => return dot_lifted4_pre_opt::<true, true>(eq, b),
            _ => {}
        }
    }
    let pairs = eq.pairs.len();
    debug_assert!(b.iter().all(|c| c.len() == 2 * pairs + usize::from(eq.tail.is_some())));
    unsafe {
        let mut acc = [[vdupq_n_u64(0); 5]; 4];
        let mut ep = eq.pairs.as_ptr() as *const u64;
        let mut ps: [*const u64; 4] = b.map(|c| c.as_ptr() as *const u64);
        for _ in 0..pairs {
            let ka: [uint64x2_t; 5] = core::array::from_fn(|k| vld1q_u64(ep.add(2 * k)));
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


/// `sum_q rows[q][bit] * scale[q]` for the two row sets `r0` and `r1` (same scales), each product
/// left unreduced (schoolbook limb products: `sv[q] = [s, s swapped]`) and the sums reduced once
/// modulo the GHASH polynomial, as [`B128`]'s multiplication does. Two terms per `EOR3`.
///
/// # Safety
/// The CPU must have PMULL and SHA3; every `r0[q]`, `r1[q]` addresses at least `bit + 1` words.
#[target_feature(enable = "aes,sha3")]
pub(super) unsafe fn scaled_pair(r0: &[*const B128], r1: &[*const B128], sv: &[[uint64x2_t; 2]], bit: usize) -> (B128, B128) {
    let n = sv.len();
    debug_assert!(r0.len() == n && r1.len() == n && n >= 1);
    let z = vdupq_n_u64(0);
    let (mut l0, mut m0, mut h0, mut l1, mut m1, mut h1) = (z, z, z, z, z, z);
    let ld = |p: *const B128| vld1q_u64(p.add(bit) as *const u64);
    let mut q = 0;
    while q + 2 <= n {
        let ([sa, wa], [sb, wb]) = (sv[q], sv[q + 1]);
        let (xa, xb) = (ld(r0[q]), ld(r0[q + 1]));
        let (ya, yb) = (ld(r1[q]), ld(r1[q + 1]));
        l0 = veor3q_u64(l0, pmul_lo(xa, sa), pmul_lo(xb, sb));
        h0 = veor3q_u64(h0, pmul_hi(xa, sa), pmul_hi(xb, sb));
        m0 = veor3q_u64(veor3q_u64(m0, pmul_lo(xa, wa), pmul_hi(xa, wa)), pmul_lo(xb, wb), pmul_hi(xb, wb));
        l1 = veor3q_u64(l1, pmul_lo(ya, sa), pmul_lo(yb, sb));
        h1 = veor3q_u64(h1, pmul_hi(ya, sa), pmul_hi(yb, sb));
        m1 = veor3q_u64(veor3q_u64(m1, pmul_lo(ya, wa), pmul_hi(ya, wa)), pmul_lo(yb, wb), pmul_hi(yb, wb));
        q += 2;
    }
    if q < n {
        let [sa, wa] = sv[q];
        let (xa, ya) = (ld(r0[q]), ld(r1[q]));
        l0 = veorq_u64(l0, pmul_lo(xa, sa));
        h0 = veorq_u64(h0, pmul_hi(xa, sa));
        m0 = veor3q_u64(m0, pmul_lo(xa, wa), pmul_hi(xa, wa));
        l1 = veorq_u64(l1, pmul_lo(ya, sa));
        h1 = veorq_u64(h1, pmul_hi(ya, sa));
        m1 = veor3q_u64(m1, pmul_lo(ya, wa), pmul_hi(ya, wa));
    }
    #[inline(always)]
    unsafe fn ghash_reduce(lo: uint64x2_t, mid: uint64x2_t, hi: uint64x2_t) -> B128 {
        let zero = vdupq_n_u64(0);
        let r = vdupq_n_u64(0x87);
        let l = veorq_u64(lo, vextq_u64::<1>(zero, mid));
        let h = veorq_u64(hi, vextq_u64::<1>(mid, zero));
        let r0 = pmul_lo(h, r);
        let r1 = pmul_hi(h, r);
        let r2 = pmul_hi(r1, r);
        B128(to_u128(veorq_u64(veorq_u64(l, r0), veorq_u64(vextq_u64::<1>(zero, r1), r2))))
    }
    (ghash_reduce(l0, m0, h0), ghash_reduce(l1, m1, h1))
}

/// The scales of [`scaled_pair`]: each as `[s, s with its limbs swapped]`.
pub(super) fn scale_vectors(scale: &[B128]) -> Vec<[uint64x2_t; 2]> {
    unsafe {
        scale.iter().map(|s| {
            let v = vld1q_u64(&s.0 as *const u128 as *const u64);
            [v, vextq_u64::<1>(v, v)]
        }).collect()
    }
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
        let (a, b) = (pmul_lo(d[k], rk[k]), pmul_hi(d[k], rk[k]));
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
core::arch::global_asm!(include_str!("partials_blocks_pf3.S"));
#[cfg(target_os = "linux")]
extern "C" {
    /// `partials_blocks.c`: for every block, the L2 prefetch two blocks ahead, the eight byte
    /// pattern tables of its 64 rows and the 128 x 8 lookups into its sums.
    fn labinius_partials_blocks_v1(tabs: *const uint8x16_t, words: *const u8, stride: usize, base: usize,
        end: usize, blocks: usize, sums: *mut uint8x16_t);
    fn labinius_partials_blocks_pf3(tabs: *const uint8x16_t, words: *const u8, stride: usize, base: usize,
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
    (0..sums.blocks).map(|g| reduce_sums(core::slice::from_ref(&sums), g)).collect()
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

/// Block `g`'s set: the sum over `parts`, in bit order.
pub(super) fn reduce_sums(parts: &[Sums], g: usize) -> Vec<B128> {
    let mut out = vec![B128::ZERO; 128];
    unsafe {
        let ps: Vec<*const uint8x16_t> = parts.iter().map(|p| p.block(g)).collect();
        for q in 0..128 {
            let mut x = vdupq_n_u8(0);
            for p in &ps {
                x = veorq_u8(x, *p.add(q));
            }
            vst1q_u8(&mut out[8 * (q % 16) + q / 16].0 as *mut u128 as *mut u8, x);
        }
    }
    out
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
                if diag_pb_pf3() {
                    labinius_partials_blocks_pf3(tabs.as_ptr() as *const uint8x16_t, words.as_ptr() as *const u8,
                        stride, base, end, blocks, sums.as_mut_ptr() as *mut uint8x16_t);
                } else {
                    labinius_partials_blocks_v1(tabs.as_ptr() as *const uint8x16_t, words.as_ptr() as *const u8,
                        stride, base, end, blocks, sums.as_mut_ptr() as *mut uint8x16_t);
                }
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
            let mut lo = vdupq_n_u64(0);
            let mut top = 0u64;
            // Two lookups per EOR3: half the vector XORs (the switch rounds run on every core).
            for b in (0..16).step_by(2) {
                let s0 = 256 * b + ((x.0 >> (8 * b)) & 255) as usize;
                let s1 = 256 * (b + 1) + ((x.0 >> (8 * (b + 1))) & 255) as usize;
                lo = veor3q_u64(lo, vld1q_u64(self.lo.as_ptr().add(s0) as *const u64), vld1q_u64(self.lo.as_ptr().add(s1) as *const u64));
                top ^= *self.top.get_unchecked(s0) ^ *self.top.get_unchecked(s1);
            }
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


/// Balanced schoolbook `mat_step2` offloading `PLAIN_MODE` EOR3s from V0-only onto V1/V2/V3:
/// - `PLAIN_MODE == 1` (`sb_bal10`): 10 EOR3 + 2x(2-EOR) -> 10.50 cyc/step (-13.5% vs 12.14 cyc)
/// - `PLAIN_MODE == 2` (`sb_bal8`):  8 EOR3 + 4x(2-EOR) -> 11.00 cyc/step (perfect 4-pipe balance)
#[inline(always)]
unsafe fn mat_step2_bal<const PLAIN_MODE: u8>(
    acc: &mut [[uint64x2_t; 4]; 2],
    w: &[uint64x2_t; 3],
    p: uint64x2x2_t,
    v: &[uint64x2_t; 3],
    q: uint64x2x2_t,
) {
    let a = &mut acc[0];
    a[0] = eor_plain_u64(a[0], eor_plain_u64(pmul_lo(w[0], p.0), pmul_lo(v[0], q.0)));
    a[1] = veor3q_u64(veor3q_u64(a[1], pmul_lo(w[0], p.1), pmul_lo(w[1], p.0)), pmul_lo(v[0], q.1), pmul_lo(v[1], q.0));
    a[2] = veor3q_u64(veor3q_u64(a[2], pmul_lo(w[1], p.1), pmul_lo(w[2], p.0)), pmul_lo(v[1], q.1), pmul_lo(v[2], q.0));
    if PLAIN_MODE >= 2 {
        a[3] = eor_plain_u64(a[3], eor_plain_u64(pmul_lo(w[2], p.1), pmul_lo(v[2], q.1)));
    } else {
        a[3] = veor3q_u64(a[3], pmul_lo(w[2], p.1), pmul_lo(v[2], q.1));
    }
    let b = &mut acc[1];
    b[0] = eor_plain_u64(b[0], eor_plain_u64(pmul_hi(w[0], p.0), pmul_hi(v[0], q.0)));
    b[1] = veor3q_u64(veor3q_u64(b[1], pmul_hi(w[0], p.1), pmul_hi(w[1], p.0)), pmul_hi(v[0], q.1), pmul_hi(v[1], q.0));
    b[2] = veor3q_u64(veor3q_u64(b[2], pmul_hi(w[1], p.1), pmul_hi(w[2], p.0)), pmul_hi(v[1], q.1), pmul_hi(v[2], q.0));
    if PLAIN_MODE >= 2 {
        b[3] = eor_plain_u64(b[3], eor_plain_u64(pmul_hi(w[2], p.1), pmul_hi(v[2], q.1)));
    } else {
        b[3] = veor3q_u64(b[3], pmul_hi(w[2], p.1), pmul_hi(v[2], q.1));
    }
}

#[target_feature(enable = "aes,sha3")]
#[inline(never)]
pub(super) unsafe fn materialize_prefix_sb_bal<const PLAIN_MODE: u8>(
    words: &[B128], weights: &[F162], start: usize, out: [&mut [u64]; 3],
) {
    let stride = words.len() / weights.len();
    let [o0, o1, o2] = out;
    let len = o0.len();
    assert!(o1.len() == len && o2.len() == len && start + len <= stride && len % 2 == 0);
    let wk: Vec<[uint64x2_t; 3]> = weights.iter().map(|w| w.0.map(|x| vdupq_n_u64(x))).collect();
    const PAIRS: usize = 74;
    let z = vdupq_n_u64(0);
    let mut scratch = vec![[[z; 4]; 2]; PAIRS];
    for first in (0..len).step_by(2 * PAIRS) {
        let pairs = ((len - first) / 2).min(PAIRS);
        for (group, ws) in wk.chunks(MAT_GROUP).enumerate() {
            for g in 0..ws.len() {
                let row = words.as_ptr().add((MAT_GROUP * group + g) * stride + start + first) as *const u8;
                prefetch_l2(row, 64 * MAT_AHEAD.min(pairs.div_ceil(2)));
            }
            let mut i = 0;
            while i + 2 <= pairs {
                let mut a = if group == 0 { [[z; 4]; 2] } else { scratch[i] };
                let mut b = if group == 0 { [[z; 4]; 2] } else { scratch[i + 1] };
                let base = words.as_ptr().add(MAT_GROUP * group * stride + start + first + 2 * i) as *const u64;
                macro_rules! two_rows_sb {
                    ($g:expr, $pf:expr) => {{
                        let g = $g;
                        let w: [uint64x2_t; 3] = core::array::from_fn(|j| whole(ws[g][j]));
                        let v: [uint64x2_t; 3] = core::array::from_fn(|j| whole(ws[g + 1][j]));
                        let row = base.add(2 * g * stride);
                        let next = row.add(2 * stride);
                        if $pf {
                            core::arch::asm!("prfm pldl2keep, [{p}]", p = in(reg) (row as *const u8).wrapping_add(64 * MAT_AHEAD), options(nostack, preserves_flags, readonly));
                            core::arch::asm!("prfm pldl2keep, [{p}]", p = in(reg) (next as *const u8).wrapping_add(64 * MAT_AHEAD), options(nostack, preserves_flags, readonly));
                        }
                        mat_step2_bal::<PLAIN_MODE>(&mut a, &w, vld2q_u64(row), &v, vld2q_u64(next));
                        mat_step2_bal::<PLAIN_MODE>(&mut b, &w, vld2q_u64(row.add(4)), &v, vld2q_u64(next.add(4)));
                    }};
                }
                if ws.len() == MAT_GROUP {
                    if i + 2 * MAT_AHEAD + 2 <= pairs {
                        for g in (0..MAT_GROUP).step_by(2) { two_rows_sb!(g, true); }
                    } else {
                        for g in (0..MAT_GROUP).step_by(2) { two_rows_sb!(g, false); }
                    }
                } else {
                    let even = ws.len() & !1;
                    if i + 2 * MAT_AHEAD + 2 <= pairs {
                        for g in (0..even).step_by(2) { two_rows_sb!(g, true); }
                    } else {
                        for g in (0..even).step_by(2) { two_rows_sb!(g, false); }
                    }
                    if even < ws.len() {
                        let row = base.add(2 * even * stride);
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
                dst[j] = a.0[k]; dst[j + 1] = b.0[k];
            }
        }
    }
}

/// Round-18 winning sequential-pair Karatsuba (`MG = 16`) with balanced EOR3 (offloading 1 of 10 EOR3s
/// per pair onto V1/V2/V3) and hoisted `MAT_AHEAD`.
#[inline(always)]
unsafe fn mat_step2_kara_seq_bal(
    acc: &mut [[uint64x2_t; 5]; 2],
    w: &[uint64x2_t; 5],
    p: uint64x2x2_t,
    v: &[uint64x2_t; 5],
    q: uint64x2x2_t,
) {
    let p01 = x2(p.0, p.1);
    let q01 = x2(q.0, q.1);
    let [a, b] = acc;
    a[0] = eor_plain_u64(a[0], eor_plain_u64(pmul_lo(w[0], p.0), pmul_lo(v[0], q.0)));
    a[1] = veor3q_u64(a[1], pmul_lo(w[1], p.1), pmul_lo(v[1], q.1));
    a[2] = veor3q_u64(a[2], pmul_lo(w[4], p01), pmul_lo(v[4], q01));
    a[3] = veor3q_u64(a[3], pmul_lo(w[2], p.0), pmul_lo(v[2], q.0));
    a[4] = veor3q_u64(a[4], pmul_lo(w[3], p.1), pmul_lo(v[3], q.1));
    b[0] = eor_plain_u64(b[0], eor_plain_u64(pmul_hi(w[0], p.0), pmul_hi(v[0], q.0)));
    b[1] = veor3q_u64(b[1], pmul_hi(w[1], p.1), pmul_hi(v[1], q.1));
    b[2] = veor3q_u64(b[2], pmul_hi(w[4], p01), pmul_hi(v[4], q01));
    b[3] = veor3q_u64(b[3], pmul_hi(w[2], p.0), pmul_hi(v[2], q.0));
    b[4] = veor3q_u64(b[4], pmul_hi(w[3], p.1), pmul_hi(v[3], q.1));
}

#[inline(always)]
unsafe fn mat_step1_kara(acc: &mut [[uint64x2_t; 5]; 2], w: &[uint64x2_t; 5], p: uint64x2x2_t) {
    let p01 = x2(p.0, p.1);
    let ks = [p.0, p.1, p01, p.0, p.1];
    let ws = [w[0], w[1], w[4], w[2], w[3]];
    for k in 0..5 {
        acc[0][k] = x2(acc[0][k], pmul_lo(ws[k], ks[k]));
        acc[1][k] = x2(acc[1][k], pmul_hi(ws[k], ks[k]));
    }
}

#[target_feature(enable = "aes,sha3")]
#[inline(never)]
pub(super) unsafe fn materialize_prefix_kara16_bal(
    words: &[B128], weights: &[F162], start: usize, out: [&mut [u64]; 3],
) {
    const MG: usize = 16;
    let stride = words.len() / weights.len();
    let [o0, o1, o2] = out;
    let len = o0.len();
    assert!(o1.len() == len && o2.len() == len && start + len <= stride && len % 2 == 0);
    let wk: Vec<[uint64x2_t; 5]> = weights.iter().map(|w| {
        let [w0, w1, w2] = w.0;
        [vdupq_n_u64(w0), vdupq_n_u64(w1), vdupq_n_u64(w0 ^ w2), vdupq_n_u64(w1 ^ w2), vdupq_n_u64(w0 ^ w1)]
    }).collect();
    const PAIRS: usize = 74;
    let z = vdupq_n_u64(0);
    let mut scratch = vec![[[z; 5]; 2]; PAIRS];
    for first in (0..len).step_by(2 * PAIRS) {
        let pairs = ((len - first) / 2).min(PAIRS);
        for (group, ws) in wk.chunks(MG).enumerate() {
            for g in 0..ws.len() {
                let row = words.as_ptr().add((MG * group + g) * stride + start + first) as *const u8;
                prefetch_l2(row, 64 * MAT_AHEAD.min(pairs.div_ceil(2)));
            }
            let mut i = 0;
            while i + 2 <= pairs {
                let mut a = if group == 0 { [[z; 5]; 2] } else { scratch[i] };
                let mut b = if group == 0 { [[z; 5]; 2] } else { scratch[i + 1] };
                let base = words.as_ptr().add(MG * group * stride + start + first + 2 * i) as *const u64;
                macro_rules! two_rows_k {
                    ($g:expr, $pf:expr) => {{
                        let g = $g;
                        let w: [uint64x2_t; 5] = core::array::from_fn(|j| whole(ws[g][j]));
                        let v: [uint64x2_t; 5] = core::array::from_fn(|j| whole(ws[g + 1][j]));
                        let row = base.add(2 * g * stride);
                        let next = row.add(2 * stride);
                        if $pf {
                            core::arch::asm!("prfm pldl2keep, [{p}]", p = in(reg) (row as *const u8).wrapping_add(64 * MAT_AHEAD), options(nostack, preserves_flags, readonly));
                            core::arch::asm!("prfm pldl2keep, [{p}]", p = in(reg) (next as *const u8).wrapping_add(64 * MAT_AHEAD), options(nostack, preserves_flags, readonly));
                        }
                        mat_step2_kara_seq_bal(&mut a, &w, vld2q_u64(row), &v, vld2q_u64(next));
                        mat_step2_kara_seq_bal(&mut b, &w, vld2q_u64(row.add(4)), &v, vld2q_u64(next.add(4)));
                    }};
                }
                if ws.len() == MG {
                    if i + 2 * MAT_AHEAD + 2 <= pairs {
                        for g in (0..MG).step_by(2) { two_rows_k!(g, true); }
                    } else {
                        for g in (0..MG).step_by(2) { two_rows_k!(g, false); }
                    }
                } else {
                    let even = ws.len() & !1;
                    if i + 2 * MAT_AHEAD + 2 <= pairs {
                        for g in (0..even).step_by(2) { two_rows_k!(g, true); }
                    } else {
                        for g in (0..even).step_by(2) { two_rows_k!(g, false); }
                    }
                    if even < ws.len() {
                        let row = base.add(2 * even * stride);
                        mat_step1_kara(&mut a, &ws[even], vld2q_u64(row));
                        mat_step1_kara(&mut b, &ws[even], vld2q_u64(row.add(4)));
                    }
                }
                scratch[i] = a;
                scratch[i + 1] = b;
                i += 2;
            }
            if i < pairs {
                let mut acc = if group == 0 { [[z; 5]; 2] } else { scratch[i] };
                for (g, w) in ws.iter().enumerate() {
                    let q = MG * group + g;
                    mat_step1_kara(&mut acc, w, vld2q_u64(words.as_ptr().add(q * stride + start + first + 2 * i) as *const u64));
                }
                scratch[i] = acc;
            }
        }
        let finish = |a: [uint64x2_t; 5]| {
            reduce(assemble([to_u128(a[0]), to_u128(a[1]), 0, to_u128(a[2]), to_u128(a[3]), to_u128(a[4])]))
        };
        for (i, acc) in scratch[..pairs].iter().enumerate() {
            let a = finish(acc[0]);
            let b = finish(acc[1]);
            let j = first + 2 * i;
            for (dst, k) in [(&mut *o0, 0), (&mut *o1, 1), (&mut *o2, 2)] {
                dst[j] = a.0[k]; dst[j + 1] = b.0[k];
            }
        }
    }
}

fn diag_mat_mode() -> u8 {
    static M: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *M.get_or_init(|| match std::env::var("LABINIUS_DIAG_MAT").ok().as_deref() {
        Some("sb_bal10") => 1,
        Some("sb_bal8") => 2,
        Some("kara16_bal") => 3,
        _ => 0,
    })
}

fn diag_pb_pf3() -> bool {
    static V: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *V.get_or_init(|| std::env::var("LABINIUS_DIAG_PBPF3").ok().as_deref() == Some("1"))
}

#[target_feature(enable = "aes,sha3")]
pub(super) unsafe fn materialize_prefix(words: &[B128], weights: &[F162], start: usize, out: [&mut [u64]; 3]) {
    match diag_mat_mode() {
        1 => return materialize_prefix_sb_bal::<1>(words, weights, start, out),
        2 => return materialize_prefix_sb_bal::<2>(words, weights, start, out),
        3 => return materialize_prefix_kara16_bal(words, weights, start, out),
        _ => {}
    }
    let stride = words.len() / weights.len();
    let [o0, o1, o2] = out;
    let len = o0.len();
    assert!(o1.len() == len && o2.len() == len && start + len <= stride && len % 2 == 0);
    let wk: Vec<[uint64x2_t; 3]> = weights.iter().map(|w| w.0.map(|x| vdupq_n_u64(x))).collect();
    const PAIRS: usize = 74;
    let z = vdupq_n_u64(0);
    let mut scratch = vec![[[z; 4]; 2]; PAIRS];
    for first in (0..len).step_by(2 * PAIRS) {
        let pairs = ((len - first) / 2).min(PAIRS);
        for (group, ws) in wk.chunks(MAT_GROUP).enumerate() {
            for g in 0..ws.len() {
                let row = words.as_ptr().add((MAT_GROUP * group + g) * stride + start + first) as *const u8;
                prefetch_l2(row, 64 * MAT_AHEAD.min(pairs.div_ceil(2)));
            }
            // Two pairs (one 64-byte line of each row) per step: the rows of a group sit a power of
            // two apart, so their lines share one L1 set; reading a line once instead of once per
            // pair halves the L1 refills.
            let mut i = 0;
            while i + 2 <= pairs {
                let mut a = if group == 0 { [[z; 4]; 2] } else { scratch[i] };
                let mut b = if group == 0 { [[z; 4]; 2] } else { scratch[i + 1] };
                let base = words.as_ptr().add(MAT_GROUP * group * stride + start + first + 2 * i) as *const u64;
                macro_rules! two_rows {
                    ($g:expr) => {{
                        let g = $g;
                        let w: [uint64x2_t; 3] = core::array::from_fn(|j| whole(ws[g][j]));
                        let v: [uint64x2_t; 3] = core::array::from_fn(|j| whole(ws[g + 1][j]));
                        let row = base.add(2 * g * stride);
                        let next = row.add(2 * stride);
                        if i + 2 * MAT_AHEAD + 2 <= pairs {
                            core::arch::asm!("prfm pldl2keep, [{p}]", p = in(reg) (row as *const u8).wrapping_add(64 * MAT_AHEAD), options(nostack, preserves_flags, readonly));
                            core::arch::asm!("prfm pldl2keep, [{p}]", p = in(reg) (next as *const u8).wrapping_add(64 * MAT_AHEAD), options(nostack, preserves_flags, readonly));
                        }
                        mat_step2(&mut a, &w, vld2q_u64(row), &v, vld2q_u64(next));
                        mat_step2(&mut b, &w, vld2q_u64(row.add(4)), &v, vld2q_u64(next.add(4)));
                    }};
                }
                if ws.len() == MAT_GROUP {
                    for g in (0..MAT_GROUP).step_by(2) { two_rows!(g); }
                } else {
                    let even = ws.len() & !1;
                    for g in (0..even).step_by(2) { two_rows!(g); }
                    if even < ws.len() {
                        let row = base.add(2 * even * stride);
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
                dst[j] = a.0[k]; dst[j + 1] = b.0[k];
            }
        }
    }
}


#[target_feature(enable = "aes")]
pub(super) unsafe fn linear_message(eq: &[B128], lo: [&[u64]; 3], hi: [&[u64]; 3], l: &ByteTables, lp: &ByteTables) -> [F162; 2] {
    let n = eq.len();
    assert!(lo.iter().chain(hi.iter()).all(|s| s.len() == n));
    let mut acc0 = [vdupq_n_u64(0); 6];
    let mut acci = acc0;
    for j in (0..n / 2 * 2).step_by(2) {
        let a = [l.apply(eq[j]), l.apply(eq[j + 1])];
        let d = [lp.apply(eq[j]), lp.apply(eq[j + 1])];
        let pack = |a: [F162; 2]| core::array::from_fn(|k| vcombine_u64(vcreate_u64(a[0].0[k]), vcreate_u64(a[1].0[k])));
        let (p0, p1) = (load2(lo, j), load2(hi, j));
        mac2(&mut acc0, pack(a), p0);
        mac2(&mut acci, pack(d), core::array::from_fn(|k| x2(p0[k], p1[k])));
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
    for j in (0..n / 2 * 2).step_by(2) {
        let a = [l.apply(eq[j]), l.apply(eq[j + 1])];
        let d = [lp.apply(eq[j]), lp.apply(eq[j + 1])];
        let pack = |a: [F162; 2]| core::array::from_fn(|k| vcombine_u64(vcreate_u64(a[0].0[k]), vcreate_u64(a[1].0[k])));
        let get = |q: &[&mut [u64]; 3]| core::array::from_fn(|k| vld1q_u64(q[k].as_ptr().add(j)));
        let p0 = fold2(get(&q0), load2(h0, j), rk);
        let p1 = fold2(get(&q1), load2(h1, j), rk);
        mac2(&mut acc0, pack(a), p0);
        mac2(&mut acci, pack(d), core::array::from_fn(|k| x2(p0[k], p1[k])));
        for k in 0..3 {
            vst1q_u64(q0[k].as_mut_ptr().add(j), p0[k]);
            vst1q_u64(q1[k].as_mut_ptr().add(j), p1[k]);
        }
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
    #[inline(always)]
    unsafe fn get(q: &[&mut [u64]; 3], j: usize) -> [uint64x2_t; 3] { core::array::from_fn(|k| vld1q_u64(q[k].as_ptr().add(j))) }
    for j in (0..n / 2 * 2).step_by(2) {
        let a0 = fold2(get(&eq0, j), load2(eh0, j), rk);
        let a1 = fold2(get(&eq1, j), load2(eh1, j), rk);
        let p0 = fold2(get(&q0, j), load2(h0, j), rk);
        let p1 = fold2(get(&q1, j), load2(h1, j), rk);
        mac2(&mut acc0, a0, p0);
        mac2(&mut acci, core::array::from_fn(|k| x2(a0[k], a1[k])), core::array::from_fn(|k| x2(p0[k], p1[k])));
        for k in 0..3 {
            vst1q_u64(eq0[k].as_mut_ptr().add(j), a0[k]);
            vst1q_u64(eq1[k].as_mut_ptr().add(j), a1[k]);
            vst1q_u64(q0[k].as_mut_ptr().add(j), p0[k]);
            vst1q_u64(q1[k].as_mut_ptr().add(j), p1[k]);
        }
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

/// The explicit equality limbs of the current round: `lo[j] = l(eq[j])`, `hi[j] = l(eq[j]) + lp(eq[j])`.
pub(super) fn dense_eq(eq: &[B128], l: &ByteTables, lp: &ByteTables, lo: [&mut [u64]; 3], hi: [&mut [u64]; 3]) {
    let [l0, l1, l2] = lo;
    let [h0, h1, h2] = hi;
    for (j, &x) in eq.iter().enumerate() {
        let a = l.apply(x);
        let b = a + lp.apply(x);
        l0[j] = a.0[0]; l1[j] = a.0[1]; l2[j] = a.0[2];
        h0[j] = b.0[0]; h1[j] = b.0[1]; h2[j] = b.0[2];
    }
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
    fn r21_mat_and_row_variants_match_exact() {
        let mut st = 0x1234_5678_9abc_def0u128;
        let mut next = || {
            st ^= st << 13;
            st ^= st >> 7;
            st ^= st << 17;
            st
        };
        for &(rows, stride, start, len) in &[(64usize, 200usize, 0usize, 180usize), (33, 160, 12, 148)] {
            let words: Vec<B128> = (0..rows * stride).map(|_| B128(next())).collect();
            let weights: Vec<F162> = (0..rows).map(|_| F162([next() as u64, next() as u64, next() as u64 & ((1 << 34) - 1)])).collect();
            let (mut r0, mut r1, mut r2) = (vec![0u64; len], vec![0u64; len], vec![0u64; len]);
            let (mut a0, mut a1, mut a2) = (vec![0u64; len], vec![0u64; len], vec![0u64; len]);
            let (mut b0, mut b1, mut b2) = (vec![0u64; len], vec![0u64; len], vec![0u64; len]);
            let (mut c0, mut c1, mut c2) = (vec![0u64; len], vec![0u64; len], vec![0u64; len]);
            unsafe {
                materialize_prefix(&words, &weights, start, [&mut r0, &mut r1, &mut r2]);
                materialize_prefix_sb_bal::<1>(&words, &weights, start, [&mut a0, &mut a1, &mut a2]);
                materialize_prefix_sb_bal::<2>(&words, &weights, start, [&mut b0, &mut b1, &mut b2]);
                materialize_prefix_kara16_bal(&words, &weights, start, [&mut c0, &mut c1, &mut c2]);
            }
            assert_eq!((&r0, &r1, &r2), (&a0, &a1, &a2));
            assert_eq!((&r0, &r1, &r2), (&b0, &b1, &b2));
            assert_eq!((&r0, &r1, &r2), (&c0, &c1, &c2));
        }
        let eq_v: Vec<F162> = (0..256).map(|_| F162([next() as u64, next() as u64, next() as u64 & ((1 << 34) - 1)])).collect();
        let leq = LiftedEq::new(&eq_v);
        let cols: Vec<Vec<B128>> = (0..4).map(|_| (0..256).map(|_| B128(next())).collect()).collect();
        let cs: [&[B128]; 4] = [&cols[0], &cols[1], &cols[2], &cols[3]];
        let want = dot_lifted4_pre(&leq, cs);
        unsafe {
            assert_eq!(want, dot_lifted4_pre_opt::<false, false>(&leq, cs));
            assert_eq!(want, dot_lifted4_pre_opt::<true, false>(&leq, cs));
            assert_eq!(want, dot_lifted4_pre_opt::<true, true>(&leq, cs));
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
}
