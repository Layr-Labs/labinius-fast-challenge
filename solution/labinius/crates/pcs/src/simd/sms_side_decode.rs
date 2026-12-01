//! Zero-syndrome recovery of the digit sums of the five-digit pair codec.
//!
//! Every shaped digit row vanishes at `X^4 = -2` and `X^4 = -1/2` modulo 487 in each coefficient
//! class `c mod 4`, so the exact digit sum `S` of a chunk does too. The reconstruction knows `S`
//! modulo `P` only: `o`, the hexagon-reduced residue of `S - mean` on each Eisenstein pair
//! `(c, c + 324)`. The syndrome of `o + mean` then equals `-P` times the syndrome of the wraps
//! `k = (S - mean - o) / P`, a sparse pattern of moves in `Z[w]`: one unit move is one impulse
//! `x = (-2)^(i + 81 rho)` at the first evaluation and `1/x` at the second, which locates it.
//!
//! A decoded pattern is accepted only with a certified energy gap (`MARGIN`) against every other
//! pattern of the same syndrome; otherwise up to two sites are revealed by exact dot products, and
//! as a last resort the whole class (162 coefficients) is. Wrong accepts need the truth to differ
//! from the accepted pattern by a nonzero zero-syndrome codeword whose energy gap the guard
//! measured in its favour; [`risk`] bounds that per proof from the public moments.

/// The reconstruction prime.
pub const P: i32 = 9721;
const P_SQUARE: i64 = (P as i64) * (P as i64);
/// The side modulus.
pub const Q: i32 = 487;
const HALF_Q: i32 = Q / 2;
/// `P^-1 mod 487`.
pub const INV_P: i32 = 205;
const _: () = assert!(P * INV_P % Q == 1);
pub const N: usize = 648;
/// Coefficient positions per class (sites and their mates).
pub const POSITIONS: usize = N / 4;
pub const MATE: usize = N / 2;
pub const SITES: usize = MATE / 4;

/// Facet level above which a site adds to a class's mass.
pub const PIVOT: i16 = 7200;
/// The guard's energy gap, in units of `P^2 / 32`: an accepted pattern beats every other pattern
/// of its syndrome by more than `MARGIN / 32`.
pub const MARGIN_32NDS: i64 = 12;
pub const MARGIN: i64 = MARGIN_32NDS * P_SQUARE;
/// A zero-syndrome class whose mass is at most this skips the ranking: its gap is proven.
pub const MASS_LIMIT: i32 = ((160 * P_SQUARE - MARGIN - 1 - 160 * P as i64 * PIVOT as i64) / (128 * P as i64)) as i32;
const _: () = assert!(MASS_LIMIT >= 0 && MASS_LIMIT <= u16::MAX as i32);
const _: () = assert!(SITES * ((P as usize - PIVOT as usize + 3) / 4) <= u16::MAX as usize);
/// Exact thresholds of the guard's first test for a single unit move (`4 mass + dot <= W1_LIMIT`)
/// and for two unit moves at distinct sites (`4 mass + dot0 + dot1 <= W2_LIMIT`), where
/// `dot = (2a + b) u + (a + 2b) v` for the move `(u, v)` at the site's residues `(a, b)`.
pub const W1_LIMIT: i32 = (((96 - MARGIN_32NDS) * P as i64 - 1) / 32) as i32 - 4 * PIVOT as i32;
pub const W2_LIMIT: i32 = (((32 - MARGIN_32NDS) * P as i64 - 1) / 32) as i32 - 3 * PIVOT as i32;
const fn gap_ok(count: i64, metric: i64, f: i64) -> bool {
    32 * (count * P_SQUARE - P as i64 * f - metric * P_SQUARE) > MARGIN
}
const _: () = {
    let ok = gap_ok;
    assert!(ok(4, 1, 4 * PIVOT as i64 + W1_LIMIT as i64) && !ok(4, 1, 4 * PIVOT as i64 + W1_LIMIT as i64 + 1));
    assert!(ok(3, 2, 3 * PIVOT as i64 + W2_LIMIT as i64) && !ok(3, 2, 3 * PIVOT as i64 + W2_LIMIT as i64 + 1));
    assert!(ok(5, 0, 5 * PIVOT as i64 + 4 * MASS_LIMIT as i64) && !ok(5, 0, 5 * PIVOT as i64 + 4 * (MASS_LIMIT as i64 + 1)));
};
/// The largest residue magnitude after [`nearest`]: `floor(2P/3)`.
pub const RESIDUE_BOUND: i32 = 2 * P / 3;

pub const fn center_side(x: i32) -> i16 {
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
/// `POWERS[c / 4] = ((-2)^(c/4), (-1/2)^(c/4))` mod 487, centered: coefficient `c`'s weight in its
/// class's two syndromes.
pub static POWERS: [[i16; 2]; POSITIONS] = powers();

/// Per class, the two syndromes of the integer chunk mean, centered.
pub type MeanSide = [[i16; 2]; 4];

pub fn mean_side(mean: &[i64]) -> MeanSide {
    assert_eq!(mean.len(), N);
    core::array::from_fn(|j| {
        core::array::from_fn(|side| {
            let sum = (0..POSITIONS).map(|i| mean[4 * i + j] * i64::from(POWERS[i][side])).sum::<i64>();
            center_side(sum.rem_euclid(i64::from(Q)) as i32)
        })
    })
}

/// The hexagon reduction of a pair of square-centered residues (`|a|, |b| <= P/2`) and its facet
/// `max(|2a + b|, |a + 2b|, |a - b|)` after the reduction.
#[inline]
pub fn nearest(a: i32, b: i32) -> (i32, i32, i32) {
    let ab = a + b;
    let sum = ab.abs();
    let diff = (a - b).abs();
    let score = sum + ((sum + diff) >> 1);
    if score <= P {
        return (a, b, score.max(diff));
    }
    let dir = if ab >= 0 { P } else { -P };
    let (a2, b2) = if a.abs() >= b.abs() { (a - dir, b) } else { (a, b - dir) };
    (a2, b2, (2 * P - score).max(P - diff))
}

#[inline]
pub fn facet(a: i32, b: i32) -> i32 {
    (2 * a + b).abs().max((a + 2 * b).abs()).max((a - b).abs())
}

/// One site's contribution to its class's mass.
#[inline]
pub fn excess(facet: i32) -> i32 {
    (facet - (i32::from(PIVOT) - 3)).max(0) >> 2
}

/// The demand test of a lane-class: a nonzero syndrome, or a mass too large to skip the ranking.
#[inline]
pub fn demand(s: i32, t: i32, mass: i32) -> bool {
    s.rem_euclid(Q) != 0 || t.rem_euclid(Q) != 0 || mass > MASS_LIMIT
}

/// The wraps' syndromes from the raw syndromes `sum o POW + mean_side`.
#[inline]
pub fn wrap_sides(s: i32, t: i32) -> [i32; 2] {
    [(-s * INV_P).rem_euclid(Q), (-t * INV_P).rem_euclid(Q)]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub site: usize,
    pub a: i32,
    pub b: i32,
}
pub const NONE: Move = Move { site: SITES, a: 0, b: 0 };
pub const UNITS: [(i32, i32); 6] = [(1, 0), (0, 1), (-1, 1), (-1, 0), (0, -1), (1, -1)];

#[derive(Clone, Copy)]
struct UnitEntry {
    inv: u16,
    root: i16,
    site: u8,
    a: i8,
    b: i8,
}

const fn unit_lut() -> [UnitEntry; Q as usize] {
    let mut lut = [UnitEntry { inv: 0, root: -1, site: SITES as u8, a: 0, b: 0 }; Q as usize];
    let mut i = 0;
    while i < Q {
        lut[(i * i % Q) as usize].root = i as i16;
        if i == 1 {
            lut[1].inv = 1;
        } else if i > 1 {
            lut[i as usize].inv = (Q - ((Q / i) * lut[(Q % i) as usize].inv as i32) % Q) as u16;
        }
        i += 1;
    }
    let mut site = 0;
    while site < SITES {
        let mut u = 0;
        while u < UNITS.len() {
            let (a, b) = UNITS[u];
            let x = (a * POWERS[site][0] as i32 + b * POWERS[site + SITES][0] as i32).rem_euclid(Q);
            let y = (a * POWERS[site][1] as i32 + b * POWERS[site + SITES][1] as i32).rem_euclid(Q);
            assert!(x != 0 && x * y % Q == 1 && lut[x as usize].site as usize == SITES);
            lut[x as usize].site = site as u8;
            lut[x as usize].a = a as i8;
            lut[x as usize].b = b as i8;
            u += 1;
        }
        site += 1;
    }
    lut
}
/// Per nonzero `x` mod 487: `1/x`, a square root (or -1), and the unit move whose first
/// syndrome is `x` (the 81 sites x 6 units fill all 486 values exactly once).
static UNIT_LUT: [UnitEntry; Q as usize] = unit_lut();

fn entry_move(e: UnitEntry) -> Move {
    Move { site: e.site as usize, a: e.a as i32, b: e.b as i32 }
}

/// The pattern of at most two unit moves with wrap syndromes `(s, t)`, and its weight in units.
pub fn solve(s: i32, t: i32) -> Option<([Move; 2], usize)> {
    if s == 0 || t == 0 {
        return (s == 0 && t == 0).then_some(([NONE; 2], 0));
    }
    let e0 = UNIT_LUT[s as usize];
    if i32::from(e0.inv) == t {
        return Some(([entry_move(e0), NONE], 1));
    }
    let inv_t = i32::from(UNIT_LUT[t as usize].inv);
    let delta = (s * (s + 4 * (Q - inv_t))).rem_euclid(Q) as usize;
    let root = i32::from(UNIT_LUT[delta].root);
    if root < 0 {
        return None;
    }
    let v = (s + root) % Q;
    let x = (if v & 1 != 0 { v + Q } else { v }) >> 1;
    let y = (s - x).rem_euclid(Q);
    if x == 0 || y == 0 {
        return None;
    }
    let (a, b) = (entry_move(UNIT_LUT[x as usize]), entry_move(UNIT_LUT[y as usize]));
    if a.site != b.site {
        Some(([a, b], 2))
    } else {
        let (u, v) = (a.a + b.a, a.b + b.b);
        Some(([Move { site: a.site, a: u, b: v }, NONE], u.abs().max(v.abs()).max((u + v).abs()) as usize))
    }
}

/// The side syndromes of a move.
pub fn side_of(m: Move) -> [i32; 2] {
    core::array::from_fn(|h| (m.a * i32::from(POWERS[m.site][h]) + m.b * i32::from(POWERS[m.site + SITES][h])).rem_euclid(Q))
}

/// The residues of one lane-class: `pair(site) = (o[4 site + class], o[4 site + class + 324])`.
pub trait LaneClass {
    fn pair(&self, site: usize) -> (i32, i32);
}

impl<F: Fn(usize) -> (i32, i32)> LaneClass for F {
    fn pair(&self, site: usize) -> (i32, i32) {
        self(site)
    }
}

/// Whether `pick` is accepted: every other pattern of its syndrome costs more than `MARGIN / 32`
/// above it in the hexagonal energy of `o + P k`.
pub fn guarded(r: &impl LaneClass, pick: ([Move; 2], usize), locked: &[Move; 2], mass: i32, sides: Option<[i32; 2]>) -> bool {
    let (moves, weight) = pick;
    let mut cost = 0i64;
    for m in moves.into_iter().filter(|m| m.site != SITES) {
        if locked.iter().any(|q| q.site == m.site) {
            return false;
        }
        let (a, b) = r.pair(m.site);
        let metric = m.a * m.a + m.a * m.b + m.b * m.b;
        cost += P_SQUARE * i64::from(metric) + i64::from(P * ((2 * a + b) * m.a + (a + 2 * b) * m.b));
    }
    let count = 5 - weight;
    let enough = |facets: i64| {
        let lower = count as i64 * P_SQUARE - i64::from(P) * facets;
        32 * (lower - cost) > MARGIN
    };
    // Each active site has facet <= PIVOT + four times its excess.
    if enough(count as i64 * i64::from(PIVOT) + 4 * i64::from(mass)) {
        return true;
    }
    let mut top = [0i32; 5];
    for i in 0..SITES {
        if locked.iter().any(|q| q.site == i) {
            continue;
        }
        let (a, b) = r.pair(i);
        let mut value = facet(a, b);
        if value > top[count - 1] {
            for rank in &mut top[..count] {
                if value > *rank {
                    core::mem::swap(&mut value, rank);
                }
            }
        }
    }
    enough(top.iter().map(|&x| i64::from(x)).sum()) || sides.is_some_and(|s| gap::excludes(r, locked, cost, weight, s))
}

/// Exhaustive search for a rival below the guard's gap budget.
pub mod gap {
    use super::{solve, LaneClass, Move, MARGIN, P, POWERS, Q, SITES, UNITS};
    const CAP: usize = 1024;

    #[derive(Clone, Copy)]
    struct Atom {
        cost: i32,
        side: [i32; 2],
        site: usize,
        unit: usize,
    }

    struct Search {
        atoms: Vec<Atom>,
        order: [[i16; 6]; SITES],
        prefix: Vec<i32>,
        nodes: usize,
        cap: usize,
    }

    impl Search {
        fn lower(&self, from: usize, count: usize) -> i32 {
            if from + count > self.atoms.len() {
                return i32::MAX;
            }
            self.prefix[from + count] - self.prefix[from]
        }

        fn close(&self, from: usize, mut budget: i32, need: usize, [s, t]: [i32; 2], used: u128) -> bool {
            let Some((moves, weight)) = solve(s, t) else { return false };
            if weight < need {
                return false;
            }
            for m in moves.into_iter().filter(|m| m.site != SITES) {
                let Some(unit) = UNITS.iter().position(|&(a, b)| a == m.a && b == m.b) else { return false };
                let at = self.order[m.site][unit];
                if used >> m.site & 1 != 0 || i32::from(at) < from as i32 {
                    return false;
                }
                budget -= self.atoms[at as usize].cost;
            }
            budget >= 0
        }

        // Some(false) excludes every rival, Some(true) finds one, None hit the work limit.
        fn visit(&mut self, from: usize, budget: i32, need: usize, side: [i32; 2], used: u128) -> Option<bool> {
            if self.nodes == self.cap {
                return None;
            }
            self.nodes += 1;
            if need == 0 && side == [0, 0] {
                return Some(true);
            }
            if self.lower(from, need) > budget {
                return Some(false);
            }
            if self.lower(from, 3) > budget {
                return Some(self.close(from, budget, need, side, used));
            }
            let next_need = need.saturating_sub(1);
            for i in from..self.atoms.len() {
                let atom = self.atoms[i];
                let left = budget - atom.cost;
                if left < 0 || self.lower(i + 1, next_need) > left {
                    break;
                }
                let bit = 1u128 << atom.site;
                if used & bit != 0 {
                    continue;
                }
                let residual = [(side[0] - atom.side[0]).rem_euclid(Q), (side[1] - atom.side[1]).rem_euclid(Q)];
                if self.visit(i + 1, left, next_need, residual, used | bit)? {
                    return Some(true);
                }
            }
            Some(false)
        }
    }

    pub(super) fn run(r: &impl LaneClass, locked: &[Move; 2], budget: i32, need: usize, side: [i32; 2], cap: usize) -> Option<bool> {
        let mut atoms = Vec::new();
        for site in 0..SITES {
            if locked.iter().any(|m| m.site == site) {
                continue;
            }
            let (a, b) = r.pair(site);
            let (x, y) = (2 * a + b, a + 2 * b);
            let form = [x, y, y - x, -x, -y, x - y];
            for (unit, ((u, v), linear)) in UNITS.into_iter().zip(form).enumerate() {
                let cost = P + linear;
                if cost <= budget {
                    let side = core::array::from_fn(|h| (u * i32::from(POWERS[site][h]) + v * i32::from(POWERS[site + SITES][h])).rem_euclid(Q));
                    atoms.push(Atom { cost, side, site, unit });
                }
            }
        }
        if atoms.len() < need {
            return Some(false);
        }
        atoms.sort_unstable_by_key(|x| x.cost);
        let mut run = Search { atoms, order: [[-1; 6]; SITES], prefix: Vec::new(), nodes: 0, cap };
        run.prefix.push(0);
        for (i, a) in run.atoms.iter().enumerate() {
            run.order[a.site][a.unit] = i as i16;
            let last = *run.prefix.last().unwrap();
            run.prefix.push(last + a.cost);
        }
        if run.lower(0, need) > budget {
            return Some(false);
        }
        run.visit(0, budget, need, side, 0)
    }

    /// Mean-centered hexagon residues make every single-site energy increment nonnegative. Below
    /// `P^2` a rival can only hold single units, and a distinct rival holds at least
    /// `5 - weight` of them (the two checks' distance).
    #[cold]
    #[inline(never)]
    pub fn excludes(r: &impl LaneClass, locked: &[Move; 2], cost: i64, weight: usize, side: [i32; 2]) -> bool {
        let budget = (32 * cost + MARGIN) / (32 * i64::from(P));
        budget < i64::from(P) && run(r, locked, budget as i32, 5 - weight, side, CAP) == Some(false)
    }
}

/// How a demanded lane-class was settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Accepted after this many revealed sites (0..=2).
    Accepted(usize),
    /// Every coefficient of the class was revealed.
    Repaired,
}

/// Recover one demanded lane-class. `reveal(c)` returns the exact deviation `S - mean` of
/// coefficient `c` (an exact dot product); `fix(c, delta)` adds the multiple of `P` that turns
/// the residue of coefficient `c` into it. `s`, `t` are the raw syndromes `sum o POW + mean_side`.
#[cold]
#[inline(never)]
pub fn recover_lane(
    r: &impl LaneClass,
    class: usize,
    s: i32,
    t: i32,
    mut mass: i32,
    reveal: &mut impl FnMut(usize) -> i64,
    fix: &mut impl FnMut(usize, i32),
) -> Outcome {
    let mut sides = wrap_sides(s, t);
    let mut locked = [NONE; 2];
    for step in 0..=locked.len() {
        if let Some(pick) = solve(sides[0], sides[1]).filter(|&p| guarded(r, p, &locked, mass, Some(sides))) {
            for m in pick.0.into_iter().chain(locked).filter(|m| m.site != SITES) {
                let k = 4 * m.site + class;
                if m.a != 0 {
                    fix(k, P * m.a);
                }
                if m.b != 0 {
                    fix(k + MATE, P * m.b);
                }
            }
            return Outcome::Accepted(step);
        }
        if step == locked.len() {
            for i in 0..SITES {
                let k = 4 * i + class;
                let (a, b) = r.pair(i);
                for (c, o) in [(k, a), (k + MATE, b)] {
                    let delta = reveal(c) - i64::from(o);
                    debug_assert_eq!(delta % i64::from(P), 0);
                    if delta != 0 {
                        fix(c, delta as i32);
                    }
                }
            }
            return Outcome::Repaired;
        }
        let mut largest = -1;
        let mut site = 0;
        for i in 0..SITES {
            if locked.iter().any(|q| q.site == i) {
                continue;
            }
            let (a, b) = r.pair(i);
            let rank = facet(a, b);
            if rank > largest {
                site = i;
                largest = rank;
            }
        }
        mass -= excess(largest);
        debug_assert!(mass >= 0);
        let k = 4 * site + class;
        let (a, b) = r.pair(site);
        let da = reveal(k) - i64::from(a);
        let db = reveal(k + MATE) - i64::from(b);
        debug_assert_eq!((da % i64::from(P), db % i64::from(P)), (0, 0));
        let m = Move { site, a: (da / i64::from(P)) as i32, b: (db / i64::from(P)) as i32 };
        locked[step] = m;
        if m.a != 0 || m.b != 0 {
            let d = side_of(m);
            sides = [(sides[0] - d[0]).rem_euclid(Q), (sides[1] - d[1]).rem_euclid(Q)];
        }
    }
    unreachable!()
}

/// The raw syndromes and mass of one lane-class of hexagon-reduced residues (the scalar
/// reference of the fused pass): `o` by coefficient.
pub fn class_sums(o: &impl Fn(usize) -> i32, class: usize, side: [i16; 2]) -> (i32, i32, i32) {
    let (mut s, mut t, mut mass) = (i32::from(side[0]), i32::from(side[1]), 0);
    for i in 0..POSITIONS {
        let c = 4 * i + class;
        s += o(c) * i32::from(POWERS[i][0]);
        t += o(c) * i32::from(POWERS[i][1]);
    }
    for i in 0..SITES {
        let c = 4 * i + class;
        mass += excess(facet(o(c), o(c + MATE)));
    }
    (s.rem_euclid(Q), t.rem_euclid(Q), mass)
}

// =============================================================================================
// certificate: per-proof wrong-accept bound
// =============================================================================================

/// `CODEWORDS[W]`: nonzero patterns over the 81 sites of a class (entries in `Z[w]`), of total
/// hexagonal norm `W`, whose two syndromes vanish; exact (a dynamic program over the sites,
/// `codeword_count_table`). None has norm below 5: the move code's distance.
pub const CODEWORD_EXACT: usize = 16;
pub const CODEWORDS: [u128; CODEWORD_EXACT + 1] = [0, 0, 0, 0, 0, 867510, 64500948, 4106493450, 228155440068, 11114706198726, 480747872665638, 18648005005796418, 654016579500239658, 20881227494536839972, 610457474378879689860, 16423026270285021031386, 408347430598360668702672];

/// All patterns (any syndrome) of total norm `W`: `sum over k sites of C(81, k)` times the ways to
/// split `W` into `k` site norms, each with its count of `Z[w]` elements.
pub fn all_patterns(w: usize) -> f64 {
    // r(n): elements of Z[w] of norm n.
    let r = |n: usize| -> f64 {
        let mut c = 0;
        let lim = (2 * n as i64 + 2) as i64;
        for a in -lim..=lim {
            for b in -lim..=lim {
                if a * a + a * b + b * b == n as i64 {
                    c += 1;
                }
            }
        }
        c as f64
    };
    let rn: Vec<f64> = (0..=w).map(r).collect();
    // ways[k][x]: ordered k-tuples of nonzero norms summing to x, weighted by rn.
    let mut ways = vec![vec![0f64; w + 1]; w + 1];
    ways[0][0] = 1.0;
    for k in 1..=w {
        for x in 0..=w {
            for n in 1..=x {
                ways[k][x] += ways[k - 1][x - n] * rn[n];
            }
        }
    }
    let mut total = 0.0;
    let mut binom = 1.0; // C(81, k)
    for k in 1..=w.min(SITES) {
        binom *= (SITES + 1 - k) as f64 / k as f64;
        total += binom * ways[k][w];
    }
    total
}

/// The Gaussian upper tail.
pub fn qtail(x: f64) -> f64 {
    0.5 * erfc(x / core::f64::consts::SQRT_2)
}

/// `erfc` (W. J. Cody's rational approximations; relative error below 1e-13 where it matters).
pub fn erfc(x: f64) -> f64 {
    if x < 0.0 {
        return 2.0 - erfc(-x);
    }
    // Continued fraction for large x, series below.
    if x < 2.0 {
        // erf by its Taylor series.
        let mut sum = x;
        let mut term = x;
        let x2 = x * x;
        let mut n = 0.0;
        while term.abs() > 1e-17 * sum.abs() {
            n += 1.0;
            term *= -x2 / n;
            sum += term / (2.0 * n + 1.0);
        }
        return 1.0 - 2.0 / core::f64::consts::PI.sqrt() * sum;
    }
    // Lentz's continued fraction: erfc x = exp(-x^2)/sqrt(pi) * 1/(x + 1/2/(x + 1/(x + 3/2/(x + ...))))
    let mut f = x;
    let tiny = 1e-300;
    let (mut c, mut d) = (x, 0.0);
    for k in 1..200 {
        let a = k as f64 / 2.0;
        d = x + a * d;
        if d == 0.0 {
            d = tiny;
        }
        c = x + a / c;
        if c == 0.0 {
            c = tiny;
        }
        d = 1.0 / d;
        let delta = c * d;
        f *= delta;
        if (delta - 1.0).abs() < 1e-16 {
            break;
        }
    }
    (-x * x).exp() / core::f64::consts::PI.sqrt() / f
}

/// Patterns by total norm for the risk sum: exact zero-syndrome counts up to [`CODEWORD_EXACT`],
/// every pattern above (a bound needing no syndrome argument), up to norm [`RISK_NORMS`].
pub const RISK_NORMS: usize = 48;
pub fn pattern_table() -> Vec<f64> {
    (0..=RISK_NORMS).map(|w| if w <= CODEWORD_EXACT { CODEWORDS[w] as f64 } else { all_patterns(w) }).collect()
}

/// The wrong-accept bound of one lane-class whose deviations satisfy
/// `Var(B(delta, D)) <= mu q(D)` for every pattern `D` (`B` the bilinear form of the hexagonal
/// norm `q`). A wrong accept needs the truth to differ from the accepted pattern by a nonzero
/// zero-syndrome `D` with `q(delta) - q(delta - P D) > MARGIN / 32`, i.e.
/// `B(delta, D) > P (q(D) + MARGIN / (32 P^2))`; `E B` is at most `6 q(D)` (the integer mean's
/// rounding). Gaussian tails, as the pair rule's own bound.
pub fn lane_class_risk(mu: f64, table: &[f64]) -> f64 {
    lane_class_risk_at(mu, table, MARGIN_32NDS)
}

/// [`lane_class_risk`] at another margin (in `P^2 / 32`).
pub fn lane_class_risk_at(mu: f64, table: &[f64], margin_32nds: i64) -> f64 {
    let m = margin_32nds as f64 / 32.0;
    let p = P as f64;
    let mut total = 0.0;
    for (w, &n) in table.iter().enumerate().skip(5) {
        let x = (p * (w as f64 + m) - 6.0 * w as f64) / (mu * w as f64).sqrt();
        total += n * qtail(x);
    }
    // Norms past the table: each term is below the last one's, and they fall faster than 1/2 each.
    total + table[table.len() - 1] * qtail((p * (RISK_NORMS as f64 + m) - 6.0 * RISK_NORMS as f64) / (mu * RISK_NORMS as f64).sqrt())
}

/// Class covariance bounds of one digit's chunk sums. `rows(e)` gives digit row `e` of the chunk
/// (648 coefficients); the witness has 512 binary coefficients per ring element, independent and
/// uniform, so `Cov(S_k, S_l) = 1/4 sum_e sum_{i<512} (X^i L_e)[k] (X^i L_e)[l]`. Returns, per class,
/// `mu = 4 lambda_max(H^1/2 Sigma H^1/2)` over that class's 162 coefficients (`H` the hexagonal
/// form per pair): `Var(B(delta, D)) <= mu q(D)` for every pattern `D` on the class.
pub fn class_mu(rows: &[&[i8]]) -> [f64; 4] {
    const W: usize = 512 + N - 1; // x = k - i in -511 ..= 647
    const LAGS: usize = 2 * (POSITIONS - 1) + 1; // l = 4 j, j in -161 ..= 161
    // acc[(b, b')][j][x]: sum_e F_b(x) F_b'(x + 4 (j - 161)).
    let mut acc = vec![0i64; 4 * LAGS * W];
    let mut f = [[0i32; W]; 2];
    for row in rows {
        let at = |x: i64| -> i32 { if (0..N as i64).contains(&x) { i32::from(row[x as usize]) } else { 0 } };
        for k in 0..W {
            let x = k as i64 - 511;
            f[0][k] = at(x) - at(x + 648) - at(x + 972);
            f[1][k] = at(x) + at(x + 324);
        }
        for bb in 0..4 {
            let (fa, fb) = (&f[bb / 2], &f[bb % 2]);
            for j in 0..LAGS {
                let l = 4 * (j as i64 - (POSITIONS as i64 - 1));
                let out = &mut acc[(bb * LAGS + j) * W..][..W];
                let (lo, hi) = ((-l).max(0) as usize, (W as i64 - l.max(0)) as usize);
                for k in lo..hi {
                    out[k] += i64::from(fa[k] * fb[(k as i64 + l) as usize]);
                }
            }
        }
    }
    // Prefix sums over x.
    for line in acc.chunks_exact_mut(W) {
        let mut run = 0i64;
        for v in line.iter_mut() {
            run += *v;
            *v = run;
        }
    }
    let window = |bb: usize, j: usize, k: usize| -> f64 {
        // x from k - 511 to k: indices k ..= k + 511.
        let line = &acc[(bb * LAGS + j) * W..][..W];
        let hi = line[k + 511];
        let lo = if k == 0 { 0 } else { line[k - 1] };
        (hi - lo) as f64 / 4.0
    };
    let (sa, sb) = ((1.5f64.sqrt() + 0.5f64.sqrt()) / 2.0, (1.5f64.sqrt() - 0.5f64.sqrt()) / 2.0);
    core::array::from_fn(|class| {
        const D: usize = 2 * SITES;
        // Coordinates: 2 i + h is coefficient 4 i + class + 324 h.
        let coef = |u: usize| 4 * (u / 2) + class + MATE * (u % 2);
        let mut sigma = vec![0f64; D * D];
        for u in 0..D {
            for v in 0..D {
                let (k, l) = (coef(u), coef(v));
                let bb = 2 * usize::from(k >= MATE) + usize::from(l >= MATE);
                let j = ((l as i64 - k as i64) / 4 + POSITIONS as i64 - 1) as usize;
                sigma[u * D + v] = window(bb, j, k);
            }
        }
        // K = H^1/2 Sigma H^1/2 with the per-pair square root [[sa, sb], [sb, sa]].
        let half = |m: &Vec<f64>, left: bool| -> Vec<f64> {
            let mut out = vec![0f64; D * D];
            for u in 0..D {
                for v in 0..D {
                    out[u * D + v] = if left {
                        let p = u ^ 1;
                        sa * m[u * D + v] + sb * m[p * D + v]
                    } else {
                        let p = v ^ 1;
                        sa * m[u * D + v] + sb * m[u * D + p]
                    };
                }
            }
            out
        };
        let k = half(&half(&sigma, true), false);
        let lambda = lambda_max_upper(&k, D);
        4.0 * lambda
    })
}

/// An upper bound of the largest eigenvalue of the symmetric positive semidefinite `k` (`d x d`):
/// power iteration, then a Cholesky factorisation of `tau I - k` proves `tau` bounds it.
pub fn lambda_max_upper(k: &[f64], d: usize) -> f64 {
    let mut v = vec![1f64; d];
    let mut theta = 0.0;
    for _ in 0..500 {
        let mut w = vec![0f64; d];
        for u in 0..d {
            w[u] = (0..d).map(|t| k[u * d + t] * v[t]).sum();
        }
        let norm = w.iter().map(|x| x * x).sum::<f64>().sqrt();
        let next = w.iter().zip(&v).map(|(a, b)| a * b).sum::<f64>() / v.iter().map(|x| x * x).sum::<f64>();
        v = w.into_iter().map(|x| x / norm).collect();
        if (next - theta).abs() <= 1e-12 * next.abs() {
            theta = next;
            break;
        }
        theta = next;
    }
    let mut tau = theta * (1.0 + 1e-6);
    loop {
        // Cholesky of tau I - k with a relative floor on the pivots.
        let mut l = vec![0f64; d * d];
        let mut ok = true;
        'outer: for i in 0..d {
            for j in 0..=i {
                let mut s = if i == j { tau - k[i * d + j] } else { -k[i * d + j] };
                for t in 0..j {
                    s -= l[i * d + t] * l[j * d + t];
                }
                if i == j {
                    if s <= 1e-9 * tau {
                        ok = false;
                        break 'outer;
                    }
                    l[i * d + i] = s.sqrt();
                } else {
                    l[i * d + j] = s / l[j * d + j];
                }
            }
        }
        if ok {
            return tau;
        }
        tau *= 1.0 + 1e-4;
    }
}

/// The pair rule's per-proof bound the codec must not exceed: 6 alias directions per pair test,
/// at its certified 8 sigma, over its pair tests per proof.
pub const PAIR_RULE_RISK: f64 = 5.9e-8;

#[cfg(test)]
mod tests {
    use super::*;

    fn xs(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }

    #[test]
    fn unit_lut_covers_every_impulse() {
        let mut seen = [false; Q as usize];
        for site in 0..SITES {
            for &(a, b) in &UNITS {
                let [x, y] = side_of(Move { site, a, b });
                assert!(x != 0 && x * y % Q == 1 && !seen[x as usize]);
                seen[x as usize] = true;
                assert_eq!(solve(x, y), Some(([Move { site, a, b }, NONE], 1)));
            }
        }
    }

    #[test]
    fn solve_finds_every_pair_of_moves() {
        for s1 in 0..SITES {
            for s2 in 0..SITES {
                for &(a, b) in &UNITS {
                    for &(c, d) in &UNITS {
                        let (m1, m2) = (Move { site: s1, a, b }, Move { site: s2, a: c, b: d });
                        let (x, y) = (side_of(m1), side_of(m2));
                        let sd = [(x[0] + y[0]) % Q, (x[1] + y[1]) % Q];
                        let got = solve(sd[0], sd[1]).expect("two moves solve");
                        if s1 != s2 {
                            assert_eq!(got.1, 2);
                            assert!(got.0 == [m1, m2] || got.0 == [m2, m1]);
                        } else {
                            let (u, v) = (a + c, b + d);
                            if (u, v) == (0, 0) {
                                assert_eq!(got.1, 0);
                            } else {
                                assert_eq!(got.0[0], Move { site: s1, a: u, b: v });
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn nearest_is_the_hexagonal_closest_representative() {
        let h = |a: i32, b: i32| a as i64 * a as i64 + a as i64 * b as i64 + b as i64 * b as i64;
        for a in (-(P / 2)..=P / 2).step_by(7) {
            for b in (-(P / 2)..=P / 2).step_by(11) {
                let (x, y, f) = nearest(a, b);
                assert_eq!((a - x) % P, 0);
                assert_eq!((b - y) % P, 0);
                assert_eq!(f, facet(x, y), "{a} {b}");
                assert!(x.abs() <= RESIDUE_BOUND && y.abs() <= RESIDUE_BOUND);
                for (u, v) in UNITS {
                    assert!(h(x + P * u, y + P * v) >= h(x, y));
                }
            }
        }
    }

    #[test]
    fn mean_side_is_the_class_evaluation() {
        let mut s = 3u64;
        let mean: Vec<i64> = (0..N).map(|_| (xs(&mut s) % 200_000) as i64 - 100_000).collect();
        let ms = mean_side(&mean);
        // Direct evaluation: class j, X^4 -> -2 and -1/2, pair (c, c + 324) is a + 233 b / a + 255 b.
        for j in 0..4 {
            for (e, (r, y)) in [(485i64, 233i64), (243, 255)].into_iter().enumerate() {
                let mut acc = 0i64;
                let mut pw = 1i64;
                for i in 0..SITES {
                    acc += (mean[4 * i + j] + y * mean[4 * i + j + MATE]) % 487 * pw;
                    pw = pw * r % 487;
                }
                assert_eq!(center_side(acc.rem_euclid(487) as i32), ms[j][e]);
            }
        }
    }

    /// One lane-class of Gaussian pair deviations: the residues, the wraps and the raw syndromes.
    fn lane(sigma: f64, s: &mut u64) -> (Vec<(i32, i32)>, Vec<(i32, i32)>) {
        let g = |s: &mut u64| {
            // Box-Muller.
            let u1 = ((xs(s) >> 11) as f64 + 0.5) / (1u64 << 53) as f64;
            let u2 = ((xs(s) >> 11) as f64 + 0.5) / (1u64 << 53) as f64;
            (-2.0 * u1.ln()).sqrt() * (2.0 * core::f64::consts::PI * u2).cos()
        };
        let mut o = Vec::new();
        let mut k = Vec::new();
        for _ in 0..SITES {
            // Hexagonal covariance [[1, -1/2], [-1/2, 1]].
            let (z1, z2) = (g(s), g(s));
            let a = (sigma * z1).round() as i32;
            let b = (sigma * (-0.5 * z1 + 0.75f64.sqrt() * z2)).round() as i32;
            let c = |x: i32| (x + P / 2).rem_euclid(P) - P / 2;
            let (x, y, _) = nearest(c(a), c(b));
            o.push((x, y));
            k.push(((a - x) / P, (b - y) / P));
        }
        (o, k)
    }

    /// Gaussian lane-classes at a chunk's operating point: every accepted correction is the truth,
    /// and the demand / reveal / repair rates are those of the decoder model.
    #[test]
    fn decoder_recovers_gaussian_lanes() {
        let sigma: f64 = std::env::var("SIGMA").ok().and_then(|v| v.parse().ok()).unwrap_or(1551.0);
        let n: usize = std::env::var("LANES").ok().and_then(|v| v.parse().ok()).unwrap_or(20_000);
        let mut s = 0x2468u64;
        let (mut dem, mut acc, mut rev, mut rep) = (0usize, [0usize; 3], 0usize, 0usize);
        for _ in 0..n {
            let (o, k) = lane(sigma, &mut s);
            // Raw syndromes of o + mean with mean 0: S = o + P k has zero syndrome.
            let ov = |c: usize| if c < MATE { o[c / 4].0 } else { o[(c - MATE) / 4].1 };
            // One class only (class 0): place the lane's 81 sites at coefficients 4i.
            let oc = |c: usize| if c % 4 == 0 { ov(c) } else { 0 };
            // The mean's side syndromes make the exact sums vanish: mean_side = -syn(o + P k).
            let dv = |c: usize| -> i32 {
                let (site, hi) = if c >= MATE { ((c - MATE) / 4, true) } else { (c / 4, false) };
                if c % 4 != 0 { return 0; }
                let (u, v) = k[site];
                ov(c) + P * if hi { v } else { u }
            };
            let (ds, dt, _) = class_sums(&dv, 0, [0, 0]);
            let (rs, rt, mass) = class_sums(&oc, 0, [center_side(-ds), center_side(-dt)]);
            let ks = k.iter().enumerate().fold([0i32; 2], |acc, (i, &(a, b))| {
                let d = side_of(Move { site: i, a, b });
                [(acc[0] + d[0]) % Q, (acc[1] + d[1]) % Q]
            });
            assert_eq!(wrap_sides(rs, rt), ks);
            if !demand(rs, rt, mass) {
                assert!(k.iter().all(|&m| m == (0, 0)), "a wrap without demand");
                continue;
            }
            dem += 1;
            let r = |site: usize| o[site];
            let truth = |c: usize| -> i64 {
                let (site, hi) = if c >= MATE { ((c - MATE) / 4, true) } else { (c / 4, false) };
                let (x, y) = o[site];
                let (u, v) = k[site];
                if hi { (y + P * v) as i64 } else { (x + P * u) as i64 }
            };
            let mut reveals = 0usize;
            let mut fixed = vec![(0i32, 0i32); SITES];
            let out = recover_lane(
                &r,
                0,
                rs,
                rt,
                mass,
                &mut |c| {
                    reveals += 1;
                    truth(c)
                },
                &mut |c, delta| {
                    let (site, hi) = if c >= MATE { ((c - MATE) / 4, true) } else { (c / 4, false) };
                    if hi { fixed[site].1 += delta / P } else { fixed[site].0 += delta / P }
                },
            );
            assert_eq!(fixed, k, "wrong correction");
            match out {
                Outcome::Accepted(step) => acc[step] += 1,
                Outcome::Repaired => rep += 1,
            }
            rev += reveals;
        }
        eprintln!(
            "sigma {sigma}: demand {:.4}, accepted at 0/1/2 reveals {:?}, repairs {rep}, exact dots {rev} over {n} lane-classes",
            dem as f64 / n as f64,
            acc
        );
    }

    #[test]
    fn risk_pieces() {
        assert!((qtail(8.0) - 6.22096057427e-16).abs() < 1e-24);
        assert!((qtail(1.0) - 0.158655253931).abs() < 1e-11);
        assert!((qtail(3.0) - 0.00134989803163).abs() < 1e-13);
        // Units only, for small W: C(81, W) 6^W.
        assert_eq!(all_patterns(1), 81.0 * 6.0);
        assert_eq!(all_patterns(2), 81.0 * 80.0 / 2.0 * 36.0);
    }

    /// The gate simulator's decisions on its own demanded lane-classes (`ORACLE=file,...`, one
    /// line per case: `s t mass outcome reveals` and 81 x `a b u v`): the port decides the same.
    #[test]
    #[ignore]
    fn matches_gate_simulator() {
        let files = std::env::var("ORACLE").expect("ORACLE=cases.txt,...");
        for path in files.split(',') {
            let text = std::fs::read_to_string(path).unwrap();
            let (mut n, mut same, mut wrong) = (0, 0, 0);
            for line in text.lines() {
                let v: Vec<i32> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
                let (s, t, mass, res, rev) = (v[0], v[1], v[2], v[3], v[4]);
                let o: Vec<(i32, i32)> = (0..SITES).map(|i| (v[5 + 4 * i], v[6 + 4 * i])).collect();
                let k: Vec<(i32, i32)> = (0..SITES).map(|i| (v[7 + 4 * i], v[8 + 4 * i])).collect();
                // Raw syndromes whose wraps are (s, t).
                let raw = |x: i32| (-x * P).rem_euclid(Q);
                let (rs, rt) = (raw(s), raw(t));
                assert_eq!(wrap_sides(rs, rt), [s, t]);
                let r = |site: usize| o[site];
                let truth = |c: usize| -> i64 {
                    let (site, hi) = if c >= MATE { ((c - MATE) / 4, true) } else { (c / 4, false) };
                    let ((x, y), (u, w)) = (o[site], k[site]);
                    if hi { (y + P * w) as i64 } else { (x + P * u) as i64 }
                };
                let mut fixed = vec![(0i32, 0i32); SITES];
                let mut reveals = 0;
                let out = recover_lane(&r, 0, rs, rt, mass, &mut |c| { reveals += 1; truth(c) }, &mut |c, d| {
                    let (site, hi) = if c >= MATE { ((c - MATE) / 4, true) } else { (c / 4, false) };
                    if hi { fixed[site].1 += d / P } else { fixed[site].0 += d / P }
                });
                if fixed != k { wrong += 1; }
                let code = match out { Outcome::Accepted(s) => s as i32, Outcome::Repaired => 3 };
                // The simulator counts reveal steps; a class repair is its step 2 plus the class.
                let steps = if code == 3 { 2 } else { code };
                n += 1;
                if code == res && steps == rev { same += 1; } else { eprintln!("differs: python {res}/{rev}, port {code}/{steps}"); }
                let _ = reveals;
            }
            eprintln!("{path}: {same} of {n} cases decided alike, {wrong} wrong accepts");
            assert_eq!(same, n);
        }
    }

    /// The exact zero-syndrome pattern counts by total norm (`codeword_counts -- --ignored`):
    /// a dynamic program over the 81 sites with state (both syndromes, norm so far).
    pub(super) fn codeword_counts(wmax: usize) -> Vec<u128> {
        let q = Q as usize;
        let mut values: Vec<(i32, i32, usize)> = Vec::new();
        let lim = 2 * wmax as i32;
        for a in -lim..=lim {
            for b in -lim..=lim {
                let n = (a * a + a * b + b * b) as usize;
                if n >= 1 && n <= wmax {
                    values.push((a, b, n));
                }
            }
        }
        let idx = |s: usize, t: usize, w: usize| (w * q + s) * q + t;
        let mut cur = vec![0u128; (wmax + 1) * q * q];
        cur[idx(0, 0, 0)] = 1;
        for site in 0..SITES {
            let mut next = cur.clone();
            let shifts: Vec<(usize, usize, usize)> = values
                .iter()
                .map(|&(a, b, n)| {
                    let d = side_of(Move { site, a, b });
                    (d[0] as usize, d[1] as usize, n)
                })
                .collect();
            for w in 0..wmax {
                for s in 0..q {
                    for t in 0..q {
                        let c = cur[idx(s, t, w)];
                        if c == 0 {
                            continue;
                        }
                        for &(ds, dt, n) in &shifts {
                            if w + n <= wmax {
                                let (s2, t2) = ((s + ds) % q, (t + dt) % q);
                                next[idx(s2, t2, w + n)] += c;
                            }
                        }
                    }
                }
            }
            cur = next;
        }
        (0..=wmax).map(|w| cur[idx(0, 0, w)] - u128::from(w == 0)).collect()
    }

    #[test]
    #[ignore]
    fn codeword_count_table() {
        let wmax: usize = std::env::var("WMAX").ok().and_then(|v| v.parse().ok()).unwrap_or(CODEWORD_EXACT);
        let t = std::time::Instant::now();
        let counts = codeword_counts(wmax);
        eprintln!("{:?} in {:?}", counts, t.elapsed());
        for (w, &c) in counts.iter().enumerate() {
            eprintln!("W {w}: {c} zero-syndrome patterns of {:.4e} ({:.4e} of 1/487^2)", all_patterns(w), c as f64 / (all_patterns(w).max(1.0) / 487.0 / 487.0));
        }
        for w in 0..=wmax.min(CODEWORD_EXACT) {
            assert_eq!(CODEWORDS[w], counts[w]);
        }
    }

    /// `class_mu` against the explicit covariance of a few random rows.
    #[test]
    fn class_mu_matches_explicit_covariance() {
        let mut s = 0x77u64;
        let rows: Vec<Vec<i8>> = (0..3).map(|_| (0..N).map(|_| (xs(&mut s) % 41) as i8 - 20).collect()).collect();
        let refs: Vec<&[i8]> = rows.iter().map(|r| r.as_slice()).collect();
        let mu = class_mu(&refs);
        const D: usize = 2 * SITES;
        for class in 0..4 {
            let coef = |u: usize| 4 * (u / 2) + class + MATE * (u % 2);
            let mut sigma = vec![0f64; D * D];
            for row in &rows {
                let mut v: Vec<i64> = row.iter().map(|&x| x as i64).collect();
                for _ in 0..512 {
                    for a in 0..D {
                        for b in 0..D {
                            sigma[a * D + b] += (v[coef(a)] * v[coef(b)]) as f64 / 4.0;
                        }
                    }
                    // v <- X v mod X^648 - X^324 + 1.
                    let top = v[N - 1];
                    for k in (1..N).rev() {
                        v[k] = v[k - 1];
                    }
                    v[0] = -top;
                    v[MATE] += top;
                }
            }
            // Explicit K = H^1/2 Sigma H^1/2.
            let (sa, sb) = ((1.5f64.sqrt() + 0.5f64.sqrt()) / 2.0, (1.5f64.sqrt() - 0.5f64.sqrt()) / 2.0);
            let h = |a: usize, b: usize| if a == b { sa } else if a / 2 == b / 2 { sb } else { 0.0 };
            let mut k = vec![0f64; D * D];
            for a in 0..D {
                for b in 0..D {
                    let mut t = 0.0;
                    for x in [2 * (a / 2), 2 * (a / 2) + 1] {
                        for y in [2 * (b / 2), 2 * (b / 2) + 1] {
                            t += h(a, x) * sigma[x * D + y] * h(y, b);
                        }
                    }
                    k[a * D + b] = t;
                }
            }
            let reference = 4.0 * lambda_max_upper(&k, D);
            assert!((mu[class] / reference - 1.0).abs() < 1e-5, "class {class}: {} vs {reference}", mu[class]);
            // The bound sits above the diagonal's largest hexagonal variance.
            let diag = (0..SITES).map(|i| 4.0 * (k[2 * i * D + 2 * i] + k[(2 * i + 1) * D + 2 * i + 1]) / 2.0).fold(0.0, f64::max);
            assert!(mu[class] >= diag * 0.999);
        }
    }

    #[test]
    fn risk_of_isotropic_lanes() {
        // The decoder model's operating point (sigma 1450 per coefficient, hexagonal): mu = 3 sigma^2.
        let table = pattern_table();
        let r = lane_class_risk(3.0 * 1450.0f64 * 1450.0, &table);
        eprintln!("isotropic sigma 1450: {r:.3e} per lane-class");
        assert!(r > 0.0 && r < 1e-12);
    }
}
