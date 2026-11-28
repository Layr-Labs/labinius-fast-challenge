//! Folded eight-lane inverse at 17,497, with 324^-1 in the slot products.
//! The hot argument bound is 8,887. See range.py for the stage intervals.
use std::arch::aarch64::*;

pub const P: i16 = 17497;
pub const N: usize = 648;
pub const INPUT_BOUND: i16 = 8887;
pub type Row = [int16x8_t; N];
include!("twiddles.rs");

#[inline(always)]
unsafe fn mls(mut lo: int16x8_t, q: int16x8_t, k: int16x8_t) -> int16x8_t {
    core::arch::asm!("mls {lo:v}.8h, {q:v}.8h, {k:v}.h[0]",
        lo = inout(vreg) lo, q = in(vreg) q, k = in(vreg_low16) k,
        options(pure, nomem, nostack, preserves_flags));
    lo
}

#[inline(always)]
unsafe fn mul<const W: i32, const Q: i32>(a: int16x8_t, t: int16x8_t, k: int16x8_t) -> int16x8_t {
    mls(vmulq_laneq_s16::<W>(a, t), vqrdmulhq_laneq_s16::<Q>(a, t), k)
}

#[inline(always)]
unsafe fn r14(a: int16x8_t, k: int16x8_t) -> int16x8_t {
    mls(a, vrshrq_n_s16::<14>(a), k)
}

#[inline(always)]
pub unsafe fn center(a: int16x8_t, k: int16x8_t) -> int16x8_t {
    // Exact for all 65,536 halfwords. The reciprocal is 7671 / 2^27.
    mls(a, vrshrq_n_s16::<12>(vqdmulhq_laneq_s16::<1>(a, k)), k)
}

#[inline(always)]
pub(crate) unsafe fn constants() -> int16x8_t {
    // Modulus, centering reciprocal, Montgomery epsilon, its low-word
    // multiplier, and the Barrett pair for epsilon.
    vld1q_s16([P, 7671, -457, 17679, -4720, -8840, 0, 0].as_ptr())
}

#[inline(always)]
unsafe fn r3<const REDUCE: bool, const MONT: bool>(
    a: int16x8_t, b: int16x8_t, c: int16x8_t, t: int16x8_t, k: int16x8_t,
) -> (int16x8_t, int16x8_t, int16x8_t) {
    let d = vsubq_s16(b, c);
    let e = if MONT {
        let u = vmulq_laneq_s16::<3>(d, k);
        vhsubq_s16(vqdmulhq_laneq_s16::<2>(d, k), vqdmulhq_laneq_s16::<0>(u, k))
    } else {
        mul::<4, 5>(d, k, k)
    };
    let a0 = r14(vaddq_s16(vaddq_s16(a, b), c), k);
    let b0 = mul::<0, 1>(vaddq_s16(vsubq_s16(a, c), e), t, k);
    let c0 = mul::<2, 3>(vsubq_s16(vsubq_s16(a, b), e), t, k);
    if REDUCE { (a0, r14(b0, k), r14(c0, k)) } else { (a0, b0, c0) }
}

#[inline(always)]
unsafe fn r2(a: int16x8_t, b: int16x8_t, t: int16x8_t, k: int16x8_t) -> (int16x8_t, int16x8_t) {
    (r14(vaddq_s16(a, b), k), mul::<0, 1>(vsubq_s16(a, b), t, k))
}

#[inline(always)]
unsafe fn r3_level<const ROWS: usize, const LEN: usize, const START: usize, const REDUCE: bool>(
    xs: [*mut int16x8_t; ROWS], k: int16x8_t,
) {
    for n in 0..N / (3 * LEN) {
        let t = vld1q_s16(R3.get_unchecked(START + n).as_ptr());
        let base = 3 * LEN * n;
        for j0 in (0..LEN).step_by(3) {
            for &p in &xs {
                let at = p.add(base + j0);
                let v: [[int16x8_t; 3]; 3] =
                    core::array::from_fn(|q| core::array::from_fn(|i| *at.add(q + LEN * i)));
                let w = v.map(|[a, b, c]| r3::<REDUCE, true>(a, b, c, t, k));
                for (q, &(a, b, c)) in w.iter().enumerate() {
                    *at.add(q) = a;
                    *at.add(q + LEN) = b;
                    *at.add(q + 2 * LEN) = c;
                }
            }
        }
    }
}

#[inline(always)]
unsafe fn prefix<const ROWS: usize, const CHECKED: bool>(
    xs: [*mut int16x8_t; ROWS], mut input: impl FnMut(usize, usize) -> int16x8_t,
    k: int16x8_t,
) {
    for m in 0..72 {
        let base = 9 * m;
        let mut v: [[int16x8_t; 9]; ROWS] = core::array::from_fn(|h|
            core::array::from_fn(|i| {
                let x = input(h, base + i);
                if CHECKED { center(x, k) } else { x }
            }));
        for g in 0..3 {
            let t = vld1q_s16(R3.get_unchecked(3 * m + g).as_ptr());
            for w in &mut v {
                (w[3 * g], w[3 * g + 1], w[3 * g + 2]) =
                    r3::<true, false>(w[3 * g], w[3 * g + 1], w[3 * g + 2], t, k);
            }
        }
        let t = vld1q_s16(R3.get_unchecked(216 + m).as_ptr());
        for j in 0..3 {
            for w in &mut v {
                (w[j], w[j + 3], w[j + 6]) = r3::<true, true>(w[j], w[j + 3], w[j + 6], t, k);
            }
        }
        for (p, w) in xs.iter().zip(v) {
            for (i, y) in w.into_iter().enumerate() {
                *p.add(base + i) = y;
            }
        }
    }
    r3_level::<ROWS, 9, 288, true>(xs, k);
    r3_level::<ROWS, 27, 312, false>(xs, k);
}

#[inline(always)]
unsafe fn endpoint<const ROWS: usize>(
    xs: [*const int16x8_t; ROWS], mut output: impl FnMut(usize, usize, int16x8_t), k: int16x8_t,
) {
    let t2: [int16x8_t; 4] = core::array::from_fn(|n| vld1q_s16(R2[n].as_ptr()));
    let t1: [int16x8_t; 2] = core::array::from_fn(|n| vld1q_s16(R2[4 + n].as_ptr()));
    let uv = vld1q_s16(UNSPLIT.as_ptr());
    for j in 0..81 {
        let mut v: [[int16x8_t; 8]; ROWS] = core::array::from_fn(|h|
            core::array::from_fn(|i| *xs[h].add(j + 81 * i)));
        for w in &mut v {
            for n in 0..4 {
                (w[2 * n], w[2 * n + 1]) = r2(w[2 * n], w[2 * n + 1], t2[n], k);
            }
        }
        for w in &mut v {
            for n in 0..2 {
                for h in 0..2 {
                    (w[4 * n + h], w[4 * n + h + 2]) = r2(w[4 * n + h], w[4 * n + h + 2], t1[n], k);
                }
            }
        }
        for w in &mut v {
            for i in 0..4 {
                let u = w[i];
                let d = vsubq_s16(u, w[i + 4]);
                // Two products keep both results in range before the mean.
                w[i] = vsubq_s16(u, mul::<2, 3>(d, uv, k));
                w[i + 4] = mul::<0, 1>(d, uv, k);
            }
        }
        for (h, w) in v.into_iter().enumerate() {
            for (i, y) in w.into_iter().enumerate() {
                output(h, j + 81 * i, y);
            }
        }
    }
}

/// With CHECKED=false, every input lane must lie in +/-INPUT_BOUND.
/// CHECKED=true accepts all halfwords. Scratch, input and outputs must
/// be disjoint. The callback must subtract only centered means before
/// calling center, or call center directly for the base row.
#[inline(always)]
pub unsafe fn inverse_io<const ROWS: usize, const CHECKED: bool>(
    x: [&mut Row; ROWS], input: impl FnMut(usize, usize) -> int16x8_t,
    mut output: impl FnMut(usize, usize, int16x8_t, int16x8_t),
) {
    let k = constants();
    let xs = x.map(|row| row.as_mut_ptr());
    prefix::<ROWS, CHECKED>(xs, input, k);
    endpoint(xs.map(|row| row.cast_const()), |h, s, v| output(h, s, v, k), k);
}

/// Replay levels 2, 1 and the trinomial unsplit from one saved level-3 row.
#[inline(always)]
pub unsafe fn replay(x: &Row, mut output: impl FnMut(usize, int16x8_t, int16x8_t)) {
    let k = constants();
    endpoint([x.as_ptr()], |_, s, v| output(s, v, k), k);
}
