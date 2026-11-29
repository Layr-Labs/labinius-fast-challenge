#[path = "sms_lattice4_encode.rs"]
mod encoder;

#[path = "sms_key_shape_saved.rs"]
mod zero_key;

use encoder::{Basis, DIM, encode};
pub(super) use encoder::{DIGITS, MAX_DIGIT_ABS, M};
use zero_key::SideField;

const N: usize = 648;
const HALF: usize = N / 2;
const SEARCH: usize = 512;

pub(crate) const WEIGHTS: [(i64, i64); DIGITS] = [
    (1, 0),
    (-1766704, -753020),
    (-1383737, -1564966),
    (140133, 1287057),
];

const SEED_914_ROWS: [[i64; DIM]; DIM] = [
    [-11, -28, -21, -12, 10, 7, -7, 2],
    [-28, 39, -12, 33, 7, -17, 2, 5],
    [-5, 4, -13, 36, -25, -7, 27, -7],
    [-12, -23, 2, 1, -22, 32, 13, -25],
    [1, -15, -13, 11, 36, 2, 33, -14],
    [15, -14, -11, -2, -2, 38, 14, 19],
    [-17, 16, 27, -39, 7, 22, 28, -4],
    [29, 7, -14, 12, -48, 32, -3, -18],
];

fn metric(a: &[f64; DIM], b: &[f64; DIM]) -> f64 {
    (0..DIGITS)
        .map(|d| {
            let j = 2 * d;
            a[j] * (2.0 * b[j] + b[j + 1]) + a[j + 1] * (b[j] + 2.0 * b[j + 1])
        })
        .sum()
}

fn seed_914_basis() -> Basis {
    let mut mu = [[0.; DIM]; DIM];
    let mut ortho = [[0.; DIM]; DIM];
    let mut norms = [0.; DIM];
    for (i, row) in SEED_914_ROWS.iter().enumerate() {
        let mut v = row.map(|x| x as f64);
        for j in 0..i {
            let x = metric(&v, &ortho[j]) / norms[j];
            mu[i][j] = x;
            for (y, &b) in v.iter_mut().zip(&ortho[j]) {
                *y -= x * b;
            }
        }
        norms[i] = metric(&v, &v);
        ortho[i] = v;
    }
    let dual = std::array::from_fn(|i| {
        [
            (2.0 * ortho[i][0] + ortho[i][1]) / norms[i],
            (ortho[i][0] + 2.0 * ortho[i][1]) / norms[i],
        ]
    });
    Basis {
        nd: DIGITS,
        scales: [1; DIGITS],
        rows: SEED_914_ROWS,
        dual,
        mu,
        norms,
    }
}

pub(crate) struct Encoder {
    original: Basis,
    side: SideField,
}

impl Encoder {
    pub(crate) fn new() -> Self {
        Self {
            original: seed_914_basis(),
            side: SideField::new(),
        }
    }

    /// Encode a fresh public element and check the finished signed digits against it.
    /// Output is [digit][coefficient], with no transform or scaling.
    pub(crate) fn element_digits(&self, coefficients: &[u128], digits: &mut [i16], shape: bool) {
        assert_eq!(coefficients.len(), N);
        assert_eq!(digits.len(), DIGITS * N);
        let center = |x| {
            let x = (x % M as u128) as i64;
            if x >= M / 2 { x - M } else { x }
        };
        for j in 0..HALF {
            let (a, b) = (center(coefficients[j]), center(coefficients[j + HALF]));
            let (v, _) = encode(a, b, &self.original, SEARCH);
            for d in 0..DIGITS {
                digits[d * N + j] = v[2 * d] as i16;
                digits[d * N + j + HALF] = v[2 * d + 1] as i16;
            }
        }
        if shape {
            self.side.shape_element(digits, true);
        }
        for j in 0..HALF {
            let (mut a, mut b) = (0, 0);
            for (d, (u, v)) in WEIGHTS.into_iter().enumerate() {
                let l = digits[d * N + j] as i64;
                let h = digits[d * N + j + HALF] as i64;
                a += u * l - v * h;
                b += v * l + (u + v) * h;
            }
            assert_eq!(a.rem_euclid(M) as u128, coefficients[j] % M as u128);
            assert_eq!(b.rem_euclid(M) as u128, coefficients[j + HALF] % M as u128);
        }
    }
}
