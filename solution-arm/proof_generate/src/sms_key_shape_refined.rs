const R: i32 = 487;
const HALF: usize = 324;
const N: usize = 2 * HALF;
const ROWS: usize = 4;
const CAP: i32 = 42;
const M: i64 = 55 * 65536;
const WEIGHTS: [(i64, i64); ROWS] = [
    (1, 0),
    (-1766704, -753020),
    (-1383737, -1564966),
    (140133, 1287057),
];
type Pair = [i32; 2 * ROWS];
type Side = [i32; 2];

// The eight short kernel bases of the fixed refined key.
const BASIS: [[Pair; ROWS]; 8] = [
    [
        [-17, 16, 27, -39, 7, 22, 28, -4],
        [-15, 14, 11, 2, 2, -38, -14, -19],
        [-39, 11, -33, 21, 17, -10, -5, 7],
        [-35, 12, 3, -2, 10, 22, -12, -13],
    ],
    [
        [-32, 30, 38, -37, 9, -16, 14, -23],
        [-15, 14, 11, 2, 2, -38, -14, -19],
        [-39, 11, -33, 21, 17, -10, -5, 7],
        [-35, 12, 3, -2, 10, 22, -12, -13],
    ],
    [
        [-17, 16, 27, -39, 7, 22, 28, -4],
        [-15, 14, 11, 2, 2, -38, -14, -19],
        [-5, 4, -13, 36, -25, -7, 27, -7],
        [-35, 12, 3, -2, 10, 22, -12, -13],
    ],
    [
        [-18, 8, -33, -14, -22, -9, 11, -19],
        [-15, 14, 11, 2, 2, -38, -14, -19],
        [-39, 11, -33, 21, 17, -10, -5, 7],
        [-35, 12, 3, -2, 10, 22, -12, -13],
    ],
    [
        [-21, 15, -9, -16, 14, -10, 35, 16],
        [-15, 14, 11, 2, 2, -38, -14, -19],
        [-39, 11, -33, 21, 17, -10, -5, 7],
        [-35, 12, 3, -2, 10, 22, -12, -13],
    ],
    [
        [-17, 16, 27, -39, 7, 22, 28, -4],
        [-15, 14, 11, 2, 2, -38, -14, -19],
        [-5, 4, -13, 36, -25, -7, 27, -7],
        [-39, 11, -33, 21, 17, -10, -5, 7],
    ],
    [
        [-32, 30, 38, -37, 9, -16, 14, -23],
        [-15, 14, 11, 2, 2, -38, -14, -19],
        [-5, 4, -13, 36, -25, -7, 27, -7],
        [-35, 12, 3, -2, 10, 22, -12, -13],
    ],
    [
        [-18, 8, -33, -14, -22, -9, 11, -19],
        [-15, 14, 11, 2, 2, -38, -14, -19],
        [-5, 4, -13, 36, -25, -7, 27, -7],
        [-35, 12, 3, -2, 10, 22, -12, -13],
    ],
];

fn reduce(x: i32) -> i32 {
    x.rem_euclid(R)
}

fn public_value(v: Pair) -> [i64; 2] {
    let [a, b] = WEIGHTS
        .into_iter()
        .zip(v.chunks_exact(2))
        .fold([0, 0], |[a, b], ((u, w), c)| {
            let l = c[0] as i64;
            let h = c[1] as i64;
            [a + u * l - w * h, b + w * l + (u + w) * h]
        });
    [a.rem_euclid(M), b.rem_euclid(M)]
}

fn rotate(v: Pair) -> Pair {
    std::array::from_fn(|j| {
        if j % 2 == 0 {
            -v[j + 1]
        } else {
            v[j - 1] + v[j]
        }
    })
}

fn add(v: Pair, w: Pair) -> Pair {
    std::array::from_fn(|j| v[j] + w[j])
}

fn inverse(columns: [Pair; ROWS], root: i32, inv: &[i32; R as usize]) -> [[i32; ROWS]; ROWS] {
    let mut a: [[i32; 2 * ROWS]; ROWS] = std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            if j < ROWS {
                reduce(columns[j][2 * i] + root * columns[j][2 * i + 1])
            } else {
                i32::from(j == ROWS + i)
            }
        })
    });
    for i in 0..ROWS {
        let k = (i..ROWS).find(|&k| a[k][i] != 0).unwrap();
        a.swap(i, k);
        let f = inv[a[i][i] as usize];
        a[i].iter_mut().for_each(|x| *x = reduce(f * *x));
        for k in 0..ROWS {
            if k == i {
                continue;
            }
            let f = a[k][i];
            for j in 0..2 * ROWS {
                a[k][j] = reduce(a[k][j] - f * a[i][j]);
            }
        }
    }
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][j + ROWS]))
}

#[derive(Clone, Copy)]
struct Move {
    position: usize,
    rotation: usize,
    v: Side,
}

pub(crate) struct SideField {
    root: [i32; 2],
    directions: [[Pair; 6]; ROWS],
    inv_basis: [[[i32; ROWS]; ROWS]; 2],
    locator: [Move; R as usize],
    squares: [i32; R as usize],
    inv: [i32; R as usize],
}

impl SideField {
    fn new(basis: [Pair; ROWS]) -> Self {
        let mut p = [1; R as usize - 1];
        for i in 1..p.len() {
            p[i] = reduce(-2 * p[i - 1]);
        }
        let root = [p[81], p[405]];
        assert_eq!(root, [233, 255]);
        let mut locator = [Move {
            position: 0,
            rotation: 0,
            v: [0, 0],
        }; R as usize];
        let mut squares = [-1; R as usize];
        let mut inv = [0; R as usize];
        let mut seen = [false; R as usize];
        for i in 0..p.len() {
            let x = p[i] as usize;
            assert!(!seen[x]);
            seen[x] = true;
            let y = p[(p.len() - i) % p.len()];
            inv[x] = y;
            locator[x] = Move {
                position: i % 81,
                rotation: i / 81,
                v: [x as i32, y],
            };
            squares[reduce(x as i32 * x as i32) as usize] = x as i32;
        }
        squares[0] = 0;
        let directions = basis.map(|mut v| {
            std::array::from_fn(|_| {
                assert_eq!(public_value(v), [0, 0]);
                let out = v;
                v = rotate(v);
                out
            })
        });
        let inv_basis = root.map(|r| inverse(basis, r, &inv));
        Self {
            root,
            directions,
            inv_basis,
            locator,
            squares,
            inv,
        }
    }

    fn syndrome(&self, values: &[Pair; 81]) -> [[i32; ROWS]; 2] {
        [R - 2, self.inv[(R - 2) as usize]]
            .into_iter()
            .zip(self.root)
            .map(|(r, y)| {
                values.iter().rev().fold([0; ROWS], |s, c| {
                    std::array::from_fn(|d| reduce(r * s[d] + c[2 * d] + y * c[2 * d + 1]))
                })
            })
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    }

    fn targets(&self, syndrome: [[i32; ROWS]; 2]) -> [Side; ROWS] {
        std::array::from_fn(|k| {
            std::array::from_fn(|s| {
                reduce(
                    -self.inv_basis[s][k]
                        .iter()
                        .zip(syndrome[s])
                        .map(|(x, y)| x * y)
                        .sum::<i32>(),
                )
            })
        })
    }

    // For two nonopposing impulses, xy = s/t and x+y = s.
    fn close_pair(&self, [s, t]: Side) -> Option<[usize; 2]> {
        if s == 0 || t == 0 {
            return None;
        }
        let d = reduce(s * s - 4 * s * self.inv[t as usize]);
        let root = self.squares[d as usize];
        if root < 0 {
            return None;
        }
        let x = ((s + root) * ((R + 1) / 2)) % R;
        let y = reduce(s - x);
        if self.locator[x as usize].position == self.locator[y as usize].position {
            return None;
        }
        Some([x as usize, y as usize])
    }

    fn choose(
        &self,
        target: Side,
        candidates: &[(i32, usize)],
        max_changes: usize,
    ) -> Option<(i32, [usize; 5])> {
        let mut costs = [i32::MAX / 8; R as usize];
        for &(c, x) in candidates {
            costs[x] = c;
        }
        let pos = |x: usize| self.locator[x].position;
        let remainder = |[s, t]: Side, x: usize| {
            let [a, b] = self.locator[x].v;
            [reduce(s - a), reduce(t - b)]
        };
        let mut result = None;
        let mut best = 10_000_000;
        let mut consider = |c, choice| {
            if c < best {
                best = c;
                result = Some((c, choice));
            }
        };
        if target == [0, 0] {
            consider(0, [0; 5]);
        }
        if target[0] != 0 && self.inv[target[0] as usize] == target[1] {
            let x = target[0] as usize;
            consider(costs[x], [x, 0, 0, 0, 0]);
        }
        if let Some([x, y]) = self.close_pair(target) {
            consider(costs[x] + costs[y], [x, y, 0, 0, 0]);
        }
        for &(c, x) in candidates {
            if let Some([y, z]) = self.close_pair(remainder(target, x)) {
                if pos(x) != pos(y) && pos(x) != pos(z) {
                    consider(c + costs[y] + costs[z], [x, y, z, 0, 0]);
                }
            }
        }
        if max_changes >= 4 {
            // Enumerate the cheapest two (or three) movements of each solution.
            // The final decoded pair cannot have a lower cost than this prefix.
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
                        if costs[z].min(costs[w]) < d
                            || pos(z) == pos(x)
                            || pos(w) == pos(x)
                            || pos(z) == pos(y)
                            || pos(w) == pos(y)
                        {
                            continue;
                        }
                        let cost = c + d + costs[z] + costs[w];
                        if cost < best {
                            best = cost;
                            result = Some((cost, [x, y, z, w, 0]));
                        }
                    }
                }
            }
            if max_changes == 6 || (result.is_none() && max_changes == 5) {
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
                                if costs[w].min(costs[v]) < e
                                    || [x, y, z]
                                        .into_iter()
                                        .any(|h| pos(h) == pos(w) || pos(h) == pos(v))
                                {
                                    continue;
                                }
                                let cost = c + d + e + costs[w] + costs[v];
                                if cost < best {
                                    best = cost;
                                    result = Some((cost, [x, y, z, w, v]));
                                }
                            }
                        }
                    }
                }
            }
        }
        result
    }


}

fn coefficient_pair(row: &[i16], j: usize) -> Pair {
    std::array::from_fn(|d| row[d / 2 * N + j + d % 2 * HALF] as i32)
}

const DIGIT_COST: RowCost = [20, 20, 21, 22];

pub(crate) struct Refined {
    fields: [SideField; 8],
}

impl Refined {
    pub(crate) fn new() -> Self {
        Self { fields: BASIS.map(SideField::new) }
    }

    /// Shape one natural-order digit row, with the fixed refined schedule.
    pub(crate) fn shape_element(&self, row: &mut [i16]) {
        assert_eq!(row.len(), ROWS * N);
        let orders = [[0, 1, 2, 3], [1, 2, 3, 0], [2, 3, 0, 1], [3, 0, 1, 2]];
        for j in 0..4 {
            let original = std::array::from_fn(|i| coefficient_pair(row, 4 * i + j));
            let result = self.fields.iter()
                .filter_map(|field| field.schedule(original, &orders, 1, DIGIT_COST))
                .min_by_key(|result| result.energy)
                .expect("no legal shape");
            assert_eq!(self.fields[0].syndrome(&result.row), [[0; ROWS]; 2]);
            for (i, (a, b)) in original.into_iter().zip(result.row).enumerate() {
                assert_eq!(public_value(a), public_value(b));
                assert!(b.iter().all(|x| x.abs() <= CAP));
                for (d, x) in b.into_iter().enumerate() {
                    row[d / 2 * N + 4 * i + j + d % 2 * HALF] = x as i16;
                }
            }
        }
    }
}

type RowCost = [i32; ROWS];

fn score(v: Pair, cost: RowCost) -> i32 {
    v.chunks_exact(2)
        .zip(cost)
        .map(|(q, w)| w * (q[0] * q[0] + q[0] * q[1] + q[1] * q[1]))
        .sum()
}

impl SideField {
    fn weighted_candidates(
        &self,
        dir: usize,
        row: &[Pair; 81],
        cost: RowCost,
    ) -> Vec<(i32, usize)> {
        let mut out = Vec::new();
        for (x, m) in self.locator.iter().enumerate().skip(1) {
            let v = row[m.position];
            let w = add(v, self.directions[dir][m.rotation]);
            if w.iter().all(|y| y.abs() <= CAP) {
                out.push((score(w, cost) - score(v, cost), x));
            }
        }
        out.sort_unstable();
        out
    }
}

#[derive(Clone)]
struct Schedule {
    row: [Pair; 81],
    moves: [[usize; 5]; ROWS],
    energy: i32,
    order: [usize; ROWS],
}

impl SideField {
    fn apply_direction(&self, base: &mut [Pair; 81], dir: usize, moves: [usize; 5], undo: bool) {
        for key in moves.into_iter().filter(|&k| k != 0) {
            let m = self.locator[key];
            let rotation = (m.rotation + 3 * usize::from(undo)) % 6;
            base[m.position] = add(base[m.position], self.directions[dir][rotation]);
        }
    }

    fn schedule(
        &self,
        original: [Pair; 81],
        orders: &[[usize; ROWS]],
        revisits: usize,
        cost: RowCost,
    ) -> Option<Schedule> {
        let targets = self.targets(self.syndrome(&original));
        let mut best: Option<Schedule> = None;
        let base = original.into_iter().map(|x| score(x, cost)).sum::<i32>();
        for &order in orders {
            let mut result = Schedule {
                row: original,
                moves: [[0; 5]; ROWS],
                energy: base,
                order,
            };
            let mut complete = true;
            for dir in order {
                let available = self.weighted_candidates(dir, &result.row, cost);
                let Some((delta, moves)) = self.choose(targets[dir], &available, 6) else {
                    complete = false;
                    break;
                };
                result.energy += delta;
                result.moves[dir] = moves;
                self.apply_direction(&mut result.row, dir, moves, false);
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
                self.apply_direction(&mut base, dir, best.moves[dir], true);
                if base.iter().flatten().any(|x| x.abs() > CAP) {
                    continue;
                }
                let base_energy = base.into_iter().map(|x| score(x, cost)).sum::<i32>();
                let available = self.weighted_candidates(dir, &base, cost);
                let (delta, moves) = self.choose(targets[dir], &available, 6).unwrap();
                if base_energy + delta < best.energy {
                    self.apply_direction(&mut base, dir, moves, false);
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
        assert_eq!(
            best.energy,
            best.row.into_iter().map(|x| score(x, cost)).sum()
        );
        Some(best)
    }
}
