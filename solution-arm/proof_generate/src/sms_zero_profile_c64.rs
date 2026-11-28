use super::super::profile::{self, Phase::*};
// Two side evaluations per coefficient class modulo 487.
// Every certified digit polynomial vanishes at both evaluations.
use super::{repair, Repair, N, P1};
use std::arch::aarch64::*;

const Q: i32 = 487;
const HALF_Q: i32 = Q / 2;
const P: i32 = P1 as i32;
const P_SQUARE: i64 = (P as i64) * (P as i64);
const POSITIONS: usize = N / 4;
const INV_P: i32 = 205;
const _: () = assert!(P * INV_P % Q == 1 && N == 648);

pub(super) type MeanSide = [[i16; 2]; 4];

const fn center_side(x: i32) -> i16 {
    ((x + HALF_Q).rem_euclid(Q) - HALF_Q) as i16
}

const fn powers() -> [[i16; 2]; POSITIONS] {
    let mut table = [[0; 2]; POSITIONS];
    let (mut a, mut b) = (1, 1);
    let mut i = 0;
    while i < POSITIONS {
        table[i] = [center_side(a), center_side(b)];
        a = a * 485 % Q;
        b = b * 243 % Q;
        i += 1;
    }
    table
}
static POWERS: [[i16; 2]; POSITIONS] = powers();

pub(super) fn mean_side(mean: &[i64]) -> MeanSide {
    std::array::from_fn(|j| {
        std::array::from_fn(|side| {
            let sum = (0..POSITIONS)
                .map(|i| mean[4 * i + j] * i64::from(POWERS[i][side]))
                .sum::<i64>();
            center_side(sum.rem_euclid(i64::from(Q)) as i32)
        })
    })
}

// A signed nonzero index stores the sign and (one-based) position of a power.
const fn indices() -> [i16; Q as usize] {
    let mut index = [0; Q as usize];
    let mut i = 0;
    while i < POSITIONS {
        let a = (POWERS[i][0] as i32).rem_euclid(Q) as usize;
        let b = Q as usize - a;
        assert!(index[a] == 0 && index[b] == 0);
        index[a] = (i + 1) as i16;
        index[b] = -index[a];
        i += 1;
    }
    index
}
static INDICES: [i16; Q as usize] = indices();

const fn squares_and_inverses() -> ([i16; Q as usize], [i32; Q as usize]) {
    let mut roots = [-1; Q as usize];
    let mut inv = [0; Q as usize];
    let mut i = 0;
    while i < Q {
        roots[(i * i % Q) as usize] = i as i16;
        if i == 1 {
            inv[i as usize] = 1;
        } else if i > 1 {
            inv[i as usize] = Q - ((Q / i) * inv[(Q % i) as usize]) % Q;
        }
        i += 1;
    }
    (roots, inv)
}
static FIELD: ([i16; Q as usize], [i32; Q as usize]) = squares_and_inverses();

#[inline]
fn positions(s: i32, t: i32) -> Option<[i16; 2]> {
    if s == 0 || t == 0 {
        return (s == 0 && t == 0).then_some([0, 0]);
    }
    let single = INDICES[s as usize];
    if s * t % Q == 1 && single != 0 {
        return Some([single, 0]);
    }
    // For two signed powers x,y, s=x+y and t=x^-1+y^-1, so xy=s/t.
    let delta = (s * s - 4 * s * FIELD.1[t as usize]).rem_euclid(Q);
    let root = i32::from(FIELD.0[delta as usize]);
    if root < 0 {
        return None;
    }
    let half = (Q + 1) / 2;
    let x = INDICES[((s + root) * half % Q) as usize];
    let y = INDICES[((s - root) * half).rem_euclid(Q) as usize];
    (x != 0 && y != 0 && x.abs() != y.abs()).then_some([x, y])
}

#[inline]
fn slot(index: i16, class: usize) -> usize {
    4 * (usize::from(index.unsigned_abs()) - 1) + class
}

fn has_margin(r: &[[i16; 8]; N], class: usize, lane: usize, positions: [i16; 2]) -> bool {
    // The checks have minimum integer L1 distance five. At least (5 - weight)
    // of the cheapest unit moves are necessary for any alternative lift.
    let mut count = 5;
    let mut cost = 0;
    for index in positions.into_iter().filter(|&index| index != 0) {
        count -= 1;
        let value = i64::from(r[slot(index, class)][lane]);
        cost += P_SQUARE + 2 * i64::from(P) * i64::from(index.signum()) * value;
    }
    let mut top = [0i32; 5];
    for i in (class..N).step_by(4) {
        let mut value = i32::from(r[i][lane]).abs();
        if value <= top[count - 1] {
            continue;
        }
        for rank in &mut top[..count] {
            if value > *rank {
                std::mem::swap(&mut value, rank);
            }
        }
    }
    let rank = count as i64 * P_SQUARE - 2 * i64::from(P) * i64::from(top.iter().sum::<i32>());
    8 * (rank - cost) > P_SQUARE
}

#[inline]
unsafe fn repair_class(r: &[[i16; 8]; N], class: usize, lane: usize, row: usize, ctx: &Repair, dev: *mut i32) {
    profile::count(WholeClass);
    for k in (class..N).step_by(4) {
        let exact = repair(ctx.words[lane], ctx.a, ctx.c, row, k) as i32;
        let delta = exact - i32::from(r[k][lane]);
        debug_assert_eq!(delta % P, 0);
        *dev.add(8 * k + lane) += delta;
    }
}

// The rounded reciprocal detects every multiple of 487 exactly in the dot
// bound. A dirty residue is reduced canonically before the scalar solve.
#[inline(always)]
unsafe fn narrow(x: int32x4_t) -> int32x4_t {
    const RECIP: i32 = (((1i64 << 31) + Q as i64 / 2) / Q as i64) as i32;
    const _: () = assert!(POSITIONS as i64 * HALF_Q as i64 * (P / 2) as i64 + HALF_Q as i64 <= 192_000_000);
    const _: () = assert!((Q as i64 * RECIP as i64 - (1i64 << 31)).abs() * 192_000_000 < (1i64 << 30) * Q as i64);
    vmlsq_n_s32(x, vqrdmulhq_n_s32(x, RECIP), Q)
}

#[cold]
#[inline(never)]
unsafe fn recover(
    r: &[[i16; 8]; N], class: usize, left: [int32x4_t; 2], right: [int32x4_t; 2],
    row: usize, ctx: &Repair, dev: *mut i32,
) {
    let left: [i32; 8] = std::mem::transmute(left);
    let right: [i32; 8] = std::mem::transmute(right);
    for lane in 0..8 {
        if ctx.words[lane].1 == 0 || (left[lane] == 0 && right[lane] == 0) {
            continue;
        }
        profile::count(ColdClass);
        let s = (-left[lane] * INV_P).rem_euclid(Q);
        let t = (-right[lane] * INV_P).rem_euclid(Q);
        if let Some(indices) = positions(s, t).filter(|indices| has_margin(r, class, lane, *indices)) {
            for index in indices.into_iter().filter(|&index| index != 0) {
                let k = slot(index, class);
                *dev.add(8 * k + lane) += P * i32::from(index.signum());
            }
        } else {
            repair_class(r, class, lane, row, ctx, dev);
        }
    }
}

#[inline(never)]
pub(super) unsafe fn scan(
    row: usize, r: &[int16x8_t; N], mean: Option<&MeanSide>, ctx: &Repair, dev: *mut int32x4_t,
) {
    let _section = profile::Mark::new(profile::Phase::Scan);
    let r: &[[i16; 8]; N] = &*(r as *const _ as *const _);
    let wide = dev.cast::<i32>();
    let Some(mean) = mean else {
        for lane in 0..8 {
            if ctx.words[lane].1 != 0 {
                for class in 0..4 {
                    repair_class(r, class, lane, row, ctx, wide);
                }
            }
        }
        return;
    };
    for class in 0..4 {
        let [s, t] = mean[class].map(i32::from);
        let (mut sl, mut sh) = (vdupq_n_s32(s), vdupq_n_s32(s));
        let (mut tl, mut th) = (vdupq_n_s32(t), vdupq_n_s32(t));
        for (i, &[a, b]) in POWERS.iter().enumerate() {
            let v = vld1q_s16(r.get_unchecked(i * 4 + class).as_ptr());
            sl = vmlal_n_s16(sl, vget_low_s16(v), a);
            sh = vmlal_high_n_s16(sh, v, a);
            tl = vmlal_n_s16(tl, vget_low_s16(v), b);
            th = vmlal_high_n_s16(th, v, b);
        }
        let [sl, sh, tl, th] = [sl, sh, tl, th].map(|v| narrow(v));
        let any = vorrq_s32(vorrq_s32(sl, sh), vorrq_s32(tl, th));
        if vmaxvq_u32(vreinterpretq_u32_s32(any)) != 0 {
            recover(r, class, [sl, sh], [tl, th], row, ctx, wide);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_double_and_duplicate_positions() {
        assert_eq!(positions(0, 0), Some([0, 0]));
        assert!(positions(0, 1).is_none());
        for i in 0..POSITIONS {
            let [a, b] = POWERS[i].map(i32::from);
            assert_eq!(positions(a.rem_euclid(Q), b.rem_euclid(Q)), Some([i as i16 + 1, 0]));
            assert_eq!(positions((-a).rem_euclid(Q), (-b).rem_euclid(Q)), Some([-(i as i16) - 1, 0]));
            assert!(positions((2 * a).rem_euclid(Q), (2 * b).rem_euclid(Q)).is_none());
            for j in i + 1..POSITIONS {
                let [c, d] = POWERS[j].map(i32::from);
                for (u, v) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let mut got = positions((u * a + v * c).rem_euclid(Q), (u * b + v * d).rem_euclid(Q)).unwrap();
                    let mut want = [u as i16 * (i as i16 + 1), v as i16 * (j as i16 + 1)];
                    got.sort_unstable();
                    want.sort_unstable();
                    assert_eq!(got, want);
                }
            }
        }
    }

    #[test]
    fn guard_rejects_ambiguous_corrections() {
        let mut row = [[0i16; 8]; N];
        row[0][0] = -4860;
        assert!(has_margin(&row, 0, 0, [1, 0]));
        for k in (0..N).step_by(4) {
            row[k][0] = -4860;
        }
        assert!(!has_margin(&row, 0, 0, [1, 0]));
    }

    #[test]
    fn dirty_class_repairs_both_signed_wraps_and_skips_padding() {
        let elements = super::super::CHUNK;
        let a = super::super::matrix(elements, 2);
        let digit = 0;
        let k = N / 2;
        let mut words = vec![[[0u128; 4]; 2]; elements];
        let mut products = [[0i64; N + 511]; 2];
        for (m, words) in words.iter_mut().enumerate() {
            let key = &a.digits[(m * super::super::DIGITS + digit) * N..][..N];
            let at = |x| key.get(x).copied().unwrap_or(0);
            for i in 0..512 {
                let weight = i16::from(at(k.wrapping_sub(i))) + i16::from(at(2 * k - i));
                let lane = usize::from(weight < 0);
                words[lane][i % 4] |= 1u128 << (i / 4);
                for (j, &value) in key.iter().enumerate() {
                    products[lane][i + j] += i64::from(value);
                }
            }
        }
        for product in &mut products {
            for j in (N..product.len()).rev() {
                product[j - N / 2] += product[j];
                product[j - N] -= product[j];
            }
        }
        let ctx_words = std::array::from_fn(|lane| {
            if lane < 2 {
                (words[0][lane].as_ptr().cast::<u8>(), 128)
            } else {
                (super::super::ZERO_WORDS.as_ptr().cast::<u8>(), 0)
            }
        });
        let ctx = Repair { words: &ctx_words, a: &a, c: 0 };
        let mut centered = [[0i16; 8]; N];
        for (i, r) in centered.iter_mut().enumerate() {
            for lane in 0..2 {
                let exact = products[lane][i] - i64::from(a.mean_int[i]);
                r[lane] = crate::ntt::centered(exact, P1);
            }
        }
        assert!(products[0][k] - i64::from(a.mean_int[k]) > i64::from(P));
        assert!(products[1][k] - i64::from(a.mean_int[k]) < -i64::from(P));
        let mut dev = [[0i32; 8]; N];
        unsafe {
            // Two inconsistent side coordinates force exact repair.
            recover(&centered, k % 4, [vdupq_n_s32(0); 2], [vdupq_n_s32(1); 2],
                    digit, &ctx, dev.as_mut_ptr().cast());
        }
        for i in (k % 4..N).step_by(4) {
            for lane in 0..2 {
                assert_eq!(i64::from(centered[i][lane]) + i64::from(dev[i][lane]),
                           products[lane][i] - i64::from(a.mean_int[i]));
            }
            assert_eq!(dev[i][2..], [0; 6]);
        }
    }
}
