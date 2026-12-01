use super::crossfield::{eq_expand_b128, eq_expand_f162};
use super::neon::{self, ByteTables, PairedByteTables};
use super::scalar::{B128, F162};
use crate::par;

const PACK: usize = 128;
const PREFIX: usize = 8;
const PLANE_RESERVE: usize = 4 << 20;
/// The live length at which the tail turns dense (see [`Switch::msg`] and [`Switch::fold`]).
/// At 65_536 (`2^16`), `2 * n` limbs per plane (`1.0 MiB`) still fits inside the single 2 MiB
/// huge page already backing each materialized plane, letting Round `prefix` jump directly to
/// the dense tail and skip linear Rounds `prefix + 1 ..`.
const DENSE_HALF: usize = 65_536;

fn inverse(x: B128) -> B128 {
    assert_ne!(x, B128::ZERO);
    let (mut a, mut b, mut e) = (B128::ONE, x, u128::MAX - 1);
    while e != 0 {
        if e & 1 != 0 {
            a = a * b;
        }
        b = b * b;
        e >>= 1;
    }
    a
}

fn inverses(xs: &[B128]) -> Vec<B128> {
    let mut prefix = Vec::with_capacity(xs.len());
    let mut product = B128::ONE;
    for &x in xs {
        prefix.push(product);
        product = product * x;
    }
    let mut inv = inverse(product);
    let mut out = vec![B128::ZERO; xs.len()];
    for i in (0..xs.len()).rev() {
        out[i] = inv * prefix[i];
        inv = inv * xs[i];
    }
    out
}

const GHASH_MOD: u128 = (1 << 7) | (1 << 2) | (1 << 1) | 1;

#[inline(always)]
fn mul_x(v: u128) -> u128 {
    let mask = ((v as i128) >> 127) as u128;
    (v << 1) ^ (mask & GHASH_MOD)
}

#[cfg(test)]
fn scales(ratios: &[B128]) -> Vec<B128> {
    let mut out = vec![B128::ONE; 1usize << ratios.len()];
    let mut half = 1usize;
    for &r in ratios.iter().rev() {
        for q in 0..half {
            out[q + half] = out[q] * r;
        }
        half <<= 1;
    }
    out
}

fn compose(map: &ByteTables, d: B128) -> Vec<F162> {
    let mut out = Vec::with_capacity(PACK);
    let mut v = d.0;
    for _ in 0..PACK {
        out.push(map.apply(B128(v)));
        v = mul_x(v);
    }
    out
}

/// Stack-allocated 4-bit nibble composition (`12 KiB`, zero heap allocation) used during
/// prefix rounds where `ByteTables` is not needed for messages.
fn compose_nibble(l: &[F162], d: B128) -> Vec<F162> {
    assert_eq!(l.len(), PACK);
    let mut lo = [[0u128; 16]; 32];
    let mut top = [[0u64; 16]; 32];
    for nb in 0..32 {
        let tl = &mut lo[nb];
        let tt = &mut top[nb];
        for i in 0..4 {
            let x = l[4 * nb + i];
            let xl = x.0[0] as u128 | ((x.0[1] as u128) << 64);
            let xt = x.0[2];
            let n = 1usize << i;
            for k in 0..n {
                tl[n + k] = tl[k] ^ xl;
                tt[n + k] = tt[k] ^ xt;
            }
        }
    }
    let mut out = Vec::with_capacity(PACK);
    let mut v = d.0;
    for _ in 0..PACK {
        let mut acc_lo = 0u128;
        let mut acc_top = 0u64;
        let mut tmp = v;
        for nb in 0..32 {
            let idx = (tmp & 0xf) as usize;
            acc_lo ^= lo[nb][idx];
            acc_top ^= top[nb][idx];
            tmp >>= 4;
        }
        out.push(F162([acc_lo as u64, (acc_lo >> 64) as u64, acc_top]));
        v = mul_x(v);
    }
    out
}

struct EqFactors {
    high: Vec<B128>,
    low: Vec<B128>,
}

impl EqFactors {
    fn new(r: &[B128], scale: B128) -> Self {
        let split = r.len().div_ceil(2);
        let high = eq_expand_b128(&r[..split]).into_iter().map(|x| x * scale).collect();
        let low = eq_expand_b128(&r[split..]);
        Self { high, low }
    }

    fn len(&self) -> usize { self.high.len() * self.low.len() }

    fn fill(&self, start: usize, out: &mut [B128]) {
        if neon::pmull() {
            unsafe { neon::eq_fill(&self.high, &self.low, start, out) };
            return;
        }
        let mask = self.low.len() - 1;
        let shift = self.low.len().trailing_zeros();
        for (i, e) in out.iter_mut().enumerate() {
            let j = start + i;
            *e = self.high[j >> shift] * self.low[j & mask];
        }
    }
}

/// The first equality block and the pre-folded binary suffix tree of witness block partials.
///
/// Level `k` (`0 <= k < prefix`) holds `2 << k` nodes at offset `(2 << k) - 2` inside `tree`,
/// defined bottom-up from the reduced leaf blocks `T_{prefix - 1}[g] = sets[g]` by
/// `T_k[g] = T_{k + 1}[2g] + ratios[k + 1] * T_{k + 1}[2g + 1]`. Every prefix round `k` then
/// reads its exact half-sums `(T_k[2z], T_k[2z + 1])` with zero `B128` multiplications, and
/// `partials = T_0[0] + ratios[0] * T_0[1]` is folded once during preparation.
pub struct Prepared {
    eq: EqFactors,
    tree: Vec<[B128; PACK]>,
    partials: Vec<B128>,
    inverses: Vec<B128>,
    prefix: usize,
}

impl Prepared {
    pub fn new(words: &[B128], r: &[B128]) -> Option<Self> {
        Self::with_prefix(words, r, PREFIX)
    }

    #[inline]
    fn level(&self, k: usize) -> &[[B128; PACK]] {
        let len = 2usize << k;
        &self.tree[len - 2..2 * len - 2]
    }

    fn with_prefix(words: &[B128], r: &[B128], requested: usize) -> Option<Self> {
        assert_eq!(words.len(), 1usize << r.len());
        if !neon::pmull() || r.len() < 3 || r.contains(&B128::ONE) {
            return None;
        }
        let prefix = requested.min(r.len() - 3);
        let shifted: Vec<B128> = r.iter().map(|&x| B128::ONE + x).collect();
        let inverses = inverses(&shifted);
        let ratios: Vec<B128> = r.iter().zip(&inverses).map(|(&x, &d)| x * d).collect();
        let scale = r[..prefix].iter().fold(B128::ONE, |a, &x| a * (B128::ONE + x));
        let eq = EqFactors::new(&r[prefix..], scale);
        let parts = par::workers(words.len(), 1 << 16).min(eq.len() / 8);
        // Each worker sweeps its own contiguous rows of every block and keeps its own sums; the
        // sums are reduced per disjoint subtree and folded bottom-up in a single coarse dispatch.
        let step = 8 * neon::PASS;
        let parts = par::map_blocks(eq.len(), parts, 64.min(eq.len()), |_, start, end| {
            let mut at = start;
            neon::partial_evals_sums(words, eq.len(), end, || {
                let base = at;
                at += step;
                (base < end).then_some(base)
            }, |base, tile| eq.fill(base, tile))
        });
        let parts = &parts;
        let blocks = 1usize << prefix;
        let (tree, partials) = if prefix == 0 {
            let mut leaf = [B128::ZERO; PACK];
            neon::reduce_sums_into(parts, 0, &mut leaf);
            (Vec::new(), leaf.to_vec())
        } else {
            let nodes = (2usize << prefix) - 2;
            // For `prefix == 8`, `510 * 2048 = 1,044,480` B comes straight from the hot `hugealloc`
            // THP cache with zero page faults, zero zero-fill, and zero per-block heap allocations.
            let mut tree: Vec<[B128; PACK]> = Vec::with_capacity(nodes);
            let tree_addr = tree.as_mut_ptr() as usize;
            let workers = 1usize << par::threads().min(blocks).ilog2();
            let par_lvl = if workers == 1 { 0 } else { workers.trailing_zeros() as usize - 1 };
            let ratios_ref = &ratios;
            let run_subtree = |w: usize| unsafe {
                let base = tree_addr as *mut [B128; PACK];
                let leaf_off = blocks - 2;
                let per = blocks / workers;
                let g_lo = w * per;
                let max_steps = prefix - 1 - par_lvl;
                // Binary-carry post-order: fold each completed pair immediately while both child
                // nodes remain hot in private L1D (<= 14 KiB live working set vs 96 KiB level-order).
                for idx in 0..per {
                    let g = g_lo + idx;
                    neon::reduce_sums_into(parts, g, &mut *base.add(leaf_off + g));
                    let steps = ((idx + 1).trailing_zeros() as usize).min(max_steps);
                    let mut node = g;
                    for step in 0..steps {
                        let lvl = prefix - 2 - step;
                        let src_off = (2usize << (lvl + 1)) - 2;
                        let dst_off = (2usize << lvl) - 2;
                        let parent = node >> 1;
                        neon::fold_b128_node(
                            &*base.add(src_off + 2 * parent),
                            &*base.add(src_off + 2 * parent + 1),
                            ratios_ref[lvl + 1],
                            &mut *base.add(dst_off + parent),
                        );
                        node = parent;
                    }
                }
            };
            if workers == 1 {
                run_subtree(0);
            } else {
                par::pool().run(workers, run_subtree);
            }
            unsafe {
                let base = tree_addr as *mut [B128; PACK];
                for lvl in (0..par_lvl).rev() {
                    let ratio = ratios_ref[lvl + 1];
                    let cnt = 2usize << lvl;
                    let src_off = (2usize << (lvl + 1)) - 2;
                    let dst_off = (2usize << lvl) - 2;
                    for g in 0..cnt {
                        neon::fold_b128_node(
                            &*base.add(src_off + 2 * g),
                            &*base.add(src_off + 2 * g + 1),
                            ratio,
                            &mut *base.add(dst_off + g),
                        );
                    }
                }
                tree.set_len(nodes);
            }
            let mut partials = [B128::ZERO; PACK];
            unsafe {
                neon::fold_b128_node(&tree[0], &tree[1], ratios[0], &mut partials);
            }
            (tree, partials.to_vec())
        };
        Some(Self { eq, tree, partials, inverses, prefix })
    }

    pub fn partials(&self) -> Vec<B128> {
        self.partials.clone()
    }
}

/// The equality polynomial stays a linear map on the original equality weights.
/// Prefix messages use partial sets, so only the folded witness is materialized.
pub struct Switch<'a> {
    words: &'a [B128],
    prepared: Prepared,
    l: Vec<F162>,
    lp: Vec<F162>,
    lt: Option<ByteTables>,
    prefix_r: Vec<F162>,
    planes: [Vec<u64>; 3],
    /// Dense tail: once the live length is at most `dense_half`, the equality polynomial is kept as
    /// explicit F162 limbs, and each round folds both it and the witness. Each plane then holds the
    /// witness limbs from 0 and the equality limbs from `eoff` (the materialized length), in the part
    /// of the plane's huge page that the witness limbs leave unused.
    dense: bool,
    dense_half: usize,
    tail: bool,
    eoff: usize,
    half: usize,
    round: usize,
    pending: Option<[F162; 2]>,
}

impl<'a> Switch<'a> {
    pub fn new(words: &'a [B128], prepared: Prepared, batch: &[F162]) -> Self {
        Self::with_dense_half(words, prepared, batch, DENSE_HALF)
    }

    #[doc(hidden)]
    pub fn with_dense_half(words: &'a [B128], prepared: Prepared, batch: &[F162], dense_half: usize) -> Self {
        let direct_dense = dense_half != 0 && (words.len() >> prepared.prefix) <= dense_half;
        let (lt, lp) = if prepared.prefix == 0 && !direct_dense {
            let lt = ByteTables::new(batch);
            let lp = compose(&lt, prepared.inverses[0]);
            (Some(lt), lp)
        } else {
            (None, compose_nibble(batch, prepared.inverses[0]))
        };
        let prefix_r = vec![F162::ZERO; prepared.prefix];
        let mut out = Self {
            words,
            prepared,
            l: batch.to_vec(),
            lp,
            lt,
            prefix_r,
            planes: core::array::from_fn(|_| Vec::new()),
            dense: dense_half != 0,
            dense_half,
            tail: false,
            eoff: 0,
            half: words.len(),
            round: 0,
            pending: None,
        };
        if out.prepared.prefix == 0 { out.materialize(); }
        out
    }

    fn prefix_message(&self) -> [F162; 2] {
        let k = self.round;
        let weights = eq_expand_f162(&self.prefix_r[..k]);
        let n_w = weights.len();
        let level = self.prepared.level(k);
        let eval_range = |start: usize, end: usize| {
            let mut msg = [F162::ZERO; 2];
            let mut z = start;
            let mut buf: [core::mem::MaybeUninit<[B128; PACK]>; 4] =
                [const { core::mem::MaybeUninit::uninit() }; 4];
            while z + 4 <= end {
                let [b0, b1, b2, b3] = &mut buf;
                let t0 = unsafe {
                    [
                        neon::transpose128_into(&level[2 * z], b0),
                        neon::transpose128_into(&level[2 * (z + 1)], b1),
                        neon::transpose128_into(&level[2 * (z + 2)], b2),
                        neon::transpose128_into(&level[2 * (z + 3)], b3),
                    ]
                };
                let d0 = neon::dot_lifted4(&self.l, [t0[0], t0[1], t0[2], t0[3]]);
                for i in 0..4 {
                    msg[0] += weights[z + i] * d0[i];
                }
                let [b0, b1, b2, b3] = &mut buf;
                let td = unsafe {
                    [
                        neon::transpose128_xor_into(&level[2 * z], &level[2 * z + 1], b0),
                        neon::transpose128_xor_into(&level[2 * (z + 1)], &level[2 * (z + 1) + 1], b1),
                        neon::transpose128_xor_into(&level[2 * (z + 2)], &level[2 * (z + 2) + 1], b2),
                        neon::transpose128_xor_into(&level[2 * (z + 3)], &level[2 * (z + 3) + 1], b3),
                    ]
                };
                let d1 = neon::dot_lifted4(&self.lp, [td[0], td[1], td[2], td[3]]);
                for i in 0..4 {
                    msg[1] += weights[z + i] * d1[i];
                }
                z += 4;
            }
            while z < end {
                let s0 = &level[2 * z];
                let s1 = &level[2 * z + 1];
                let t0 = unsafe { neon::transpose128_into(s0, &mut buf[0]) };
                msg[0] += weights[z] * neon::dot_lifted(&self.l, t0);
                let td = unsafe { neon::transpose128_xor_into(s0, s1, &mut buf[0]) };
                msg[1] += weights[z] * neon::dot_lifted(&self.lp, td);
                z += 1;
            }
            msg
        };
        let workers = par::workers(n_w, 4);
        if workers > 1 {
            let sums = par::map_blocks(n_w, workers, 4.min(n_w), |_, start, end| eval_range(start, end));
            return sums.into_iter().fold([F162::ZERO; 2], |a, b| [a[0] + b[0], a[1] + b[1]]);
        }
        eval_range(0, n_w)
    }

    pub fn msg(&mut self) -> [F162; 2] {
        self.half /= 2;
        if let Some(m) = self.pending.take() { return m; }
        if self.round < self.prepared.prefix {
            return self.prefix_message();
        }
        if self.tail {
            return self.dense_message(self.half);
        }
        if self.dense && 2 * self.half <= self.dense_half {
            return self.dense_eq_and_message(self.half);
        }
        self.message(self.half)
    }

    fn message(&self, half: usize) -> [F162; 2] {
        let owned_lt;
        let l = match &self.lt {
            Some(t) => t,
            None => {
                owned_lt = ByteTables::new(&self.l);
                &owned_lt
            }
        };
        let lp = ByteTables::new(&self.lp);
        let p = &self.planes;
        let parts = par::workers(half, 1 << 9);
        let sums = par::map_blocks(half, parts, 64.min(half), |_, start, end| unsafe {
            let mut out = [F162::ZERO; 2];
            let mut eq = [B128::ZERO; 64];
            for base in (start..end).step_by(64) {
                let count = (end - base).min(64);
                self.prepared.eq.fill(base, &mut eq[..count]);
                let m = neon::linear_message(
                    &eq[..count],
                    core::array::from_fn(|k| &p[k][base..base + count]),
                    core::array::from_fn(|k| &p[k][half + base..half + base + count]),
                    &l, &lp,
                );
                out[0] += m[0];
                out[1] += m[1];
            }
            out
        });
        sums.into_iter().fold([F162::ZERO; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
    }

    pub fn fold(&mut self, r: F162) {
        if self.round + 1 < self.prepared.inverses.len() && !self.tail {
            for (l, &lp) in self.l.iter_mut().zip(&self.lp) {
                *l += r * lp;
            }
            let next_direct_dense = self.round + 1 == self.prepared.prefix
                && self.dense
                && (self.words.len() >> self.prepared.prefix) <= self.dense_half;
            if self.round + 1 < self.prepared.prefix || next_direct_dense {
                self.lp = compose_nibble(&self.l, self.prepared.inverses[self.round + 1]);
            } else {
                let lt = ByteTables::new(&self.l);
                self.lp = compose(&lt, self.prepared.inverses[self.round + 1]);
                self.lt = Some(lt);
            }
        }
        if self.round < self.prepared.prefix {
            self.prefix_r[self.round] = r;
            if self.round + 1 == self.prepared.prefix {
                let n = self.words.len() >> self.prepared.prefix;
                if self.dense && n <= self.dense_half && n >= 4 && self.round + 1 < self.prepared.inverses.len() {
                    self.pending = Some(self.materialize_and_dense_eq_message());
                } else {
                    self.materialize();
                }
            }
        } else if self.half == 1 {
            let [p0, p1, p2] = &mut self.planes;
            let (l0, h0) = p0.split_at_mut(1);
            let (l1, h1) = p1.split_at_mut(1);
            let (l2, h2) = p2.split_at_mut(1);
            unsafe { neon::fold_share([l0, l1, l2], [&h0[..1], &h1[..1], &h2[..1]], r); }
        } else if self.tail {
            self.pending = Some(self.fold_dense(r));
        } else if self.dense && self.half <= self.dense_half {
            // The last linear round: fold the witness, then make the equality side explicit through
            // the maps just updated for the next round.
            let h = self.half;
            let [p0, p1, p2] = &mut self.planes;
            let (l0, h0) = p0.split_at_mut(h);
            let (l1, h1) = p1.split_at_mut(h);
            let (l2, h2) = p2.split_at_mut(h);
            unsafe { neon::fold_share([l0, l1, l2], [&h0[..h], &h1[..h], &h2[..h]], r); }
            self.build_dense_eq(h);
            self.tail = true;
        } else {
            self.pending = Some(self.fold_message(r));
        }
        self.round += 1;
    }

    fn fold_message(&mut self, r: F162) -> [F162; 2] {
        let hh = self.half / 2;
        let owned_lt;
        let l = match &self.lt {
            Some(t) => t,
            None => {
                owned_lt = ByteTables::new(&self.l);
                &owned_lt
            }
        };
        let lp = ByteTables::new(&self.lp);
        let eq = &self.prepared.eq;
        let parts = par::workers(hh, 1 << 9);
        let edges: Vec<_> = (0..parts).map(|t| par::block(hh, parts, t, 64.min(hh))).collect();
        let [p0, p1, p2] = &mut self.planes;
        fn split(p: &mut [u64], hh: usize) -> (&mut [u64], &mut [u64], &[u64], &[u64]) {
            let (lo, hi) = p[..4 * hh].split_at_mut(2 * hh);
            let (q0, q1) = lo.split_at_mut(hh);
            let (h0, h1) = hi.split_at(hh);
            (q0, q1, h0, h1)
        }
        let (a0, a1, ah0, ah1) = split(p0, hh);
        let (b0, b1, bh0, bh1) = split(p1, hh);
        let (c0, c1, ch0, ch1) = split(p2, hh);
        let work = |q0: [&mut [u64]; 3], q1: [&mut [u64]; 3], start: usize, end: usize| unsafe {
            let [a0, b0, c0] = q0;
            let [a1, b1, c1] = q1;
            let mut out = [F162::ZERO; 2];
            let mut tile = [B128::ZERO; 64];
            for base in (start..end).step_by(64) {
                let count = (end - base).min(64);
                eq.fill(base, &mut tile[..count]);
                let offset = base - start;
                let m = neon::fold_linear_message(
                    &tile[..count],
                    [ &mut a0[offset..offset + count], &mut b0[offset..offset + count], &mut c0[offset..offset + count] ],
                    [ &mut a1[offset..offset + count], &mut b1[offset..offset + count], &mut c1[offset..offset + count] ],
                    [&ah0[base..base + count], &bh0[base..base + count], &ch0[base..base + count]],
                    [&ah1[base..base + count], &bh1[base..base + count], &ch1[base..base + count]],
                    r, &l, &lp,
                );
                out[0] += m[0]; out[1] += m[1];
            }
            out
        };
        if parts == 1 {
            return work([a0, b0, c0], [a1, b1, c1], 0, hh);
        }
        let chunks = par::split_mut(a0, &edges).into_iter().zip(par::split_mut(a1, &edges))
            .zip(par::split_mut(b0, &edges)).zip(par::split_mut(b1, &edges))
            .zip(par::split_mut(c0, &edges)).zip(par::split_mut(c1, &edges));
        let sums = par::map_each(chunks.zip(&edges), |((((((a0, a1), b0), b1), c0), c1), &(start, end))| {
            work([a0, b0, c0], [a1, b1, c1], start, end)
        });
        sums.into_iter().fold([F162::ZERO; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
    }

    /// The dense round message over the explicit equality limbs.
    fn dense_message(&self, half: usize) -> [F162; 2] {
        let p = &self.planes;
        let n = self.eoff;
        let e: [&[u64]; 3] = core::array::from_fn(|k| &p[k][n..]);
        let parts = par::workers(half, 1 << 10);
        let sums = par::map_blocks(half, parts, 2.min(half), |_, s, t| unsafe {
            neon::msg_range(
                core::array::from_fn(|k| &e[k][s..t]),
                core::array::from_fn(|k| &e[k][half + s..half + t]),
                core::array::from_fn(|k| &p[k][s..t]),
                core::array::from_fn(|k| &p[k][half + s..half + t]),
            )
        });
        sums.into_iter().fold([F162::ZERO; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
    }

    /// The dense fold at `r` of both the equality and the witness limbs, fused with the next message.
    fn fold_dense(&mut self, r: F162) -> [F162; 2] {
        let hh = self.half / 2;
        let parts = par::workers(hh, 1 << 9);
        let n = self.eoff;
        if parts == 1 {
            fn split(p: &mut [u64], hh: usize) -> (&mut [u64], &mut [u64], &[u64], &[u64]) {
                let (lo, hi) = p[..4 * hh].split_at_mut(2 * hh);
                let (q0, q1) = lo.split_at_mut(hh);
                let (h0, h1) = hi.split_at(hh);
                (q0, q1, h0, h1)
            }
            let [p0, p1, p2] = &mut self.planes;
            let (p0, e0) = p0.split_at_mut(n);
            let (p1, e1) = p1.split_at_mut(n);
            let (p2, e2) = p2.split_at_mut(n);
            let (ea0, ea1, eah0, eah1) = split(e0, hh);
            let (eb0, eb1, ebh0, ebh1) = split(e1, hh);
            let (ec0, ec1, ech0, ech1) = split(e2, hh);
            let (a0, a1, ah0, ah1) = split(p0, hh);
            let (b0, b1, bh0, bh1) = split(p1, hh);
            let (c0, c1, ch0, ch1) = split(p2, hh);
            return unsafe {
                neon::fold_dense_message(
                    [ea0, eb0, ec0], [ea1, eb1, ec1], [eah0, ebh0, ech0], [eah1, ebh1, ech1],
                    [a0, b0, c0], [a1, b1, c1], [ah0, bh0, ch0], [ah1, bh1, ch1], r,
                )
            };
        }
        assert!(4 * hh <= n);
        for plane in &self.planes {
            assert!(plane.len() >= n + 4 * hh);
        }
        let p_addrs: [usize; 3] = core::array::from_fn(|k| self.planes[k].as_mut_ptr() as usize);
        let sums = par::map_blocks(hh, parts, 2.min(hh), |_, s, t| unsafe {
            let len = t - s;
            let mut_slice = |k: usize, off: usize| {
                core::slice::from_raw_parts_mut((p_addrs[k] as *mut u64).add(off + s), len)
            };
            let ref_slice = |k: usize, off: usize| {
                core::slice::from_raw_parts((p_addrs[k] as *const u64).add(off + s), len)
            };
            neon::fold_dense_message(
                core::array::from_fn(|k| mut_slice(k, n)),
                core::array::from_fn(|k| mut_slice(k, n + hh)),
                core::array::from_fn(|k| ref_slice(k, n + 2 * hh)),
                core::array::from_fn(|k| ref_slice(k, n + 3 * hh)),
                core::array::from_fn(|k| mut_slice(k, 0)),
                core::array::from_fn(|k| mut_slice(k, hh)),
                core::array::from_fn(|k| ref_slice(k, 2 * hh)),
                core::array::from_fn(|k| ref_slice(k, 3 * hh)),
                r,
            )
        });
        sums.into_iter().fold([F162::ZERO; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
    }

    /// Direct dense entry on Round `prefix`: builds cache-line-packed [`PairedByteTables`] in
    /// parallel, writes explicit equality halves into `planes[k][n..2*n]`, and immediately
    /// accumulates the round message while each tile is L1D-hot.
    fn dense_eq_and_message(&mut self, half: usize) -> [F162; 2] {
        let n = self.eoff;
        assert_eq!(2 * half, n);
        for plane in &self.planes {
            assert!(plane.len() == n && plane.capacity() >= n + 2 * half);
        }
        let paired = PairedByteTables::new_par(&self.l, &self.lp);
        let p_addrs: [usize; 3] = core::array::from_fn(|k| self.planes[k].as_mut_ptr() as usize);
        let eq_factors = &self.prepared.eq;
        let paired = &paired;
        let parts = par::workers(half, 1 << 9);
        let sums = par::map_blocks(half, parts, 64.min(half), |_, start, end| unsafe {
            let mut out = [F162::ZERO; 2];
            let mut eq = [B128::ZERO; 64];
            let p0_base: [*const u64; 3] = core::array::from_fn(|k| p_addrs[k] as *const u64);
            let p1_base: [*const u64; 3] = core::array::from_fn(|k| (p_addrs[k] as *const u64).add(half));
            let e0_base: [*mut u64; 3] = core::array::from_fn(|k| (p_addrs[k] as *mut u64).add(n));
            let e1_base: [*mut u64; 3] = core::array::from_fn(|k| (p_addrs[k] as *mut u64).add(n + half));
            for base in (start..end).step_by(64) {
                let count = (end - base).min(64);
                eq_factors.fill(base, &mut eq[..count]);
                let m = neon::dense_eq_and_message(
                    &eq[..count],
                    core::array::from_fn(|k| core::slice::from_raw_parts(p0_base[k].add(base), count)),
                    core::array::from_fn(|k| core::slice::from_raw_parts(p1_base[k].add(base), count)),
                    core::array::from_fn(|k| e0_base[k].add(base)),
                    core::array::from_fn(|k| e1_base[k].add(base)),
                    paired,
                );
                out[0] += m[0];
                out[1] += m[1];
            }
            out
        });
        for plane in &mut self.planes {
            unsafe { plane.set_len(n + 2 * half) };
        }
        self.tail = true;
        sums.into_iter().fold([F162::ZERO; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
    }

    /// The explicit equality limbs of the first dense round: both halves of the live equality
    /// polynomial, from the original weights through the current maps.
    fn build_dense_eq(&mut self, live: usize) {
        let n = self.eoff;
        let half = live / 2;
        if half == 0 {
            return;
        }
        for plane in &mut self.planes {
            assert!(plane.len() == n && plane.capacity() >= n + 2 * half);
            plane.resize(n + 2 * half, 0);
        }
        let owned_lt;
        let l = match &self.lt {
            Some(t) => t,
            None => {
                owned_lt = ByteTables::new(&self.l);
                &owned_lt
            }
        };
        let lp = &ByteTables::new(&self.lp);
        let eq = &self.prepared.eq;
        let parts = par::workers(half, 1 << 9);
        let p_addrs: [usize; 3] = core::array::from_fn(|k| self.planes[k].as_mut_ptr() as usize);
        par::for_blocks(half, parts, 64.min(half), |_, start, end| {
            let mut tile = [B128::ZERO; 64];
            for base in (start..end).step_by(64) {
                let count = (end - base).min(64);
                eq.fill(base, &mut tile[..count]);
                unsafe {
                    let lo: [&mut [u64]; 3] = core::array::from_fn(|k| {
                        core::slice::from_raw_parts_mut((p_addrs[k] as *mut u64).add(n + base), count)
                    });
                    let hi: [&mut [u64]; 3] = core::array::from_fn(|k| {
                        core::slice::from_raw_parts_mut((p_addrs[k] as *mut u64).add(n + half + base), count)
                    });
                    neon::dense_eq(&tile[..count], l, lp, lo, hi);
                }
            }
        });
    }

    fn materialize_and_dense_eq_message(&mut self) -> [F162; 2] {
        let n = self.words.len() >> self.prepared.prefix;
        let half = n / 2;
        debug_assert!(half >= 2 && 2 * half == n);
        let reserve = 2 * n;
        self.planes = core::array::from_fn(|_| {
            let mut v = Vec::<u64>::with_capacity(reserve);
            unsafe { v.set_len(reserve) };
            v
        });
        let weights = eq_expand_f162(&self.prefix_r);
        let paired = PairedByteTables::new_par(&self.l, &self.lp);
        let p_addrs: [usize; 3] = core::array::from_fn(|k| self.planes[k].as_mut_ptr() as usize);
        let words = self.words;
        let eq_factors = &self.prepared.eq;
        let weights = &weights;
        let paired = &paired;
        let parts = par::workers(half, 1 << 9);
        let sums = par::map_blocks(half, parts, 64.min(half), |_, start, end| unsafe {
            let p0_base: [*mut u64; 3] = core::array::from_fn(|k| p_addrs[k] as *mut u64);
            let p1_base: [*mut u64; 3] = core::array::from_fn(|k| (p_addrs[k] as *mut u64).add(half));
            let e0_base: [*mut u64; 3] = core::array::from_fn(|k| (p_addrs[k] as *mut u64).add(n));
            let e1_base: [*mut u64; 3] = core::array::from_fn(|k| (p_addrs[k] as *mut u64).add(n + half));
            neon::materialize_and_dense_eq_message(
                words,
                weights,
                paired,
                half,
                start,
                end,
                p0_base,
                p1_base,
                e0_base,
                e1_base,
                |base, dst| eq_factors.fill(base, dst),
            )
        });
        self.eoff = n;
        self.tail = true;
        sums.into_iter().fold([F162::ZERO; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
    }

    fn materialize(&mut self) {
        let n = self.words.len() >> self.prepared.prefix;
        let reserve = if self.dense { n + n.min(self.dense_half) } else { n };
        self.planes = core::array::from_fn(|_| {
            let mut v = Vec::<u64>::with_capacity(reserve);
            unsafe { v.set_len(n) };
            v
        });
        let weights = eq_expand_f162(&self.prefix_r);
        let words = self.words;
        let parts = par::workers(n, 1 << 12);
        let edges: Vec<_> = (0..parts).map(|t| par::block(n, parts, t, 2)).collect();
        let [p0, p1, p2] = &mut self.planes;
        let chunks = par::split_mut(p0, &edges).into_iter()
            .zip(par::split_mut(p1, &edges)).zip(par::split_mut(p2, &edges));
        let weights = &weights;
        par::for_each(chunks.zip(&edges), |(((a, b), c), &(start, _))| unsafe {
            neon::materialize_prefix(words, weights, start, [a, b, c])
        });
        self.eoff = n;
    }

    pub fn final_eval(&self) -> F162 {
        assert_eq!(self.round, self.prepared.inverses.len());
        F162(core::array::from_fn(|k| self.planes[k][0]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::crossfield::SwitchProver;

    #[test]
    fn prefix_switch_matches_materialized_transcript() {
        let mut state = 0x9e3779b97f4a7c15u128;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for (log, prefix) in [(3, 0), (7, 1), (7, 4), (8, 5), (10, 4), (10, 6), (14, 6), (18, 4), (19, 6)] {
            let words: Vec<_> = (0..1 << log).map(|_| B128(next())).collect();
            let r: Vec<_> = (0..log).map(|_| B128(next())).collect();
            let batch = eq_expand_f162(&(0..7).map(|_| F162::from_b128(B128(next()))).collect::<Vec<_>>());
            let prepared = Prepared::with_prefix(&words, &r, prefix).unwrap();
            let (v, eq) = SwitchProver::partial_evals_and_eq(&words, &r);
            assert_eq!(prepared.partials(), v, "partials log={log}");
            let mut lean = Switch::new(&words, prepared, &batch);
            let mut full = SwitchProver::new(&words, &eq, &batch);
            for round in 0..log {
                assert_eq!(lean.msg(), full.msg(), "log={log} round={round}");
                let x = next();
                let challenge = F162([x as u64, (x >> 64) as u64, next() as u64 & ((1 << 34) - 1)]);
                lean.fold(challenge);
                full.fold(challenge);
            }
            assert_eq!(lean.final_eval(), full.final_eval());
        }
    }

    #[test]
    fn dense_tail_matches_at_every_threshold() {
        let mut state = 0x2545f4914f6cdd1du128;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for (log, prefix) in [(3, 0), (7, 1), (10, 4), (14, 6), (15, 7)] {
            for dense_half in [0usize, 1, 2, 8, 256, 1 << 20] {
                for dense in [false, true] {
                    let words: Vec<_> = (0..1 << log).map(|_| B128(next())).collect();
                    let r: Vec<_> = (0..log).map(|_| B128(next())).collect();
                    let batch = eq_expand_f162(&(0..7).map(|_| F162::from_b128(B128(next()))).collect::<Vec<_>>());
                    let prepared = Prepared::with_prefix(&words, &r, prefix).unwrap();
                    let (_, eq) = SwitchProver::partial_evals_and_eq(&words, &r);
                    let mut lean = Switch::new(&words, prepared, &batch);
                    // `new` may have materialized already (prefix 0) with the default settings: rebuild it.
                    lean.dense = dense;
                    lean.dense_half = dense_half;
                    if lean.prepared.prefix == 0 { lean.materialize(); }
                    let mut full = SwitchProver::new(&words, &eq, &batch);
                    for round in 0..log {
                        assert_eq!(lean.msg(), full.msg(), "log={log} prefix={prefix} dense={dense} at={dense_half} round={round}");
                        let x = next();
                        let challenge = F162([x as u64, (x >> 64) as u64, next() as u64 & ((1 << 34) - 1)]);
                        lean.fold(challenge);
                        full.fold(challenge);
                    }
                    assert_eq!(lean.final_eval(), full.final_eval());
                }
            }
        }
    }

    #[test]
    fn direct_dense_matches_switch_prover_across_parallel_and_production_prefix() {
        let mut state = 0x51a7_9e37_79b9_7f4a_1234_5678_9abc_def0_u128;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for &(log, prefix) in &[(3usize, 0usize), (11, 8), (14, 8), (16, 8), (17, 6)] {
            let words: Vec<_> = (0..1 << log).map(|_| B128(next())).collect();
            let r: Vec<_> = (0..log).map(|_| B128(next())).collect();
            let batch = eq_expand_f162(&(0..7).map(|_| F162::from_b128(B128(next()))).collect::<Vec<_>>());
            let prepared = Prepared::with_prefix(&words, &r, prefix).unwrap();
            let (_, eq) = SwitchProver::partial_evals_and_eq(&words, &r);
            let mut lean = Switch::new(&words, prepared, &batch);
            let mut full = SwitchProver::new(&words, &eq, &batch);
            for round in 0..log {
                assert_eq!(lean.msg(), full.msg(), "log={log} prefix={prefix} round={round}");
                if round >= prefix {
                    assert!(lean.tail, "direct dense should activate on round={round}");
                    assert!(lean.lt.is_none(), "direct dense should never build ByteTables::new");
                }
                let x = next();
                let challenge = F162([x as u64, (x >> 64) as u64, next() as u64 & ((1 << 34) - 1)]);
                lean.fold(challenge);
                full.fold(challenge);
            }
            assert_eq!(lean.final_eval(), full.final_eval());
        }
    }

    #[test]
    fn zero_coordinates_match_the_materialized_switch() {
        let log = 10;
        let words: Vec<_> = (0..1 << log).map(|j| B128((j as u128).wrapping_mul(0x3812_8901_0102_0304_0506_879A_FEDC_7641))).collect();
        let batch = eq_expand_f162(&vec![F162([123, 45, 6]); 7]);
        for r in [vec![B128::ZERO; log], (0..log).map(|k| if k % 2 == 0 { B128::ZERO } else { B128(789) }).collect()] {
            let prepared = Prepared::new(&words, &r).unwrap();
            let (v, eq) = SwitchProver::partial_evals_and_eq(&words, &r);
            assert_eq!(prepared.partials(), v);
            let mut lean = Switch::new(&words, prepared, &batch);
            let mut full = SwitchProver::new(&words, &eq, &batch);
            for k in 0..log {
                assert_eq!(lean.msg(), full.msg(), "round={k}");
                let challenge = F162([k as u64 + 789, 123456789, 1 << 33]);
                lean.fold(challenge); full.fold(challenge);
            }
            assert_eq!(lean.final_eval(), full.final_eval());
        }
    }

    #[test]
    fn exceptional_coordinates_use_reference_path() {
        use super::super::crossfield::{eval_pi1, SwitchVerifier};
        let log = 10;
        let words: Vec<_> = (0..1 << log).map(|j| B128((j as u128).wrapping_mul(0xFEDC_1234_5678_9ABC_0A1B_2C3D_4E5F_6789))).collect();
        let mut r = vec![B128(3); log];
        let lo = vec![B128(456); 7];
        let batch = eq_expand_f162(&vec![F162([123, 45, 6]); 7]);
        let challenges: Vec<_> = (0..log).map(|k| F162([k as u64 + 99, 456, 1 << 31])).collect();
        for k in 0..r.len() {
            r[k] = B128::ONE;
            assert!(Prepared::new(&words, &r).is_none());
            let (partials, eq) = SwitchProver::partial_evals_and_eq(&words, &r);
            let claim = partials.iter().zip(eq_expand_b128(&lo)).fold(B128::ZERO, |a, (&v, e)| a + v * e);
            let mut verifier = SwitchVerifier::start(&partials, claim, &lo, &batch).unwrap();
            let mut full = SwitchProver::new(&words, &eq, &batch);
            for &challenge in &challenges {
                verifier.round(full.msg(), challenge);
                full.fold(challenge);
            }
            assert_eq!(full.final_eval(), eval_pi1(&words, &challenges));
            verifier.finish(&r, &challenges, &batch, full.final_eval()).unwrap();
            r[k] = B128(3);
        }
    }

    #[test]
    fn prefix_tree_levels_match_explicit_scales_through_production_depth() {
        let mut state = 0x7123_4567_89ab_cdef_fedc_ba98_7654_3210_u128;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for &(log, prefix) in &[(3usize, 0usize), (4, 1), (5, 2), (6, 3), (7, 4), (11, 8)] {
            let words: Vec<_> = (0..1 << log).map(|_| B128(next())).collect();
            let r: Vec<_> = (0..log).map(|_| B128(next())).collect();
            let prepared = Prepared::with_prefix(&words, &r, prefix).unwrap();
            let (want_partials, eq) = SwitchProver::partial_evals_and_eq(&words, &r);
            assert_eq!(prepared.partials(), want_partials, "partials log={log} prefix={prefix}");
            if prefix == 0 {
                assert!(prepared.tree.is_empty());
                continue;
            }
            let shifted: Vec<B128> = r.iter().map(|&x| B128::ONE + x).collect();
            let inv = inverses(&shifted);
            let ratios: Vec<B128> = r.iter().zip(&inv).map(|(&x, &d)| x * d).collect();
            let leaves = prepared.level(prefix - 1);
            assert_eq!(leaves.len(), 1usize << prefix);
            for k in 0..prefix {
                let suffix = prefix - k - 1;
                let scale = scales(&ratios[k + 1..prefix]);
                let level = prepared.level(k);
                assert_eq!(level.len(), 2usize << k);
                for g in 0..level.len() {
                    let base = g << suffix;
                    for bit in 0..PACK {
                        let mut want = B128::ZERO;
                        for (q, &sc) in scale.iter().enumerate() {
                            want = want + sc * leaves[base | q][bit];
                        }
                        assert_eq!(level[g][bit], want, "log={log} prefix={prefix} k={k} g={g} bit={bit}");
                    }
                }
            }
            if prefix == PREFIX {
                let batch = eq_expand_f162(&(0..7).map(|_| F162([next() as u64, next() as u64, (next() as u64) & ((1 << 34) - 1)])).collect::<Vec<_>>());
                let mut lean = Switch::new(&words, prepared, &batch);
                let mut full = SwitchProver::new(&words, &eq, &batch);
                for k in 0..log {
                    assert_eq!(lean.msg(), full.msg(), "switch log={log} prefix={prefix} round={k}");
                    let ch = F162([next() as u64, next() as u64, (next() as u64) & ((1 << 34) - 1)]);
                    lean.fold(ch);
                    full.fold(ch);
                }
                assert_eq!(lean.final_eval(), full.final_eval());
            }
        }
    }
}
