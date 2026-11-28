//! Bounded short moves in the existing public five-digit kernel.
use super::*;

pub(super) const CLASSES: usize = 4;
const TRITS: usize = 243;
const H: usize = N / 2;
const INF: i32 = 1 << 28;

#[derive(Clone, Copy)]
struct Move {
    v: [i16; 10],
    polar: [i16; 10],
    norm: i32,
    code: [usize; 2],
}

type Difference = [[u8; TRITS]; TRITS];
fn norm(v: &[i16; 10]) -> i32 {
    v.chunks_exact(2)
        .map(|x| {
            let (a, b) = (i32::from(x[0]), i32::from(x[1]));
            a * a + a * b + b * b
        })
        .sum()
}
fn code(v: &[i16; 10], sign: i16) -> usize {
    v.chunks_exact(2).rev().fold(0, |r, x| {
        3 * r + (sign * (x[0] - x[1])).rem_euclid(3) as usize
    })
}
fn catalog() -> &'static (Difference, Vec<Move>) {
    static CATALOG: std::sync::OnceLock<(Difference, Vec<Move>)> = std::sync::OnceLock::new();
    CATALOG.get_or_init(|| {
        let difference = core::array::from_fn(|a| {
            core::array::from_fn(|b| {
                let (mut a, mut b, mut w) = (a as i32, b as i32, 1);
                let mut v = 0;
                for _ in 0..DIGITS {
                    v += (a % 3 - b % 3).rem_euclid(3) * w;
                    a /= 3;
                    b /= 3;
                    w *= 3;
                }
                v as u8
            })
        });
        let mut moves = Vec::new();
        for mut k in 1..59049 {
            let mut v = [0i16; 10];
            for row in lattice::kernel_rows() {
                let s = [0, 1, -1][k % 3];
                k /= 3;
                for (x, y) in v.iter_mut().zip(row) {
                    *x += s * (*y as i16);
                }
            }
            let n = norm(&v);
            let c = code(&v, 1);
            if n > 1200 || c == 0 {
                continue;
            }
            let mut polar = v;
            let (mut x, mut y) = (0i64, 0i64);
            for (d, &(u, w)) in lattice::WEIGHTS.iter().enumerate() {
                let (a, b) = (v[2 * d], v[2 * d + 1]);
                polar[2 * d] = 2 * a + b;
                polar[2 * d + 1] = a + 2 * b;
                let (a, b) = (i64::from(a), i64::from(b));
                x += i64::from(u) * a - i64::from(w) * b;
                y += i64::from(w) * a + i64::from(u + w) * b;
            }
            assert_eq!((x.rem_euclid(lattice::M), y.rem_euclid(lattice::M)), (0, 0));
            assert!(
                i32::from(lattice::MAX_DIGIT_ABS)
                    * polar[..8].iter().map(|x| i32::from(x.abs())).sum::<i32>()
                    < 32768
            );
            moves.push(Move {
                v,
                polar,
                norm: n,
                code: [c, code(&v, -1)],
            });
        }
        moves.sort_unstable_by_key(|m| (m.norm, m.v));
        moves.dedup_by_key(|m| m.v);
        (difference, moves)
    })
}

#[derive(Clone, Copy)]
struct Pick {
    cost: i32,
    at: usize,
    id: usize,
}
const EMPTY: Pick = Pick {
    cost: INF,
    at: usize::MAX,
    id: 0,
};

fn add(p: &mut [Pick; 2], v: Pick) {
    if v.at == p[0].at {
        if v.cost < p[0].cost {
            p[0] = v;
        }
    } else if v.at != p[1].at || v.cost < p[1].cost {
        if v.cost < p[0].cost {
            *p = [v, p[0]];
        } else if v.cost < p[1].cost {
            p[1] = v;
        }
    }
}

fn pair(row: &[i16], j: usize) -> [i16; 10] {
    core::array::from_fn(|i| row[(i / 2) * N + (i % 2) * H + j])
}

/// Two-coordinate moves suffice for the full key. A failed class retains its
/// original valid digits and disables the ternary cold route for that matrix.
pub(super) fn shape(row: &mut [i16]) -> bool {
    let (dif, moves) = catalog();
    let mut shaped = true;
    for c in 0..CLASSES {
        let mut options = [[EMPTY; 2]; TRITS];
        let mut total = [0i16; 10];
        for j in (c..H).step_by(CLASSES) {
            let x = pair(row, j);
            let neg = (j / CLASSES) & 1;
            let s = if neg == 0 { 1 } else { -1 };
            for (t, x) in total.iter_mut().zip(x) {
                *t += s * x;
            }
            let z = unsafe { vld1q_s16(x.as_ptr()) };
            for (id, m) in moves.iter().enumerate() {
                let best = &mut options[m.code[neg]];
                let last = i32::from(m.polar[8]) * i32::from(x[8])
                    + i32::from(m.polar[9]) * i32::from(x[9]);
                let dot = unsafe { vaddvq_s16(vmulq_s16(z, vld1q_s16(m.polar.as_ptr()))) };
                let cost = m.norm + i32::from(dot) + last;
                if cost < best[1].cost
                    && (0..10).all(|i| (x[i] + m.v[i]).abs() <= lattice::MAX_DIGIT_ABS as i16)
                {
                    add(best, Pick { cost, at: j, id });
                }
            }
        }
        let target = code(&total, -1);
        if target == 0 {
            continue;
        }
        let mut win = [options[target][0], EMPTY];
        let mut cost = win[0].cost;
        for a in 1..TRITS {
            let (x, y) = (options[a], options[dif[target][a] as usize]);
            if x[0].cost + y[0].cost >= cost {
                continue;
            }
            for u in x {
                for v in y {
                    if u.at != v.at && u.cost + v.cost < cost {
                        cost = u.cost + v.cost;
                        win = [u, v];
                    }
                }
            }
        }
        if cost == INF {
            shaped = false;
            continue;
        }
        for x in win {
            if x.at == usize::MAX {
                continue;
            }
            for (i, a) in moves[x.id].v.into_iter().enumerate() {
                row[(i / 2) * N + (i % 2) * H + x.at] += a;
            }
        }
        total.fill(0);
        for j in (c..H).step_by(CLASSES) {
            let s = if (j / CLASSES) & 1 == 0 { 1 } else { -1 };
            for (t, v) in total.iter_mut().zip(pair(row, j)) {
                *t += s * v;
            }
        }
        assert_eq!(code(&total, 1), 0);
    }
    shaped
}
