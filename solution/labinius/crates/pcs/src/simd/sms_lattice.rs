//! Public coefficient encoding in the kernel of five fixed Phi_6 weights.
//! The integer basis is unimodularly derived from the two modular constraints.
//! Floating point guides a bounded closest-vector search; every returned vector
//! is an exact integer translate by kernel rows. The full public key is checked
//! against the unchanged reconstruction-margin floor when it is built.
pub(super) const MAX_DIGIT_ABS: i8 = 32;
pub(super) const M: i64 = 55 * (1 << 16);
struct Basis {
    nd: usize,
    scales: [i64; 5],
    rows: [[i64; 10]; 10],
    dual: [[f64; 2]; 10],
    mu: [[f64; 10]; 10],
    norms: [f64; 10],
}
const BASIS: Basis = Basis {
    nd: 5,
    scales: [1000, 1000, 1000, 1000, 1000],
    rows: [[3, 4, 3, -3, -5, 5, 12, -13, 7, 4], [4, -7, -3, 0, 5, 0, -13, 1, 4, -11], [5, 2, -7, -8, -1, 3, -9, 5, 7, 4], [-2, 7, 8, -15, -3, 2, -5, -4, -4, 11], [-2, -15, -1, -8, 4, -4, 5, -2, 0, 0], [-17, 2, -9, 1, 0, -4, 3, -5, 0, 0], [-1, 1, 8, 2, -8, 14, -15, 6, 7, 4], [2, 16, 11, 0, 2, 12, -14, 17, 11, -7], [-2, 5, -7, 2, -8, 30, -6, 3, -22, 7], [-5, 3, -2, -5, -30, 22, -3, -3, -7, -15]],
    dual: [[0.01557632398753894, 0.017133956386292833], [0.012461059190031152, -0.009345794392523364], [0.012262344544803978, 0.013732278591184264], [-0.010134808425043036, 0.007194940332282461], [-0.02454410614119437, -0.04116581932560283], [-0.03852502167334086, 0.005281595304523948], [-0.02153963017177729, -0.02041718498304894], [-0.012863159862880384, 0.015108050240337099], [-2.0807439630697796e-6, -2.4968927556821743e-6], [1.9420276988640593e-6, -1.1097301136353033e-6]],
    mu: [[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [-0.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.17445482866043618, 0.3925233644859813, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [0.38161993769470404, 0.021806853582554454, 0.49999999999999994, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [-0.1884735202492213, 0.07165109034267926, -0.04413186855695034, -0.03178732375297373, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], [-0.14797507788161993, -0.15264797507788172, -0.04590642709320544, 0.02823820668046338, 0.5, 0.0, 0.0, 0.0, 0.0, 0.0], [0.10280373831775697, 0.3613707165109033, 0.22379745856139868, 0.29578554435912824, -0.44997273956199063, -0.13207159002205318, 0.0, 0.0, 0.0, 0.0], [-0.031152647975077854, 0.2118380062305295, 0.3778697561069958, -0.04411736262886098, -1.1259326772644556, -0.5160085345730172, 0.5, 0.0, 0.0, 0.0], [-0.31308411214953263, 0.021806853582554703, 0.14270932054232835, 0.41494690830319325, -0.4401885280405798, -0.009390344768418395, 0.23128107712849463, -0.08220066463912903, 0.0, 0.0], [-0.1401869158878506, 0.32398753894081, -0.23985552095623103, 0.350182774693925, -0.22713702259660382, 0.4354933556563706, 0.05399004008490047, -0.2723814094480592, 0.5, 0.0]],
    norms: [642000000.0, 481500000.0, 644274143.3021806, 483205607.47663546, 706979691.7006751, 530234768.77550626, 697397687.8103833, 523048265.8577876, 2038647066.1275494, 1528985299.595662],
};
pub(super) const WEIGHTS: [(i32, i32); 5] = [(1, 0), (1185, 2863), (-10729, 5760), (515, -2208), (969888, -1002439)];
fn norm(a: i64, b: i64) -> i64 {
    a * a + a * b + b * b
}
fn cost(v: &[i64; 10], t: &Basis) -> i64 {
    (0..t.nd)
        .map(|d| t.scales[d] * t.scales[d] * norm(v[2 * d], v[2 * d + 1]))
        .sum()
}
struct Search<'a> {
    b: &'a Basis,
    target: [i64; 10],
    projection: [f64; 10],
    k: [i64; 10],
    best: [i64; 10],
    bound: f64,
    nodes: usize,
    limit: usize,
}
impl Search<'_> {
    fn residual(&self) -> [i64; 10] {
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
fn encode(a: i64, b: i64, t: &Basis, limit: usize) -> ([i64; 10], usize) {
    let n = 2 * t.nd;
    let mut target = [0i64; 10];
    target[0] = a;
    target[1] = b;
    let projection = std::array::from_fn(|i| a as f64 * t.dual[i][0] + b as f64 * t.dual[i][1]);
    let mut s = Search {
        b: t,
        target,
        projection,
        k: [0; 10],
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
    s.bound = (2 * cost(&s.best, t)) as f64;
    s.visit(n as isize - 1, 0.);
    (s.best, s.nodes)
}

pub(super) fn digits_pair(x: u128, y: u128) -> ([i8; 5], [i8; 5]) {
    let center = |v: u128| {
        let r = (v % M as u128) as i64;
        if r >= M / 2 {
            r - M
        } else {
            r
        }
    };
    let (r, _) = encode(center(x), center(y), &BASIS, 512);
    assert!(r.iter().all(|v| v.abs() <= MAX_DIGIT_ABS as i64));
    (
        std::array::from_fn(|d| r[2 * d] as i8),
        std::array::from_fn(|d| r[2 * d + 1] as i8),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basis_is_the_full_modular_kernel() {
        for row in BASIS.rows {
            let (mut x, mut y) = (0i64, 0i64);
            for d in 0..5 {
                let (u, v) = WEIGHTS[d];
                x += u as i64 * row[2 * d] - v as i64 * row[2 * d + 1];
                y += v as i64 * row[2 * d] + (u + v) as i64 * row[2 * d + 1];
            }
            assert_eq!((x.rem_euclid(M), y.rem_euclid(M)), (0, 0));
        }
        let mut a = BASIS.rows.map(|row| row.map(i128::from));
        let (mut previous, mut sign) = (1i128, 1i128);
        for k in 0..9 {
            let pivot = (k..10).find(|&i| a[i][k] != 0).unwrap();
            if pivot != k {
                a.swap(k, pivot);
                sign = -sign;
            }
            let p = a[k][k];
            for i in k + 1..10 {
                for j in k + 1..10 {
                    let numerator = a[i][j] * p - a[i][k] * a[k][j];
                    assert_eq!(numerator % previous, 0);
                    a[i][j] = numerator / previous;
                }
            }
            for i in k + 1..10 {
                a[i][k] = 0;
            }
            previous = p;
        }
        assert_eq!((sign * a[9][9]).abs(), M as i128 * M as i128);
    }

    #[test]
    fn gram_schmidt_tables_match_the_integer_basis() {
        let dot = |a: &[f64; 10], b: &[f64; 10]| {
            (0..5)
                .map(|d| {
                    let w = (BASIS.scales[d] * BASIS.scales[d]) as f64;
                    let (a0, b0) = (a[2 * d], a[2 * d + 1]);
                    let (a1, b1) = (b[2 * d], b[2 * d + 1]);
                    w * (2.0 * a0 * a1 + a0 * b1 + b0 * a1 + 2.0 * b0 * b1)
                })
                .sum::<f64>()
        };
        let mut ortho = [[0.0f64; 10]; 10];
        for i in 0..10 {
            let mut v = BASIS.rows[i].map(|x| x as f64);
            for j in 0..i {
                let mu = dot(&v, &ortho[j]) / BASIS.norms[j];
                assert!((mu - BASIS.mu[i][j]).abs() < 1e-9);
                for k in 0..10 {
                    v[k] -= mu * ortho[j][k];
                }
            }
            assert!((dot(&v, &v) - BASIS.norms[i]).abs() / BASIS.norms[i] < 1e-9);
            ortho[i] = v;
        }
    }
}
