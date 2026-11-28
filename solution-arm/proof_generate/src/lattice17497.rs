//! Public coefficient encoding in the kernel of five fixed Phi_6 weights.
//! Every encoded digit vector is an integer translate by kernel rows.
//! Floating point guides the bounded search. Matrix construction checks the
//! statistical reconstruction margin for the complete public key.
pub(crate) const DIGITS: usize = 4;
pub(crate) const DIM: usize = 2 * DIGITS;
pub(crate) const MAX_DIGIT_ABS: i8 = 42;
pub(crate) const M: i64 = 1 << 21;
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
        let center = s.projection[i] - (i + 1..n).map(|j| s.k[j] as f64 * t.mu[j][i]).sum::<f64>();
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


// Fixed R17 seed 1583. Exact coefficient checks are performed by matrix().
pub const WEIGHTS: [(i32,i32); DIGITS] = [(1, 0), (838644, 624945), (221745, -15008), (-635238, -768223)];
const FIXED: Basis = Basis {
    nd: DIGITS, scales: [1; DIGITS],
    rows: [[38, -23, 13, 1, 23, -16, -5, -2], [-23, -15, 1, -14, -16, -7, -2, 7], [27, 6, -10, 9, 12, -22, 21, 8], [-33, 27, 1, -10, 10, 12, -29, 21], [-4, 3, -37, 10, -1, 19, -14, -15], [6, -6, -5, -41, 10, -15, 0, 5], [21, -24, -15, 15, -13, 42, -3, -1], [6, -14, 0, -23, -25, 18, -35, 22]],
    dual: [[0.01524741081703107, -0.0023014959723820483], [-0.013233601841196778, -0.02186421173762946], [0.007819752830501995, 0.006661250291158044], [-0.0036684985012093996, 0.0059855035798972965], [0.002714421124678323, -0.0038859750897852464], [0.006990914202832548, 0.006209878226094599], [0.003458261489868163, -0.00910520553588867], [0.014445781707763675, 0.010681152343749998]],
    mu: [[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [-0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.42635212888377444, -0.38204833141542005, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [-0.49971231300345226, -0.23532796317606444, -0.5, 0.0, 0.0, 0.0, 0.0, 0.0], [-0.2827963176064442, -0.37802071346375143, -0.47081361167113756, -0.08192732323688248, 0.0, 0.0, 0.0, 0.0], [0.0017261219792865361, 0.476409666283084, 0.32603868659209306, 0.4882227267104213, 0.5, 0.0, 0.0, 0.0], [0.11565017261219793, -0.30955120828538546, -0.4609034648086048, -0.46525031047570864, 0.39226304059018224, -0.17781442432001315, 0.0, 0.0], [-0.17405063291139242, 0.494246260069045, -0.38151399954752097, 0.3064713799535411, 0.32949233853510107, 0.30335582843017567, 0.4999999999999999, 0.0]],
    norms: [3476.0, 2607.0, 3097.626006904488, 2323.2195051783656, 2819.2414726448883, 2114.431104483666, 2318.135273578896, 1738.6014551841722],
};
pub(super) fn encode_fixed(x: i64,y: i64, limit: usize) -> [i64;DIM] {
    encode(x,y,&FIXED,limit).0
}
