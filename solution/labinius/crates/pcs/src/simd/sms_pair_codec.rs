//! Five-digit Eisenstein-pair codec of the public matrix modulo `M = 55 * 2^16`.
//!
//! With `w = X^324` (so `w^2 = w - 1`) the ring `Z[X]/(X^648 - X^324 + 1)` is `Z[w][X]/(X^324 - w)`:
//! the coefficient pair `(m, m + 324)`, `m < 324`, is one element `a + b w` of `Z[w]`, and
//! multiplying by a constant of `Z[w]` acts on every pair alone. A public pair is written as
//! `sum_d W_d (a_d + b_d w) (mod M)` with fixed weights `W_d` in `Z[w]` (`W_0 = 1`), where the digit
//! vector is the point of the coset closest to 0 in the hexagonal norm `sum_d a_d^2 + a_d b_d + b_d^2`
//! (exact enumeration in the 10-dimensional kernel lattice, determinant `M^2`).
//!
//! Every digit row is then shaped with kernel moves (which keep the public value) so that, in each
//! of the four coefficient classes `c mod 4`, its class polynomial vanishes at `X^4 = -2` and at
//! `X^4 = -1/2` modulo 487. Both evaluations are ring homomorphisms modulo `(487, X^4 - r)`, so
//! every digit sum `sum_e D_e w_e` of shaped rows vanishes there too, whatever the witness.
#![allow(clippy::needless_range_loop)]

/// Digit rows.
pub const DIGITS: usize = 5;
/// Integer coordinates of a pair's digit vector: `(a_0, b_0, ..., a_4, b_4)`.
pub const DIM: usize = 2 * DIGITS;
pub const N: usize = 648;
pub const HALF: usize = N / 2;
/// The tail modulus.
pub const M: i64 = 55 * (1 << 16);
/// Largest digit magnitude of a shaped row (6-bit two's complement images).
pub const CAP: i32 = 31;
/// The pair weights `(u, v)` = `u + v w`. Digits 1..3 have `u`, `v` and `u + v` in i16, so their
/// reconstruction products need no high words; digit 4 is unrestricted.
pub const WEIGHTS: [(i64, i64); DIGITS] = [(1, 0), (-18392, -3496), (-3396, 7001), (18479, 11903), (-873757, -1634186)];
/// The side modulus: `X^4 -> -2` and `X^4 -> -1/2` evaluate every class polynomial in F_487.
pub const R: i32 = 487;
/// Sites (pairs) per coefficient class.
pub const SITES: usize = 81;

pub type Pair = [i32; DIM];

/// `(u + v w)(a + b w) = (u a - v b) + (v a + u b + v b) w`.
#[inline]
pub fn zw_mul((u, v): (i64, i64), (a, b): (i64, i64)) -> (i64, i64) {
    (u * a - v * b, v * a + (u + v) * b)
}

/// The public value of a digit vector modulo `M`.
pub fn public_value(r: &[i64; DIM]) -> (i64, i64) {
    public_value_with(&WEIGHTS, r)
}

pub fn public_value_with(weights: &[(i64, i64); DIGITS], r: &[i64; DIM]) -> (i64, i64) {
    let (mut x, mut y) = (0i64, 0i64);
    for d in 0..DIGITS {
        let (p, q) = zw_mul(weights[d], (r[2 * d], r[2 * d + 1]));
        x += p;
        y += q;
    }
    (x.rem_euclid(M), y.rem_euclid(M))
}

/// Hexagonal norm of one digit's pair.
#[inline]
pub fn hex(a: i64, b: i64) -> i64 {
    a * a + a * b + b * b
}

pub fn norm(r: &[i64; DIM]) -> i64 {
    (0..DIGITS).map(|d| hex(r[2 * d], r[2 * d + 1])).sum()
}

#[inline]
fn dot(x: &[f64; DIM], y: &[f64; DIM]) -> f64 {
    let mut s = 0.0;
    for d in 0..DIGITS {
        let (a, b, c, e) = (x[2 * d], x[2 * d + 1], y[2 * d], y[2 * d + 1]);
        s += a * c + b * e + 0.5 * (a * e + b * c);
    }
    s
}

/// Multiplication by `w` on every digit: `(a, b) -> (-b, a + b)`. Order 6.
pub fn rotate<T: Copy + core::ops::Neg<Output = T> + core::ops::Add<Output = T>>(v: [T; DIM]) -> [T; DIM] {
    core::array::from_fn(|j| if j % 2 == 0 { -v[j + 1] } else { v[j - 1] + v[j] })
}

/// A basis of the kernel `K = {r : sum_d W_d r_d = 0 (mod M)}` with its Gram-Schmidt data in the
/// hexagonal metric.
#[derive(Clone)]
pub struct Kernel {
    pub rows: [[i64; DIM]; DIM],
    mu: [[f64; DIM]; DIM],
    r: [f64; DIM],
    star: [[f64; DIM]; DIM],
}

impl Kernel {
    /// The obvious basis: `M` on digit 0, and `e_{d,k} - W_d unit_k` folded into digit 0.
    pub fn plain(weights: &[(i64, i64); DIGITS]) -> [[i64; DIM]; DIM] {
        let mut rows = [[0i64; DIM]; DIM];
        rows[0][0] = M;
        rows[1][1] = M;
        for d in 1..DIGITS {
            for k in 0..2 {
                let unit = if k == 0 { (1, 0) } else { (0, 1) };
                let (x, y) = zw_mul(weights[d], unit);
                let row = &mut rows[2 * d + k];
                row[2 * d + k] = 1;
                row[0] = (-x).rem_euclid(M);
                row[1] = (-y).rem_euclid(M);
            }
        }
        rows
    }

    pub fn new(rows: [[i64; DIM]; DIM]) -> Self {
        let mut k = Kernel { rows, mu: [[0.0; DIM]; DIM], r: [0.0; DIM], star: [[0.0; DIM]; DIM] };
        k.gs();
        k
    }

    fn gs(&mut self) {
        for i in 0..DIM {
            let mut v: [f64; DIM] = self.rows[i].map(|x| x as f64);
            for j in 0..i {
                let m = dot(&self.rows[i].map(|x| x as f64), &self.star[j]) / self.r[j];
                self.mu[i][j] = m;
                for t in 0..DIM {
                    v[t] -= m * self.star[j][t];
                }
            }
            self.r[i] = dot(&v, &v);
            self.star[i] = v;
        }
    }

    /// LLL reduction in the hexagonal metric.
    pub fn lll(&mut self, delta: f64) {
        let mut k = 1;
        while k < DIM {
            for j in (0..k).rev() {
                let q = self.mu[k][j].round() as i64;
                if q != 0 {
                    for t in 0..DIM {
                        self.rows[k][t] -= q * self.rows[j][t];
                    }
                    self.gs();
                }
            }
            if self.r[k] >= (delta - self.mu[k][k - 1] * self.mu[k][k - 1]) * self.r[k - 1] {
                k += 1;
            } else {
                self.rows.swap(k, k - 1);
                self.gs();
                k = k.max(2) - 1;
            }
        }
    }

    /// The reduced kernel of `weights`.
    pub fn reduced(weights: &[(i64, i64); DIGITS]) -> Self {
        let mut k = Kernel::new(Self::plain(weights));
        k.lll(0.99);
        k
    }

    /// `ln` of the lattice volume in the hexagonal metric.
    pub fn log_volume(&self) -> f64 {
        self.r.iter().map(|x| x.ln()).sum::<f64>() / 2.0
    }

    /// The digit vector of the public pair `(x, y)`: `t - k` for the kernel vector `k` closest to
    /// the target `t = (x, y, 0, ...)` (centered), with every digit at most `cap` in magnitude.
    pub fn encode(&self, x: i64, y: i64, cap: i64) -> [i64; DIM] {
        let center = |v: i64| {
            let v = v.rem_euclid(M);
            if v >= M / 2 { v - M } else { v }
        };
        let mut target = [0i64; DIM];
        target[0] = center(x);
        target[1] = center(y);
        let tf = target.map(|v| v as f64);
        let proj: [f64; DIM] = core::array::from_fn(|i| dot(&tf, &self.star[i]) / self.r[i]);
        let mut s = Enum { k: self, target, proj, x: [0; DIM], best: target, bound: f64::INFINITY, best_exact: i64::MAX, cap };
        // Babai's point first: a finite starting bound.
        for i in (0..DIM).rev() {
            let c = proj[i] - (i + 1..DIM).map(|j| s.x[j] as f64 * self.mu[j][i]).sum::<f64>();
            s.x[i] = c.round() as i64;
        }
        s.leaf();
        if s.best_exact == i64::MAX {
            // Babai's point breaks the cap: search every vector within it.
            s.bound = (DIGITS as i64 * 3 * cap * cap) as f64 + 1e-6;
        }
        s.visit(DIM - 1, 0.0);
        assert!(s.best_exact < i64::MAX, "no digit vector within the cap");
        s.best
    }
}

struct Enum<'a> {
    k: &'a Kernel,
    target: [i64; DIM],
    proj: [f64; DIM],
    x: [i64; DIM],
    best: [i64; DIM],
    bound: f64,
    best_exact: i64,
    cap: i64,
}

impl Enum<'_> {
    fn leaf(&mut self) {
        let mut r = self.target;
        for i in 0..DIM {
            if self.x[i] != 0 {
                for t in 0..DIM {
                    r[t] -= self.x[i] * self.k.rows[i][t];
                }
            }
        }
        if r.iter().any(|v| v.abs() > self.cap) {
            return;
        }
        let c = norm(&r);
        if c < self.best_exact {
            self.best_exact = c;
            self.best = r;
            // A slightly inflated bound keeps floating-point pruning from losing an exact tie.
            self.bound = c as f64 * (1.0 + 1e-9) + 1e-6;
        }
    }

    fn visit(&mut self, i: usize, partial: f64) {
        let c = self.proj[i] - (i + 1..DIM).map(|j| self.x[j] as f64 * self.k.mu[j][i]).sum::<f64>();
        let z = c.round();
        let dir = if c >= z { 1.0 } else { -1.0 };
        let mut misses = 0;
        let mut s = 0i64;
        loop {
            let off = if s == 0 { 0.0 } else { ((s + 1) / 2) as f64 * if s % 2 == 1 { dir } else { -dir } };
            s += 1;
            let v = z + off;
            let d = partial + (v - c) * (v - c) * self.k.r[i];
            if d > self.bound {
                misses += 1;
                if misses >= 2 {
                    return;
                }
                continue;
            }
            self.x[i] = v as i64;
            if i == 0 {
                self.leaf();
            } else {
                self.visit(i - 1, d);
            }
        }
    }
}

// =============================================================================================
// the side field: syndromes modulo 487 and their cancellation by kernel moves
// =============================================================================================

#[inline]
fn red(x: i32) -> i32 {
    x.rem_euclid(R)
}

/// `(-2)^i mod 487` for `i < 486`: `-2` generates the multiplicative group.
pub const fn powers_of_minus_two() -> [i32; 486] {
    let mut p = [1i32; 486];
    let mut i = 1;
    while i < 486 {
        p[i] = (p[i - 1] * (R - 2)) % R;
        i += 1;
    }
    p
}
pub static PW: [i32; 486] = powers_of_minus_two();
/// `w = X^324 = (X^4)^81` at both evaluation points.
pub const ROOT: [i32; 2] = [233, 255];
const _: () = {
    let p = powers_of_minus_two();
    assert!(p[81] == ROOT[0] && p[405] == ROOT[1]);
};

/// Syndromes of the 81 pairs of one class, per evaluation and digit:
/// `sum_i (a_i + y b_i) r^i` with `(r, y) = (-2, 233)` and `(-1/2, 255)`.
pub fn syndrome(values: &[Pair; SITES]) -> [[i32; DIGITS]; 2] {
    let rr = [R - 2, 243];
    core::array::from_fn(|e| {
        let (r, y) = (rr[e], ROOT[e]);
        values.iter().rev().fold([0; DIGITS], |s, c| core::array::from_fn(|d| red(r * s[d] + c[2 * d] + y * c[2 * d + 1])))
    })
}

#[derive(Clone, Copy)]
struct Locate {
    position: usize,
    rotation: usize,
    v: [i32; 2],
}

/// One `Z[w]`-basis of the kernel and the tables to cancel syndromes with it.
pub struct SideField {
    directions: [[Pair; 6]; DIGITS],
    inv_basis: [[[i32; DIGITS]; DIGITS]; 2],
    locator: [Locate; R as usize],
    squares: [i32; R as usize],
    inv: [i32; R as usize],
}

fn inverse_mod(columns: &[Pair; DIGITS], root: i32, inv: &[i32; R as usize]) -> Option<[[i32; DIGITS]; DIGITS]> {
    let mut a: [[i32; 2 * DIGITS]; DIGITS] = core::array::from_fn(|i| {
        core::array::from_fn(|j| if j < DIGITS { red(columns[j][2 * i] + root * columns[j][2 * i + 1]) } else { i32::from(j == DIGITS + i) })
    });
    for i in 0..DIGITS {
        let k = (i..DIGITS).find(|&k| a[k][i] != 0)?;
        a.swap(i, k);
        let f = inv[a[i][i] as usize];
        a[i].iter_mut().for_each(|x| *x = red(f * *x));
        for k in 0..DIGITS {
            if k != i {
                let f = a[k][i];
                for j in 0..2 * DIGITS {
                    a[k][j] = red(a[k][j] - f * a[i][j]);
                }
            }
        }
    }
    Some(core::array::from_fn(|i| core::array::from_fn(|j| a[i][j + DIGITS])))
}

fn add(v: Pair, w: Pair) -> Pair {
    core::array::from_fn(|j| v[j] + w[j])
}

fn score(v: &Pair) -> i32 {
    (0..DIGITS).map(|d| v[2 * d] * v[2 * d] + v[2 * d] * v[2 * d + 1] + v[2 * d + 1] * v[2 * d + 1]).sum()
}

#[derive(Clone)]
struct Schedule {
    row: [Pair; SITES],
    moves: [[usize; 5]; DIGITS],
    energy: i32,
    order: [usize; DIGITS],
}

impl SideField {
    /// `None` unless the basis vectors are kernel vectors invertible at both evaluations.
    pub fn new(basis: [Pair; DIGITS], weights: &[(i64, i64); DIGITS]) -> Option<Self> {
        let mut locator = [Locate { position: 0, rotation: 0, v: [0, 0] }; R as usize];
        let mut squares = [-1; R as usize];
        let mut inv = [0; R as usize];
        for i in 0..486 {
            let x = PW[i] as usize;
            let y = PW[(486 - i) % 486];
            inv[x] = y;
            locator[x] = Locate { position: i % SITES, rotation: i / SITES, v: [x as i32, y] };
        }
        for x in 0..R {
            squares[(x * x % R) as usize] = x;
        }
        for v in &basis {
            if public_value_with(weights, &v.map(i64::from)) != (0, 0) {
                return None;
            }
        }
        let directions = basis.map(|mut v| {
            core::array::from_fn(|_| {
                let out = v;
                v = rotate(v);
                out
            })
        });
        let inv_basis = [inverse_mod(&basis, ROOT[0], &inv)?, inverse_mod(&basis, ROOT[1], &inv)?];
        Some(Self { directions, inv_basis, locator, squares, inv })
    }

    /// The largest basis norm (the cost scale of a move).
    pub fn max_score(&self) -> i32 {
        self.directions.iter().map(|d| score(&d[0])).max().unwrap()
    }

    fn targets(&self, syn: [[i32; DIGITS]; 2]) -> [[i32; 2]; DIGITS] {
        core::array::from_fn(|k| core::array::from_fn(|s| red(-self.inv_basis[s][k].iter().zip(syn[s]).map(|(x, y)| x * y).sum::<i32>())))
    }

    /// Two impulses at distinct sites with `x + y = s` and `1/x + 1/y = t`.
    fn close_pair(&self, [s, t]: [i32; 2]) -> Option<[usize; 2]> {
        if s == 0 || t == 0 {
            return None;
        }
        let d = red(s * s - 4 * s * self.inv[t as usize]);
        let root = self.squares[d as usize];
        if root < 0 {
            return None;
        }
        let x = ((s + root) * ((R + 1) / 2)) % R;
        let y = red(s - x);
        if x == 0 || y == 0 || self.locator[x as usize].position == self.locator[y as usize].position {
            return None;
        }
        Some([x as usize, y as usize])
    }

    /// The cheapest set of at most five impulses (distinct sites) with the target syndrome.
    fn choose(&self, target: [i32; 2], candidates: &[(i32, usize)]) -> Option<(i32, [usize; 5])> {
        let mut costs = [i32::MAX / 8; R as usize];
        for &(c, x) in candidates {
            costs[x] = c;
        }
        let pos = |x: usize| self.locator[x].position;
        let remainder = |[s, t]: [i32; 2], x: usize| {
            let [a, b] = self.locator[x].v;
            [red(s - a), red(t - b)]
        };
        let mut result = None;
        let mut best = 10_000_000;
        macro_rules! consider {
            ($c:expr, $choice:expr) => {{
                let c: i32 = $c;
                if c < best {
                    best = c;
                    result = Some((c, $choice));
                }
            }};
        }
        if target == [0, 0] {
            consider!(0, [0; 5]);
        }
        if target[0] != 0 && self.inv[target[0] as usize] == target[1] {
            let x = target[0] as usize;
            consider!(costs[x], [x, 0, 0, 0, 0]);
        }
        if let Some([x, y]) = self.close_pair(target) {
            consider!(costs[x] + costs[y], [x, y, 0, 0, 0]);
        }
        for &(c, x) in candidates {
            if let Some([y, z]) = self.close_pair(remainder(target, x)) {
                if pos(x) != pos(y) && pos(x) != pos(z) {
                    consider!(c + costs[y] + costs[z], [x, y, z, 0, 0]);
                }
            }
        }
        for (i, &(c, x)) in candidates.iter().enumerate() {
            if 4 * c >= best {
                break;
            }
            let rem = remainder(target, x);
            for &(d, y) in &candidates[i + 1..] {
                if c + 3 * d >= best {
                    break;
                }
                if pos(x) == pos(y) {
                    continue;
                }
                if let Some([z, w]) = self.close_pair(remainder(rem, y)) {
                    if costs[z].min(costs[w]) < d || [x, y].into_iter().any(|h| pos(h) == pos(z) || pos(h) == pos(w)) {
                        continue;
                    }
                    consider!(c + d + costs[z] + costs[w], [x, y, z, w, 0]);
                }
            }
        }
        for (i, &(c, x)) in candidates.iter().enumerate() {
            if 5 * c >= best {
                break;
            }
            let rem = remainder(target, x);
            for (j, &(d, y)) in candidates.iter().enumerate().skip(i + 1) {
                if c + 4 * d >= best {
                    break;
                }
                if pos(x) == pos(y) {
                    continue;
                }
                let rem = remainder(rem, y);
                for &(e, z) in &candidates[j + 1..] {
                    if c + d + 3 * e >= best {
                        break;
                    }
                    if pos(z) == pos(x) || pos(z) == pos(y) {
                        continue;
                    }
                    if let Some([w, v]) = self.close_pair(remainder(rem, z)) {
                        if costs[w].min(costs[v]) < e || [x, y, z].into_iter().any(|h| pos(h) == pos(w) || pos(h) == pos(v)) {
                            continue;
                        }
                        consider!(c + d + e + costs[w] + costs[v], [x, y, z, w, v]);
                    }
                }
            }
        }
        // Infeasible picks (an impulse without a legal move) carry the sentinel cost.
        result.filter(|&(c, _)| c < i32::MAX / 16)
    }

    fn candidates(&self, dir: usize, row: &[Pair; SITES]) -> Vec<(i32, usize)> {
        let mut out = Vec::with_capacity(486);
        for x in 1..R as usize {
            let m = self.locator[x];
            let v = row[m.position];
            let w = add(v, self.directions[dir][m.rotation]);
            if w.iter().all(|y| y.abs() <= CAP) {
                out.push((score(&w) - score(&v), x));
            }
        }
        out.sort_unstable();
        out
    }

    fn apply(&self, row: &mut [Pair; SITES], dir: usize, moves: [usize; 5], undo: bool) {
        for key in moves.into_iter().filter(|&k| k != 0) {
            let m = self.locator[key];
            let rotation = (m.rotation + 3 * usize::from(undo)) % 6;
            row[m.position] = add(row[m.position], self.directions[dir][rotation]);
        }
    }

    fn schedule(&self, original: &[Pair; SITES], orders: &[[usize; DIGITS]], revisits: usize) -> Option<Schedule> {
        let targets = self.targets(syndrome(original));
        let base = original.iter().map(score).sum::<i32>();
        let mut best: Option<Schedule> = None;
        for &order in orders {
            let mut result = Schedule { row: *original, moves: [[0; 5]; DIGITS], energy: base, order };
            let mut complete = true;
            for dir in order {
                let available = self.candidates(dir, &result.row);
                let Some((delta, moves)) = self.choose(targets[dir], &available) else {
                    complete = false;
                    break;
                };
                result.energy += delta;
                result.moves[dir] = moves;
                self.apply(&mut result.row, dir, moves, false);
            }
            if complete && best.as_ref().is_none_or(|x| result.energy < x.energy) {
                best = Some(result);
            }
        }
        let mut best = best?;
        for _ in 0..revisits {
            let mut changed = false;
            for dir in best.order.into_iter().rev() {
                let mut base = best.row;
                self.apply(&mut base, dir, best.moves[dir], true);
                if base.iter().flatten().any(|x| x.abs() > CAP) {
                    continue;
                }
                let base_energy = base.iter().map(score).sum::<i32>();
                let available = self.candidates(dir, &base);
                let Some((delta, moves)) = self.choose(targets[dir], &available) else { continue };
                if base_energy + delta < best.energy {
                    self.apply(&mut base, dir, moves, false);
                    best.row = base;
                    best.moves[dir] = moves;
                    best.energy = base_energy + delta;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        debug_assert_eq!(best.energy, best.row.iter().map(score).sum::<i32>());
        Some(best)
    }
}

/// 10 x 10 integer determinant (fraction-free elimination).
fn det(m: &[[i64; DIM]; DIM]) -> i128 {
    let mut a: [[i128; DIM]; DIM] = m.map(|r| r.map(i128::from));
    let mut sign = 1i128;
    let mut prev = 1i128;
    for k in 0..DIM - 1 {
        if a[k][k] == 0 {
            let Some(s) = (k + 1..DIM).find(|&s| a[s][k] != 0) else { return 0 };
            a.swap(k, s);
            sign = -sign;
        }
        for i in k + 1..DIM {
            for j in k + 1..DIM {
                a[i][j] = (a[i][j] * a[k][k] - a[i][k] * a[k][j]) / prev;
            }
        }
        prev = a[k][k];
    }
    sign * a[DIM - 1][DIM - 1]
}

/// Short kernel vectors (one per orbit under the six units), shortest first.
pub fn short_vectors(k: &Kernel, bound: i64) -> Vec<[i64; DIM]> {
    let mut out: Vec<[i64; DIM]> = Vec::new();
    let mut x = [0i64; DIM];
    fn rec(k: &Kernel, i: usize, x: &mut [i64; DIM], partial: f64, bound: f64, out: &mut Vec<[i64; DIM]>) {
        let c = -(i + 1..DIM).map(|j| x[j] as f64 * k.mu[j][i]).sum::<f64>();
        let rad = ((bound - partial) / k.r[i]).max(0.0).sqrt();
        let (lo, hi) = ((c - rad).ceil() as i64, (c + rad).floor() as i64);
        for v in lo..=hi {
            x[i] = v;
            let d = partial + (v as f64 - c).powi(2) * k.r[i];
            if d > bound + 1e-6 {
                continue;
            }
            if i == 0 {
                if x.iter().any(|&t| t != 0) {
                    let mut r = [0i64; DIM];
                    for a in 0..DIM {
                        for t in 0..DIM {
                            r[t] += x[a] * k.rows[a][t];
                        }
                    }
                    out.push(r);
                }
            } else {
                rec(k, i - 1, x, d, bound, out);
            }
        }
    }
    rec(k, DIM - 1, &mut x, 0.0, bound as f64, &mut out);
    out.retain(|v| norm(v) <= bound);
    // One representative per unit orbit: the lexicographically largest image.
    let canon = |v: &[i64; DIM]| {
        let mut best = *v;
        let mut u = *v;
        for _ in 0..6 {
            u = rotate(u);
            if u > best {
                best = u;
            }
        }
        best
    };
    let mut reps: Vec<[i64; DIM]> = out.iter().map(canon).collect();
    reps.sort_unstable_by_key(|v| (norm(v), *v));
    reps.dedup();
    reps
}

/// Up to `count` `Z[w]`-bases of the kernel from its short vectors, ranked by their largest and
/// total norms.
pub fn side_bases(k: &Kernel, weights: &[(i64, i64); DIGITS], pool: usize, count: usize) -> Vec<[Pair; DIGITS]> {
    let target = det(&k.rows).abs();
    let mut bound = 400;
    let mut short = short_vectors(k, bound);
    while short.len() < pool {
        bound += 100;
        short = short_vectors(k, bound);
    }
    short.truncate(pool);
    let mut found: Vec<((i64, i64), [usize; 5])> = Vec::new();
    let n = short.len();
    for a in 0..n {
        for b in a + 1..n {
            for c in b + 1..n {
                for d in c + 1..n {
                    for e in d + 1..n {
                        let idx = [a, b, c, d, e];
                        let key = (norm(&short[e]), idx.iter().map(|&i| norm(&short[i])).sum::<i64>());
                        if found.len() == count && key >= found[count - 1].0 {
                            continue;
                        }
                        let mut m = [[0i64; DIM]; DIM];
                        for (t, &i) in idx.iter().enumerate() {
                            m[2 * t] = short[i];
                            m[2 * t + 1] = rotate(short[i]);
                        }
                        if det(&m).abs() != target {
                            continue;
                        }
                        let basis: [Pair; DIGITS] = idx.map(|i| short[i].map(|x| x as i32));
                        if SideField::new(basis, weights).is_none() {
                            continue;
                        }
                        found.push((key, idx));
                        found.sort_unstable();
                        found.truncate(count);
                    }
                }
            }
        }
    }
    found.into_iter().map(|(_, idx)| idx.map(|i| short[i].map(|x| x as i32))).collect()
}

/// The codec: the reduced kernel and the side fields of its short bases.
pub struct Codec {
    pub weights: [(i64, i64); DIGITS],
    pub kernel: Kernel,
    pub fields: Vec<SideField>,
    orders: Vec<[usize; DIGITS]>,
}

impl Codec {
    pub fn new() -> Self {
        Self::with_weights(WEIGHTS)
    }

    pub fn with_weights(weights: [(i64, i64); DIGITS]) -> Self {
        let kernel = Kernel::reduced(&weights);
        let fields = side_bases(&kernel, &weights, 24, 8).into_iter().map(|b| SideField::new(b, &weights).unwrap()).collect::<Vec<_>>();
        assert!(!fields.is_empty(), "no short kernel basis over Z[w]");
        let orders = (0..DIGITS).map(|s| core::array::from_fn(|i| (s + i) % DIGITS)).collect();
        Codec { weights, kernel, fields, orders }
    }

    /// Shape one class (81 pairs) to zero syndrome. Returns the energy added.
    pub fn shape_class(&self, row: &mut [Pair; SITES]) -> i32 {
        let before = row.iter().map(score).sum::<i32>();
        let best = self
            .fields
            .iter()
            .filter_map(|f| f.schedule(row, &self.orders, 1))
            .min_by_key(|s| s.energy)
            .expect("no legal shape for a digit class");
        assert_eq!(syndrome(&best.row), [[0; DIGITS]; 2]);
        for (a, b) in row.iter().zip(&best.row) {
            assert_eq!(public_value_with(&self.weights, &a.map(i64::from)), public_value_with(&self.weights, &b.map(i64::from)));
        }
        *row = best.row;
        best.energy - before
    }

    /// The shaped digits of one ring element (`a`: 648 coefficients modulo a multiple of `M`),
    /// as `out[m][d]`.
    pub fn element(&self, a: &[u128], out: &mut [[i8; DIGITS]]) {
        assert_eq!(a.len(), N);
        assert_eq!(out.len(), N);
        let mut pairs = [[0i32; DIM]; HALF];
        for m in 0..HALF {
            let x = (a[m] % M as u128) as i64;
            let y = (a[m + HALF] % M as u128) as i64;
            pairs[m] = self.kernel.encode(x, y, CAP as i64).map(|v| v as i32);
        }
        for class in 0..4 {
            let mut row: [Pair; SITES] = core::array::from_fn(|i| pairs[4 * i + class]);
            self.shape_class(&mut row);
            for i in 0..SITES {
                pairs[4 * i + class] = row[i];
            }
        }
        for m in 0..HALF {
            for d in 0..DIGITS {
                out[m][d] = pairs[m][2 * d] as i8;
                out[m + HALF][d] = pairs[m][2 * d + 1] as i8;
            }
        }
    }
}

impl Default for Codec {
    fn default() -> Self {
        Self::new()
    }
}

/// Whether `digits` (`[e * N + m][d]`) encode `a` modulo `M` exactly, with every class syndrome 0.
pub fn check(a: &[u128], digits: &[[i8; DIGITS]]) -> bool {
    assert_eq!(a.len(), digits.len());
    for (poly, dig) in a.chunks_exact(N).zip(digits.chunks_exact(N)) {
        for m in 0..HALF {
            let r: [i64; DIM] = core::array::from_fn(|j| dig[m + HALF * (j % 2)][j / 2] as i64);
            if r.iter().any(|v| v.abs() > CAP as i64) {
                return false;
            }
            let (x, y) = public_value(&r);
            if x as u128 != poly[m] % M as u128 || y as u128 != poly[m + HALF] % M as u128 {
                return false;
            }
        }
        for class in 0..4 {
            let row: [Pair; SITES] = core::array::from_fn(|i| {
                let m = 4 * i + class;
                core::array::from_fn(|j| dig[m + HALF * (j % 2)][j / 2] as i32)
            });
            if syndrome(&row) != [[0; DIGITS]; 2] {
                return false;
            }
        }
    }
    true
}

/// Encode `elements` ring elements on `threads` threads.
pub fn encode_all(a: &[u128], elements: usize, threads: usize) -> Vec<[i8; DIGITS]> {
    assert_eq!(a.len(), elements * N);
    let codec = Codec::new();
    let mut out = vec![[0i8; DIGITS]; elements * N];
    let per = elements.div_ceil(threads.max(1));
    std::thread::scope(|s| {
        for (t, chunk) in out.chunks_mut(per * N).enumerate() {
            let codec = &codec;
            s.spawn(move || {
                for (i, el) in chunk.chunks_exact_mut(N).enumerate() {
                    let e = t * per + i;
                    codec.element(&a[e * N..(e + 1) * N], el);
                }
            });
        }
    });
    out
}

/// Ring elements of the public matrix.
pub const PUBLIC_ELEMENTS: usize = 4096;
/// The offline digit image of the public matrix (`encode_all`, then [`pack6`]); the build checks
/// it against the matrix (congruence, cap and zero syndromes) before using it.
const IMAGE: &[u8] = include_bytes!("pair-digits6.bin");

/// Shaped digits of `a` (`[e * N + m][d]`): the public image when it matches, else encoded here.
pub fn build_digits(a: &[u128], elements: usize) -> Vec<[i8; DIGITS]> {
    assert_eq!(a.len(), elements * N);
    if elements == PUBLIC_ELEMENTS && IMAGE.len() == (DIGITS * elements * N * 6).div_ceil(8) {
        let d = unpack6(IMAGE, elements);
        if check(a, &d) {
            return d;
        }
    }
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let d = encode_all(a, elements, threads);
    assert!(check(a, &d), "pair codec digits");
    d
}

/// The 6-bit image: digit `d` of coefficient `m` of element `e` at bit `6 ((d E + e) N + m)`.
pub fn pack6(digits: &[[i8; DIGITS]], elements: usize) -> Vec<u8> {
    let total = DIGITS * elements * N;
    let mut out = vec![0u8; (total * 6).div_ceil(8) + 1];
    for d in 0..DIGITS {
        for e in 0..elements {
            for m in 0..N {
                let index = (d * elements + e) * N + m;
                let v = digits[e * N + m][d];
                assert!((-32..=31).contains(&v), "6-bit image digit range");
                let bits = (v as u8 & 63) as u16;
                let (k, shift) = (index * 6 / 8, index * 6 % 8);
                let w = bits << shift;
                out[k] |= w as u8;
                out[k + 1] |= (w >> 8) as u8;
            }
        }
    }
    out.truncate((total * 6).div_ceil(8));
    out
}

pub fn unpack6(image: &[u8], elements: usize) -> Vec<[i8; DIGITS]> {
    let mut out = vec![[0i8; DIGITS]; elements * N];
    for d in 0..DIGITS {
        for e in 0..elements {
            for m in 0..N {
                let index = (d * elements + e) * N + m;
                let (k, shift) = (index * 6 / 8, index * 6 % 8);
                let w = (image[k] as u16 | (image.get(k + 1).copied().unwrap_or(0) as u16) << 8) >> shift;
                let v = (w & 63) as i8;
                out[e * N + m][d] = if v >= 32 { v - 64 } else { v };
            }
        }
    }
    out
}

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
    fn rotation_is_multiplication_by_w() {
        let mut s = 7u64;
        for _ in 0..100 {
            let r: [i64; DIM] = core::array::from_fn(|_| (xs(&mut s) % 41) as i64 - 20);
            let (x, y) = public_value(&r);
            let (p, q) = zw_mul((0, 1), (x, y));
            assert_eq!(public_value(&rotate(r)), (p.rem_euclid(M), q.rem_euclid(M)));
            let mut u = r;
            for _ in 0..6 {
                u = rotate(u);
            }
            assert_eq!(u, r);
        }
    }

    #[test]
    fn kernel_rows_vanish_and_span() {
        let k = Kernel::reduced(&WEIGHTS);
        for row in &k.rows {
            assert_eq!(public_value(row), (0, 0));
        }
        assert_eq!(det(&k.rows).abs(), (M as i128) * (M as i128));
    }

    #[test]
    fn encode_is_congruent_and_closest_on_small_shifts() {
        let k = Kernel::reduced(&WEIGHTS);
        let mut s = 99u64;
        for _ in 0..300 {
            let (x, y) = ((xs(&mut s) % M as u64) as i64, (xs(&mut s) % M as u64) as i64);
            let r = k.encode(x, y, CAP as i64);
            assert_eq!(public_value(&r), (x, y));
            // No kernel row (or small combination) shortens it.
            for a in 0..DIM {
                for sgn in [-1i64, 1] {
                    let t: [i64; DIM] = core::array::from_fn(|j| r[j] + sgn * k.rows[a][j]);
                    assert!(norm(&t) >= norm(&r));
                }
            }
        }
    }

    #[test]
    fn shaping_zeroes_syndromes_and_keeps_values() {
        let codec = Codec::new();
        let mut s = 5u64;
        let a: Vec<u128> = (0..N).map(|_| xs(&mut s) as u128).collect();
        let mut out = vec![[0i8; DIGITS]; N];
        codec.element(&a, &mut out);
        assert!(check(&a, &out));
        let img = pack6(&out, 1);
        assert_eq!(unpack6(&img, 1), out);
    }

    /// `cargo test --release pair_codec_quality -- --ignored --nocapture`: G, E[d^2] and the
    /// shaping energy factor of the weights (or of `CODEC_W4=u,v` etc. overrides are not read: the
    /// weight search is separate).
    #[test]
    #[ignore]
    fn pair_codec_quality() {
        let t = std::time::Instant::now();
        let codec = Codec::new();
        eprintln!("codec {:?}, {} fields, max basis scores {:?}", t.elapsed(), codec.fields.len(), codec.fields.iter().map(|f| f.max_score()).collect::<Vec<_>>());
        let k = &codec.kernel;
        let vol2 = (2.0 * k.log_volume() / DIM as f64).exp();
        let mut s = 0x1234u64;
        let classes: usize = std::env::var("CLASSES").ok().and_then(|v| v.parse().ok()).unwrap_or(200);
        let (mut e0, mut e1, mut sq, mut mx, mut mx1) = (0i64, 0i64, 0f64, 0i64, 0i32);
        let t = std::time::Instant::now();
        for _ in 0..classes {
            let mut row: [Pair; SITES] = core::array::from_fn(|_| {
                let (x, y) = ((xs(&mut s) % M as u64) as i64, (xs(&mut s) % M as u64) as i64);
                let r = k.encode(x, y, CAP as i64);
                e0 += norm(&r);
                sq += r.iter().map(|&v| (v * v) as f64).sum::<f64>();
                mx = mx.max(r.iter().map(|v| v.abs()).max().unwrap());
                r.map(|v| v as i32)
            });
            let add = codec.shape_class(&mut row);
            e1 += add as i64;
            mx1 = mx1.max(row.iter().flatten().map(|v| v.abs()).max().unwrap());
        }
        let n = (classes * SITES) as f64;
        eprintln!(
            "{} classes: G {:.4}, E[d^2] {:.2}, max|d| {} -> shaped {}, energy factor {:.4}, {:.1} ms/class",
            classes,
            e0 as f64 / n / DIM as f64 / vol2,
            sq / n / DIM as f64,
            mx,
            mx1,
            (e0 + e1) as f64 / e0 as f64,
            t.elapsed().as_secs_f64() * 1e3 / classes as f64
        );
    }

    fn g_of(k: &Kernel, samples: usize, seed: u64) -> (f64, f64, i64) {
        let vol2 = (2.0 * k.log_volume() / DIM as f64).exp();
        let mut s = seed;
        let (mut e, mut sq, mut mx) = (0i64, 0f64, 0i64);
        for _ in 0..samples {
            let (x, y) = ((xs(&mut s) % M as u64) as i64, (xs(&mut s) % M as u64) as i64);
            let r = k.encode(x, y, 63);
            e += norm(&r);
            sq += r.iter().map(|&v| (v * v) as f64).sum::<f64>();
            mx = mx.max(r.iter().map(|v| v.abs()).max().unwrap());
        }
        (e as f64 / samples as f64 / DIM as f64 / vol2, sq / samples as f64 / DIM as f64, mx)
    }

    /// `TRIALS=n SEED=s cargo test --release weight_search -- --ignored --nocapture`: random weight
    /// sets (digits 1..3 with u, v, u + v in i16, digit 4 free), ranked by G, the best shaped.
    #[test]
    #[ignore]
    fn weight_search() {
        let trials: usize = std::env::var("TRIALS").ok().and_then(|v| v.parse().ok()).unwrap_or(64);
        let mut s: u64 = std::env::var("SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(11) | 1;
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        let mut sets = vec![WEIGHTS];
        while sets.len() < trials {
            let mut w = [(1i64, 0i64); DIGITS];
            for d in 1..4 {
                loop {
                    let u = (xs(&mut s) % 65536) as i64 - 32768;
                    let v = (xs(&mut s) % 65536) as i64 - 32768;
                    if (-32768..32768).contains(&(u + v)) && u.abs() > 1000 && v.abs() > 1000 {
                        w[d] = (u, v);
                        break;
                    }
                }
            }
            w[4] = ((xs(&mut s) % M as u64) as i64 - M / 2, (xs(&mut s) % M as u64) as i64 - M / 2);
            sets.push(w);
        }
        let results = std::sync::Mutex::new(Vec::new());
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|sc| {
            for _ in 0..threads {
                sc.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= sets.len() {
                        break;
                    }
                    let k = Kernel::reduced(&sets[i]);
                    let (g, ed2, mx) = g_of(&k, 600, 0x5151 + i as u64);
                    results.lock().unwrap().push((g, ed2, mx, i));
                });
            }
        });
        let mut r = results.into_inner().unwrap();
        r.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for &(g, ed2, mx, i) in r.iter().take(12) {
            eprintln!("G {g:.4} E[d^2] {ed2:.1} max {mx} weights {:?}", sets[i]);
        }
        let base = r.iter().find(|x| x.3 == 0).unwrap();
        eprintln!("current WEIGHTS: G {:.4} E[d^2] {:.1}", base.0, base.1);
        // Refine the best: more samples, then the shaped energy per digit on random classes.
        let top: usize = std::env::var("TOP").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let classes: usize = std::env::var("CLASSES").ok().and_then(|v| v.parse().ok()).unwrap_or(64);
        let picks: Vec<usize> = r.iter().take(top).map(|x| x.3).collect();
        let fine = std::sync::Mutex::new(Vec::new());
        let next = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|sc| {
            for _ in 0..threads {
                sc.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if i >= picks.len() {
                        break;
                    }
                    let w = sets[picks[i]];
                    let codec = Codec::with_weights(w);
                    let (g, ed2, _) = g_of(&codec.kernel, 4000, 0x7777 + i as u64);
                    let mut s = 0x99u64 + i as u64;
                    let (mut sq, mut mx) = (0f64, 0i32);
                    for _ in 0..classes {
                        let mut row: [Pair; SITES] = core::array::from_fn(|_| {
                            let (x, y) = ((xs(&mut s) % M as u64) as i64, (xs(&mut s) % M as u64) as i64);
                            codec.kernel.encode(x, y, CAP as i64).map(|v| v as i32)
                        });
                        codec.shape_class(&mut row);
                        sq += row.iter().flatten().map(|&v| (v * v) as f64).sum::<f64>();
                        mx = mx.max(row.iter().flatten().map(|v| v.abs()).max().unwrap());
                    }
                    let shaped = sq / (classes * SITES * DIM) as f64;
                    fine.lock().unwrap().push((shaped, g, ed2, mx, codec.fields.len(), w));
                });
            }
        });
        let mut fine = fine.into_inner().unwrap();
        fine.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for (shaped, g, ed2, mx, nf, w) in fine {
            eprintln!("shaped E[d^2] {shaped:.2} (G {g:.4} E[d^2] {ed2:.2}, factor {:.3}) max {mx} fields {nf} weights {w:?}", shaped / ed2);
        }
    }
}
