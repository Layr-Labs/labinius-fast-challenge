//! Public coefficient encoding in the kernel of four fixed Phi_6 weights.
//! Every encoded digit vector is an integer translate by kernel rows.
//! Floating point guides the bounded search. The build checks exact reconstruction against every fresh public coefficient.
pub(crate) const DIGITS: usize = 4;
pub(crate) const DIM: usize = 2 * DIGITS;
pub(crate) const MAX_DIGIT_ABS: i8 = 42;
pub(crate) const M: i64 = 55 * (1 << 16);
pub(crate) struct Basis {
    pub(crate) nd: usize,
    pub(crate) scales: [i64; DIGITS],
    pub(crate) rows: [[i64; DIM]; DIM],
    pub(crate) dual: [[f64; 2]; DIM],
    pub(crate) mu: [[f64; DIM]; DIM],
    pub(crate) norms: [f64; DIM],
}
fn norm(a: i64, b: i64) -> i64 {
    a * a + a * b + b * b
}
pub(crate) fn cost(v: &[i64; DIM], t: &Basis) -> i64 {
    (0..t.nd)
        .map(|d| t.scales[d] * t.scales[d] * norm(v[2 * d], v[2 * d + 1]))
        .sum()
}
struct Search<'a> {
    b: &'a Basis,
    target: [i64; DIM],
    projection: [f64; DIM],
    k: [i64; DIM],
    best: [i64; DIM],
    bound: f64,
    nodes: usize,
    limit: usize,
}
impl Search<'_> {
    fn residual(&self) -> [i64; DIM] {
        let n = 2 * self.b.nd;
        let mut r = self.target;
        for i in 0..n {
            for j in 0..n {
                r[j] -= self.k[i] * self.b.rows[i][j];
            }
        }
        r
    }
    fn visit(&mut self, level: isize, partial: f64) {
        if self.nodes >= self.limit {
            return;
        }
        self.nodes += 1;
        if level < 0 {
            let r = self.residual();
            if r.iter().any(|v| v.abs() > MAX_DIGIT_ABS as i64) { return; }
            let d = (2 * cost(&r, self.b)) as f64;
            if d < self.bound {
                self.best = r;
                self.bound = d;
            }
            return;
        }
        let i = level as usize;
        let n = 2 * self.b.nd;
        let center = self.projection[i]
            - (i + 1..n)
                .map(|j| self.k[j] as f64 * self.b.mu[j][i])
                .sum::<f64>();
        let remain = self.bound - partial + 0.25;
        if remain < 0. {
            return;
        }
        let radius = (remain / self.b.norms[i]).sqrt();
        let lo = (center - radius).ceil() as i64;
        let hi = (center + radius).floor() as i64;
        if lo > hi {
            return;
        }
        let z = center.round() as i64;
        let dir = if center - z as f64 >= 0. { 1 } else { -1 };
        let mut visited = 0;
        let count = hi - lo + 1;
        for step in 0..2 * count + 2 {
            let off = if step == 0 {
                0
            } else {
                ((step + 1) / 2) * if step % 2 == 1 { dir } else { -dir }
            };
            let k = z + off;
            if k < lo || k > hi {
                continue;
            }
            visited += 1;
            let delta = center - k as f64;
            let d = partial + delta * delta * self.b.norms[i];
            if d <= self.bound + 0.25 {
                self.k[i] = k;
                self.visit(level - 1, d);
            }
            if visited == count || self.nodes >= self.limit {
                break;
            }
        }
    }
}
pub(crate) fn encode(a: i64, b: i64, t: &Basis, limit: usize) -> ([i64; DIM], usize) {
    let n = 2 * t.nd;
    let mut target = [0i64; DIM];
    target[0] = a;
    target[1] = b;
    let projection = std::array::from_fn(|i| a as f64 * t.dual[i][0] + b as f64 * t.dual[i][1]);
    let mut s = Search {
        b: t,
        target,
        projection,
        k: [0; DIM],
        best: target,
        bound: 0.,
        nodes: 0,
        limit,
    };
    for i in (0..n).rev() {
        let center = s.projection[i] - (i + 1..n).map(|j| s.k[j] as f64 * s.b.mu[j][i]).sum::<f64>();
        s.k[i] = center.round() as i64;
    }
    s.best = s.residual();
    s.bound = if s.best.iter().any(|v| v.abs()>MAX_DIGIT_ABS as i64) {
        s.limit = limit.max(32768);
        (2*DIGITS*3*(MAX_DIGIT_ABS as usize).pow(2)+1) as f64
    }else {(2 * cost(&s.best, t)) as f64};
    s.visit(n as isize - 1, 0.);
    (s.best, s.nodes)
}