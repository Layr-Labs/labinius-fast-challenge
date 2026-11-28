//! Two side evaluations per coefficient class modulo 487.
//! Every certified digit polynomial vanishes at both evaluations.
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

const MATE: usize = N / 2;
const SITES: usize = MATE / 4;
pub(super) const PIVOT: i16 = 7200;
// Each rounded-up excess e satisfies facet <= PIVOT + 4e.
const MASS_LIMIT: i32 = ((19 * P_SQUARE - 1 - 20 * P as i64 * PIVOT as i64) / (16 * P as i64)) as i32;
const _: () = assert!(MASS_LIMIT >= 0 && MASS_LIMIT <= u16::MAX as i32);
const _: () = assert!(SITES * ((P as usize - PIVOT as usize + 3) / 4) <= u16::MAX as usize);

#[inline(always)]
pub(super) unsafe fn nearest(a: int16x8_t, b: int16x8_t) -> (int16x8_t, int16x8_t, int16x8_t) {
    let (aa, bb) = (vabsq_s16(a), vabsq_s16(b));
    let ab = vaddq_s16(a, b);
    let score = vaddq_s16(vabsq_s16(ab), vmaxq_s16(aa, bb));
    let diff = vabsq_s16(vsubq_s16(a, b));
    let flags = vcgtq_s16(score, vdupq_n_s16(P as i16));
    if vmaxvq_u16(flags) == 0 {
        return (a, b, vmaxq_s16(score, diff));
    }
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

fn has_margin(r: &[[i16; 8]; N], class: usize, lane: usize, pick: ([Move; 2], usize), locked: &[Move; 2]) -> bool {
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
    let lower = count as i64 * P_SQUARE - i64::from(P * top.iter().sum::<i32>());
    4 * (lower - cost) > P_SQUARE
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

// The rounded reciprocal detects every multiple of 487 exactly in the dot
// bound. A dirty residue is reduced canonically before the scalar solve.
#[inline(always)]
unsafe fn narrow(x: int32x4_t) -> int32x4_t {
    const RECIP: i32 = (((1i64 << 31) + Q as i64 / 2) / Q as i64) as i32;
    const _: () = assert!(POSITIONS as i64 * HALF_Q as i64 * 6480 + HALF_Q as i64 <= 256_000_000);
    const _: () = assert!((Q as i64 * RECIP as i64 - (1i64 << 31)).abs() * 256_000_000 < (1i64 << 30) * Q as i64);
    vmlsq_n_s32(x, vqrdmulhq_n_s32(x, RECIP), Q)
}

#[cold]
#[inline(never)]
unsafe fn recover_lane<const MIN_REVEALS: usize>(
    r: &[[i16; 8]; N], class: usize, lane: usize, mut sides: [i32; 2],
    row: usize, ctx: &Repair, dev: *mut i32,
) -> usize {
    let mut locked = [NONE; 2];
    for step in 0..=locked.len() {
        if let Some(pick) = solve(sides[0], sides[1]).filter(|&p| step >= MIN_REVEALS && has_margin(r, class, lane, p, &locked)) {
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
    r: &[[i16; 8]; N], class: usize, left: [int32x4_t; 2], right: [int32x4_t; 2],
    demand: uint16x8_t, row: usize, ctx: &Repair, dev: *mut i32,
) {
    let left: [i32; 8] = std::mem::transmute(left);
    let right: [i32; 8] = std::mem::transmute(right);
    let demand: [u16; 8] = std::mem::transmute(demand);
    for lane in 0..8 {
        if ctx.words[lane].1 == 0 || demand[lane] == 0 {
            continue;
        }
        let sides = [left[lane], right[lane]].map(|s| (-s * INV_P).rem_euclid(Q));
        recover_lane::<0>(r, class, lane, sides, row, ctx, dev);
    }
}

#[inline(never)]
pub(super) unsafe fn scan(
    row: usize, r: &[int16x8_t; N], mean: Option<&MeanSide>, mass: &[uint16x8_t; 4], ctx: &Repair, dev: *mut int32x4_t,
) {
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
        let dirty = vmovn_high_u32(vmovn_u32(vmvnq_u32(vceqzq_s32(vorrq_s32(sl, tl)))),
                                   vmvnq_u32(vceqzq_s32(vorrq_s32(sh, th))));
        let demand = vorrq_u16(dirty, vcgtq_u16(mass[class], vdupq_n_u16(MASS_LIMIT as u16)));
        if vmaxvq_u16(demand) != 0 {
            recover(r, class, [sl, sh], [tl, th], demand, row, ctx, wide);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn strict_zero_guard_and_locked_pair() {
        let mut r = [[0; 8]; N];
        assert!(has_margin(&r, 0, 0, ([NONE; 2], 0), &[NONE; 2]));
        for k in (0..MATE).step_by(4) {
            r[k][0] = 4860;
            r[k + MATE][0] = 1;
        }
        assert!(!has_margin(&r, 0, 0, ([NONE; 2], 0), &[NONE; 2]));
        assert!(!has_margin(&[[0; 8]; N], 0, 0, ([INDEX[1], NONE], 1), &[INDEX[1], NONE]));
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
                    assert_eq!(recover_lane::<3>(&r,class,lane,sides,digit,&ctx,forced.as_mut_ptr().cast()),3);
                    recover_lane::<1>(&r,class,lane,sides,digit,&ctx,production.as_mut_ptr().cast());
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
