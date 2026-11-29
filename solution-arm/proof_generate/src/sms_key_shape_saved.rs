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

// Short seed-914 kernel directions, ordered by decreasing squared norm.
const BASIS: [Pair; ROWS] = [
    [-17, 16, 27, -39, 7, 22, 28, -4],
    [-15, 14, 11, 2, 2, -38, -14, -19],
    [-39, 11, -33, 21, 17, -10, -5, 7],
    [-35, 12, 3, -2, 10, 22, -12, -13],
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

fn energy(v: Pair) -> i32 {
    v.chunks_exact(2)
        .map(|c| c[0] * c[0] + c[0] * c[1] + c[1] * c[1])
        .sum()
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
    pub(crate) fn new() -> Self {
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
        let directions = BASIS.map(|mut v| {
            std::array::from_fn(|_| {
                assert_eq!(public_value(v), [0, 0]);
                let out = v;
                v = rotate(v);
                out
            })
        });
        let inv_basis = root.map(|r| inverse(BASIS, r, &inv));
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

    fn candidates(&self, dir: usize, row: &[Pair; 81]) -> Vec<(i32, usize)> {
        let mut out = Vec::new();
        for (x, m) in self.locator.iter().enumerate().skip(1) {
            let v = row[m.position];
            let w = add(v, self.directions[dir][m.rotation]);
            if w.iter().all(|y| y.abs() <= CAP) {
                out.push((energy(w) - energy(v), x));
            }
        }
        out.sort_unstable();
        out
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

    /// Shape one natural-order [digit][coefficient] signed digit image.
    /// Check every digit cap, exact coefficient-pair residue, and zero syndrome.
    pub(crate) fn shape_element(&self, digits: &mut [i16], refine: bool) -> [usize; 6] {
        assert_eq!(digits.len(), ROWS * N);
        self.shape_element_with(digits, 4, if refine { 6 } else { 5 })
    }

    fn shape_element_with(
        &self,
        digits: &mut [i16],
        attempts: usize,
        max_changes: usize,
    ) -> [usize; 6] {
        let mut counts = [0; 6];
        for j in 0..4 {
            let original = std::array::from_fn(|i| coefficient_pair(digits, 4 * i + j));
            let (values, c) = self.shape(original, attempts, max_changes);
            assert_eq!(self.syndrome(&values), [[0; ROWS]; 2]);
            for (i, (v, w)) in original.into_iter().zip(values).enumerate() {
                assert_eq!(public_value(v), public_value(w));
                assert!(w.iter().all(|x| x.abs() <= CAP));
                for (d, x) in w.into_iter().enumerate() {
                    digits[d / 2 * N + 4 * i + j + d % 2 * HALF] = x as i16;
                }
            }
            for (count, add) in counts.iter_mut().zip(c) {
                *count += add;
            }
        }
        counts
    }

    fn shape(
        &self,
        original: [Pair; 81],
        attempts: usize,
        max_changes: usize,
    ) -> ([Pair; 81], [usize; 6]) {
        let targets = self.targets(self.syndrome(&original));
        let mut result = None;
        let mut best = i32::MAX;
        for first in 0..attempts {
            let mut values = original;
            let mut counts = [0; 6];
            let mut total = 0;
            let mut complete = true;
            for offset in 0..ROWS {
                let dir = (first + offset) % ROWS;
                let candidates = self.candidates(dir, &values);
                let Some((cost, changes)) = self.choose(targets[dir], &candidates, max_changes)
                else {
                    complete = false;
                    break;
                };
                total += cost;
                counts[changes.into_iter().filter(|&x| x != 0).count()] += 1;
                for x in changes.into_iter().filter(|&x| x != 0) {
                    let m = self.locator[x];
                    values[m.position] = add(values[m.position], self.directions[dir][m.rotation]);
                }
            }
            if complete && total < best {
                best = total;
                result = Some((values, counts));
            }
        }
        result.expect("no bounded schedule")
    }
}

fn coefficient_pair(row: &[i16], j: usize) -> Pair {
    std::array::from_fn(|d| row[d / 2 * N + j + d % 2 * HALF] as i32)
}
