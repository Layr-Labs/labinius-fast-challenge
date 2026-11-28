use super::super::profile::{self, Phase::*};
// Two side evaluations per coefficient class modulo 487.
// Every certified digit polynomial vanishes at both evaluations.
use super::{parity, repair, Repair, DIGITS, N, P1};
use std::arch::aarch64::*;

const Q: i32 = 487;
const HALF_Q: i32 = Q / 2;
const P: i32 = P1 as i32;
const P_SQUARE: i64 = (P as i64) * (P as i64);
const POSITIONS: usize = N / 4;
const INV_P: i32 = 205;
const _: () = assert!(P * INV_P % Q == 1 && N == 648);
const PIVOT: i32 = 3600;
const REVEALS: usize = 6;
const MASS_LIMIT: u16 =
    ((147 * P_SQUARE - 1 - 320 * P as i64 * PIVOT as i64) / (256 * P as i64)) as u16;
const _: () = assert!(POSITIONS as i32 * ((P / 2 - PIVOT + 3) / 4) <= u16::MAX as i32);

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

type Residues = [[i16; 8]; N];

#[inline]
fn excess(x: i32) -> i32 {
    (x.abs() - PIVOT + 3).max(0) >> 2
}

#[inline]
fn gap_enough(gap: i64) -> bool {
    32 * gap > 13 * P_SQUARE
}

fn has_margin(
    r: &Residues, class: usize, lane: usize, pick: [i16; 2], locked: &[usize], mass: i32,
) -> bool {
    // Two valid correction vectors differ by at least five signed units.
    let mut count = 5;
    let mut cost = 0;
    for index in pick.into_iter().filter(|&index| index != 0) {
        let k = slot(index, class);
        if locked.contains(&k) {
            return false;
        }
        count -= 1;
        let value = i64::from(r[k][lane]);
        cost += P_SQUARE + 2 * i64::from(P) * i64::from(index.signum()) * value;
    }
    // The sum of the largest k absolute residues is at most 3600*k
    // plus four times the accumulated positive excess. Ranking only
    // matters when this lower bound on the gap is insufficient.
    let upper = count as i32 * PIVOT + 4 * mass;
    let bound = |sum| count as i64 * P_SQUARE - 2 * i64::from(P) * i64::from(sum) - cost;
    if gap_enough(bound(upper)) {
        return true;
    }
    let mut top = [0i32; 5];
    for i in (class..N).step_by(4) {
        let mut value = i32::from(r[i][lane]).abs();
        if value <= top[count - 1] || locked.contains(&i) {
            continue;
        }
        for rank in &mut top[..count] {
            if value > *rank {
                std::mem::swap(&mut value, rank);
            }
        }
    }
    gap_enough(bound(top.iter().sum::<i32>()))
}

fn reveal_position(r: &Residues, class: usize, lane: usize, pick: Option<[i16; 2]>, locked: &[usize]) -> usize {
    let largest = pick
        .into_iter()
        .flatten()
        .filter(|&index| index != 0 && !locked.contains(&slot(index, class)))
        .max_by_key(|&index| i32::from(r[slot(index, class)][lane]) * i32::from(index.signum()));
    if let Some(index) = largest {
        return slot(index, class);
    }
    (class..N).step_by(4).filter(|k| !locked.contains(k))
        .max_by_key(|&k| r[k][lane].abs()).expect("a class has more than six positions")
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

unsafe fn recover_lane<const LIMIT: usize>(
    r: &Residues, class: usize, lane: usize, mut syndrome: [i32; 2], mut mass: i32,
    row: usize, ctx: &Repair, dev: *mut i32,
) {
    let mut locked = [0usize; LIMIT];
    let mut deltas = [0i32; LIMIT];
    for count in 0..=LIMIT {
        let known = &locked[..count];
        let pick = positions(syndrome[0], syndrome[1]);
        if let Some(good) = pick.filter(|&pick| has_margin(r, class, lane, pick, known, mass)) {
            for index in good.into_iter().filter(|&index| index != 0) {
                *dev.add(8 * slot(index, class) + lane) += P * i32::from(index.signum());
            }
            for (&k, &delta) in known.iter().zip(&deltas) {
                *dev.add(8 * k + lane) += delta;
            }
            return;
        }
        if count == LIMIT {
            repair_class(r, class, lane, row, ctx, dev);
            return;
        }
        let k = reveal_position(r, class, lane, pick, known);
        let centered = i32::from(r[k][lane]);
        let mean = ctx.a.mean_int[(ctx.c * DIGITS + row) * N + k];
        let col = ctx.words[lane];
        let exact = if ctx.a.packed_parity.is_empty() {
            None
        } else {
            parity::lift(centered, mean, parity::point(col, ctx.a, ctx.c, row, k))
        };
        let delta = exact.unwrap_or_else(|| repair(col, ctx.a, ctx.c, row, k) as i32) - centered;
        debug_assert_eq!(delta % P, 0);
        locked[count] = k;
        deltas[count] = delta;
        mass -= excess(centered);
        let units = delta / P;
        for (t, rho) in syndrome.iter_mut().zip(POWERS[k / 4]) {
            *t = (*t - units * i32::from(rho)).rem_euclid(Q);
        }
    }
}

#[cold]
#[inline(never)]
unsafe fn recover(
    r: &Residues, class: usize, left: [int32x4_t; 2], right: [int32x4_t; 2], masses: uint16x8_t,
    row: usize, ctx: &Repair, dev: *mut i32,
) {
    let left: [i32; 8] = std::mem::transmute(left);
    let right: [i32; 8] = std::mem::transmute(right);
    let masses: [u16; 8] = std::mem::transmute(masses);
    for lane in 0..8 {
        if ctx.words[lane].1 == 0 || (left[lane] == 0 && right[lane] == 0 && masses[lane] <= MASS_LIMIT) {
            continue;
        }
        profile::count(ColdClass);
        let s = (-left[lane] * INV_P).rem_euclid(Q);
        let t = (-right[lane] * INV_P).rem_euclid(Q);
        recover_lane::<REVEALS>(r, class, lane, [s, t], i32::from(masses[lane]), row, ctx, dev);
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
    let limit = vdupq_n_u16(MASS_LIMIT);
    let pivot = vdupq_n_s16((PIVOT - 3) as i16);
    let zero = vdupq_n_s16(0);
    for class in 0..4 {
        let [s, t] = mean[class].map(i32::from);
        let (mut sl, mut sh) = (vdupq_n_s32(s), vdupq_n_s32(s));
        let (mut tl, mut th) = (vdupq_n_s32(t), vdupq_n_s32(t));
        let mut mass = vdupq_n_u16(0);
        for (i, &[a, b]) in POWERS.iter().enumerate() {
            let v = vld1q_s16(r.get_unchecked(i * 4 + class).as_ptr());
            sl = vmlal_n_s16(sl, vget_low_s16(v), a);
            sh = vmlal_high_n_s16(sh, v, a);
            tl = vmlal_n_s16(tl, vget_low_s16(v), b);
            th = vmlal_high_n_s16(th, v, b);
            let more = vmaxq_s16(vsubq_s16(vabsq_s16(v), pivot), zero);
            mass = vsraq_n_u16::<2>(mass, vreinterpretq_u16_s16(more));
        }
        let [sl, sh, tl, th] = [sl, sh, tl, th].map(|v| narrow(v));
        let low = vmovn_s32(vorrq_s32(sl, tl));
        let high = vmovn_s32(vorrq_s32(sh, th));
        let any = vreinterpretq_u16_s16(vcombine_s16(low, high));
        if vmaxvq_u16(vorrq_u16(any, vcgtq_u16(mass, limit))) != 0 {
            recover(r, class, [sl, sh], [tl, th], mass, row, ctx, wide);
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
    fn c72_guard_rejects_ambiguous_corrections() {
        let mass = |row: &Residues| (0..N).step_by(4).map(|k| excess(i32::from(row[k][0]))).sum();
        let mut row = [[0i16; 8]; N];
        row[0][0] = -4860;
        assert!(has_margin(&row, 0, 0, [1, 0], &[], mass(&row)));
        for k in (0..N).step_by(4) {
            row[k][0] = -4860;
        }
        assert!(!has_margin(&row, 0, 0, [1, 0], &[], mass(&row)));
    }

    #[test]
    fn c72_excess_guarantees_the_strict_empty_gap() {
        for a in 0..=P / 2 {
            assert!(a <= PIVOT + 4 * excess(a));
        }
        assert!(gap_enough(5 * P_SQUARE - 2 * i64::from(P) *
                           (5 * i64::from(PIVOT) + 4 * i64::from(MASS_LIMIT))));
        assert!(!gap_enough(5 * P_SQUARE - 2 * i64::from(P) *
                            (5 * i64::from(PIVOT) + 4 * i64::from(MASS_LIMIT) + 4)));
        assert!(!gap_enough(13 * P_SQUARE / 32));
        assert!(gap_enough(13 * P_SQUARE / 32 + 1));
    }

    #[test]
    fn c72_shortcut_and_locked_gap_match_sorted_reference() {
        let mut rng = 0x72_65_29_u64;
        let mut row = [[0i16; 8]; N];
        for spread in (3200..=4860).step_by(7) {
            for k in (0..N).step_by(4) {
                let bits = crate::ntt::tests::xorshift(&mut rng);
                row[k][0] = (bits % ((2 * spread + 1) as u64)) as i16 - spread;
            }
            for locked in [&[][..], &[0, 8, 64], &[4, 12, 20, 328]] {
                let active = (0..N).step_by(4).filter(|k| !locked.contains(k));
                let mass = active.clone().map(|k| excess(i32::from(row[k][0]))).sum();
                let mut ranked: Vec<_> = active.map(|k| row[k][0].abs()).collect();
                ranked.sort_unstable_by_key(|x| -x);
                for pick in [[0i16, 0], [1, 0], [-2, 0], [1, -2], [-3, 87]] {
                    let indices: Vec<_> = pick.into_iter().filter(|&v| v != 0).collect();
                    let n = 5 - indices.len();
                    let cost: i64 = indices.iter().map(|&index| {
                        P_SQUARE + 2 * i64::from(P) * i64::from(index.signum()) *
                            i64::from(row[slot(index, 0)][0])
                    }).sum();
                    let first: i64 = ranked[..n].iter().map(|&v| {
                        P_SQUARE - 2 * i64::from(P) * i64::from(v)
                    }).sum();
                    let exact = indices.iter().all(|&index| !locked.contains(&slot(index, 0)))
                        && gap_enough(first - cost);
                    assert_eq!(has_margin(&row, 0, 0, pick, locked, mass), exact);
                }
            }
        }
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
            for lane in 0..2 {
                recover_lane::<0>(&centered, k % 4, lane, [0, 1], 0,
                                  digit, &ctx, dev.as_mut_ptr().cast());
            }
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
