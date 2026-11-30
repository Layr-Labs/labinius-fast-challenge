//! Two side evaluations per coefficient class modulo 487.
//! Every certified digit polynomial vanishes at both evaluations.
use super::{repair, Repair, N, P1};
use std::arch::aarch64::*;

#[path = "sms_gap.rs"]
mod gap;

const Q: i32 = 487;
const HALF_Q: i32 = Q / 2;
const P: i32 = P1 as i32;
const P_SQUARE: i64 = (P as i64) * (P as i64);
const POSITIONS: usize = N / 4;
const INV_P: i32 = 205;
const _: () = assert!(P * INV_P % Q == 1 && N == 648);
const _: () = assert!(POSITIONS as i64 * HALF_Q as i64 * 6480 + (HALF_Q as i64) < i32::MAX as i64);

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

const MATE: usize = N / 2;
const SITES: usize = MATE / 4;
pub(super) const PIVOT: i16 = 7200;
// A class with zero syndrome may skip ranking only if its mass proves this gap.
const MARGIN: i64 = 7 * P_SQUARE;
const MASS_LIMIT: i32 = ((160 * P_SQUARE - MARGIN - 1 - 160 * P as i64 * PIVOT as i64) /
    (128 * P as i64)) as i32;
const _: () = assert!(MASS_LIMIT >= 0 && MASS_LIMIT <= u16::MAX as i32);
const _: () = assert!(SITES * ((P as usize - PIVOT as usize + 3) / 4) <= u16::MAX as usize);

#[inline(always)]
pub(super) unsafe fn nearest(a: int16x8_t, b: int16x8_t) -> (int16x8_t, int16x8_t, int16x8_t) {
    let ab = vaddq_s16(a, b);
    let sum = vabsq_s16(ab);
    let diff = vabdq_s16(a, b);
    // For square-centered inputs sum + diff is twice max(|a|, |b|).
    let score = vaddq_s16(sum, vhaddq_s16(sum, diff));
    let flags = vcgtq_s16(score, vdupq_n_s16(P as i16));
    if vmaxvq_u16(flags) == 0 {
        return (a, b, vmaxq_s16(score, diff));
    }
    let (aa, bb) = (vabsq_s16(a), vabsq_s16(b));
    let direction = vbslq_s16(vcgeq_s16(ab, vdupq_n_s16(0)), vdupq_n_s16(P as i16), vdupq_n_s16(-(P as i16)));
    let shift = vandq_s16(vreinterpretq_s16_u16(flags), direction);
    let larger = vreinterpretq_s16_u16(vcgeq_s16(aa, bb));
    let changed = vmaxq_s16(vsubq_s16(vdupq_n_s16((2 * P) as i16), score),
                            vsubq_s16(vdupq_n_s16(P as i16), diff));
    (vsubq_s16(a, vandq_s16(shift, larger)), vsubq_s16(b, vbicq_s16(shift, larger)),
     vbslq_s16(flags, changed, vmaxq_s16(score, diff)))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Move { site: usize, a: i32, b: i32 }
const NONE: Move = Move { site: SITES, a: 0, b: 0 };
const UNITS: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

const fn indices() -> [Move; Q as usize] {
    let mut index = [NONE; Q as usize];
    let mut i = 0;
    while i < SITES {
        let mut u = 0;
        while u < UNITS.len() {
            let (a, b) = UNITS[u];
            let x = (a * POWERS[i][0] as i32 + b * POWERS[i + SITES][0] as i32).rem_euclid(Q);
            let y = (a * POWERS[i][1] as i32 + b * POWERS[i + SITES][1] as i32).rem_euclid(Q);
            assert!(x != 0 && x * y % Q == 1 && index[x as usize].site == SITES);
            index[x as usize] = Move { site: i, a, b };
            u += 1;
        }
        i += 1;
    }
    index
}
static INDEX: [Move; Q as usize] = indices();

#[inline]
fn solve(s: i32, t: i32) -> Option<([Move; 2], usize)> {
    if s == 0 || t == 0 {
        return (s == 0 && t == 0).then_some(([NONE; 2], 0));
    }
    if s * t % Q == 1 {
        return Some(([INDEX[s as usize], NONE], 1));
    }
    let delta = (s * s - 4 * s * FIELD.1[t as usize]).rem_euclid(Q);
    let root = i32::from(FIELD.0[delta as usize]);
    if root < 0 {
        return None;
    }
    let half = (Q + 1) / 2;
    let x = ((s + root) * half % Q) as usize;
    let y = ((s - root) * half).rem_euclid(Q) as usize;
    if x == 0 || y == 0 {
        return None;
    }
    let (a, b) = (INDEX[x], INDEX[y]);
    if a.site != b.site {
        Some(([a, b], 2))
    } else {
        let (u, v) = (a.a + b.a, a.b + b.b);
        let weight = u.abs().max(v.abs()).max((u + v).abs()) as usize;
        Some(([Move { site: a.site, a: u, b: v }, NONE], weight))
    }
}

#[inline]
fn pair(r: &[[i16; 8]; N], class: usize, lane: usize, site: usize) -> (i32, i32) {
    let k = 4 * site + class;
    (i32::from(r[k][lane]), i32::from(r[k + MATE][lane]))
}

#[inline]
fn facet(a: i32, b: i32) -> i32 {
    (2 * a + b).abs().max((a + 2 * b).abs()).max((a - b).abs())
}

fn guarded(r: &[[i16; 8]; N], class: usize, lane: usize, pick: ([Move; 2], usize), locked: &[Move; 2], mass: i32, sides: Option<[i32; 2]>) -> bool {
    let (moves, weight) = pick;
    let mut cost = 0;
    for m in moves.into_iter().filter(|m| m.site != SITES) {
        if locked.iter().any(|q| q.site == m.site) {
            return false;
        }
        let (a, b) = pair(r, class, lane, m.site);
        let metric = m.a * m.a + m.a * m.b + m.b * m.b;
        cost += P_SQUARE * i64::from(metric) + i64::from(P * ((2 * a + b) * m.a + (a + 2 * b) * m.b));
    }
    let count = 5 - weight;
    let enough = |facets: i32| {
        let lower = count as i64 * P_SQUARE - i64::from(P) * i64::from(facets);
        32 * (lower - cost) > MARGIN
    };
    // Each active mate has facet <= PIVOT + four times its excess.
    if enough(count as i32 * i32::from(PIVOT) + 4 * mass) {
        return true;
    }
    let mut top = [0; 5];
    for i in 0..SITES {
        if locked.iter().any(|q| q.site == i) {
            continue;
        }
        let (a, b) = pair(r, class, lane, i);
        let mut value = facet(a, b);
        if value > top[count - 1] {
            for rank in &mut top[..count] {
                if value > *rank {
                    std::mem::swap(&mut value, rank);
                }
            }
        }
    }
    enough(top.iter().sum::<i32>()) ||
        sides.is_some_and(|s| gap::excludes(r, class, lane, locked, cost, weight, s))
}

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
unsafe fn repair_class(r: &[[i16; 8]; N], class: usize, lane: usize, row: usize, ctx: &Repair, dev: *mut i32) {
    for k in (class..N).step_by(4) {
        let exact = repair(ctx.words[lane], ctx.a, ctx.c, row, k) as i32;
        let delta = exact - i32::from(r[k][lane]);
        debug_assert_eq!(delta % P, 0);
        *dev.add(8 * k + lane) += delta;
    }
}

#[cfg(test)]
type SavedSides = [[int16x8_t; 2]; 4];

#[cfg(test)]
extern "C" {
    fn labinius_scan_saved487(
        residues: *const [i16; 8], powers: *const [i16; 2], mean: *const MeanSide,
        saved: *mut i16,
    );
}

#[cfg(all(test, target_vendor = "apple"))]
core::arch::global_asm!(include_str!("sms_scan487.S"),
                         entry = sym labinius_scan_saved487);
#[cfg(all(test, not(target_vendor = "apple")))]
core::arch::global_asm!(".type {entry}, %function", include_str!("sms_scan487.S"),
                         ".size {entry}, .-{entry}", entry = sym labinius_scan_saved487);

// The rounded quotient keeps the signed remainder in a halfword over
// every i32 plateau. Only the scalar decoder needs its canonical residue.
#[cfg(test)]
#[inline]
unsafe fn project_saved(r: &[[i16; 8]; N], mean: &MeanSide) -> SavedSides {
    let mut saved = core::mem::MaybeUninit::<SavedSides>::uninit();
    labinius_scan_saved487(r.as_ptr(), POWERS.as_ptr(), mean, saved.as_mut_ptr().cast());
    saved.assume_init()
}

#[cold]
#[inline(never)]
unsafe fn recover_lane<const MIN_REVEALS: usize>(
    r: &[[i16; 8]; N], class: usize, lane: usize, mut sides: [i32; 2], mut mass: i32,
    row: usize, ctx: &Repair, dev: *mut i32,
) -> usize {
    let mut locked = [NONE; 2];
    for step in 0..=locked.len() {
        if let Some(pick) = solve(sides[0], sides[1]).filter(|&p| step >= MIN_REVEALS && guarded(r, class, lane, p, &locked, mass, Some(sides))) {
            for m in pick.0.into_iter().chain(locked).filter(|m| m.site != SITES) {
                let k = 4 * m.site + class;
                *dev.add(8 * k + lane) += P * m.a;
                *dev.add(8 * (k + MATE) + lane) += P * m.b;
            }
            return step;
        }
        if step == locked.len() {
            repair_class(r, class, lane, row, ctx, dev);
            return step + 1;
        }
        let mut largest = -1;
        let mut site = 0;
        for i in 0..SITES {
            if locked.iter().any(|q| q.site == i) {
                continue;
            }
            let (a, b) = pair(r, class, lane, i);
            let rank = facet(a, b);
            if rank > largest {
                site = i;
                largest = rank;
            }
        }
        mass -= (largest - i32::from(PIVOT) + 3).max(0) >> 2;
        debug_assert!(mass >= 0);
        let k = 4 * site + class;
        let (a, b) = pair(r, class, lane, site);
        let da = repair(ctx.words[lane], ctx.a, ctx.c, row, k) as i32 - a;
        let db = repair(ctx.words[lane], ctx.a, ctx.c, row, k + MATE) as i32 - b;
        debug_assert_eq!((da % P, db % P), (0, 0));
        let (a, b) = (da / P, db / P);
        locked[step] = Move { site, a, b };
        for side in 0..2 {
            sides[side] = (sides[side] - a * i32::from(POWERS[site][side])
                - b * i32::from(POWERS[site + SITES][side])).rem_euclid(Q);
        }
    }
    unreachable!()
}

#[cold]
#[inline(never)]
unsafe fn recover(
    r: &[[i16; 8]; N], class: usize, saved: [int16x8_t; 2], mass: uint16x8_t,
    demand: uint16x8_t, row: usize, ctx: &Repair, dev: *mut i32,
) {
    let [left, right]: [[i16; 8]; 2] = std::mem::transmute(saved);
    let mass: [u16; 8] = std::mem::transmute(mass);
    let demand: [u16; 8] = std::mem::transmute(demand);
    for lane in 0..8 {
        if ctx.words[lane].1 == 0 || demand[lane] == 0 {
            continue;
        }
        let sides = [left[lane], right[lane]].map(|s| (-i32::from(s) * INV_P).rem_euclid(Q));
        recover_lane::<0>(r, class, lane, sides, i32::from(mass[lane]), row, ctx, dev);
    }
}

const fn mate_weights() -> [[i16; 4]; SITES] {
    let mut weights = [[0; 4]; SITES];
    let mut i = 0;
    while i < SITES {
        weights[i] = [POWERS[i][0], POWERS[i][1], POWERS[i + SITES][0], POWERS[i + SITES][1]];
        i += 1;
    }
    weights
}
static MATE_WEIGHTS: [[i16; 4]; SITES] = mate_weights();

/// Process one class of one row so the four wide accumulators stay in registers.
#[inline(never)]
unsafe fn linear_class<const CERTIFIED: bool>(
    raw: *mut int16x8_t, means: *const i16, carry: *mut int16x8_t, class: usize, side: [i16; 2],
) -> ([int16x8_t; 2], uint16x8_t) {
    let mut forward_lo = vdupq_n_s32(i32::from(side[0]));
    let mut forward_hi = forward_lo;
    let mut reverse_lo = vdupq_n_s32(i32::from(side[1]));
    let mut reverse_hi = reverse_lo;
    let mut mass = vdupq_n_u16(0);
    for (i, weights) in MATE_WEIGHTS.iter().enumerate() {
        let k = class + 4 * i;
        let low = raw.add(k);
        let high = low.add(MATE);
        let a = super::canonical(vsubq_s16(low.read(), vld1q_dup_s16(means.add(k))));
        let b = super::canonical(vsubq_s16(high.read(), vld1q_dup_s16(means.add(k + MATE))));
        let (a, b, facet) = nearest(a, b);
        if CERTIFIED {
            let excess = vreinterpretq_u16_s16(vmaxq_s16(
                vsubq_s16(facet, vdupq_n_s16(PIVOT - 3)), vdupq_n_s16(0)));
            mass = vsraq_n_u16::<2>(mass, excess);
            let weight = vld1_s16(weights.as_ptr());
            forward_lo = vmlal_lane_s16::<0>(forward_lo, vget_low_s16(a), weight);
            forward_hi = vmlal_high_lane_s16::<0>(forward_hi, a, weight);
            reverse_lo = vmlal_lane_s16::<1>(reverse_lo, vget_low_s16(a), weight);
            reverse_hi = vmlal_high_lane_s16::<1>(reverse_hi, a, weight);
            forward_lo = vmlal_lane_s16::<2>(forward_lo, vget_low_s16(b), weight);
            forward_hi = vmlal_high_lane_s16::<2>(forward_hi, b, weight);
            reverse_lo = vmlal_lane_s16::<3>(reverse_lo, vget_low_s16(b), weight);
            reverse_hi = vmlal_high_lane_s16::<3>(reverse_hi, b, weight);
        }
        let lo = carry.add(k);
        let hi = lo.add(MATE);
        lo.write(vaddq_s16(lo.read(), a));
        hi.write(vaddq_s16(hi.read(), b));
        low.write(a);
        high.write(b);
    }
    let reduce = |a| vreinterpretq_s16_s32(vmlsq_n_s32(a, vqrdmulhq_n_s32(a, 4409617), Q));
    ([vuzp1q_s16(reduce(forward_lo), reduce(forward_hi)),
      vuzp1q_s16(reduce(reverse_lo), reduce(reverse_hi))], mass)
}

#[cold]
#[inline(never)]
unsafe fn materialize_phase_class(raw: *mut int16x8_t, phase: *const i16, class: usize) {
    let pk = vdupq_n_s16(super::PHASE_EXACT_K as i16);
    let neg_p = vdupq_n_s16(-(P as i16));
    for i in 0..SITES {
        let k = class + 4 * i;
        let low = raw.add(k);
        let high = low.add(MATE);
        let a_raw = vmlaq_s16(vld1q_dup_s16(phase.add(k)), low.read(), pk);
        let b_raw = vmlaq_s16(vld1q_dup_s16(phase.add(k + MATE)), high.read(), pk);
        // -P != -32768, so sqdmulh(x, -P) >> 1 == smulh(x, -P) for every signed halfword.
        let a = vshrq_n_s16::<1>(vqdmulhq_s16(a_raw, neg_p));
        let b = vshrq_n_s16::<1>(vqdmulhq_s16(b_raw, neg_p));
        let (a, b, _) = nearest(a, b);
        low.write(a);
        high.write(b);
    }
}

pub(super) const ROW_FIRST: u8 = 0;
pub(super) const ROW_ACC: u8 = 1;
pub(super) const ROW_FLUSH: u8 = 2;

const SIDE_LUT_BIAS: i32 = 256;
const fn side_lut() -> [u16; 512] {
    let mut lut = [0u16; 512];
    let mut i = 0;
    while i < 512 {
        let s = i as i32 - SIDE_LUT_BIAS;
        lut[i] = ((-s * INV_P).rem_euclid(Q)) as u16;
        i += 1;
    }
    lut
}
static SIDE_LUT: [u16; 512] = side_lut();

#[inline(always)]
fn norm_side(s: i16) -> i32 {
    let idx = (i32::from(s) + SIDE_LUT_BIAS) as usize;
    if idx < 512 {
        i32::from(SIDE_LUT[idx])
    } else {
        (-i32::from(s) * INV_P).rem_euclid(Q)
    }
}

#[inline(always)]
fn solve_fast(s: i32, t: i32) -> Option<([Move; 2], usize)> {
    if s == 0 || t == 0 {
        return (s == 0 && t == 0).then_some(([NONE; 2], 0));
    }
    if FIELD.1[s as usize] == t {
        return Some(([INDEX[s as usize], NONE], 1));
    }
    let delta = (s * s - 4 * s * FIELD.1[t as usize]).rem_euclid(Q);
    let root = i32::from(FIELD.0[delta as usize]);
    if root < 0 {
        return None;
    }
    let half = (Q + 1) / 2;
    let x = ((s + root) * half % Q) as usize;
    let y = ((s - root) * half).rem_euclid(Q) as usize;
    if x == 0 || y == 0 {
        return None;
    }
    let (a, b) = (INDEX[x], INDEX[y]);
    if a.site != b.site {
        Some(([a, b], 2))
    } else {
        let (u, v) = (a.a + b.a, a.b + b.b);
        let weight = u.abs().max(v.abs()).max((u + v).abs()) as usize;
        Some(([Move { site: a.site, a: u, b: v }, NONE], weight))
    }
}

/// Exact scalar equivalent of one `(class, lane, site)` entry from `materialize_phase_class`,
/// avoiding materializing all 81 sites x 8 lanes when the fast guarded check passes (~98% of dirty lanes).
#[inline(always)]
unsafe fn pair_phase_scalar(
    raw_ptr: *const int16x8_t, phase_ptr: *const i16, class: usize, lane: usize, site: usize,
) -> (i32, i32) {
    let k = 4 * site + class;
    let raw_i16 = raw_ptr as *const i16;
    let pk = super::PHASE_EXACT_K as i16;
    let r_lo = *raw_i16.add(8 * k + lane);
    let r_hi = *raw_i16.add(8 * (k + MATE) + lane);
    let a_raw = (*phase_ptr.add(k)).wrapping_add(r_lo.wrapping_mul(pk));
    let b_raw = (*phase_ptr.add(k + MATE)).wrapping_add(r_hi.wrapping_mul(pk));
    let a = (i32::from(a_raw) * -P) >> 16;
    let b = (i32::from(b_raw) * -P) >> 16;
    let ab = a + b;
    let sum = ab.abs();
    let diff = (a - b).abs();
    let score = sum + ((sum + diff) >> 1);
    if score <= P {
        (a, b)
    } else {
        let dir = if ab >= 0 { P } else { -P };
        if a.abs() >= b.abs() {
            (a - dir, b)
        } else {
            (a, b - dir)
        }
    }
}

#[cold]
#[inline(never)]
unsafe fn recover_phase_class(
    raw_ptr: *mut int16x8_t, phase_ptr: *const i16, class: usize,
    side0: int16x8_t, side1: int16x8_t, mass: uint16x8_t, demand: uint16x8_t,
    row: usize, ctx: &Repair, wide: *mut i32, z_cnt: &mut [u64; 2],
) {
    z_cnt[0] += 1;
    z_cnt[1] += 1;
    materialize_phase_class(raw_ptr, phase_ptr, class);
    let r = &*raw_ptr.cast::<[[i16; 8]; N]>();
    recover(r, class, [side0, side1], mass, demand, row, ctx, wide);
}

#[cold]
#[inline(never)]
unsafe fn recover_phase_class_slow(
    raw_ptr: *mut int16x8_t, phase_ptr: *const i16, class: usize,
    left: &[i16; 8], right: &[i16; 8], mass_arr: &[u16; 8], mut slow_mask: u64,
    row: usize, ctx: &Repair, wide: *mut i32, z_cnt: &mut [u64; 2],
) {
    z_cnt[1] += 1;
    materialize_phase_class(raw_ptr, phase_ptr, class);
    let r = &*raw_ptr.cast::<[[i16; 8]; N]>();
    while slow_mask != 0 {
        let lane = (slow_mask.trailing_zeros() >> 3) as usize;
        slow_mask ^= 0xffu64 << (8 * lane);
        let sides = [norm_side(left[lane]), norm_side(right[lane])];
        recover_lane::<0>(r, class, lane, sides, i32::from(mass_arr[lane]), row, ctx, wide);
    }
}

/// Hot lazy recovery path: ~35% of phase classes have a dirty lane, and ~98% of those resolve
/// immediately with 1 (or 2) scalar `pair_phase_scalar` evaluations and zero `materialize_phase_class`.
#[inline(never)]
unsafe fn recover_phase_class_lazy(
    raw_ptr: *mut int16x8_t, phase_ptr: *const i16, class: usize,
    side0: int16x8_t, side1: int16x8_t, mass: uint16x8_t, mut rem: u64,
    row: usize, ctx: &Repair, wide: *mut i32, z_cnt: &mut [u64; 2],
) {
    z_cnt[0] += 1;
    let left: [i16; 8] = core::mem::transmute(side0);
    let right: [i16; 8] = core::mem::transmute(side1);
    let mass_arr: [u16; 8] = core::mem::transmute(mass);
    let mut slow_mask = 0u64;
    while rem != 0 {
        let lane = (rem.trailing_zeros() >> 3) as usize;
        rem ^= 0xffu64 << (8 * lane);
        if ctx.words[lane].1 == 0 {
            continue;
        }
        let s0 = norm_side(left[lane]);
        let s1 = norm_side(right[lane]);
        let m_lane = i32::from(mass_arr[lane]);
        if let Some((moves, weight)) = solve_fast(s0, s1) {
            let mut cost = 0i64;
            if moves[0].site != SITES {
                let m0 = moves[0];
                let (a0, b0) = pair_phase_scalar(raw_ptr, phase_ptr, class, lane, m0.site);
                let metric0 = m0.a * m0.a + m0.a * m0.b + m0.b * m0.b;
                cost += P_SQUARE * i64::from(metric0)
                    + i64::from(P * ((2 * a0 + b0) * m0.a + (a0 + 2 * b0) * m0.b));
                if moves[1].site != SITES {
                    let m1 = moves[1];
                    let (a1, b1) = pair_phase_scalar(raw_ptr, phase_ptr, class, lane, m1.site);
                    let metric1 = m1.a * m1.a + m1.a * m1.b + m1.b * m1.b;
                    cost += P_SQUARE * i64::from(metric1)
                        + i64::from(P * ((2 * a1 + b1) * m1.a + (a1 + 2 * b1) * m1.b));
                }
            }
            let count = (5 - weight) as i64;
            let facets = count as i32 * i32::from(PIVOT) + 4 * m_lane;
            let lower = count * P_SQUARE - i64::from(P) * i64::from(facets);
            if 32 * (lower - cost) > MARGIN {
                if moves[0].site != SITES {
                    let m0 = moves[0];
                    let k0 = 4 * m0.site + class;
                    *wide.add(8 * k0 + lane) += P * m0.a;
                    *wide.add(8 * (k0 + MATE) + lane) += P * m0.b;
                    if moves[1].site != SITES {
                        let m1 = moves[1];
                        let k1 = 4 * m1.site + class;
                        *wide.add(8 * k1 + lane) += P * m1.a;
                        *wide.add(8 * (k1 + MATE) + lane) += P * m1.b;
                    }
                }
                continue;
            }
        }
        slow_mask |= 0xffu64 << (8 * lane);
    }
    if slow_mask != 0 {
        recover_phase_class_slow(raw_ptr, phase_ptr, class, &left, &right, &mass_arr, slow_mask, row, ctx, wide, z_cnt);
    }
}

#[inline(never)]
unsafe fn linear_row_phase<const MODE: u8, const LAZY: bool, const LD_MODE: u8, const PF: u8, const AL6: bool>(
    raw_ptr: *mut int16x8_t, phase_ptr: *const i16, carry: *mut int16x8_t,
    sides: &MeanSide, row: usize, ctx: &Repair, dev: *mut int32x4_t,
    z_sub: &mut [u64; 3], z_cnt: &mut [u64; 2],
) {
    let wide = dev.cast::<i32>();
    for pair in 0..2 {
        let c0 = 2 * pair;
        let c1 = c0 + 1;
        let t0 = super::diag_cntvct();
        let ((side0, mass0), (side1, mass1)) = match MODE {
            ROW_FIRST => predicate_exact_pair::<{ cfg!(target_feature = "sve") }, true, LD_MODE, AL6>(
                raw_ptr, phase_ptr, carry, c0, sides[c0], sides[c1],
            ),
            ROW_FLUSH => predicate_exact_pair_flush::<{ cfg!(target_feature = "sve") }, LD_MODE, PF, AL6>(
                raw_ptr, phase_ptr, carry, dev, c0, sides[c0], sides[c1],
            ),
            _ => predicate_exact_pair::<{ cfg!(target_feature = "sve") }, false, LD_MODE, AL6>(
                raw_ptr, phase_ptr, carry, c0, sides[c0], sides[c1],
            ),
        };
        let t1 = super::diag_cntvct();
        if MODE == ROW_FLUSH {
            z_sub[1] += t1 - t0;
        } else {
            z_sub[0] += t1 - t0;
        }
        #[inline(always)]
        unsafe fn check_class<const LAZY: bool>(
            raw_ptr: *mut int16x8_t, phase_ptr: *const i16, class: usize,
            side: [int16x8_t; 2], mass: uint16x8_t, row: usize, ctx: &Repair, wide: *mut i32,
            z_cnt: &mut [u64; 2],
        ) {
            let either = vreinterpretq_u16_s16(vorrq_s16(side[0], side[1]));
            let dirty = vtstq_u16(either, either);
            let demand = vorrq_u16(dirty, vcgtq_u16(mass, vdupq_n_u16(MASS_LIMIT as u16)));
            if LAZY {
                let d64 = vget_lane_u64::<0>(vreinterpret_u64_u8(vshrn_n_u16::<8>(demand)));
                if d64 != 0 {
                    recover_phase_class_lazy(raw_ptr, phase_ptr, class, side[0], side[1], mass, d64, row, ctx, wide, z_cnt);
                }
            } else if vmaxvq_u16(demand) != 0 {
                recover_phase_class(raw_ptr, phase_ptr, class, side[0], side[1], mass, demand, row, ctx, wide, z_cnt);
            }
        }
        check_class::<LAZY>(raw_ptr, phase_ptr, c0, side0, mass0, row, ctx, wide, z_cnt);
        check_class::<LAZY>(raw_ptr, phase_ptr, c1, side1, mass1, row, ctx, wide, z_cnt);
        let t2 = super::diag_cntvct();
        z_sub[2] += t2 - t1;
    }
}

#[inline(never)]
pub(super) unsafe fn linear_row_diag(
    raw: &mut [int16x8_t; N], means: &[i16], carry: *mut int16x8_t, sides: Option<&MeanSide>,
    row: usize, ctx: &Repair, dev: *mut int32x4_t, mode: u8, z_cfg: u8,
    z_sub: &mut [u64; 3], z_cnt: &mut [u64; 2],
) {
    let wide = dev.cast::<i32>();
    let raw_ptr = raw.as_mut_ptr();
    let phase = ctx.a.phase_residues(ctx.c, row);
    debug_assert!(phase.is_none() || sides.is_some());
    if let Some(sides) = sides {
        if let Some(phase) = phase {
            let phase_ptr = phase.as_ptr();
            macro_rules! dispatch_mode {
                ($lazy:expr, $ld:expr, $pf:expr, $al6:expr) => {
                    match mode {
                        ROW_FIRST => linear_row_phase::<ROW_FIRST, $lazy, $ld, $pf, $al6>(raw_ptr, phase_ptr, carry, sides, row, ctx, dev, z_sub, z_cnt),
                        ROW_FLUSH => linear_row_phase::<ROW_FLUSH, $lazy, $ld, $pf, $al6>(raw_ptr, phase_ptr, carry, sides, row, ctx, dev, z_sub, z_cnt),
                        _ => linear_row_phase::<ROW_ACC, $lazy, $ld, $pf, $al6>(raw_ptr, phase_ptr, carry, sides, row, ctx, dev, z_sub, z_cnt),
                    }
                };
            }
            match z_cfg {
                1 => dispatch_mode!(true, 0, 0, false),
                2 => dispatch_mode!(true, 1, 0, false),
                3 => dispatch_mode!(true, 2, 0, false),
                4 => dispatch_mode!(true, 0, 1, false),
                5 => dispatch_mode!(true, 0, 2, false),
                6 => dispatch_mode!(true, 0, 0, true),
                7 => dispatch_mode!(true, 2, 1, true),
                _ => dispatch_mode!(false, 0, 0, false),
            }
        } else {
            for (class, &mean) in sides.iter().enumerate() {
                let (side, mass) = {
                    #[cfg(target_feature = "sve")]
                    { predicate_class::<true>(raw_ptr, means.as_ptr(), carry, class, mean) }
                    #[cfg(not(target_feature = "sve"))]
                    { linear_class::<true>(raw_ptr, means.as_ptr(), carry, class, mean) }
                };
                let either = vreinterpretq_u16_s16(vorrq_s16(side[0], side[1]));
                let dirty = vtstq_u16(either, either);
                let demand = vorrq_u16(dirty, vcgtq_u16(mass, vdupq_n_u16(MASS_LIMIT as u16)));
                if vmaxvq_u16(demand) != 0 {
                    let r = &*raw_ptr.cast::<[[i16; 8]; N]>();
                    recover(r, class, side, mass, demand, row, ctx, wide);
                }
            }
        }
    } else {
        for class in 0..4 {
            linear_class::<false>(raw_ptr, means.as_ptr(), carry, class, [0; 2]);
        }
        let r = &*raw_ptr.cast::<[[i16; 8]; N]>();
        for lane in 0..8 {
            if ctx.words[lane].1 != 0 {
                for class in 0..4 {
                    repair_class(r, class, lane, row, ctx, wide);
                }
            }
        }
    }
}

#[inline(always)]
pub(super) unsafe fn linear_row(
    raw: &mut [int16x8_t; N], means: &[i16], carry: *mut int16x8_t, sides: Option<&MeanSide>,
    row: usize, ctx: &Repair, dev: *mut int32x4_t, mode: u8,
) {
    let mut z_sub = [0u64; 3];
    let mut z_cnt = [0u64; 2];
    linear_row_diag(raw, means, carry, sides, row, ctx, dev, mode, 0, &mut z_sub, &mut z_cnt);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_margin(r: &[[i16; 8]; N], class: usize, lane: usize, p: ([Move; 2], usize), locked: &[Move; 2], mass: i32) -> bool {
        guarded(r, class, lane, p, locked, mass, None)
    }

    fn class_mass(r: &[[i16; 8]; N], class: usize, lane: usize) -> i32 {
        (0..SITES).map(|i| {
            let (a, b) = pair(r, class, lane, i);
            (facet(a, b) - i32::from(PIVOT) + 3).max(0) >> 2
        }).sum()
    }

    fn side(m: Move) -> [i32; 2] {
        core::array::from_fn(|h| (m.a * i32::from(POWERS[m.site][h])
            + m.b * i32::from(POWERS[m.site + SITES][h])).rem_euclid(Q))
    }

    #[test]
    fn all_field_pairs_including_repeated_units() {
        for i in 1..Q as usize {
            for j in i..Q as usize {
                let (a, b) = (INDEX[i], INDEX[j]);
                let [s, t] = [side(a), side(b)];
                let (got, weight) = solve((s[0] + t[0]) % Q, (s[1] + t[1]) % Q).unwrap();
                let mut truth = [a, b];
                let mut got = got;
                truth.sort_by_key(|m| m.site);
                got.sort_by_key(|m| m.site);
                if a.site != b.site {
                    assert_eq!(weight, 2);
                    assert_eq!(got, truth);
                } else {
                    let (u, v) = (a.a + b.a, a.b + b.b);
                    assert_eq!(weight, u.abs().max(v.abs()).max((u + v).abs()) as usize);
                    if weight == 0 {
                        assert_eq!(got, [NONE; 2]);
                    } else {
                        assert_eq!(got, [Move { site: a.site, a: u, b: v }, NONE]);
                    }
                }
            }
        }
    }

    #[test]
    fn nearest_metrics_and_ties() {
        let height = (P as i16 - 1) / 2;
        let metric = |a: i32,b: i32| a * a + a * b + b * b;
        for a in -height..=height {
            for start in (-height..=height).step_by(8) {
                let bs: [i16; 8] = core::array::from_fn(|i| (start + i as i16).min(height));
                let (x,y,f): ([i16; 8],[i16; 8],[i16; 8]) = unsafe {
                    let (x,y,f) = nearest(vdupq_n_s16(a), vld1q_s16(bs.as_ptr()));
                    (core::mem::transmute(x),core::mem::transmute(y),core::mem::transmute(f))
                };
                for i in 0..8 {
                    let (a,b, x,y) = (i32::from(a),i32::from(bs[i]),i32::from(x[i]),i32::from(y[i]));
                    assert_eq!(((x-a)%P,(y-b)%P),(0,0));
                    assert!(x.abs() <= 6480 && y.abs() <= 6480 && i32::from(f[i]) <= P);
                    assert_eq!(i32::from(f[i]),facet(x,y));
                    let score=(a+b).abs()+a.abs().max(b.abs());
                    if score == P { assert_eq!((x,y),(a,b)); }
                    if score > P && a.abs()==b.abs() {
                        assert_eq!((x,y),(a-P*(a+b).signum(),b));
                    }
                    for u in -1..=1 {
                        for v in -1..=1 {
                            assert!(metric(x,y)<=metric(a+u*P,b+v*P));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn saved_487_matches_signed_scalar_projections() {
        let mut r = [[0i16; 8]; N];
        let mut state = 0x361e569fd2cc7305;
        for case in 0..32 {
            for (k, slot) in r.iter_mut().enumerate() {
                for (lane, out) in slot.iter_mut().enumerate() {
                    let x = crate::ntt::tests::xorshift(&mut state);
                    *out = match case {
                        0 => if (k / 4 + lane) % 2 == 0 { i16::MIN } else { i16::MAX },
                        1 => if (k / 4 + lane) % 3 == 0 { -6480 } else { 6480 },
                        _ => (x % 12961) as i16 - 6480,
                    };
                }
            }
            let sum = |class: usize, side: usize, lane: usize| (0..POSITIONS).map(|i|
                i64::from(POWERS[i][side]) * i64::from(r[4 * i + class][lane])
            ).sum::<i64>();
            let mean: MeanSide = core::array::from_fn(|class| core::array::from_fn(|side|
                center_side((-sum(class, side, 0)).rem_euclid(i64::from(Q)) as i32)));
            let actual: [[[i16; 8]; 2]; 4] = unsafe { core::mem::transmute(project_saved(&r, &mean)) };
            for class in 0..4 {
                for side in 0..2 {
                    for lane in 0..8 {
                        let x = sum(class, side, lane) + i64::from(mean[class][side]);
                        let want = x.rem_euclid(i64::from(Q));
                        let got = i64::from(actual[class][side][lane]);
                        assert_eq!(got.rem_euclid(i64::from(Q)), want);
                        assert_eq!(got == 0, want == 0);
                    }
                }
            }
        }
    }

    #[test]
    fn saved_pack_range_covers_every_signed_i32_plateau() {
        const K: i64 = ((1 << 31) + 243) / 487;
        const SCALE: i64 = 1 << 31;
        const MIN: i64 = i32::MIN as i64;
        const MAX: i64 = i32::MAX as i64;
        let ceil = |n: i64, d: i64| -(-n).div_euclid(d);
        for q in -K..=K {
            let low = MIN.max(ceil(q * SCALE - SCALE / 2, K));
            let high = MAX.min(ceil((q + 1) * SCALE - SCALE / 2, K) - 1);
            if low > high { continue; }
            let first_multiple = ceil(low, i64::from(Q)) * i64::from(Q);
            let last_multiple = high.div_euclid(i64::from(Q)) * i64::from(Q);
            let samples = [low, high, if first_multiple <= high { first_multiple } else { low },
                            if last_multiple >= low { last_multiple } else { high }].map(|v| v as i32);
            let actual: [i32; 4] = unsafe {
                let x = vld1q_s32(samples.as_ptr());
                core::mem::transmute(vmlsq_n_s32(x, vqrdmulhq_n_s32(x, K as i32), Q))
            };
            for (v, got) in samples.into_iter().zip(actual) {
                let want = i64::from(v) - q * i64::from(Q);
                assert_eq!(i64::from(got), want);
                assert!(i16::try_from(got).is_ok());
                assert_eq!(got == 0, v % Q == 0);
            }
        }
    }

    #[test]
    fn excess_gate_matches_a_sorted_rank_with_ties_and_locks() {
        let mut r = [[0i16; 8]; N];
        let mut state = 0x665be931083bead5;
        for spread in (2000..=4860i16).step_by(17) {
            for i in 0..SITES {
                let x = (crate::ntt::tests::xorshift(&mut state) % (2 * spread as u64 + 1)) as i16 - spread;
                let z = (crate::ntt::tests::xorshift(&mut state) % (2 * spread as u64 + 1)) as i16 - spread;
                let (a, b, _): ([i16; 8], [i16; 8], [i16; 8]) = unsafe {
                    core::mem::transmute(nearest(vdupq_n_s16(x), vdupq_n_s16(z)))
                };
                r[4*i][0] = a[0];
                r[4*i+MATE][0] = b[0];
            }
            // p is odd. This pair lies on one of its exact nearest-cell ties.
            r[0][0] = 4860;
            r[MATE][0] = 1;
            for locked in [[NONE; 2], [Move { site: 0, a: 1, b: 0 }, NONE],
                           [Move { site: 1, a: 0, b: 1 }, Move { site: 52, a: -1, b: 0 }]] {
                let free = |site| locked.iter().all(|q| q.site != site);
                let mut facets: Vec<i32> = (0..SITES).filter(|&site| free(site)).map(|site| {
                    let (a, b) = pair(&r, 0, 0, site);
                    facet(a, b)
                }).collect();
                let mass = facets.iter().map(|&x| (x - i32::from(PIVOT) + 3).max(0) >> 2).sum();
                facets.sort_unstable_by_key(|&x| -x);
                for (moves, w) in [([NONE; 2], 0), ([INDEX[1], NONE], 1),
                                   ([Move { site: 2, a: 2, b: -1 }, NONE], 2),
                                   ([Move { site: 52, a: 0, b: 1 }, Move { site: 7, a: -1, b: 0 }], 2)] {
                    let mut cost = 0i64;
                    let mut valid = true;
                    for m in moves.into_iter().filter(|m| m.site != SITES) {
                        valid &= free(m.site);
                        let (a, b) = pair(&r, 0, 0, m.site);
                        let energy = |a: i32, b: i32| i64::from(a) * i64::from(a + b) + i64::from(b) * i64::from(b);
                        cost += energy(a + P*m.a, b + P*m.b) - energy(a,b);
                    }
                    let bound: i64 = facets[..5-w].iter().map(|&v| P_SQUARE-i64::from(P*v)).sum();
                    assert_eq!(has_margin(&r, 0, 0, (moves, w), &locked, mass),
                               valid && 32 * (bound-cost) > MARGIN);
                }
            }
        }
    }

    #[test]
    fn strict_zero_guard_and_locked_pair() {
        let mut r = [[0; 8]; N];
        assert!(has_margin(&r, 0, 0, ([NONE; 2], 0), &[NONE; 2], 0));
        for k in (0..MATE).step_by(4) {
            r[k][0] = 4860;
            r[k + MATE][0] = 1;
        }
        assert!(!has_margin(&r, 0, 0, ([NONE; 2], 0), &[NONE; 2], class_mass(&r, 0, 0)));
        assert!(!has_margin(&[[0; 8]; N], 0, 0, ([INDEX[1], NONE], 1), &[INDEX[1], NONE], 0));
    }

    #[test]
    fn forced_mate_reveals_and_full_class_match_integer_product() {
        let elements = super::super::CHUNK - 3;
        let matrix = super::super::matrix(elements, 2);
        let mut words = vec![[[0u128; 4]; 3]; elements];
        let mut products = [[0i64; N + 511]; 3];
        let digit = 0;
        let k = MATE;
        let mut state = 183u64;
        for (e,w) in words.iter_mut().enumerate() {
            let key = &matrix.digits[e * super::super::DIGITS * N..][..N];
            for j in 0..512usize {
                let weight = i16::from(key.get(k.wrapping_sub(j)).copied().unwrap_or(0))
                             + i16::from(key.get(2*k-j).copied().unwrap_or(0));
                state = state.wrapping_mul(2862933555777941757).wrapping_add(3037000493);
                let lanes = [weight > 0,weight < 0,state>>63 != 0];
                for lane in 0..3 {
                    if !lanes[lane] { continue; }
                    w[lane][j % 4] |= 1 << (j/4);
                    for (i,&value) in key.iter().enumerate() {
                        products[lane][i+j] += i64::from(value);
                    }
                }
            }
        }
        for product in &mut products {
            for j in (N..product.len()).rev() {
                product[j-MATE] += product[j];
                product[j-N] -= product[j];
            }
        }
        let pointers = core::array::from_fn(|lane| {
            if lane < 3 { (words[0][lane].as_ptr().cast(),192) }
            else { (super::super::ZERO_WORDS.as_ptr().cast(),0) }
        });
        let ctx = Repair {words:&pointers,a:&matrix,c:0};
        let exact: [[i64; N]; 3] = core::array::from_fn(|lane|
            core::array::from_fn(|k| products[lane][k] - i64::from(matrix.mean_int[k])));
        assert!(exact[0][k]>2*i64::from(P)&&exact[1][k]< -2*i64::from(P));
        let mut r = [[0i16; 8]; N];
        for k in 0..MATE {
            let a: [i16;8] = core::array::from_fn(|lane| if lane < 3 { crate::ntt::centered(exact[lane][k],P1) } else {0});
            let b: [i16;8] = core::array::from_fn(|lane| if lane < 3 { crate::ntt::centered(exact[lane][k+MATE],P1) } else {0});
            unsafe {
                let (a,b,_) = nearest(vld1q_s16(a.as_ptr()),vld1q_s16(b.as_ptr()));
                vst1q_s16(r[k].as_mut_ptr(),a);
                vst1q_s16(r[k+MATE].as_mut_ptr(),b);
            }
        }
        for class in 0..4 {
            let mut production = [[0i32;8];N];
            let mut forced = [[0i32;8];N];
            for lane in 0..3 {
                let mut sides = [0,0];
                for i in 0..SITES {
                    let k = 4*i+class;
                    let q = |k: usize| ((exact[lane][k]-i64::from(r[k][lane]))/i64::from(P)) as i32;
                    let h = side(Move {site:i,a:q(k),b:q(k+MATE)});
                    for t in 0..2 { sides[t]=(sides[t]+h[t])%Q; }
                }
                unsafe {
                    // Force entire class replay after both mates were read. Deferring
                    // those two corrections prevents applying them a second time.
                    let mass = class_mass(&r, class, lane);
                    assert_eq!(recover_lane::<3>(&r,class,lane,sides,mass,digit,&ctx,forced.as_mut_ptr().cast()),3);
                    recover_lane::<1>(&r,class,lane,sides,mass,digit,&ctx,production.as_mut_ptr().cast());
                }
                for k in (class..N).step_by(4) {
                    assert_eq!(i64::from(r[k][lane])+i64::from(forced[k][lane]),exact[lane][k]);
                    assert_eq!(i64::from(r[k][lane])+i64::from(production[k][lane]),exact[lane][k]);
                    assert_eq!(production[k][3..], [0; 5]);
                }
            }
        }
    }
}

#[cfg(test)]
mod linear_tests {
    use super::*;

    #[test]
    fn linear_projection_preserves_signed_pairs_carries_and_mass() {
        let low = [-4860, 4860, 4860, 0, -4860, 4860, -4860, 1];
        let high = [-1, 1, 4860, -4860, 4860, -4860, -4860, 4860];
        let sides: MeanSide = [[-243, 243], [0, 0], [86, -61], [-1, 1]];
        let means: [i16; N] = core::array::from_fn(|k| (k as i16 * 3 % 511) - 255);
        let mut words = [[0i16; 8]; N];
        for k in 0..MATE {
            let row = if k % 4 == 0 { low } else { high };
            let mate = if k % 4 == 0 { high } else { low };
            words[k] = row.map(|x| x + means[k]);
            words[k + MATE] = mate.map(|x| x + means[k + MATE]);
        }
        unsafe {
            let mut expected: [int16x8_t; N] = core::mem::transmute(words);
            let mut actual = expected;
            let mut masses = [[0u16; 8]; 4];
            for k in 0..MATE {
                let a = super::super::canonical(vsubq_s16(expected[k], vdupq_n_s16(means[k])));
                let b = super::super::canonical(vsubq_s16(expected[k + MATE], vdupq_n_s16(means[k + MATE])));
                let (a, b, facet) = nearest(a, b);
                expected[k] = a;
                expected[k + MATE] = b;
                let f: [i16; 8] = core::mem::transmute(facet);
                for (mass, f) in masses[k % 4].iter_mut().zip(f) {
                    *mass += ((f - (PIVOT - 3)).max(0) >> 2) as u16;
                }
            }
            let expected_words = &*expected.as_ptr().cast::<[[i16; 8]; N]>();
            let side = project_saved(expected_words, &sides);
            let mut carry = [vdupq_n_s16(237); N];
            let mut other = actual;
            let mut exact_carry = carry;
            for class in 0..4 {
                let (projected, mass) = linear_class::<true>(actual.as_mut_ptr(), means.as_ptr(), carry.as_mut_ptr(),
                                                            class, sides[class]);
                linear_class::<false>(other.as_mut_ptr(), means.as_ptr(), exact_carry.as_mut_ptr(), class, [0; 2]);
                let p: [[i16; 8]; 2] = core::mem::transmute(projected);
                let w: [[i16; 8]; 2] = core::mem::transmute(side[class]);
                let m: [u16; 8] = core::mem::transmute(mass);
                assert_eq!(p, w);
                assert_eq!(m, masses[class]);
            }
            for k in 0..N {
                let got: [i16; 8] = core::mem::transmute(actual[k]);
                let exact: [i16; 8] = core::mem::transmute(other[k]);
                let summed: [i16; 8] = core::mem::transmute(carry[k]);
                let exact_sum: [i16; 8] = core::mem::transmute(exact_carry[k]);
                assert_eq!(got, expected_words[k]);
                assert_eq!(got, exact);
                assert_eq!(summed, got.map(|lane| lane + 237));
                assert_eq!(summed, exact_sum);
            }
        }
    }
}

/// NEON computes the same eight mates on all vector lengths. The SVE predicate
/// reduces the eight comparisons directly into NZCV and forms a mask on a hit.
#[cfg(any(target_feature = "sve", test))]
#[inline(never)]
unsafe fn predicate_class<const SVE: bool>(
    raw: *mut int16x8_t, means: *const i16, carry: *mut int16x8_t, class: usize, side: [i16; 2],
) -> ([int16x8_t; 2], uint16x8_t) {
    predicate_body::<SVE, false>(raw, means, carry, class, side)
}

// Reciprocal roots pair two sites as (x - 2*y, 2*x - y). The final site is direct.
const PAIR_WEIGHTS: [[i16; 4]; 40] = [
    [1, -243, 233, -116],
    [4, 61, -42, -29],
    [16, 137, -168, -129],
    [64, 156, -185, -154],
    [-231, 39, 234, 205],
    [50, -112, -38, 173],
    [200, -28, -152, 165],
    [-174, -7, -121, 163],
    [-209, 120, 3, -81],
    [138, 30, 12, -142],
    [65, -236, 48, 208],
    [-227, -59, 192, 52],
    [66, 107, -206, 13],
    [-223, -95, 150, 125],
    [82, 98, 113, 153],
    [-159, -219, -35, 160],
    [-149, 67, -140, 40],
    [-109, -105, -73, 10],
    [51, -148, 195, -241],
    [204, -37, -194, -182],
    [-158, -131, 198, 198],
    [-145, 89, -182, -194],
    [-93, 144, -241, 195],
    [115, 36, 10, -73],
    [-27, 9, 40, -140],
    [-108, 124, 160, -35],
    [55, 31, 153, 113],
    [220, -114, 125, 150],
    [-94, 215, 13, -206],
    [111, -68, 52, 192],
    [-43, -17, 208, 48],
    [-172, -126, -142, 12],
    [-201, 212, -81, 3],
    [170, 53, 163, -121],
    [193, 135, 165, -152],
    [-202, -88, 173, -38],
    [166, -22, 205, 234],
    [177, 238, -154, -185],
    [221, -184, -129, -168],
    [-90, -46, -29, -42],
];

static PRED_PAIR_CONSTS: [i16; 8] = [super::PHASE_EXACT_K as i16, 1, 2, 0, 0, 0, 0, 0];

/// Two-class fused phase predicate: processes `(class, class + 1)` together using contiguous
/// `ldp`/`stp` on `raw`/`carry`, pure-SIMD `ldr q` + lane `dup` on `phase` (zero M0 cross-domain
/// GPR->SIMD transfers), shared `PAIR_WEIGHTS` loads, and balanced cold `mla`/`mls` for carry
/// accumulation and pair-weight linear combinations.
#[inline(always)]
unsafe fn predicate_exact_pair<const SVE: bool, const FIRST: bool, const LD_MODE: u8, const AL6: bool>(
    raw: *mut int16x8_t, phase: *const i16, carry: *mut int16x8_t, class: usize,
    side0: [i16; 2], side1: [i16; 2],
) -> (([int16x8_t; 2], uint16x8_t), ([int16x8_t; 2], uint16x8_t)) {
    let mut fwd0_lo = vdupq_n_s32(i32::from(side0[0]));
    let mut fwd0_hi = fwd0_lo;
    let mut rev0_lo = vdupq_n_s32(i32::from(side0[1]));
    let mut rev0_hi = rev0_lo;
    let mut mass0 = vdupq_n_u16(0);
    let mut fwd1_lo = vdupq_n_s32(i32::from(side1[0]));
    let mut fwd1_hi = fwd1_lo;
    let mut rev1_lo = vdupq_n_s32(i32::from(side1[1]));
    let mut rev1_hi = rev1_lo;
    let mut mass1 = vdupq_n_u16(0);
    let pstride: usize = if LD_MODE == 1 { 6 } else { 8 };
    core::arch::asm!(
        ".if {sve}",
        "ptrue p0.h, vl8",
        ".endif",
        ".if {al6}",
        ".p2align 6",
        ".endif",
        "2:",
        ".if {ld} == 2",
        "ld2r {{v25.8h, v26.8h}}, [{phase_lo}], {pstride}",
        "ld2r {{v21.8h, v22.8h}}, [{phase_hi}], {pstride}",
        "ldp q8, q10, [{raw_lo}]",
        "ldp q9, q11, [{raw_hi}]",
        "ld2r {{v29.8h, v30.8h}}, [{phase_lo}], {pstride}",
        "ld2r {{v23.8h, v24.8h}}, [{phase_hi}], {pstride}",
        "ldp q19, q12, [{raw_lo}, #64]",
        "ldp q20, q13, [{raw_hi}, #64]",
        "add {raw_lo}, {raw_lo}, #128",
        "add {raw_hi}, {raw_hi}, #128",
        "mla v25.8h, v8.8h, v5.h[0]",
        "mla v21.8h, v9.8h, v5.h[0]",
        "mla v29.8h, v19.8h, v5.h[0]",
        "mla v23.8h, v20.8h, v5.h[0]",
        "mla v30.8h, v12.8h, v5.h[0]",
        "mla v24.8h, v13.8h, v5.h[0]",
        "mla v26.8h, v10.8h, v5.h[0]",
        "mla v22.8h, v11.8h, v5.h[0]",
        ".if {sve}",
        "smulh z8.h, z25.h, z6.h",
        "smulh z9.h, z21.h, z6.h",
        "smulh z19.h, z29.h, z6.h",
        "smulh z20.h, z23.h, z6.h",
        "smulh z12.h, z30.h, z6.h",
        "smulh z13.h, z24.h, z6.h",
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "smulh z10.h, z26.h, z6.h",
        "smulh z11.h, z22.h, z6.h",
        "add v29.8h, v19.8h, v20.8h",
        "sabd v30.8h, v19.8h, v20.8h",
        ".else",
        "sqdmulh v8.8h, v25.8h, v6.8h",
        "sqdmulh v9.8h, v21.8h, v6.8h",
        "sqdmulh v19.8h, v29.8h, v6.8h",
        "sqdmulh v20.8h, v23.8h, v6.8h",
        "sqdmulh v12.8h, v30.8h, v6.8h",
        "sqdmulh v13.8h, v24.8h, v6.8h",
        "sqdmulh v10.8h, v26.8h, v6.8h",
        "sqdmulh v11.8h, v22.8h, v6.8h",
        "sshr v8.8h, v8.8h, #1",
        "sshr v9.8h, v9.8h, #1",
        "sshr v19.8h, v19.8h, #1",
        "sshr v20.8h, v20.8h, #1",
        "sshr v12.8h, v12.8h, #1",
        "sshr v13.8h, v13.8h, #1",
        "sshr v10.8h, v10.8h, #1",
        "sshr v11.8h, v11.8h, #1",
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "add v29.8h, v19.8h, v20.8h",
        "sabd v30.8h, v19.8h, v20.8h",
        ".endif",
        "abs v25.8h, v24.8h",
        "abs v26.8h, v29.8h",
        "shadd v21.8h, v25.8h, v23.8h",
        "shadd v22.8h, v26.8h, v30.8h",
        "add v31.8h, v25.8h, v21.8h",
        "add v25.8h, v26.8h, v22.8h",
        "smax v26.8h, v31.8h, v25.8h",
        "smax v21.8h, v31.8h, v23.8h",
        "smax v22.8h, v25.8h, v30.8h",
        ".else",
        ".if {ld} == 1",
        "ld1r {{v25.8h}}, [{phase_lo}], #2",
        "ld1r {{v26.8h}}, [{phase_hi}], #2",
        "ldp q8, q10, [{raw_lo}]",
        "ldp q9, q11, [{raw_hi}]",
        "ld1r {{v21.8h}}, [{phase_lo}], {pstride}",
        "ld1r {{v22.8h}}, [{phase_hi}], {pstride}",
        "ldp q19, q12, [{raw_lo}, #64]",
        "ldp q20, q13, [{raw_hi}, #64]",
        "add {raw_lo}, {raw_lo}, #128",
        "add {raw_hi}, {raw_hi}, #128",
        "ld1r {{v29.8h}}, [{phase_lo}], #2",
        "ld1r {{v30.8h}}, [{phase_hi}], #2",
        "mla v25.8h, v8.8h, v5.h[0]",
        "mla v26.8h, v9.8h, v5.h[0]",
        "ld1r {{v31.8h}}, [{phase_lo}], {pstride}",
        "ld1r {{v2.8h}}, [{phase_hi}], {pstride}",
        "mla v29.8h, v19.8h, v5.h[0]",
        "mla v30.8h, v20.8h, v5.h[0]",
        ".else",
        "ldr q24, [{phase_lo}], #16",
        "ldr q23, [{phase_hi}], #16",
        "ldp q8, q10, [{raw_lo}]",
        "ldp q9, q11, [{raw_hi}]",
        "ldp q19, q12, [{raw_lo}, #64]",
        "ldp q20, q13, [{raw_hi}, #64]",
        "add {raw_lo}, {raw_lo}, #128",
        "add {raw_hi}, {raw_hi}, #128",
        "dup v25.8h, v24.h[0]",
        "dup v26.8h, v23.h[0]",
        "dup v29.8h, v24.h[4]",
        "dup v30.8h, v23.h[4]",
        "mla v25.8h, v8.8h, v5.h[0]",
        "mla v26.8h, v9.8h, v5.h[0]",
        "dup v21.8h, v24.h[1]",
        "dup v22.8h, v23.h[1]",
        "mla v29.8h, v19.8h, v5.h[0]",
        "mla v30.8h, v20.8h, v5.h[0]",
        "dup v31.8h, v24.h[5]",
        "dup v2.8h, v23.h[5]",
        ".endif",
        ".if {sve}",
        "smulh z8.h, z25.h, z6.h",
        "smulh z9.h, z26.h, z6.h",
        "smulh z19.h, z29.h, z6.h",
        "smulh z20.h, z30.h, z6.h",
        ".else",
        "sqdmulh v8.8h, v25.8h, v6.8h",
        "sqdmulh v9.8h, v26.8h, v6.8h",
        "sqdmulh v19.8h, v29.8h, v6.8h",
        "sqdmulh v20.8h, v30.8h, v6.8h",
        "sshr v8.8h, v8.8h, #1",
        "sshr v9.8h, v9.8h, #1",
        "sshr v19.8h, v19.8h, #1",
        "sshr v20.8h, v20.8h, #1",
        ".endif",
        // Interleave Class A facet ALU with Class B phase mla+smulh
        "mla v21.8h, v10.8h, v5.h[0]",
        "mla v22.8h, v11.8h, v5.h[0]",
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "mla v31.8h, v12.8h, v5.h[0]",
        "mla v2.8h, v13.8h, v5.h[0]",
        "add v29.8h, v19.8h, v20.8h",
        "sabd v30.8h, v19.8h, v20.8h",
        ".if {sve}",
        "smulh z10.h, z21.h, z6.h",
        "smulh z11.h, z22.h, z6.h",
        ".else",
        "sqdmulh v10.8h, v21.8h, v6.8h",
        "sqdmulh v11.8h, v22.8h, v6.8h",
        "sshr v10.8h, v10.8h, #1",
        "sshr v11.8h, v11.8h, #1",
        ".endif",
        "abs v25.8h, v24.8h",
        "abs v26.8h, v29.8h",
        ".if {sve}",
        "smulh z12.h, z31.h, z6.h",
        "smulh z13.h, z2.h, z6.h",
        ".else",
        "sqdmulh v12.8h, v31.8h, v6.8h",
        "sqdmulh v13.8h, v2.8h, v6.8h",
        "sshr v12.8h, v12.8h, #1",
        "sshr v13.8h, v13.8h, #1",
        ".endif",
        "shadd v21.8h, v25.8h, v23.8h",
        "shadd v22.8h, v26.8h, v30.8h",
        "add v31.8h, v25.8h, v21.8h",
        "add v25.8h, v26.8h, v22.8h",
        "smax v26.8h, v31.8h, v25.8h",
        "smax v21.8h, v31.8h, v23.8h",
        "smax v22.8h, v25.8h, v30.8h",
        ".endif",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z26.h, z16.h",
        "b.ne 4f",
        ".else",
        "cmgt v26.8h, v26.8h, v16.8h",
        "umaxv h26, v26.8h",
        "fmov w12, s26",
        "tbnz w12, #0, 4f",
        ".endif",
        "3:",
        // Interleave Class A mass + syndrome smlal with Class B facet ALU
        "ldr d2, [{weights}], #8",
        "uqsub v21.8h, v21.8h, v17.8h",
        "uqsub v22.8h, v22.8h, v17.8h",
        "usra v3.8h, v21.8h, #2",
        "usra v3.8h, v22.8h, #2",
        "sub v25.8h, v8.8h, v19.8h",
        "add v21.8h, v25.8h, v8.8h",
        "sub v22.8h, v25.8h, v19.8h",
        "add v24.8h, v10.8h, v11.8h",
        "sabd v23.8h, v10.8h, v11.8h",
        "smlal v7.4s, v22.4h, v2.h[0]",
        "smlal2 v1.4s, v22.8h, v2.h[0]",
        "add v29.8h, v12.8h, v13.8h",
        "sabd v30.8h, v12.8h, v13.8h",
        "smlal v0.4s, v21.4h, v2.h[1]",
        "smlal2 v28.4s, v21.8h, v2.h[1]",
        "sub v25.8h, v9.8h, v20.8h",
        "abs v21.8h, v24.8h",
        "abs v22.8h, v29.8h",
        "add v26.8h, v25.8h, v9.8h",
        "sub v25.8h, v25.8h, v20.8h",
        "smlal v7.4s, v25.4h, v2.h[2]",
        "smlal2 v1.4s, v25.8h, v2.h[2]",
        "shadd v31.8h, v21.8h, v23.8h",
        "shadd v25.8h, v22.8h, v30.8h",
        "smlal v0.4s, v26.4h, v2.h[3]",
        "smlal2 v28.4s, v26.8h, v2.h[3]",
        "add v31.8h, v21.8h, v31.8h",
        "add v25.8h, v22.8h, v25.8h",
        "smax v26.8h, v31.8h, v25.8h",
        "smax v21.8h, v31.8h, v23.8h",
        "smax v22.8h, v25.8h, v30.8h",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z26.h, z16.h",
        "b.ne 8f",
        ".else",
        "cmgt v26.8h, v26.8h, v16.8h",
        "umaxv h26, v26.8h",
        "fmov w12, s26",
        "tbnz w12, #0, 8f",
        ".endif",
        "9:",
        // Interleave Class B mass + syndrome smlal with contiguous carry ldp/add+mla/stp
        ".if {first}",
        "uqsub v21.8h, v21.8h, v17.8h",
        "uqsub v22.8h, v22.8h, v17.8h",
        "usra v27.8h, v21.8h, #2",
        "usra v27.8h, v22.8h, #2",
        "stp q8, q10, [{carry_lo}]",
        "stp q9, q11, [{carry_hi}]",
        "sub v23.8h, v10.8h, v12.8h",
        "sub v24.8h, v11.8h, v13.8h",
        "add v21.8h, v23.8h, v10.8h",
        "sub v23.8h, v23.8h, v12.8h",
        "smlal v14.4s, v23.4h, v2.h[0]",
        "smlal2 v15.4s, v23.8h, v2.h[0]",
        "add v22.8h, v24.8h, v11.8h",
        "sub v24.8h, v24.8h, v13.8h",
        "stp q19, q12, [{carry_lo}, #64]",
        "stp q20, q13, [{carry_hi}, #64]",
        "add {carry_lo}, {carry_lo}, #128",
        "add {carry_hi}, {carry_hi}, #128",
        "smlal v18.4s, v21.4h, v2.h[1]",
        "smlal2 v4.4s, v21.8h, v2.h[1]",
        "smlal v14.4s, v24.4h, v2.h[2]",
        "smlal2 v15.4s, v24.8h, v2.h[2]",
        "smlal v18.4s, v22.4h, v2.h[3]",
        "smlal2 v4.4s, v22.8h, v2.h[3]",
        ".else",
        "ldp q25, q26, [{carry_lo}]",
        "ldp q29, q30, [{carry_hi}]",
        "uqsub v21.8h, v21.8h, v17.8h",
        "uqsub v22.8h, v22.8h, v17.8h",
        "usra v27.8h, v21.8h, #2",
        "usra v27.8h, v22.8h, #2",
        "sub v23.8h, v10.8h, v12.8h",
        "sub v24.8h, v11.8h, v13.8h",
        "add v21.8h, v23.8h, v10.8h",
        "sub v23.8h, v23.8h, v12.8h",
        "mla v25.8h, v8.8h, v5.h[1]",
        "mla v26.8h, v10.8h, v5.h[1]",
        "mla v29.8h, v9.8h, v5.h[1]",
        "mla v30.8h, v11.8h, v5.h[1]",
        "smlal v14.4s, v23.4h, v2.h[0]",
        "smlal2 v15.4s, v23.8h, v2.h[0]",
        "add v22.8h, v24.8h, v11.8h",
        "sub v24.8h, v24.8h, v13.8h",
        "stp q25, q26, [{carry_lo}]",
        "stp q29, q30, [{carry_hi}]",
        "ldp q25, q26, [{carry_lo}, #64]",
        "ldp q29, q30, [{carry_hi}, #64]",
        "smlal v18.4s, v21.4h, v2.h[1]",
        "smlal2 v4.4s, v21.8h, v2.h[1]",
        "add v25.8h, v25.8h, v19.8h",
        "add v26.8h, v26.8h, v12.8h",
        "add v29.8h, v29.8h, v20.8h",
        "add v30.8h, v30.8h, v13.8h",
        "smlal v14.4s, v24.4h, v2.h[2]",
        "smlal2 v15.4s, v24.8h, v2.h[2]",
        "stp q25, q26, [{carry_lo}, #64]",
        "stp q29, q30, [{carry_hi}, #64]",
        "add {carry_lo}, {carry_lo}, #128",
        "add {carry_hi}, {carry_hi}, #128",
        "smlal v18.4s, v22.4h, v2.h[3]",
        "smlal2 v4.4s, v22.8h, v2.h[3]",
        ".endif",
        "subs {left}, {left}, #1",
        "b.ne 2b",
        // Final site (site = 80): ldr s loads exact 4 bytes (2 i16s, zero OOB)
        "ldr s24, [{phase_lo}]",
        "ldr s23, [{phase_hi}]",
        "ldp q8, q10, [{raw_lo}]",
        "ldp q9, q11, [{raw_hi}]",
        "dup v25.8h, v24.h[0]",
        "dup v26.8h, v23.h[0]",
        "dup v21.8h, v24.h[1]",
        "dup v22.8h, v23.h[1]",
        "mla v25.8h, v8.8h, v5.h[0]",
        "mla v26.8h, v9.8h, v5.h[0]",
        "mla v21.8h, v10.8h, v5.h[0]",
        "mla v22.8h, v11.8h, v5.h[0]",
        ".if {sve}",
        "smulh z8.h, z25.h, z6.h",
        "smulh z9.h, z26.h, z6.h",
        "smulh z10.h, z21.h, z6.h",
        "smulh z11.h, z22.h, z6.h",
        ".else",
        "sqdmulh v8.8h, v25.8h, v6.8h",
        "sqdmulh v9.8h, v26.8h, v6.8h",
        "sqdmulh v10.8h, v21.8h, v6.8h",
        "sqdmulh v11.8h, v22.8h, v6.8h",
        "sshr v8.8h, v8.8h, #1",
        "sshr v9.8h, v9.8h, #1",
        "sshr v10.8h, v10.8h, #1",
        "sshr v11.8h, v11.8h, #1",
        ".endif",
        // Tail Class A facet
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "abs v21.8h, v24.8h",
        "shadd v26.8h, v21.8h, v23.8h",
        "add v31.8h, v21.8h, v26.8h",
        "smax v21.8h, v31.8h, v23.8h",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z31.h, z16.h",
        "b.ne 5f",
        ".else",
        "cmgt v26.8h, v31.8h, v16.8h",
        "umaxv h2, v26.8h",
        "fmov w12, s2",
        "tbnz w12, #0, 5f",
        ".endif",
        "6:",
        "uqsub v21.8h, v21.8h, v17.8h",
        "usra v3.8h, v21.8h, #2",
        // Tail Class B facet
        "add v24.8h, v10.8h, v11.8h",
        "sabd v23.8h, v10.8h, v11.8h",
        "abs v21.8h, v24.8h",
        "shadd v26.8h, v21.8h, v23.8h",
        "add v31.8h, v21.8h, v26.8h",
        "smax v21.8h, v31.8h, v23.8h",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z31.h, z16.h",
        "b.ne 10f",
        ".else",
        "cmgt v26.8h, v31.8h, v16.8h",
        "umaxv h2, v26.8h",
        "fmov w12, s2",
        "tbnz w12, #0, 10f",
        ".endif",
        "11:",
        "uqsub v21.8h, v21.8h, v17.8h",
        "usra v27.8h, v21.8h, #2",
        "ldr d2, [{tail_weights}]",
        "smlal v7.4s, v8.4h, v2.h[0]",
        "smlal2 v1.4s, v8.8h, v2.h[0]",
        "smlal v0.4s, v8.4h, v2.h[1]",
        "smlal2 v28.4s, v8.8h, v2.h[1]",
        "smlal v7.4s, v9.4h, v2.h[2]",
        "smlal2 v1.4s, v9.8h, v2.h[2]",
        "smlal v0.4s, v9.4h, v2.h[3]",
        "smlal2 v28.4s, v9.8h, v2.h[3]",
        "smlal v14.4s, v10.4h, v2.h[0]",
        "smlal2 v15.4s, v10.8h, v2.h[0]",
        "smlal v18.4s, v10.4h, v2.h[1]",
        "smlal2 v4.4s, v10.8h, v2.h[1]",
        "smlal v14.4s, v11.4h, v2.h[2]",
        "smlal2 v15.4s, v11.8h, v2.h[2]",
        "smlal v18.4s, v11.4h, v2.h[3]",
        "smlal2 v4.4s, v11.8h, v2.h[3]",
        ".if {first}",
        "stp q8, q10, [{carry_lo}]",
        "stp q9, q11, [{carry_hi}]",
        ".else",
        "ldp q21, q22, [{carry_lo}]",
        "ldp q23, q24, [{carry_hi}]",
        "add v21.8h, v21.8h, v8.8h",
        "add v22.8h, v22.8h, v10.8h",
        "add v23.8h, v23.8h, v9.8h",
        "add v24.8h, v24.8h, v11.8h",
        "stp q21, q22, [{carry_lo}]",
        "stp q23, q24, [{carry_hi}]",
        ".endif",
        "b 7f",
        // Out-of-line fixup 4: Class A pair (v8, v9, v21) & (v19, v20, v22)
        "4:",
        "cmgt v2.8h, v31.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "bsl v24.16b, v6.16b, v16.16b",
        "and v24.16b, v2.16b, v24.16b",
        "sub v26.8h, v16.8h, v31.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "smax v23.8h, v26.8h, v23.8h",
        "bit v21.16b, v23.16b, v2.16b",
        "abs v26.8h, v8.8h",
        "abs v23.8h, v9.8h",
        "cmgt v26.8h, v23.8h, v26.8h",
        "bic v31.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v8.8h, v8.8h, v31.8h",
        "sub v9.8h, v9.8h, v24.8h",
        "cmgt v2.8h, v25.8h, v16.8h",
        "cmlt v29.8h, v29.8h, #0",
        "bsl v29.16b, v6.16b, v16.16b",
        "and v29.16b, v2.16b, v29.16b",
        "sub v26.8h, v16.8h, v25.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v30.8h, v16.8h, v30.8h",
        "smax v30.8h, v26.8h, v30.8h",
        "bit v22.16b, v30.16b, v2.16b",
        "abs v26.8h, v19.8h",
        "abs v30.8h, v20.8h",
        "cmgt v26.8h, v30.8h, v26.8h",
        "bic v25.16b, v29.16b, v26.16b",
        "and v29.16b, v26.16b, v29.16b",
        "sub v19.8h, v19.8h, v25.8h",
        "sub v20.8h, v20.8h, v29.8h",
        "b 3b",
        // Out-of-line fixup 8: Class B pair (v10, v11, v21) & (v12, v13, v22)
        "8:",
        "cmgt v2.8h, v31.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "bsl v24.16b, v6.16b, v16.16b",
        "and v24.16b, v2.16b, v24.16b",
        "sub v26.8h, v16.8h, v31.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "smax v23.8h, v26.8h, v23.8h",
        "bit v21.16b, v23.16b, v2.16b",
        "abs v26.8h, v10.8h",
        "abs v23.8h, v11.8h",
        "cmgt v26.8h, v23.8h, v26.8h",
        "bic v31.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v10.8h, v10.8h, v31.8h",
        "sub v11.8h, v11.8h, v24.8h",
        "cmgt v2.8h, v25.8h, v16.8h",
        "cmlt v29.8h, v29.8h, #0",
        "bsl v29.16b, v6.16b, v16.16b",
        "and v29.16b, v2.16b, v29.16b",
        "sub v26.8h, v16.8h, v25.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v30.8h, v16.8h, v30.8h",
        "smax v30.8h, v26.8h, v30.8h",
        "bit v22.16b, v30.16b, v2.16b",
        "abs v26.8h, v12.8h",
        "abs v30.8h, v13.8h",
        "cmgt v26.8h, v30.8h, v26.8h",
        "bic v25.16b, v29.16b, v26.16b",
        "and v29.16b, v26.16b, v29.16b",
        "sub v12.8h, v12.8h, v25.8h",
        "sub v13.8h, v13.8h, v29.8h",
        "ldr d2, [{weights}, #-8]",
        "b 9b",
        // Out-of-line fixup 5: Tail Class A (v8, v9, v21)
        "5:",
        "cmgt v2.8h, v31.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "bsl v24.16b, v6.16b, v16.16b",
        "and v24.16b, v2.16b, v24.16b",
        "sub v26.8h, v16.8h, v31.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "smax v23.8h, v26.8h, v23.8h",
        "bit v21.16b, v23.16b, v2.16b",
        "abs v26.8h, v8.8h",
        "abs v23.8h, v9.8h",
        "cmgt v26.8h, v23.8h, v26.8h",
        "bic v31.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v8.8h, v8.8h, v31.8h",
        "sub v9.8h, v9.8h, v24.8h",
        "b 6b",
        // Out-of-line fixup 10: Tail Class B (v10, v11, v21)
        "10:",
        "cmgt v2.8h, v31.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "bsl v24.16b, v6.16b, v16.16b",
        "and v24.16b, v2.16b, v24.16b",
        "sub v26.8h, v16.8h, v31.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "smax v23.8h, v26.8h, v23.8h",
        "bit v21.16b, v23.16b, v2.16b",
        "abs v26.8h, v10.8h",
        "abs v23.8h, v11.8h",
        "cmgt v26.8h, v23.8h, v26.8h",
        "bic v31.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v10.8h, v10.8h, v31.8h",
        "sub v11.8h, v11.8h, v24.8h",
        "b 11b",
        "7:",
        sve = const { SVE as u8 },
        first = const { FIRST as u8 },
        ld = const { LD_MODE },
        al6 = const { AL6 as u8 },
        pstride = in(reg) pstride,
        raw_lo = inout(reg) raw.add(class) => _,
        raw_hi = inout(reg) raw.add(class + MATE) => _,
        carry_lo = inout(reg) carry.add(class) => _,
        carry_hi = inout(reg) carry.add(class + MATE) => _,
        phase_lo = inout(reg) phase.add(class) => _,
        phase_hi = inout(reg) phase.add(class + MATE) => _,
        weights = inout(reg) PAIR_WEIGHTS.as_ptr() => _,
        tail_weights = in(reg) MATE_WEIGHTS[SITES - 1].as_ptr(),
        left = inout(reg) 40_usize => _,
        in("v5") vld1q_s16(PRED_PAIR_CONSTS.as_ptr()),
        in("v6") vdupq_n_s16(-(P as i16)),
        in("v16") vdupq_n_s16(P as i16),
        in("v17") vdupq_n_u16((PIVOT - 3) as u16),
        inout("v7") fwd0_lo, inout("v1") fwd0_hi,
        inout("v0") rev0_lo, inout("v28") rev0_hi, inout("v3") mass0,
        inout("v14") fwd1_lo, inout("v15") fwd1_hi,
        inout("v18") rev1_lo, inout("v4") rev1_hi, inout("v27") mass1,
        out("x12") _,
        out("v2") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
        out("v12") _, out("v13") _, out("v19") _, out("v20") _, out("v21") _,
        out("v22") _, out("v23") _, out("v24") _, out("v25") _, out("v26") _,
        out("v29") _, out("v30") _, out("v31") _,
        out("p0") _, out("p1") _,
        options(nostack),
    );
    let reduce = |a| vreinterpretq_s16_s32(vmlsq_n_s32(a, vqrdmulhq_n_s32(a, 4409617), Q));
    (
        ([vuzp1q_s16(reduce(fwd0_lo), reduce(fwd0_hi)),
          vuzp1q_s16(reduce(rev0_lo), reduce(rev0_hi))], mass0),
        ([vuzp1q_s16(reduce(fwd1_lo), reduce(fwd1_hi)),
          vuzp1q_s16(reduce(rev1_lo), reduce(rev1_hi))], mass1),
    )
}

/// Fused flush variant of [`predicate_exact_pair`] for `c % FLUSH == FLUSH - 1` (and final chunks):
/// reads `carry` (`dev16`), adds this chunk's nearest deviations in `i16`, and widens+accumulates
/// directly into 32-bit `dev` (`devs`) without writing dead `dev16` back or running `flush16_nozero`.
#[inline(always)]
unsafe fn predicate_exact_pair_flush<const SVE: bool, const LD_MODE: u8, const PF: u8, const AL6: bool>(
    raw: *mut int16x8_t, phase: *const i16, carry: *mut int16x8_t, dev: *mut int32x4_t,
    class: usize, side0: [i16; 2], side1: [i16; 2],
) -> (([int16x8_t; 2], uint16x8_t), ([int16x8_t; 2], uint16x8_t)) {
    let mut fwd0_lo = vdupq_n_s32(i32::from(side0[0]));
    let mut fwd0_hi = fwd0_lo;
    let mut rev0_lo = vdupq_n_s32(i32::from(side0[1]));
    let mut rev0_hi = rev0_lo;
    let mut mass0 = vdupq_n_u16(0);
    let mut fwd1_lo = vdupq_n_s32(i32::from(side1[0]));
    let mut fwd1_hi = fwd1_lo;
    let mut rev1_lo = vdupq_n_s32(i32::from(side1[1]));
    let mut rev1_hi = rev1_lo;
    let mut mass1 = vdupq_n_u16(0);
    let pstride: usize = if LD_MODE == 1 { 6 } else { 8 };
    core::arch::asm!(
        ".if {sve}",
        "ptrue p0.h, vl8",
        ".endif",
        ".if {pf} == 0",
        "prfm pstl1keep, [{dev_lo}, #0]",
        "prfm pstl1keep, [{dev_lo}, #128]",
        "prfm pstl1keep, [{dev_lo}, #256]",
        "prfm pstl1keep, [{dev_lo}, #384]",
        "prfm pstl1keep, [{dev_lo}, #512]",
        "prfm pstl1keep, [{dev_lo}, #640]",
        "prfm pstl1keep, [{dev_hi}, #0]",
        "prfm pstl1keep, [{dev_hi}, #128]",
        "prfm pstl1keep, [{dev_hi}, #256]",
        "prfm pstl1keep, [{dev_hi}, #384]",
        "prfm pstl1keep, [{dev_hi}, #512]",
        "prfm pstl1keep, [{dev_hi}, #640]",
        ".elseif {pf} == 2",
        "prfm pstl2keep, [{dev_lo}, #0]",
        "prfm pstl2keep, [{dev_lo}, #128]",
        "prfm pstl2keep, [{dev_lo}, #256]",
        "prfm pstl2keep, [{dev_lo}, #384]",
        "prfm pstl2keep, [{dev_lo}, #512]",
        "prfm pstl2keep, [{dev_lo}, #640]",
        "prfm pstl2keep, [{dev_hi}, #0]",
        "prfm pstl2keep, [{dev_hi}, #128]",
        "prfm pstl2keep, [{dev_hi}, #256]",
        "prfm pstl2keep, [{dev_hi}, #384]",
        "prfm pstl2keep, [{dev_hi}, #512]",
        "prfm pstl2keep, [{dev_hi}, #640]",
        ".endif",
        ".if {al6}",
        ".p2align 6",
        ".endif",
        "2:",
        ".if {ld} == 2",
        "ld2r {{v25.8h, v26.8h}}, [{phase_lo}], {pstride}",
        "ld2r {{v21.8h, v22.8h}}, [{phase_hi}], {pstride}",
        "ldp q8, q10, [{raw_lo}], #128",
        "ldp q9, q11, [{raw_hi}], #128",
        "ld2r {{v29.8h, v30.8h}}, [{phase_lo}], {pstride}",
        "ld2r {{v23.8h, v24.8h}}, [{phase_hi}], {pstride}",
        "ldp q19, q12, [{raw_lo}, #-64]",
        "ldp q20, q13, [{raw_hi}, #-64]",
        "mla v25.8h, v8.8h, v5.8h",
        "mla v21.8h, v9.8h, v5.8h",
        "mla v29.8h, v19.8h, v5.8h",
        "mla v23.8h, v20.8h, v5.8h",
        "mla v30.8h, v12.8h, v5.8h",
        "mla v24.8h, v13.8h, v5.8h",
        "mla v26.8h, v10.8h, v5.8h",
        "mla v22.8h, v11.8h, v5.8h",
        ".if {sve}",
        "smulh z8.h, z25.h, z6.h",
        "smulh z9.h, z21.h, z6.h",
        "smulh z19.h, z29.h, z6.h",
        "smulh z20.h, z23.h, z6.h",
        "smulh z12.h, z30.h, z6.h",
        "smulh z13.h, z24.h, z6.h",
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "smulh z10.h, z26.h, z6.h",
        "smulh z11.h, z22.h, z6.h",
        "add v29.8h, v19.8h, v20.8h",
        "sabd v30.8h, v19.8h, v20.8h",
        ".else",
        "sqdmulh v8.8h, v25.8h, v6.8h",
        "sqdmulh v9.8h, v21.8h, v6.8h",
        "sqdmulh v19.8h, v29.8h, v6.8h",
        "sqdmulh v20.8h, v23.8h, v6.8h",
        "sqdmulh v12.8h, v30.8h, v6.8h",
        "sqdmulh v13.8h, v24.8h, v6.8h",
        "sqdmulh v10.8h, v26.8h, v6.8h",
        "sqdmulh v11.8h, v22.8h, v6.8h",
        "sshr v8.8h, v8.8h, #1",
        "sshr v9.8h, v9.8h, #1",
        "sshr v19.8h, v19.8h, #1",
        "sshr v20.8h, v20.8h, #1",
        "sshr v12.8h, v12.8h, #1",
        "sshr v13.8h, v13.8h, #1",
        "sshr v10.8h, v10.8h, #1",
        "sshr v11.8h, v11.8h, #1",
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "add v29.8h, v19.8h, v20.8h",
        "sabd v30.8h, v19.8h, v20.8h",
        ".endif",
        "abs v25.8h, v24.8h",
        "abs v26.8h, v29.8h",
        "shadd v21.8h, v25.8h, v23.8h",
        "shadd v22.8h, v26.8h, v30.8h",
        "add v31.8h, v25.8h, v21.8h",
        "add v25.8h, v26.8h, v22.8h",
        "smax v26.8h, v31.8h, v25.8h",
        "smax v21.8h, v31.8h, v23.8h",
        "smax v22.8h, v25.8h, v30.8h",
        ".else",
        ".if {ld} == 1",
        "ld1r {{v25.8h}}, [{phase_lo}], #2",
        "ld1r {{v26.8h}}, [{phase_hi}], #2",
        "ldp q8, q10, [{raw_lo}], #128",
        "ldp q9, q11, [{raw_hi}], #128",
        "ld1r {{v21.8h}}, [{phase_lo}], {pstride}",
        "ld1r {{v22.8h}}, [{phase_hi}], {pstride}",
        "ldp q19, q12, [{raw_lo}, #-64]",
        "ldp q20, q13, [{raw_hi}, #-64]",
        "ld1r {{v29.8h}}, [{phase_lo}], #2",
        "ld1r {{v30.8h}}, [{phase_hi}], #2",
        "mla v25.8h, v8.8h, v5.8h",
        "mla v26.8h, v9.8h, v5.8h",
        "ld1r {{v31.8h}}, [{phase_lo}], {pstride}",
        "ld1r {{v2.8h}}, [{phase_hi}], {pstride}",
        "mla v29.8h, v19.8h, v5.8h",
        "mla v30.8h, v20.8h, v5.8h",
        ".else",
        "ldr q24, [{phase_lo}], #16",
        "ldr q23, [{phase_hi}], #16",
        "ldp q8, q10, [{raw_lo}], #128",
        "ldp q9, q11, [{raw_hi}], #128",
        "ldp q19, q12, [{raw_lo}, #-64]",
        "ldp q20, q13, [{raw_hi}, #-64]",
        "dup v25.8h, v24.h[0]",
        "dup v26.8h, v23.h[0]",
        "dup v29.8h, v24.h[4]",
        "dup v30.8h, v23.h[4]",
        "mla v25.8h, v8.8h, v5.8h",
        "mla v26.8h, v9.8h, v5.8h",
        "dup v21.8h, v24.h[1]",
        "dup v22.8h, v23.h[1]",
        "mla v29.8h, v19.8h, v5.8h",
        "mla v30.8h, v20.8h, v5.8h",
        "dup v31.8h, v24.h[5]",
        "dup v2.8h, v23.h[5]",
        ".endif",
        ".if {sve}",
        "smulh z8.h, z25.h, z6.h",
        "smulh z9.h, z26.h, z6.h",
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "smulh z19.h, z29.h, z6.h",
        "smulh z20.h, z30.h, z6.h",
        ".else",
        "sqdmulh v8.8h, v25.8h, v6.8h",
        "sqdmulh v9.8h, v26.8h, v6.8h",
        "sshr v8.8h, v8.8h, #1",
        "sshr v9.8h, v9.8h, #1",
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "sqdmulh v19.8h, v29.8h, v6.8h",
        "sqdmulh v20.8h, v30.8h, v6.8h",
        "sshr v19.8h, v19.8h, #1",
        "sshr v20.8h, v20.8h, #1",
        ".endif",
        "add v29.8h, v19.8h, v20.8h",
        "sabd v30.8h, v19.8h, v20.8h",
        "mla v21.8h, v10.8h, v5.8h",
        "mla v22.8h, v11.8h, v5.8h",
        "abs v25.8h, v24.8h",
        "mla v31.8h, v12.8h, v5.8h",
        "mla v2.8h, v13.8h, v5.8h",
        "abs v26.8h, v29.8h",
        ".if {sve}",
        "smulh z10.h, z21.h, z6.h",
        "smulh z11.h, z22.h, z6.h",
        ".else",
        "sqdmulh v10.8h, v21.8h, v6.8h",
        "sqdmulh v11.8h, v22.8h, v6.8h",
        "sshr v10.8h, v10.8h, #1",
        "sshr v11.8h, v11.8h, #1",
        ".endif",
        "shadd v21.8h, v25.8h, v23.8h",
        "shadd v22.8h, v26.8h, v30.8h",
        ".if {sve}",
        "smulh z12.h, z31.h, z6.h",
        "smulh z13.h, z2.h, z6.h",
        ".else",
        "sqdmulh v12.8h, v31.8h, v6.8h",
        "sqdmulh v13.8h, v2.8h, v6.8h",
        "sshr v12.8h, v12.8h, #1",
        "sshr v13.8h, v13.8h, #1",
        ".endif",
        "add v31.8h, v25.8h, v21.8h",
        "add v25.8h, v26.8h, v22.8h",
        "smax v26.8h, v31.8h, v25.8h",
        "smax v21.8h, v31.8h, v23.8h",
        "smax v22.8h, v25.8h, v30.8h",
        ".endif",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z26.h, z16.h",
        "b.ne 4f",
        ".else",
        "cmgt v26.8h, v26.8h, v16.8h",
        "umaxv h26, v26.8h",
        "fmov w12, s26",
        "tbnz w12, #0, 4f",
        ".endif",
        "3:",
        "ldr d2, [{weights}], #8",
        "uqsub v21.8h, v21.8h, v17.8h",
        "uqsub v22.8h, v22.8h, v17.8h",
        "usra v3.8h, v21.8h, #2",
        "usra v3.8h, v22.8h, #2",
        "sub v25.8h, v8.8h, v19.8h",
        "add v21.8h, v25.8h, v8.8h",
        "sub v22.8h, v25.8h, v19.8h",
        "add v24.8h, v10.8h, v11.8h",
        "sabd v23.8h, v10.8h, v11.8h",
        "smlal v7.4s, v22.4h, v2.h[0]",
        "smlal2 v1.4s, v22.8h, v2.h[0]",
        "add v29.8h, v12.8h, v13.8h",
        "sabd v30.8h, v12.8h, v13.8h",
        "smlal v0.4s, v21.4h, v2.h[1]",
        "smlal2 v28.4s, v21.8h, v2.h[1]",
        "sub v25.8h, v9.8h, v20.8h",
        "abs v21.8h, v24.8h",
        "abs v22.8h, v29.8h",
        "add v26.8h, v25.8h, v9.8h",
        "sub v25.8h, v25.8h, v20.8h",
        "smlal v7.4s, v25.4h, v2.h[2]",
        "smlal2 v1.4s, v25.8h, v2.h[2]",
        "shadd v31.8h, v21.8h, v23.8h",
        "shadd v25.8h, v22.8h, v30.8h",
        "smlal v0.4s, v26.4h, v2.h[3]",
        "smlal2 v28.4s, v26.8h, v2.h[3]",
        "add v31.8h, v21.8h, v31.8h",
        "add v25.8h, v22.8h, v25.8h",
        "smax v26.8h, v31.8h, v25.8h",
        "smax v21.8h, v31.8h, v23.8h",
        "smax v22.8h, v25.8h, v30.8h",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z26.h, z16.h",
        "b.ne 8f",
        ".else",
        "cmgt v26.8h, v26.8h, v16.8h",
        "umaxv h26, v26.8h",
        "fmov w12, s26",
        "tbnz w12, #0, 8f",
        ".endif",
        "9:",
        // Fused carry load + direct widening accumulate into 32-bit dev (zero dev16 stores)
        "ldp q25, q26, [{carry_lo}], #128",
        "ldp q29, q30, [{carry_hi}], #128",
        "uqsub v21.8h, v21.8h, v17.8h",
        "uqsub v22.8h, v22.8h, v17.8h",
        "usra v27.8h, v21.8h, #2",
        "usra v27.8h, v22.8h, #2",
        "sub v23.8h, v10.8h, v12.8h",
        "sub v24.8h, v11.8h, v13.8h",
        "add v21.8h, v23.8h, v10.8h",
        "sub v23.8h, v23.8h, v12.8h",
        "add v25.8h, v25.8h, v8.8h",
        "add v26.8h, v26.8h, v10.8h",
        "ldp q8, q10, [{dev_lo}]",
        "smlal v14.4s, v23.4h, v2.h[0]",
        "smlal2 v15.4s, v23.8h, v2.h[0]",
        "add v29.8h, v29.8h, v9.8h",
        "add v30.8h, v30.8h, v11.8h",
        "add v22.8h, v24.8h, v11.8h",
        "sub v24.8h, v24.8h, v13.8h",
        "ldp q9, q11, [{dev_lo}, #32]",
        "ldp q23, q31, [{dev_hi}]",
        "saddw v8.4s, v8.4s, v25.4h",
        "saddw2 v10.4s, v10.4s, v25.8h",
        "smlal v18.4s, v21.4h, v2.h[1]",
        "smlal2 v4.4s, v21.8h, v2.h[1]",
        "saddw v9.4s, v9.4s, v26.4h",
        "saddw2 v11.4s, v11.4s, v26.8h",
        "stp q8, q10, [{dev_lo}], #256",
        "stp q9, q11, [{dev_lo}, #-224]",
        "ldp q25, q26, [{dev_hi}, #32]",
        "ldp q8, q10, [{carry_lo}, #-64]",
        "ldp q9, q11, [{carry_hi}, #-64]",
        "saddw v23.4s, v23.4s, v29.4h",
        "saddw2 v31.4s, v31.4s, v29.8h",
        "smlal v14.4s, v24.4h, v2.h[2]",
        "smlal2 v15.4s, v24.8h, v2.h[2]",
        "saddw v25.4s, v25.4s, v30.4h",
        "saddw2 v26.4s, v26.4s, v30.8h",
        "stp q23, q31, [{dev_hi}], #256",
        "stp q25, q26, [{dev_hi}, #-224]",
        "add v8.8h, v8.8h, v19.8h",
        "add v10.8h, v10.8h, v12.8h",
        "ldp q19, q12, [{dev_lo}, #-128]",
        "ldp q25, q26, [{dev_lo}, #-96]",
        "add v9.8h, v9.8h, v20.8h",
        "add v11.8h, v11.8h, v13.8h",
        "ldp q20, q13, [{dev_hi}, #-128]",
        "ldp q29, q30, [{dev_hi}, #-96]",
        "smlal v18.4s, v22.4h, v2.h[3]",
        "smlal2 v4.4s, v22.8h, v2.h[3]",
        "saddw v19.4s, v19.4s, v8.4h",
        "saddw2 v12.4s, v12.4s, v8.8h",
        "saddw v25.4s, v25.4s, v10.4h",
        "saddw2 v26.4s, v26.4s, v10.8h",
        "stp q19, q12, [{dev_lo}, #-128]",
        "stp q25, q26, [{dev_lo}, #-96]",
        "saddw v20.4s, v20.4s, v9.4h",
        "saddw2 v13.4s, v13.4s, v9.8h",
        "saddw v29.4s, v29.4s, v11.4h",
        "saddw2 v30.4s, v30.4s, v11.8h",
        "stp q20, q13, [{dev_hi}, #-128]",
        "stp q29, q30, [{dev_hi}, #-96]",
        ".if {pf} == 0",
        "prfm pstl1keep, [{dev_lo}, #512]",
        "prfm pstl1keep, [{dev_lo}, #640]",
        "prfm pstl1keep, [{dev_hi}, #512]",
        "prfm pstl1keep, [{dev_hi}, #640]",
        ".elseif {pf} == 2",
        "prfm pstl2keep, [{dev_lo}, #512]",
        "prfm pstl2keep, [{dev_lo}, #640]",
        "prfm pstl2keep, [{dev_hi}, #512]",
        "prfm pstl2keep, [{dev_hi}, #640]",
        ".endif",
        "subs {left}, {left}, #1",
        "b.ne 2b",
        // Final site (site = 80)
        "ldr s24, [{phase_lo}]",
        "ldr s23, [{phase_hi}]",
        "ldp q8, q10, [{raw_lo}]",
        "ldp q9, q11, [{raw_hi}]",
        "dup v25.8h, v24.h[0]",
        "dup v26.8h, v23.h[0]",
        "dup v21.8h, v24.h[1]",
        "dup v22.8h, v23.h[1]",
        "mla v25.8h, v8.8h, v5.8h",
        "mla v26.8h, v9.8h, v5.8h",
        "mla v21.8h, v10.8h, v5.8h",
        "mla v22.8h, v11.8h, v5.8h",
        ".if {sve}",
        "smulh z8.h, z25.h, z6.h",
        "smulh z9.h, z26.h, z6.h",
        "smulh z10.h, z21.h, z6.h",
        "smulh z11.h, z22.h, z6.h",
        ".else",
        "sqdmulh v8.8h, v25.8h, v6.8h",
        "sqdmulh v9.8h, v26.8h, v6.8h",
        "sqdmulh v10.8h, v21.8h, v6.8h",
        "sqdmulh v11.8h, v22.8h, v6.8h",
        "sshr v8.8h, v8.8h, #1",
        "sshr v9.8h, v9.8h, #1",
        "sshr v10.8h, v10.8h, #1",
        "sshr v11.8h, v11.8h, #1",
        ".endif",
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "abs v21.8h, v24.8h",
        "shadd v26.8h, v21.8h, v23.8h",
        "add v31.8h, v21.8h, v26.8h",
        "smax v21.8h, v31.8h, v23.8h",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z31.h, z16.h",
        "b.ne 5f",
        ".else",
        "cmgt v26.8h, v31.8h, v16.8h",
        "umaxv h2, v26.8h",
        "fmov w12, s2",
        "tbnz w12, #0, 5f",
        ".endif",
        "6:",
        "uqsub v21.8h, v21.8h, v17.8h",
        "usra v3.8h, v21.8h, #2",
        "add v24.8h, v10.8h, v11.8h",
        "sabd v23.8h, v10.8h, v11.8h",
        "abs v21.8h, v24.8h",
        "shadd v26.8h, v21.8h, v23.8h",
        "add v31.8h, v21.8h, v26.8h",
        "smax v21.8h, v31.8h, v23.8h",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z31.h, z16.h",
        "b.ne 10f",
        ".else",
        "cmgt v26.8h, v31.8h, v16.8h",
        "umaxv h2, v26.8h",
        "fmov w12, s2",
        "tbnz w12, #0, 10f",
        ".endif",
        "11:",
        "uqsub v21.8h, v21.8h, v17.8h",
        "usra v27.8h, v21.8h, #2",
        "ldr d2, [{tail_weights}]",
        "smlal v7.4s, v8.4h, v2.h[0]",
        "smlal2 v1.4s, v8.8h, v2.h[0]",
        "smlal v0.4s, v8.4h, v2.h[1]",
        "smlal2 v28.4s, v8.8h, v2.h[1]",
        "smlal v7.4s, v9.4h, v2.h[2]",
        "smlal2 v1.4s, v9.8h, v2.h[2]",
        "smlal v0.4s, v9.4h, v2.h[3]",
        "smlal2 v28.4s, v9.8h, v2.h[3]",
        "smlal v14.4s, v10.4h, v2.h[0]",
        "smlal2 v15.4s, v10.8h, v2.h[0]",
        "smlal v18.4s, v10.4h, v2.h[1]",
        "smlal2 v4.4s, v10.8h, v2.h[1]",
        "smlal v14.4s, v11.4h, v2.h[2]",
        "smlal2 v15.4s, v11.8h, v2.h[2]",
        "smlal v18.4s, v11.4h, v2.h[3]",
        "smlal2 v4.4s, v11.8h, v2.h[3]",
        "ldp q21, q22, [{carry_lo}]",
        "ldp q23, q24, [{carry_hi}]",
        "add v21.8h, v21.8h, v8.8h",
        "add v22.8h, v22.8h, v10.8h",
        "add v23.8h, v23.8h, v9.8h",
        "add v24.8h, v24.8h, v11.8h",
        "ldp q8, q10, [{dev_lo}]",
        "ldp q9, q11, [{dev_lo}, #32]",
        "saddw v8.4s, v8.4s, v21.4h",
        "saddw2 v10.4s, v10.4s, v21.8h",
        "saddw v9.4s, v9.4s, v22.4h",
        "saddw2 v11.4s, v11.4s, v22.8h",
        "stp q8, q10, [{dev_lo}]",
        "stp q9, q11, [{dev_lo}, #32]",
        "ldp q8, q10, [{dev_hi}]",
        "ldp q9, q11, [{dev_hi}, #32]",
        "saddw v8.4s, v8.4s, v23.4h",
        "saddw2 v10.4s, v10.4s, v23.8h",
        "saddw v9.4s, v9.4s, v24.4h",
        "saddw2 v11.4s, v11.4s, v24.8h",
        "stp q8, q10, [{dev_hi}]",
        "stp q9, q11, [{dev_hi}, #32]",
        "b 7f",
        // Out-of-line fixup 4: Class A pair (v8, v9, v21) & (v19, v20, v22)
        "4:",
        "cmgt v2.8h, v31.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "bsl v24.16b, v6.16b, v16.16b",
        "and v24.16b, v2.16b, v24.16b",
        "sub v26.8h, v16.8h, v31.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "smax v23.8h, v26.8h, v23.8h",
        "bit v21.16b, v23.16b, v2.16b",
        "abs v26.8h, v8.8h",
        "abs v23.8h, v9.8h",
        "cmgt v26.8h, v23.8h, v26.8h",
        "bic v31.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v8.8h, v8.8h, v31.8h",
        "sub v9.8h, v9.8h, v24.8h",
        "cmgt v2.8h, v25.8h, v16.8h",
        "cmlt v29.8h, v29.8h, #0",
        "bsl v29.16b, v6.16b, v16.16b",
        "and v29.16b, v2.16b, v29.16b",
        "sub v26.8h, v16.8h, v25.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v30.8h, v16.8h, v30.8h",
        "smax v30.8h, v26.8h, v30.8h",
        "bit v22.16b, v30.16b, v2.16b",
        "abs v26.8h, v19.8h",
        "abs v30.8h, v20.8h",
        "cmgt v26.8h, v30.8h, v26.8h",
        "bic v25.16b, v29.16b, v26.16b",
        "and v29.16b, v26.16b, v29.16b",
        "sub v19.8h, v19.8h, v25.8h",
        "sub v20.8h, v20.8h, v29.8h",
        "b 3b",
        // Out-of-line fixup 8: Class B pair (v10, v11, v21) & (v12, v13, v22)
        "8:",
        "cmgt v2.8h, v31.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "bsl v24.16b, v6.16b, v16.16b",
        "and v24.16b, v2.16b, v24.16b",
        "sub v26.8h, v16.8h, v31.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "smax v23.8h, v26.8h, v23.8h",
        "bit v21.16b, v23.16b, v2.16b",
        "abs v26.8h, v10.8h",
        "abs v23.8h, v11.8h",
        "cmgt v26.8h, v23.8h, v26.8h",
        "bic v31.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v10.8h, v10.8h, v31.8h",
        "sub v11.8h, v11.8h, v24.8h",
        "cmgt v2.8h, v25.8h, v16.8h",
        "cmlt v29.8h, v29.8h, #0",
        "bsl v29.16b, v6.16b, v16.16b",
        "and v29.16b, v2.16b, v29.16b",
        "sub v26.8h, v16.8h, v25.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v30.8h, v16.8h, v30.8h",
        "smax v30.8h, v26.8h, v30.8h",
        "bit v22.16b, v30.16b, v2.16b",
        "abs v26.8h, v12.8h",
        "abs v30.8h, v13.8h",
        "cmgt v26.8h, v30.8h, v26.8h",
        "bic v25.16b, v29.16b, v26.16b",
        "and v29.16b, v26.16b, v29.16b",
        "sub v12.8h, v12.8h, v25.8h",
        "sub v13.8h, v13.8h, v29.8h",
        "ldr d2, [{weights}, #-8]",
        "b 9b",
        // Out-of-line fixup 5: Tail Class A (v8, v9, v21)
        "5:",
        "cmgt v2.8h, v31.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "bsl v24.16b, v6.16b, v16.16b",
        "and v24.16b, v2.16b, v24.16b",
        "sub v26.8h, v16.8h, v31.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "smax v23.8h, v26.8h, v23.8h",
        "bit v21.16b, v23.16b, v2.16b",
        "abs v26.8h, v8.8h",
        "abs v23.8h, v9.8h",
        "cmgt v26.8h, v23.8h, v26.8h",
        "bic v31.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v8.8h, v8.8h, v31.8h",
        "sub v9.8h, v9.8h, v24.8h",
        "b 6b",
        // Out-of-line fixup 10: Tail Class B (v10, v11, v21)
        "10:",
        "cmgt v2.8h, v31.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "bsl v24.16b, v6.16b, v16.16b",
        "and v24.16b, v2.16b, v24.16b",
        "sub v26.8h, v16.8h, v31.8h",
        "add v26.8h, v26.8h, v16.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "smax v23.8h, v26.8h, v23.8h",
        "bit v21.16b, v23.16b, v2.16b",
        "abs v26.8h, v10.8h",
        "abs v23.8h, v11.8h",
        "cmgt v26.8h, v23.8h, v26.8h",
        "bic v31.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v10.8h, v10.8h, v31.8h",
        "sub v11.8h, v11.8h, v24.8h",
        "b 11b",
        "7:",
        sve = const { SVE as u8 },
        ld = const { LD_MODE },
        pf = const { PF },
        al6 = const { AL6 as u8 },
        pstride = in(reg) pstride,
        raw_lo = inout(reg) raw.add(class) => _,
        raw_hi = inout(reg) raw.add(class + MATE) => _,
        carry_lo = inout(reg) carry.add(class) => _,
        carry_hi = inout(reg) carry.add(class + MATE) => _,
        dev_lo = inout(reg) dev.add(2 * class) => _,
        dev_hi = inout(reg) dev.add(2 * (class + MATE)) => _,
        phase_lo = inout(reg) phase.add(class) => _,
        phase_hi = inout(reg) phase.add(class + MATE) => _,
        weights = inout(reg) PAIR_WEIGHTS.as_ptr() => _,
        tail_weights = in(reg) MATE_WEIGHTS[SITES - 1].as_ptr(),
        left = inout(reg) 40_usize => _,
        in("v5") vdupq_n_s16(super::PHASE_EXACT_K as i16),
        in("v6") vdupq_n_s16(-(P as i16)),
        in("v16") vdupq_n_s16(P as i16),
        in("v17") vdupq_n_u16((PIVOT - 3) as u16),
        inout("v7") fwd0_lo, inout("v1") fwd0_hi,
        inout("v0") rev0_lo, inout("v28") rev0_hi, inout("v3") mass0,
        inout("v14") fwd1_lo, inout("v15") fwd1_hi,
        inout("v18") rev1_lo, inout("v4") rev1_hi, inout("v27") mass1,
        out("x12") _,
        out("v2") _, out("v8") _, out("v9") _, out("v10") _, out("v11") _,
        out("v12") _, out("v13") _, out("v19") _, out("v20") _, out("v21") _,
        out("v22") _, out("v23") _, out("v24") _, out("v25") _, out("v26") _,
        out("v29") _, out("v30") _, out("v31") _,
        out("p0") _, out("p1") _,
        options(nostack),
    );
    let reduce = |a| vreinterpretq_s16_s32(vmlsq_n_s32(a, vqrdmulhq_n_s32(a, 4409617), Q));
    (
        ([vuzp1q_s16(reduce(fwd0_lo), reduce(fwd0_hi)),
          vuzp1q_s16(reduce(rev0_lo), reduce(rev0_hi))], mass0),
        ([vuzp1q_s16(reduce(fwd1_lo), reduce(fwd1_hi)),
          vuzp1q_s16(reduce(rev1_lo), reduce(rev1_hi))], mass1),
    )
}

#[cfg(test)]
#[inline(always)]
unsafe fn predicate_exact<const SVE: bool, const FIRST: bool>(
    raw: *mut int16x8_t, phase: *const i16, carry: *mut int16x8_t, class: usize, side: [i16; 2],
) -> ([int16x8_t; 2], uint16x8_t) {
    let mut forward_lo = vdupq_n_s32(i32::from(side[0]));
    let mut forward_hi = forward_lo;
    let mut reverse_lo = vdupq_n_s32(i32::from(side[1]));
    let mut reverse_hi = reverse_lo;
    let mut mass = vdupq_n_u16(0);
    core::arch::asm!(
        ".if {sve}",
        "ptrue p0.h, vl8",
        ".endif",
        "2:",
        "ldp x12, x13, [{phase}], #16",
        "ldp x14, x15, [{phase_hi}], #16",
        "ldr q8, [{raw}]",
        "ldr q9, [{raw}, #5184]",
        "ldr q19, [{raw}, #64]",
        "ldr q20, [{raw}, #5248]",
        "dup v24.8h, w12",
        "dup v23.8h, w14",
        "dup v29.8h, w13",
        "dup v30.8h, w15",
        "mla v24.8h, v8.8h, v5.8h",
        "mla v23.8h, v9.8h, v5.8h",
        "mla v29.8h, v19.8h, v5.8h",
        "mla v30.8h, v20.8h, v5.8h",
        ".if {sve}",
        "smulh z8.h, z24.h, z6.h",
        "smulh z9.h, z23.h, z6.h",
        "smulh z19.h, z29.h, z6.h",
        "smulh z20.h, z30.h, z6.h",
        ".else",
        "sqdmulh v8.8h, v24.8h, v6.8h",
        "sqdmulh v9.8h, v23.8h, v6.8h",
        "sqdmulh v19.8h, v29.8h, v6.8h",
        "sqdmulh v20.8h, v30.8h, v6.8h",
        "sshr v8.8h, v8.8h, #1",
        "sshr v9.8h, v9.8h, #1",
        "sshr v19.8h, v19.8h, #1",
        "sshr v20.8h, v20.8h, #1",
        ".endif",
        "add v24.8h, v8.8h, v9.8h",
        "sabd v23.8h, v8.8h, v9.8h",
        "add v29.8h, v19.8h, v20.8h",
        "sabd v30.8h, v19.8h, v20.8h",
        "abs v21.8h, v24.8h",
        "abs v22.8h, v29.8h",
        "shadd v26.8h, v21.8h, v23.8h",
        "shadd v27.8h, v22.8h, v30.8h",
        "add v25.8h, v21.8h, v26.8h",
        "add v31.8h, v22.8h, v27.8h",
        "smax v26.8h, v25.8h, v31.8h",
        "smax v21.8h, v25.8h, v23.8h",
        "smax v22.8h, v31.8h, v30.8h",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z26.h, z16.h",
        "b.ne 4f",
        ".else",
        "cmgt v26.8h, v26.8h, v16.8h",
        "umaxv h2, v26.8h",
        "fmov w12, s2",
        "tbnz w12, #0, 4f",
        ".endif",
        "3:",
        "uqsub v21.8h, v21.8h, v17.8h",
        "uqsub v22.8h, v22.8h, v17.8h",
        "usra v3.8h, v21.8h, #2",
        "usra v4.8h, v22.8h, #2",
        ".if {first}",
        "str q8, [{carry}]",
        "str q9, [{carry}, #5184]",
        "str q19, [{carry}, #64]",
        "str q20, [{carry}, #5248]",
        ".else",
        "ldr q21, [{carry}]",
        "ldr q23, [{carry}, #5184]",
        "ldr q22, [{carry}, #64]",
        "ldr q30, [{carry}, #5248]",
        "add v21.8h, v21.8h, v8.8h",
        "add v23.8h, v23.8h, v9.8h",
        "add v22.8h, v22.8h, v19.8h",
        "add v30.8h, v30.8h, v20.8h",
        "str q21, [{carry}]",
        "str q23, [{carry}, #5184]",
        "str q22, [{carry}, #64]",
        "str q30, [{carry}, #5248]",
        ".endif",
        "add {raw}, {raw}, #128",
        "add {carry}, {carry}, #128",
        "ldr d2, [{weights}], #8",
        "sub v21.8h, v8.8h, v19.8h",
        "sub v22.8h, v21.8h, v19.8h",
        "add v23.8h, v21.8h, v8.8h",
        "smlal v7.4s, v22.4h, v2.h[0]",
        "smlal2 v1.4s, v22.8h, v2.h[0]",
        "smlal v0.4s, v23.4h, v2.h[1]",
        "smlal2 v28.4s, v23.8h, v2.h[1]",
        "sub v21.8h, v9.8h, v20.8h",
        "sub v22.8h, v21.8h, v20.8h",
        "add v23.8h, v21.8h, v9.8h",
        "smlal v7.4s, v22.4h, v2.h[2]",
        "smlal2 v1.4s, v22.8h, v2.h[2]",
        "smlal v0.4s, v23.4h, v2.h[3]",
        "smlal2 v28.4s, v23.8h, v2.h[3]",
        "subs {left}, {left}, #1",
        "b.ne 2b",
        "ld1r {{v20.8h}}, [{phase}]",
        "ldr q19, [{raw}]",
        "ld1r {{v21.8h}}, [{phase_hi}]",
        "mla v20.8h, v19.8h, v5.8h",
        ".if {sve}",
        "smulh z19.h, z20.h, z6.h",
        ".else",
        "sqdmulh v19.8h, v20.8h, v6.8h",
        "sshr v19.8h, v19.8h, #1",
        ".endif",
        "ldr q20, [{raw}, #5184]",
        "mla v21.8h, v20.8h, v5.8h",
        ".if {sve}",
        "smulh z20.h, z21.h, z6.h",
        ".else",
        "sqdmulh v20.8h, v21.8h, v6.8h",
        "sshr v20.8h, v20.8h, #1",
        ".endif",
        "add v24.8h, v19.8h, v20.8h",
        "sabd v23.8h, v19.8h, v20.8h",
        "abs v21.8h, v24.8h",
        "shadd v22.8h, v21.8h, v23.8h",
        "add v25.8h, v21.8h, v22.8h",
        "smax v21.8h, v25.8h, v23.8h",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z25.h, z16.h",
        "b.ne 5f",
        ".else",
        "cmgt v22.8h, v25.8h, v16.8h",
        "umaxv h2, v22.8h",
        "fmov w12, s2",
        "tbnz w12, #0, 5f",
        ".endif",
        "6:",
        "uqsub v21.8h, v21.8h, v17.8h",
        "usra v3.8h, v21.8h, #2",
        "add v3.8h, v3.8h, v4.8h",
        "ldr d2, [{tail_weights}]",
        "smlal v7.4s, v19.4h, v2.h[0]",
        "smlal2 v1.4s, v19.8h, v2.h[0]",
        "smlal v0.4s, v19.4h, v2.h[1]",
        "smlal2 v28.4s, v19.8h, v2.h[1]",
        "smlal v7.4s, v20.4h, v2.h[2]",
        "smlal2 v1.4s, v20.8h, v2.h[2]",
        "smlal v0.4s, v20.4h, v2.h[3]",
        "smlal2 v28.4s, v20.8h, v2.h[3]",
        ".if {first}",
        "str q19, [{carry}]",
        "str q20, [{carry}, #5184]",
        ".else",
        "ldr q21, [{carry}]",
        "ldr q23, [{carry}, #5184]",
        "add v21.8h, v21.8h, v19.8h",
        "add v23.8h, v23.8h, v20.8h",
        "str q21, [{carry}]",
        "str q23, [{carry}, #5184]",
        ".endif",
        "b 7f",
        "4:",
        "cmgt v2.8h, v25.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "abs v26.8h, v8.8h",
        "abs v27.8h, v9.8h",
        "sub v25.8h, v18.8h, v25.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "bsl v24.16b, v6.16b, v16.16b",
        "cmgt v26.8h, v27.8h, v26.8h",
        "smax v23.8h, v25.8h, v23.8h",
        "and v24.16b, v2.16b, v24.16b",
        "bit v21.16b, v23.16b, v2.16b",
        "bic v25.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v8.8h, v8.8h, v25.8h",
        "sub v9.8h, v9.8h, v24.8h",
        "cmgt v2.8h, v31.8h, v16.8h",
        "cmlt v29.8h, v29.8h, #0",
        "abs v26.8h, v19.8h",
        "abs v27.8h, v20.8h",
        "sub v31.8h, v18.8h, v31.8h",
        "sub v30.8h, v16.8h, v30.8h",
        "bsl v29.16b, v6.16b, v16.16b",
        "cmgt v26.8h, v27.8h, v26.8h",
        "smax v30.8h, v31.8h, v30.8h",
        "and v29.16b, v2.16b, v29.16b",
        "bit v22.16b, v30.16b, v2.16b",
        "bic v31.16b, v29.16b, v26.16b",
        "and v29.16b, v26.16b, v29.16b",
        "sub v19.8h, v19.8h, v31.8h",
        "sub v20.8h, v20.8h, v29.8h",
        "b 3b",
        "5:",
        "cmgt v22.8h, v25.8h, v16.8h",
        "cmlt v24.8h, v24.8h, #0",
        "abs v26.8h, v19.8h",
        "abs v27.8h, v20.8h",
        "sub v25.8h, v18.8h, v25.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "bsl v24.16b, v6.16b, v16.16b",
        "cmgt v26.8h, v27.8h, v26.8h",
        "smax v23.8h, v25.8h, v23.8h",
        "and v24.16b, v22.16b, v24.16b",
        "bit v21.16b, v23.16b, v22.16b",
        "bic v25.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v19.8h, v19.8h, v25.8h",
        "sub v20.8h, v20.8h, v24.8h",
        "b 6b",
        "7:",
        sve = const { SVE as u8 },
        first = const { FIRST as u8 },
        raw = inout(reg) raw.add(class) => _,
        carry = inout(reg) carry.add(class) => _,
        phase = inout(reg) phase.add(class) => _,
        phase_hi = inout(reg) phase.add(class + MATE) => _,
        weights = inout(reg) PAIR_WEIGHTS.as_ptr() => _,
        left = inout(reg) 40_usize => _,
        inout("v4") vdupq_n_u16(0) => _, in("v5") vdupq_n_s16(super::PHASE_EXACT_K as i16),
        in("v6") vdupq_n_s16(-(P as i16)), in("v16") vdupq_n_s16(P as i16),
        in("v17") vdupq_n_u16((PIVOT - 3) as u16), in("v18") vdupq_n_s16(2 * P as i16),
        inout("v7") forward_lo, inout("v1") forward_hi,
        inout("v0") reverse_lo, inout("v28") reverse_hi, inout("v3") mass,
        out("x12") _, out("x13") _, out("x14") _, out("x15") _,
        out("v2") _, out("v8") _, out("v9") _,
        out("v19") _, out("v20") _, out("v21") _, out("v22") _,
        out("v23") _, out("v24") _, out("v25") _, out("v26") _, out("v27") _,
        out("v29") _, out("v30") _, out("v31") _,
        out("p0") _, out("p1") _,
        tail_weights = in(reg) MATE_WEIGHTS[SITES - 1].as_ptr(),
        options(nostack),
    );
    let reduce = |a| vreinterpretq_s16_s32(vmlsq_n_s32(a, vqrdmulhq_n_s32(a, 4409617), Q));
    ([vuzp1q_s16(reduce(forward_lo), reduce(forward_hi)),
      vuzp1q_s16(reduce(reverse_lo), reduce(reverse_hi))], mass)
}

#[inline(always)]
unsafe fn predicate_body<const SVE: bool, const PHASE: bool>(
    raw: *mut int16x8_t, means: *const i16, carry: *mut int16x8_t, class: usize, side: [i16; 2],
) -> ([int16x8_t; 2], uint16x8_t) {
    let mut forward_lo = vdupq_n_s32(i32::from(side[0]));
    let mut forward_hi = forward_lo;
    let mut reverse_lo = vdupq_n_s32(i32::from(side[1]));
    let mut reverse_hi = reverse_lo;
    let mut mass = vdupq_n_u16(0);
    core::arch::asm!(
        ".if {sve}",
        "ptrue p0.h, vl8",
        ".endif",
        "2:",
        ".if {phase}",
        "ld1r {{v20.8h}}, [{means}]",
        "ldr q19, [{raw}]",
        "add x12, {means}, #648",
        "ld1r {{v21.8h}}, [x12]",
        "mla v20.8h, v19.8h, v5.8h",
        ".if {sve}",
        "smulh z19.h, z20.h, z6.h",
        ".else",
        "sqdmulh v19.8h, v20.8h, v6.8h",
        "sshr v19.8h, v19.8h, #1",
        ".endif",
        "ldr q20, [{raw}, #5184]",
        "mla v21.8h, v20.8h, v5.8h",
        ".if {sve}",
        "smulh z20.h, z21.h, z6.h",
        ".else",
        "sqdmulh v20.8h, v21.8h, v6.8h",
        "sshr v20.8h, v20.8h, #1",
        ".endif",
        ".else",
        "ld1r {{v20.8h}}, [{means}]",
        "ldr q19, [{raw}]",
        "add x12, {means}, #648",
        "ld1r {{v21.8h}}, [x12]",
        "sub v19.8h, v19.8h, v20.8h",
        "sqdmulh v20.8h, v19.8h, v5.8h",
        "srshr v20.8h, v20.8h, #12",
        "mla v19.8h, v20.8h, v6.8h",
        "ldr q20, [{raw}, #5184]",
        "sub v20.8h, v20.8h, v21.8h",
        "sqdmulh v21.8h, v20.8h, v5.8h",
        "srshr v21.8h, v21.8h, #12",
        "mla v20.8h, v21.8h, v6.8h",
        ".endif",
        "add v24.8h, v19.8h, v20.8h",
        "sabd v23.8h, v19.8h, v20.8h",
        "abs v21.8h, v24.8h",
        "shadd v22.8h, v21.8h, v23.8h",
        "add v25.8h, v21.8h, v22.8h",
        ".if {sve}",
        "cmpgt p1.h, p0/z, z25.h, z16.h",
        "smax v21.8h, v25.8h, v23.8h",
        "b.eq 3f",
        "cpy z22.h, p1/z, #-1",
        ".else",
        "cmgt v22.8h, v25.8h, v16.8h",
        "umaxv h21, v22.8h",
        "fmov w12, s21",
        "smax v21.8h, v25.8h, v23.8h",
        "tbz w12, #0, 3f",
        ".endif",
        "cmlt v24.8h, v24.8h, #0",
        "abs v26.8h, v19.8h",
        "abs v27.8h, v20.8h",
        "sub v25.8h, v18.8h, v25.8h",
        "sub v23.8h, v16.8h, v23.8h",
        "bsl v24.16b, v6.16b, v16.16b",
        "cmgt v26.8h, v27.8h, v26.8h",
        "smax v23.8h, v25.8h, v23.8h",
        "and v24.16b, v22.16b, v24.16b",
        "bit v21.16b, v23.16b, v22.16b",
        "bic v25.16b, v24.16b, v26.16b",
        "and v24.16b, v26.16b, v24.16b",
        "sub v19.8h, v19.8h, v25.8h",
        "sub v20.8h, v20.8h, v24.8h",
        "3:",
        "add v21.8h, v21.8h, v17.8h",
        "ldr d2, [{weights}], #8",
        "smax v21.8h, v21.8h, v4.8h",
        "usra v3.8h, v21.8h, #2",
        "smlal v7.4s, v19.4h, v2.h[0]",
        "smlal2 v1.4s, v19.8h, v2.h[0]",
        "smlal v0.4s, v19.4h, v2.h[1]",
        "smlal2 v28.4s, v19.8h, v2.h[1]",
        "smlal v7.4s, v20.4h, v2.h[2]",
        "smlal2 v1.4s, v20.8h, v2.h[2]",
        "smlal v0.4s, v20.4h, v2.h[3]",
        "smlal2 v28.4s, v20.8h, v2.h[3]",
        "ldr q21, [{carry}]",
        "ldr q23, [{carry}, #5184]",
        "add v21.8h, v21.8h, v19.8h",
        "add v23.8h, v23.8h, v20.8h",
        "str q21, [{carry}]",
        "str q23, [{carry}, #5184]",
        "str q19, [{raw}]",
        "str q20, [{raw}, #5184]",
        "add {raw}, {raw}, #64",
        "add {carry}, {carry}, #64",
        "add {means}, {means}, #8",
        "subs {left}, {left}, #1",
        "b.ne 2b",
        phase = const { PHASE as u8 },
        sve = const { SVE as u8 },
        raw = inout(reg) raw.add(class) => _,
        carry = inout(reg) carry.add(class) => _,
        means = inout(reg) means.add(class) => _,
        weights = inout(reg) MATE_WEIGHTS.as_ptr() => _,
        left = inout(reg) SITES => _,
        in("v4") vdupq_n_s16(0), in("v5") vdupq_n_s16(if PHASE { super::PHASE_EXACT_K as i16 } else { 13807 }),
        in("v6") vdupq_n_s16(-(P as i16)), in("v16") vdupq_n_s16(P as i16),
        in("v17") vdupq_n_s16(3 - PIVOT), in("v18") vdupq_n_s16(2 * P as i16),
        inout("v7") forward_lo, inout("v1") forward_hi,
        inout("v0") reverse_lo, inout("v28") reverse_hi, inout("v3") mass,
        out("x12") _, out("v2") _, out("v19") _, out("v20") _, out("v21") _,
        out("v22") _, out("v23") _, out("v24") _, out("v25") _, out("v26") _, out("v27") _,
        out("p0") _, out("p1") _,
        options(nostack),
    );
    let reduce = |a| vreinterpretq_s16_s32(vmlsq_n_s32(a, vqrdmulhq_n_s32(a, 4409617), Q));
    ([vuzp1q_s16(reduce(forward_lo), reduce(forward_hi)),
      vuzp1q_s16(reduce(reverse_lo), reduce(reverse_hi))], mass)
}

#[cfg(test)]
#[test]
fn predicate_exact_matches_predicate_body_phase() {
    unsafe {
        let mut raw0 = [vdupq_n_s16(0); N];
        let mut raw1 = [vdupq_n_s16(0); N];
        let mut carry0 = [vdupq_n_s16(0); N];
        let mut carry1 = [vdupq_n_s16(0); N];
        let mut phase = [0i16; N];
        let mut state = 0x123456789abcdef0u64;
        for class in 0..4 {
            for i in 0..N {
                let a: [i16; 8] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 32769) as i32 - 16384) as i16);
                let c: [i16; 8] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 20001) as i32 - 10000) as i16);
                raw0[i] = vld1q_s16(a.as_ptr());
                raw1[i] = raw0[i];
                carry0[i] = vld1q_s16(c.as_ptr());
                carry1[i] = carry0[i];
                phase[i] = ((crate::ntt::tests::xorshift(&mut state) % 65536) as u16) as i16;
            }
            let r0 = predicate_body::<{ cfg!(target_feature = "sve") }, true>(raw0.as_mut_ptr(), phase.as_ptr(), carry0.as_mut_ptr(), class, [-117, 203]);
            let r1 = predicate_exact::<{ cfg!(target_feature = "sve") }, false>(raw1.as_mut_ptr(), phase.as_ptr(), carry1.as_mut_ptr(), class, [-117, 203]);
            assert_eq!(core::mem::transmute::<_, [[i16; 8]; 2]>(r0.0), core::mem::transmute::<_, [[i16; 8]; 2]>(r1.0));
            assert_eq!(core::mem::transmute::<_, [u16; 8]>(r0.1), core::mem::transmute::<_, [u16; 8]>(r1.1));
            for i in 0..N {
                assert_eq!(core::mem::transmute::<_, [i16; 8]>(carry0[i]), core::mem::transmute::<_, [i16; 8]>(carry1[i]));
            }
            // Also verify FIRST=true overwrites non-zero carry identically to starting from zero carry.
            let mut raw2 = raw0;
            let mut carry_z = [vdupq_n_s16(0); N];
            let mut carry2 = [vdupq_n_s16(12345); N];
            let r0z = predicate_body::<{ cfg!(target_feature = "sve") }, true>(raw0.as_mut_ptr(), phase.as_ptr(), carry_z.as_mut_ptr(), class, [-117, 203]);
            let r2 = predicate_exact::<{ cfg!(target_feature = "sve") }, true>(raw2.as_mut_ptr(), phase.as_ptr(), carry2.as_mut_ptr(), class, [-117, 203]);
            assert_eq!(core::mem::transmute::<_, [[i16; 8]; 2]>(r0z.0), core::mem::transmute::<_, [[i16; 8]; 2]>(r2.0));
            assert_eq!(core::mem::transmute::<_, [u16; 8]>(r0z.1), core::mem::transmute::<_, [u16; 8]>(r2.1));
            for i in (class..N).step_by(4) {
                assert_eq!(core::mem::transmute::<_, [i16; 8]>(carry_z[i]), core::mem::transmute::<_, [i16; 8]>(carry2[i]));
            }
        }
    }
}

#[cfg(test)]
#[test]
fn predicate_exact_pair_flush_matches_pair_plus_flush16() {
    unsafe {
        let mut raw0 = [vdupq_n_s16(0); N];
        let mut raw1 = [vdupq_n_s16(0); N];
        let mut carry0 = [vdupq_n_s16(0); N];
        let mut carry1 = [vdupq_n_s16(0); N];
        let mut dev0 = [vdupq_n_s32(0); 2 * N];
        let mut dev1 = [vdupq_n_s32(0); 2 * N];
        let mut phase = [0i16; N];
        let mut state = 0xfeedfacecafebeefu64;
        for case in 0..8 {
            for i in 0..N {
                let a: [i16; 8] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 32769) as i32 - 16384) as i16);
                let c: [i16; 8] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 51841) as i32 - 25920) as i16);
                let d_lo: [i32; 4] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 400001) as i32) - 200000);
                let d_hi: [i32; 4] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 400001) as i32) - 200000);
                raw0[i] = vld1q_s16(a.as_ptr());
                raw1[i] = raw0[i];
                carry0[i] = vld1q_s16(c.as_ptr());
                carry1[i] = carry0[i];
                dev0[2 * i] = vld1q_s32(d_lo.as_ptr());
                dev0[2 * i + 1] = vld1q_s32(d_hi.as_ptr());
                dev1[2 * i] = dev0[2 * i];
                dev1[2 * i + 1] = dev0[2 * i + 1];
                phase[i] = ((crate::ntt::tests::xorshift(&mut state) % 65536) as u16) as i16;
            }
            let sides: MeanSide = [[-117, 203], [55, -189], [243, -243], [0, 17]];
            for pair in 0..2 {
                let c0 = 2 * pair;
                let c1 = c0 + 1;
                let r0 = predicate_exact_pair::<{ cfg!(target_feature = "sve") }, false, 0, false>(
                    raw0.as_mut_ptr(), phase.as_ptr(), carry0.as_mut_ptr(), c0, sides[c0], sides[c1],
                );
                let r1 = predicate_exact_pair_flush::<{ cfg!(target_feature = "sve") }, 0, 0, false>(
                    raw1.as_mut_ptr(), phase.as_ptr(), carry1.as_mut_ptr(), dev1.as_mut_ptr(), c0, sides[c0], sides[c1],
                );
                assert_eq!(core::mem::transmute::<_, [[i16; 8]; 2]>(r0.0.0), core::mem::transmute::<_, [[i16; 8]; 2]>(r1.0.0), "case {case} pair {pair} side0");
                assert_eq!(core::mem::transmute::<_, [u16; 8]>(r0.0.1), core::mem::transmute::<_, [u16; 8]>(r1.0.1), "case {case} pair {pair} mass0");
                assert_eq!(core::mem::transmute::<_, [[i16; 8]; 2]>(r0.1.0), core::mem::transmute::<_, [[i16; 8]; 2]>(r1.1.0), "case {case} pair {pair} side1");
                assert_eq!(core::mem::transmute::<_, [u16; 8]>(r0.1.1), core::mem::transmute::<_, [u16; 8]>(r1.1.1), "case {case} pair {pair} mass1");
            }
            for s in 0..N {
                dev0[2 * s] = vaddw_s16(dev0[2 * s], vget_low_s16(carry0[s]));
                dev0[2 * s + 1] = vaddw_high_s16(dev0[2 * s + 1], carry0[s]);
            }
            for s in 0..2 * N {
                assert_eq!(core::mem::transmute::<_, [i32; 4]>(dev0[s]), core::mem::transmute::<_, [i32; 4]>(dev1[s]), "case {case} dev[{s}]");
            }
        }
    }
}

#[cfg(test)]
#[test]
fn predicate_class_matches_facet_for_every_centered_pair() {
    unsafe {
        let mut raw = [vdupq_n_s16(0); N];
        let mut carry = [vdupq_n_s16(0); N];
        let mut reference = raw;
        let mut reference_carry = carry;
        let mut means = [0_i16; N];
        let size = P as usize;
        let center = (P / 2) as i16;
        let mut next = 0usize;
        while next < size * size {
            let class = next % 4;
            for i in 0..SITES {
                let k = class + 4 * i;
                let (low, high) = (vld1q_s16([
                    21, -19321, 3791, 31654, -30001, 27, 1529, -19,
                ].as_ptr()), vdupq_n_s16((next % 201) as i16 - 100));
                carry[k] = low;
                carry[k + MATE] = high;
                means[k] = ((k * 19) % size) as i16 - center;
                means[k + MATE] = ((k * 43) % size) as i16 - center;
                let mut a = [0_i16; 8];
                let mut b = a;
                for lane in 0..8 {
                    let index = next % (size * size);
                    a[lane] = (index / size) as i16 - center + means[k];
                    b[lane] = (index % size) as i16 - center + means[k + MATE];
                    next += 1;
                }
                raw[k] = vld1q_s16(a.as_ptr());
                raw[k + MATE] = vld1q_s16(b.as_ptr());
            }
            reference.copy_from_slice(&raw);
            reference_carry.copy_from_slice(&carry);
            let expected = linear_class::<true>(reference.as_mut_ptr(), means.as_ptr(),
                reference_carry.as_mut_ptr(), class, [-243, 228]);
            let actual = predicate_class::<{cfg!(target_feature = "sve")}>(
                raw.as_mut_ptr(), means.as_ptr(), carry.as_mut_ptr(), class, [-243, 228]);
            assert!(core::mem::transmute::<_, [[i16; 8]; 2]>(actual.0)
                == core::mem::transmute::<_, [[i16; 8]; 2]>(expected.0));
            assert!(core::mem::transmute::<_, [u16; 8]>(actual.1)
                == core::mem::transmute::<_, [u16; 8]>(expected.1));
            for i in 0..SITES {
                let k = class + 4 * i;
                for j in [k, k + MATE] {
                    assert!(core::mem::transmute::<_, [i16; 8]>(raw[j])
                        == core::mem::transmute::<_, [i16; 8]>(reference[j]));
                    assert!(core::mem::transmute::<_, [i16; 8]>(carry[j])
                        == core::mem::transmute::<_, [i16; 8]>(reference_carry[j]));
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn r41_lazy_scalar_and_ld_variants_are_bit_exact() {
    // 1. Exhaustive norm_side & solve_fast equivalence
    for s in -512..=512i16 {
        assert_eq!(norm_side(s), (-i32::from(s) * INV_P).rem_euclid(Q), "norm_side({s})");
    }
    for s in 0..Q {
        for t in 0..Q {
            assert_eq!(solve_fast(s, t), solve(s, t), "solve_fast({s},{t})");
        }
    }
    // 2. pair_phase_scalar matches materialize_phase_class across random + extreme inputs
    unsafe {
        let mut raw = [vdupq_n_s16(0); N];
        let mut phase = [0i16; N];
        let mut state = 0xabcdef0123456789u64;
        for case in 0..16 {
            for i in 0..N {
                let a: [i16; 8] = core::array::from_fn(|l| match (case, l) {
                    (0, 0) => i16::MIN,
                    (0, 1) => i16::MAX,
                    (0, 2) => -16384,
                    (0, 3) => 16384,
                    (0, 4) => 0,
                    _ => ((crate::ntt::tests::xorshift(&mut state) % 65536) as u16) as i16,
                });
                raw[i] = vld1q_s16(a.as_ptr());
                phase[i] = ((crate::ntt::tests::xorshift(&mut state) % 65536) as u16) as i16;
            }
            for class in 0..4 {
                let mut mat = raw;
                materialize_phase_class(mat.as_mut_ptr(), phase.as_ptr(), class);
                let r = &*mat.as_ptr().cast::<[[i16; 8]; N]>();
                for site in 0..SITES {
                    for lane in 0..8 {
                        let got = pair_phase_scalar(raw.as_ptr(), phase.as_ptr(), class, lane, site);
                        let want = pair(r, class, lane, site);
                        assert_eq!(got, want, "case={case} class={class} site={site} lane={lane}");
                    }
                }
            }
        }
        // 3. LD=1 (ld1r) & LD=2 (ld2r) & PF=1/2 & AL6=true match LD=0, PF=0, AL6=false bit-exact
        for case in 0..8 {
            let mut raw = [vdupq_n_s16(0); N];
            let mut carry_init = [vdupq_n_s16(0); N];
            let mut dev_init = [vdupq_n_s32(0); 2 * N];
            let mut phase = [0i16; N];
            for i in 0..N {
                let a: [i16; 8] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 32769) as i32 - 16384) as i16);
                let c: [i16; 8] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 51841) as i32 - 25920) as i16);
                let d0: [i32; 4] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 400001) as i32) - 200000);
                let d1: [i32; 4] = core::array::from_fn(|_| ((crate::ntt::tests::xorshift(&mut state) % 400001) as i32) - 200000);
                raw[i] = vld1q_s16(a.as_ptr());
                carry_init[i] = vld1q_s16(c.as_ptr());
                dev_init[2 * i] = vld1q_s32(d0.as_ptr());
                dev_init[2 * i + 1] = vld1q_s32(d1.as_ptr());
                phase[i] = ((crate::ntt::tests::xorshift(&mut state) % 65536) as u16) as i16;
            }
            let sides: MeanSide = [[-117, 203], [55, -189], [243, -243], [0, 17]];
            for pair in 0..2 {
                let c0 = 2 * pair;
                let c1 = c0 + 1;
                // FIRST=false
                let mut c_ref = carry_init;
                let r_ref = predicate_exact_pair::<{ cfg!(target_feature = "sve") }, false, 0, false>(
                    raw.as_mut_ptr(), phase.as_ptr(), c_ref.as_mut_ptr(), c0, sides[c0], sides[c1],
                );
                let mut c_ld1 = carry_init;
                let r_ld1 = predicate_exact_pair::<{ cfg!(target_feature = "sve") }, false, 1, false>(
                    raw.as_mut_ptr(), phase.as_ptr(), c_ld1.as_mut_ptr(), c0, sides[c0], sides[c1],
                );
                let mut c_ld2 = carry_init;
                let r_ld2 = predicate_exact_pair::<{ cfg!(target_feature = "sve") }, false, 2, true>(
                    raw.as_mut_ptr(), phase.as_ptr(), c_ld2.as_mut_ptr(), c0, sides[c0], sides[c1],
                );
                for (tag, res, car) in [("ld1r", r_ld1, &c_ld1), ("ld2r", r_ld2, &c_ld2)] {
                    assert_eq!(core::mem::transmute::<_, [[i16; 8]; 2]>(r_ref.0.0), core::mem::transmute::<_, [[i16; 8]; 2]>(res.0.0), "{tag} side0 case={case}");
                    assert_eq!(core::mem::transmute::<_, [u16; 8]>(r_ref.0.1), core::mem::transmute::<_, [u16; 8]>(res.0.1), "{tag} mass0 case={case}");
                    assert_eq!(core::mem::transmute::<_, [[i16; 8]; 2]>(r_ref.1.0), core::mem::transmute::<_, [[i16; 8]; 2]>(res.1.0), "{tag} side1 case={case}");
                    assert_eq!(core::mem::transmute::<_, [u16; 8]>(r_ref.1.1), core::mem::transmute::<_, [u16; 8]>(res.1.1), "{tag} mass1 case={case}");
                    for s in 0..N {
                        assert_eq!(core::mem::transmute::<_, [i16; 8]>(c_ref[s]), core::mem::transmute::<_, [i16; 8]>(car[s]), "{tag} carry[{s}]");
                    }
                }
                // FLUSH
                let mut d_ref = dev_init;
                let f_ref = predicate_exact_pair_flush::<{ cfg!(target_feature = "sve") }, 0, 0, false>(
                    raw.as_mut_ptr(), phase.as_ptr(), carry_init.as_mut_ptr(), d_ref.as_mut_ptr(), c0, sides[c0], sides[c1],
                );
                let mut d_ld1 = dev_init;
                let f_ld1 = predicate_exact_pair_flush::<{ cfg!(target_feature = "sve") }, 1, 2, false>(
                    raw.as_mut_ptr(), phase.as_ptr(), carry_init.as_mut_ptr(), d_ld1.as_mut_ptr(), c0, sides[c0], sides[c1],
                );
                let mut d_ld2 = dev_init;
                let f_ld2 = predicate_exact_pair_flush::<{ cfg!(target_feature = "sve") }, 2, 1, true>(
                    raw.as_mut_ptr(), phase.as_ptr(), carry_init.as_mut_ptr(), d_ld2.as_mut_ptr(), c0, sides[c0], sides[c1],
                );
                for (tag, res, dv) in [("fl_ld1r", f_ld1, &d_ld1), ("fl_ld2r", f_ld2, &d_ld2)] {
                    assert_eq!(core::mem::transmute::<_, [[i16; 8]; 2]>(f_ref.0.0), core::mem::transmute::<_, [[i16; 8]; 2]>(res.0.0), "{tag} side0");
                    assert_eq!(core::mem::transmute::<_, [u16; 8]>(f_ref.0.1), core::mem::transmute::<_, [u16; 8]>(res.0.1), "{tag} mass0");
                    assert_eq!(core::mem::transmute::<_, [[i16; 8]; 2]>(f_ref.1.0), core::mem::transmute::<_, [[i16; 8]; 2]>(res.1.0), "{tag} side1");
                    assert_eq!(core::mem::transmute::<_, [u16; 8]>(f_ref.1.1), core::mem::transmute::<_, [u16; 8]>(res.1.1), "{tag} mass1");
                    for s in 0..2 * N {
                        assert_eq!(core::mem::transmute::<_, [i32; 4]>(d_ref[s]), core::mem::transmute::<_, [i32; 4]>(dv[s]), "{tag} dev[{s}]");
                    }
                }
            }
        }
    }
}
