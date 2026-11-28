// Generated from the promoted five-digit ARM general sink. See generate.py.
use std::arch::aarch64::*;

pub const N: usize = 648;
pub const ROWS: usize = 5;
pub const DIGITS: usize = ROWS - 1;
pub const LOCK: usize = 8;
pub const CHUNK: usize = 128;
const PASS: usize = 4;
pub const P1: i32 = 17497;
const SHIFT: i32 = 24;
const FOLD_COEFF: i32 = -2407;
const V31: i32 = 122734;

const KEY_ABS: i64 = (P1 / 2) as i64;
const WITNESS_ABS: i64 = 1 << 15;
const MAX_BASE: i64 = 4096 * KEY_ABS * WITNESS_ABS;
const _: () = {
    assert!(LOCK as i64 / 2 * KEY_ABS * WITNESS_ABS < i32::MAX as i64);
    assert!(MAX_BASE < 1 << 41);
    let h = (MAX_BASE + (1 << (SHIFT - 1))) >> SHIFT;
    let folded = (1 << (SHIFT - 1)) + h * -(FOLD_COEFF as i64);
    assert!(folded < i32::MAX as i64);
};

/// The accumulators of slot `s`, row `r`: `acc[idx..idx + 4]`, two columns per `i64` pair.
#[inline(always)]
const fn idx(s: usize, r: usize) -> usize {
    (s * ROWS + r) * 4
}

/// `acc[q] += ` the four-term dot product per `i64` lane of `a[q]` with the low half of `key`, and
/// of `b[q]` with the high half: SVE's indexed halfword `sdot`, eight products an instruction.
/// With SVE the sums go through [`sink`]; this is the reference for its operand order.
#[cfg(target_feature = "sve")]
#[allow(dead_code)]
#[inline(always)]
unsafe fn dot(acc: *mut int64x2_t, a: &[int16x8_t; 4], b: &[int16x8_t; 4], key: int16x8_t) {
    let (mut s0, mut s1, mut s2, mut s3) = (*acc, *acc.add(1), *acc.add(2), *acc.add(3));
    core::arch::asm!(
        "sdot z0.d, z4.h, z12.h[0]", "sdot z1.d, z5.h, z12.h[0]",
        "sdot z2.d, z6.h, z12.h[0]", "sdot z3.d, z7.h, z12.h[0]",
        "sdot z0.d, z8.h, z12.h[1]", "sdot z1.d, z9.h, z12.h[1]",
        "sdot z2.d, z10.h, z12.h[1]", "sdot z3.d, z11.h, z12.h[1]",
        inout("v0") s0, inout("v1") s1, inout("v2") s2, inout("v3") s3,
        in("v4") a[0], in("v5") a[1], in("v6") a[2], in("v7") a[3],
        in("v8") b[0], in("v9") b[1], in("v10") b[2], in("v11") b[3],
        in("v12") key,
        options(pure, nomem, nostack, preserves_flags)
    );
    (*acc, *acc.add(1), *acc.add(2), *acc.add(3)) = (s0, s1, s2, s3);
}

/// The same sums without SVE, for development on other AArch64 hosts.
#[cfg(not(target_feature = "sve"))]
#[inline(always)]
unsafe fn dot(acc: *mut int64x2_t, a: &[int16x8_t; 4], b: &[int16x8_t; 4], key: int16x8_t) {
    let (k0, k1) = (vget_low_s16(key), vget_high_s16(key));
    for q in 0..4 {
        let pair = |v: int16x8_t, k: int16x4_t| {
            let (lo, hi) = (vmull_s16(vget_low_s16(v), k), vmull_s16(vget_high_s16(v), k));
            vcombine_s64(vdup_n_s64(vaddlvq_s32(lo)), vdup_n_s64(vaddlvq_s32(hi)))
        };
        *acc.add(q) = vaddq_s64(vaddq_s64(*acc.add(q), pair(a[q], k0)), pair(b[q], k1));
    }
}

/// Key groups (tiles of [`LOCK`] elements) per sweep of [`sink`] over the accumulators.
const SINK: usize = CHUNK / LOCK;
/// Elements transformed per sweep: up to eight tiles, each accumulator read and written once.
pub const SWEEP: usize = SINK * LOCK;
const _: () = assert!(CHUNK % SWEEP == 0 && SWEEP % PASS == 0);

pub type NarrowedDigits = [[int16x8_t; N]; DIGITS];

#[cfg(any(target_feature = "sve", test))]
static NARROW_COEFFICIENTS: [i32; 4] = [FOLD_COEFF - (1 << SHIFT), V31, P1 as i32, 0];

/// The two four-lane halves of [`narrow_digit`]. v0 holds its three constants.
/// The caller supplies four consecutive accumulator vectors in column order.
#[cfg(any(target_feature = "sve", test))]
macro_rules! narrow_terminal_row {
    ($a:literal, $b:literal, $c:literal, $d:literal, $offset:literal) => {
        concat!(
            "rshrn v1.2s, v", $a, ".2d, #24\n",
            "rshrn2 v1.4s, v", $b, ".2d, #24\n",
            "uzp1 v2.4s, v", $a, ".4s, v", $b, ".4s\n",
            "mla v2.4s, v1.4s, v0.s[0]\n",
            "sqrdmulh v4.4s, v2.4s, v0.s[1]\n",
            "mls v2.4s, v4.4s, v0.s[2]\n",
            "rshrn v1.2s, v", $c, ".2d, #24\n",
            "rshrn2 v1.4s, v", $d, ".2d, #24\n",
            "uzp1 v3.4s, v", $c, ".4s, v", $d, ".4s\n",
            "mla v3.4s, v1.4s, v0.s[0]\n",
            "sqrdmulh v4.4s, v3.4s, v0.s[1]\n",
            "mls v3.4s, v4.4s, v0.s[2]\n",
            "uzp1 v3.8h, v2.8h, v3.8h\n",
            "str q3, [{compact}, #", $offset, "]"
        )
    };
}

/// Accumulate all five rows of each slot together. Registers z8-z27 hold the
/// four column pairs of each row. z0-z4 hold the five indexed key operands.
/// Load each witness once and use it for all five rows before loading the next.
/// Keep the slot loop inside the assembler so the callee saves occur once per sweep.
#[cfg(target_feature = "sve")]
#[inline(never)]
unsafe fn sink_sve<const FRESH: bool, const TERMINAL: bool>(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    compact: *mut int16x8_t,
) {
    const XS: usize = N * 16;
    const KS: usize = N * ROWS * LOCK * 2;
    const _: () = assert!(ROWS == 5 && LOCK == 8);
    debug_assert!(acc.len() == ROWS * 4 * N && (1..=SINK).contains(&groups));
    macro_rules! run {
        ([$($init:literal),* $(,)?], [$($post:expr),* $(,)?], $($extra:tt)*) => {
            core::arch::asm!(
                "2:",
                "ldp q8, q9, [{a}, #0]",
                "ldp q10, q11, [{a}, #32]",
                $( $init, )*
                "mov {zp}, {z}",
                "mov {kp}, {k}",
                "mov {n}, {groups}",
                "3:",
                "ldp q0, q1, [{kp}]",
                "ldp q2, q3, [{kp}, #32]",
                "ldr q4, [{kp}, #64]",
                "ldr q6, [{zp}]",
                "ldr q7, [{zp}, #{xs1}]",
                "sdot z8.d, z6.h, z0.h[0]",
                "sdot z9.d, z7.h, z0.h[0]",
                "sdot z12.d, z6.h, z1.h[0]",
                "sdot z13.d, z7.h, z1.h[0]",
                "sdot z16.d, z6.h, z2.h[0]",
                "sdot z17.d, z7.h, z2.h[0]",
                "sdot z20.d, z6.h, z3.h[0]",
                "sdot z21.d, z7.h, z3.h[0]",
                "sdot z24.d, z6.h, z4.h[0]",
                "sdot z25.d, z7.h, z4.h[0]",
                "ldr q6, [{zp}, #{xs2}]",
                "ldr q7, [{zp}, #{xs3}]",
                "add {zp}, {zp}, {xs4}",
                "sdot z10.d, z6.h, z0.h[0]",
                "sdot z11.d, z7.h, z0.h[0]",
                "sdot z14.d, z6.h, z1.h[0]",
                "sdot z15.d, z7.h, z1.h[0]",
                "sdot z18.d, z6.h, z2.h[0]",
                "sdot z19.d, z7.h, z2.h[0]",
                "sdot z22.d, z6.h, z3.h[0]",
                "sdot z23.d, z7.h, z3.h[0]",
                "sdot z26.d, z6.h, z4.h[0]",
                "sdot z27.d, z7.h, z4.h[0]",
                "ldr q6, [{zp}]",
                "ldr q7, [{zp}, #{xs1}]",
                "sdot z8.d, z6.h, z0.h[1]",
                "sdot z9.d, z7.h, z0.h[1]",
                "sdot z12.d, z6.h, z1.h[1]",
                "sdot z13.d, z7.h, z1.h[1]",
                "sdot z16.d, z6.h, z2.h[1]",
                "sdot z17.d, z7.h, z2.h[1]",
                "sdot z20.d, z6.h, z3.h[1]",
                "sdot z21.d, z7.h, z3.h[1]",
                "sdot z24.d, z6.h, z4.h[1]",
                "sdot z25.d, z7.h, z4.h[1]",
                "ldr q6, [{zp}, #{xs2}]",
                "ldr q7, [{zp}, #{xs3}]",
                "add {zp}, {zp}, {xs4}",
                "add {kp}, {kp}, {ks}",
                "sdot z10.d, z6.h, z0.h[1]",
                "sdot z11.d, z7.h, z0.h[1]",
                "sdot z14.d, z6.h, z1.h[1]",
                "sdot z15.d, z7.h, z1.h[1]",
                "sdot z18.d, z6.h, z2.h[1]",
                "sdot z19.d, z7.h, z2.h[1]",
                "sdot z22.d, z6.h, z3.h[1]",
                "sdot z23.d, z7.h, z3.h[1]",
                "sdot z26.d, z6.h, z4.h[1]",
                "sdot z27.d, z7.h, z4.h[1]",
                "subs {n}, {n}, #1",
                "b.ne 3b",
                "stp q8, q9, [{a}, #0]",
                "stp q10, q11, [{a}, #32]",
                $($post,)*
                "add {a}, {a}, #320",
                "add {z}, {z}, #16",
                "add {k}, {k}, #80",
                "subs {slots}, {slots}, #1",
                "b.ne 2b",
                a = inout(reg) acc.as_mut_ptr() => _,
                z = inout(reg) xs.as_ptr() => _,
                k = inout(reg) keys => _,
                slots = inout(reg) N => _,
                groups = in(reg) groups,
                xs4 = in(reg) 4 * XS,
                ks = in(reg) KS,
                xs1 = const XS,
                xs2 = const 2 * XS,
                xs3 = const 3 * XS,
                zp = out(reg) _,
                kp = out(reg) _,
                n = out(reg) _,
                $($extra)*
                out("v0") _, out("v1") _, out("v2") _, out("v3") _,
                out("v4") _, out("v6") _, out("v7") _,
                out("v8") _, out("v9") _, out("v10") _, out("v11") _,
                out("v12") _, out("v13") _, out("v14") _, out("v15") _,
                out("v16") _, out("v17") _, out("v18") _, out("v19") _,
                out("v20") _, out("v21") _, out("v22") _, out("v23") _,
                out("v24") _, out("v25") _, out("v26") _, out("v27") _,
                options(nostack)
            )
        };
    }
    macro_rules! run_with_init {
        ([$($post:expr),* $(,)?], $($extra:tt)*) => {{
            if FRESH {
                run!([
                    "movi v12.16b, #0", "movi v13.16b, #0",
                    "movi v14.16b, #0", "movi v15.16b, #0",
                    "movi v16.16b, #0", "movi v17.16b, #0",
                    "movi v18.16b, #0", "movi v19.16b, #0",
                    "movi v20.16b, #0", "movi v21.16b, #0",
                    "movi v22.16b, #0", "movi v23.16b, #0",
                    "movi v24.16b, #0", "movi v25.16b, #0",
                    "movi v26.16b, #0", "movi v27.16b, #0",
                ], [$($post),*], $($extra)*);
            } else {
                run!([
                    "ldp q12, q13, [{a}, #64]", "ldp q14, q15, [{a}, #96]",
                    "ldp q16, q17, [{a}, #128]", "ldp q18, q19, [{a}, #160]",
                    "ldp q20, q21, [{a}, #192]", "ldp q22, q23, [{a}, #224]",
                    "ldp q24, q25, [{a}, #256]", "ldp q26, q27, [{a}, #288]",
                ], [$($post),*], $($extra)*);
            }
        }};
    }
    if TERMINAL {
        run_with_init!([
            "ldr q0, [{coefficients}]",
            narrow_terminal_row!(12, 13, 14, 15, "0"),
            narrow_terminal_row!(16, 17, 18, 19, "{row1}"),
            narrow_terminal_row!(20, 21, 22, 23, "{row2}"),
            narrow_terminal_row!(24, 25, 26, 27, "{row3}"),
            "add {compact}, {compact}, #16",
        ],
            coefficients = in(reg) NARROW_COEFFICIENTS.as_ptr(),
            compact = inout(reg) compact => _,
            row1 = const 16 * N, row2 = const 32 * N, row3 = const 48 * N,
        );
    } else {
        run_with_init!([
            "stp q12, q13, [{a}, #64]",
            "stp q14, q15, [{a}, #96]",
            "stp q16, q17, [{a}, #128]",
            "stp q18, q19, [{a}, #160]",
            "stp q20, q21, [{a}, #192]",
            "stp q22, q23, [{a}, #224]",
            "stp q24, q25, [{a}, #256]",
            "stp q26, q27, [{a}, #288]",
        ],);
    }
}

#[cfg(target_feature = "sve")]
#[inline(always)]
pub unsafe fn sink<const FRESH: bool>(xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize) {
    sink_sve::<FRESH, false>(xs, keys, acc, groups, core::ptr::null_mut());
}

#[cfg(target_feature = "sve")]
#[inline(always)]
pub unsafe fn sink_terminal<const FRESH: bool>(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    narrowed: &mut NarrowedDigits,
) {
    sink_sve::<FRESH, true>(xs, keys, acc, groups, narrowed.as_mut_ptr().cast());
}

#[cfg(not(target_feature = "sve"))]
#[inline(never)]
pub unsafe fn sink_terminal<const FRESH: bool>(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    narrowed: &mut NarrowedDigits,
) {
    sink::<FRESH>(xs, keys, acc, groups);
    for (d, row) in narrowed.iter_mut().enumerate() {
        narrow_digits(acc, d + 1, row);
    }
}

/// Keep the base row in wide storage across chunks. Convert the digit rows
/// at the terminal sweep. A later chunk initializes those rows afresh.
/// The same products for development on AArch64 hosts without SVE.
#[cfg(not(target_feature = "sve"))]
#[inline(never)]
pub unsafe fn sink<const FRESH: bool>(xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize) {
    debug_assert!(acc.len() == ROWS * 4 * N && (1..=SINK).contains(&groups));
    let accp = acc.as_mut_ptr();
    for g in 0..groups {
        let tile = keys.add(g * N * ROWS * LOCK);
        for s in 0..N {
            let y: [int16x8_t; LOCK] = core::array::from_fn(|i| *xs[LOCK * g + i].get_unchecked(s));
            let (a, b): (&[int16x8_t; 4], &[int16x8_t; 4]) = (&*(y.as_ptr() as *const _), &*(y.as_ptr().add(4) as *const _));
            for r in 0..ROWS {
                if FRESH && g == 0 && r > 0 {
                    for q in 0..4 {
                        *accp.add(idx(s, r) + q) = vdupq_n_s64(0);
                    }
                }
                dot(accp.add(idx(s, r)), a, b, vld1q_s16(tile.add((s * ROWS + r) * LOCK)));
            }
        }
    }
}

/// Exact signed split of a digit sum into h*2^24 + l, with h rounded.
/// Folding h and reducing in i32 gives a residue with magnitude at most 8792.
/// Applying the same helper to a full-length base row gives a bound of 9312.
#[inline(always)]
unsafe fn narrow_digits(acc: &[int64x2_t], r: usize, out: &mut [int16x8_t; N]) {
    for (s, o) in out.iter_mut().enumerate() {
        *o = narrow_digit(acc, s, r);
    }
}

/// Slot `s` of [`narrow_digits`].
#[inline(always)]
pub unsafe fn narrow_digit(acc: &[int64x2_t], s: usize, r: usize) -> int16x8_t {
    // The wrapping MLA recovers the representable i32 l + h*FOLD_COEFF.
    let c = vdupq_n_s32(FOLD_COEFF - (1 << SHIFT));
    let half = |a: int64x2_t, b: int64x2_t| -> int32x4_t {
        let h = vrshrn_high_n_s64::<SHIFT>(vrshrn_n_s64::<SHIFT>(a), b);
        let l = vmovn_high_s64(vmovn_s64(a), b);
        let t = vmlaq_s32(l, h, c);
        vmlsq_n_s32(t, vqrdmulhq_n_s32(t, V31), P1 as i32)
    };
    let at = idx(s, r);
    let lo = half(*acc.get_unchecked(at), *acc.get_unchecked(at + 1));
    let hi = half(*acc.get_unchecked(at + 2), *acc.get_unchecked(at + 3));
    vmovn_high_s32(vmovn_s32(lo), hi)
}

