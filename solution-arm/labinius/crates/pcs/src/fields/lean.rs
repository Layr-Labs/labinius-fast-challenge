use super::crossfield::{eq_expand_b128, eq_expand_f162};
use super::neon::{self, ByteTables};
use super::scalar::{B128, F162};
use crate::par;

const PACK: usize = 128;
const PREFIX: usize = 8;
const PLANE_RESERVE: usize = 4 << 20;
/// The live length at which the tail turns dense (see [`Switch::fold`]).
const DENSE_HALF: usize = 2048;

pub static DIAG_SW_P_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static DIAG_SW_P_BLK_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static DIAG_SW_P_RED_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
pub static DIAG_SW_M_NS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[inline]
fn diag_swdense_mode() -> u8 {
    static MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| {
        std::env::var("LABINIUS_DIAG_SWDENSE")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    })
}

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
        let mask = self.low.len() - 1;
        let shift = self.low.len().trailing_zeros();
        for (i, e) in out.iter_mut().enumerate() {
            let j = start + i;
            *e = self.high[j >> shift] * self.low[j & mask];
        }
    }
}

/// The first equality block and the bit partials of each witness block.
/// All blocks use the first block's weights; ratios restore the prefix coordinates.
pub struct Prepared {
    eq: EqFactors,
    sets: Vec<Vec<B128>>,
    inverses: Vec<B128>,
    ratios: Vec<B128>,
    prefix: usize,
}

impl Prepared {
    pub fn new(words: &[B128], r: &[B128]) -> Option<Self> {
        Self::with_prefix(words, r, PREFIX)
    }

    fn with_prefix(words: &[B128], r: &[B128], requested: usize) -> Option<Self> {
        assert_eq!(words.len(), 1usize << r.len());
        if !neon::pmull() || r.len() < 3 || r.contains(&B128::ONE) {
            return None;
        }
        let prefix = requested.min(r.len() - 3);
        let shifted: Vec<B128> = r.iter().map(|&x| B128::ONE + x).collect();
        let inverses = inverses(&shifted);
        let ratios = r.iter().zip(&inverses).map(|(&x, &d)| x * d).collect();
        let scale = r[..prefix].iter().fold(B128::ONE, |a, &x| a * (B128::ONE + x));
        let eq = EqFactors::new(&r[prefix..], scale);
        let parts = par::workers(words.len(), 1 << 16).min(eq.len() / 8);
        // Each worker sweeps its own contiguous rows of every block and keeps its own sums; the
        // sums are added up per block afterwards, on the workers.
        let t_p0 = std::time::Instant::now();
        let step = 8 * neon::PASS;
        let parts = par::map_blocks(eq.len(), parts, 64.min(eq.len()), |_, start, end| {
            let mut at = start;
            neon::partial_evals_sums(words, eq.len(), end, || {
                let base = at;
                at += step;
                (base < end).then_some(base)
            }, |base, tile| eq.fill(base, tile))
        });
        let t_blk = t_p0.elapsed();
        let t_r0 = std::time::Instant::now();
        let parts = &parts;
        let n_sets = 1usize << prefix;
        let sets = if neon::diag_swp_mode() == 1 && n_sets >= 8 {
            let rw = par::threads().min(n_sets);
            let chunks = par::map_blocks(n_sets, rw, 1, |_, start, end| {
                neon::reduce_sums_range(parts, start, end)
            });
            let mut out = Vec::with_capacity(n_sets);
            for mut c in chunks {
                out.append(&mut c);
            }
            out
        } else {
            par::map_each(0..n_sets, |g| neon::reduce_sums(parts, g))
        };
        let t_red = t_r0.elapsed();
        DIAG_SW_P_BLK_NS.store(t_blk.as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
        DIAG_SW_P_RED_NS.store(t_red.as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
        DIAG_SW_P_NS.store((t_blk + t_red).as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
        Some(Self { eq, sets, inverses, ratios, prefix })
    }

    pub fn partials(&self) -> Vec<B128> {
        if self.sets.len() == 1 {
            return self.sets[0].clone();
        }
        let scale = scales(&self.ratios[..self.prefix]);
        let sv = neon::scale_vectors(&scale[1..]);
        let rows: Vec<usize> = self.sets[1..].iter().map(|r| r.as_ptr() as usize).collect();
        let mut out = vec![B128::ZERO; PACK];
        let workers = par::workers(PACK, 16);
        let out_addr = out.as_mut_ptr() as usize;
        let set0 = &self.sets[0];
        let (rows, sv) = (&rows, &sv);
        par::pool().run(workers, |w| {
            let (start, end) = par::block(PACK, workers, w, 1);
            let ptrs: Vec<*const B128> = rows.iter().map(|&a| a as *const B128).collect();
            let dst = out_addr as *mut B128;
            for bit in start..end {
                let v = set0[bit] + unsafe { neon::scaled_one(&ptrs, sv, bit) };
                unsafe { dst.add(bit).write(v); }
            }
        });
        out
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
        let dh = match diag_swdense_mode() {
            1 => 16384,
            2 => 65536,
            _ => DENSE_HALF,
        };
        Self::with_dense_half(words, prepared, batch, dh)
    }

    #[doc(hidden)]
    pub fn with_dense_half(words: &'a [B128], prepared: Prepared, batch: &[F162], dense_half: usize) -> Self {
        let (lt, lp) = if prepared.prefix == 0 {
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
        let prefix = self.prepared.prefix;
        let suffix = prefix - k - 1;
        let scale = scales(&self.prepared.ratios[k + 1..prefix]);
        let weights = eq_expand_f162(&self.prefix_r[..k]);
        let sv = neon::scale_vectors(&scale[1..]);
        let sv = &sv;
        let n_w = weights.len();
        if n_w >= 8 {
            let sums = par::map_blocks(n_w, par::workers(n_w, 1), 1, |_, start, end| {
                let mut msg = [F162::ZERO; 2];
                let mut r0: Vec<*const B128> = Vec::with_capacity(scale.len());
                let mut r1: Vec<*const B128> = Vec::with_capacity(scale.len());
                for z in start..end {
                    let g0 = z << (prefix - k);
                    let g1 = g0 | (1 << suffix);
                    r0.clear();
                    r1.clear();
                    for q in 1..scale.len() {
                        r0.push(self.prepared.sets[g0 | q].as_ptr());
                        r1.push(self.prepared.sets[g1 | q].as_ptr());
                    }
                    let mut s0_arr = [B128::ZERO; PACK];
                    let mut sd_arr = [B128::ZERO; PACK];
                    let base0 = &self.prepared.sets[g0];
                    let base1 = &self.prepared.sets[g1];
                    if sv.is_empty() {
                        for bit in 0..PACK {
                            let a = base0[bit];
                            s0_arr[bit] = a;
                            sd_arr[bit] = a + base1[bit];
                        }
                    } else {
                        for bit in 0..PACK {
                            let (t0, t1) = unsafe { neon::scaled_pair(&r0, &r1, sv, bit) };
                            let a = base0[bit] + t0;
                            let b = base1[bit] + t1;
                            s0_arr[bit] = a;
                            sd_arr[bit] = a + b;
                        }
                    }
                    let t0 = unsafe { neon::transpose128(&s0_arr) };
                    let td = unsafe { neon::transpose128(&sd_arr) };
                    msg[0] += weights[z] * neon::dot_lifted(&self.l, &t0);
                    msg[1] += weights[z] * neon::dot_lifted(&self.lp, &td);
                }
                msg
            });
            return sums.into_iter().fold([F162::ZERO; 2], |a, b| [a[0] + b[0], a[1] + b[1]]);
        }
        // Early rounds (n_w in {1, 2, 4}): parallelize scaled_pair across all 8 cores by bit chunks.
        let mut s0_all = vec![[B128::ZERO; PACK]; n_w];
        let mut sd_all = vec![[B128::ZERO; PACK]; n_w];
        let s0_addr = s0_all.as_mut_ptr() as usize;
        let sd_addr = sd_all.as_mut_ptr() as usize;
        let tasks = n_w * PACK;
        let workers = par::workers(tasks, 16);
        par::pool().run(workers, |w| {
            let (start, end) = par::block(tasks, workers, w, 16);
            let mut r0: Vec<*const B128> = Vec::with_capacity(scale.len());
            let mut r1: Vec<*const B128> = Vec::with_capacity(scale.len());
            let mut task = start;
            while task < end {
                let z = task / PACK;
                let first = task % PACK;
                let count = (PACK - first).min(end - task);
                let g0 = z << (prefix - k);
                let g1 = g0 | (1 << suffix);
                r0.clear();
                r1.clear();
                for q in 1..scale.len() {
                    r0.push(self.prepared.sets[g0 | q].as_ptr());
                    r1.push(self.prepared.sets[g1 | q].as_ptr());
                }
                let base0 = &self.prepared.sets[g0];
                let base1 = &self.prepared.sets[g1];
                let dst0 = unsafe { (s0_addr as *mut [B128; PACK]).add(z) };
                let dstd = unsafe { (sd_addr as *mut [B128; PACK]).add(z) };
                for bit in first..first + count {
                    let mut a = base0[bit];
                    let mut b = base1[bit];
                    if !sv.is_empty() {
                        let (t0, t1) = unsafe { neon::scaled_pair(&r0, &r1, sv, bit) };
                        a = a + t0;
                        b = b + t1;
                    }
                    unsafe {
                        (*dst0)[bit] = a;
                        (*dstd)[bit] = a + b;
                    }
                }
                task += count;
            }
        });
        let mut msg = [F162::ZERO; 2];
        for z in 0..n_w {
            let t0 = unsafe { neon::transpose128(&s0_all[z]) };
            let td = unsafe { neon::transpose128(&sd_all[z]) };
            msg[0] += weights[z] * neon::dot_lifted(&self.l, &t0);
            msg[1] += weights[z] * neon::dot_lifted(&self.lp, &td);
        }
        msg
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
        self.message(self.half)
    }

    fn message(&self, half: usize) -> [F162; 2] {
        let l = self.lt.as_ref().unwrap();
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
            if self.round + 1 < self.prepared.prefix {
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
                self.materialize();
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
        let l = self.lt.as_ref().unwrap();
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
        let parts = par::workers(hh, 1 << 10);
        let edges: Vec<_> = (0..parts).map(|t| par::block(hh, parts, t, 2.min(hh))).collect();
        fn split(p: &mut [u64], hh: usize) -> (&mut [u64], &mut [u64], &[u64], &[u64]) {
            let (lo, hi) = p[..4 * hh].split_at_mut(2 * hh);
            let (q0, q1) = lo.split_at_mut(hh);
            let (h0, h1) = hi.split_at(hh);
            (q0, q1, h0, h1)
        }
        let n = self.eoff;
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
        if parts == 1 {
            return unsafe {
                neon::fold_dense_message(
                    [ea0, eb0, ec0], [ea1, eb1, ec1], [eah0, ebh0, ech0], [eah1, ebh1, ech1],
                    [a0, b0, c0], [a1, b1, c1], [ah0, bh0, ch0], [ah1, bh1, ch1], r,
                )
            };
        }
        fn sp<'x>(x: &'x mut [u64], edges: &[(usize, usize)]) -> Vec<&'x mut [u64]> { par::split_mut(x, edges) }
        let mut eq0: Vec<[&mut [u64]; 3]> = sp(ea0, &edges).into_iter().zip(sp(eb0, &edges)).zip(sp(ec0, &edges)).map(|((a, b), c)| [a, b, c]).collect();
        let mut eq1: Vec<[&mut [u64]; 3]> = sp(ea1, &edges).into_iter().zip(sp(eb1, &edges)).zip(sp(ec1, &edges)).map(|((a, b), c)| [a, b, c]).collect();
        let mut q0: Vec<[&mut [u64]; 3]> = sp(a0, &edges).into_iter().zip(sp(b0, &edges)).zip(sp(c0, &edges)).map(|((a, b), c)| [a, b, c]).collect();
        let mut q1: Vec<[&mut [u64]; 3]> = sp(a1, &edges).into_iter().zip(sp(b1, &edges)).zip(sp(c1, &edges)).map(|((a, b), c)| [a, b, c]).collect();
        let tasks: Vec<_> = (0..parts).rev().map(|t| (eq0.pop().unwrap(), eq1.pop().unwrap(), q0.pop().unwrap(), q1.pop().unwrap(), edges[t])).collect();
        let (eh0, eh1, ph0, ph1) = ([&*eah0, &*ebh0, &*ech0], [&*eah1, &*ebh1, &*ech1], [&*ah0, &*bh0, &*ch0], [&*ah1, &*bh1, &*ch1]);
        let sums = par::map_each(tasks, |(e0, e1, q0, q1, (s, t))| unsafe {
            fn cut<'x>(h: [&'x [u64]; 3], s: usize, t: usize) -> [&'x [u64]; 3] { core::array::from_fn(|k| &h[k][s..t]) }
            neon::fold_dense_message(e0, e1, cut(eh0, s, t), cut(eh1, s, t), q0, q1, cut(ph0, s, t), cut(ph1, s, t), r)
        });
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
        let (l, lp) = (self.lt.as_ref().unwrap(), &ByteTables::new(&self.lp));
        let eq = &self.prepared.eq;
        let parts = par::workers(half, 1 << 12);
        let edges: Vec<_> = (0..parts).map(|t| par::block(half, parts, t, 64.min(half))).collect();
        let [p0, p1, p2] = &mut self.planes;
        let need = n + 2 * half;
        debug_assert!(p0.capacity() >= need && p1.capacity() >= need && p2.capacity() >= need);
        // SAFETY: `p[k]` has capacity >= `n + 2 * half`; every element in `[n .. n + 2 * half)`
        // is written by `neon::dense_eq` before any read or return.
        let (e0, e1, e2) = unsafe {
            (
                core::slice::from_raw_parts_mut(p0.as_mut_ptr().add(n), 2 * half),
                core::slice::from_raw_parts_mut(p1.as_mut_ptr().add(n), 2 * half),
                core::slice::from_raw_parts_mut(p2.as_mut_ptr().add(n), 2 * half),
            )
        };
        let (a0, b0) = e0.split_at_mut(half);
        let (a1, b1) = e1.split_at_mut(half);
        let (a2, b2) = e2.split_at_mut(half);
        let chunks = par::split_mut(a0, &edges).into_iter().zip(par::split_mut(a1, &edges)).zip(par::split_mut(a2, &edges))
            .zip(par::split_mut(b0, &edges)).zip(par::split_mut(b1, &edges)).zip(par::split_mut(b2, &edges));
        par::for_each(chunks.zip(&edges), |((((((x0, x1), x2), y0), y1), y2), &(start, end))| {
            let mut tile = [B128::ZERO; 64];
            for base in (start..end).step_by(64) {
                let count = (end - base).min(64);
                eq.fill(base, &mut tile[..count]);
                let o = base - start;
                neon::dense_eq(
                    &tile[..count], l, lp,
                    [&mut x0[o..o + count], &mut x1[o..o + count], &mut x2[o..o + count]],
                    [&mut y0[o..o + count], &mut y1[o..o + count], &mut y2[o..o + count]],
                );
            }
        });
        unsafe {
            if p0.len() < need { p0.set_len(need); }
            if p1.len() < need { p1.set_len(need); }
            if p2.len() < need { p2.set_len(need); }
        }
    }

    /// Fused first dense round right at `materialize()`: builds `e[0..live]` AND computes
    /// the round message over `p[0..live]` in one L1-hot pass, skipping all linear rounds.
    fn build_dense_eq_and_message(&mut self, live: usize) -> [F162; 2] {
        let n = self.eoff;
        let half = live / 2;
        assert!(half > 0 && 2 * half <= n);
        let (l, lp) = (self.lt.as_ref().unwrap(), &ByteTables::new(&self.lp));
        let eq = &self.prepared.eq;
        let parts = par::workers(half, 1 << 9);
        let edges: Vec<_> = (0..parts).map(|t| par::block(half, parts, t, 64.min(half))).collect();
        let [p0, p1, p2] = &mut self.planes;
        let need = n + 2 * half;
        debug_assert!(p0.capacity() >= need && p1.capacity() >= need && p2.capacity() >= need);
        let (w0, e0) = unsafe {
            let ptr = p0.as_mut_ptr();
            (core::slice::from_raw_parts(ptr, n), core::slice::from_raw_parts_mut(ptr.add(n), 2 * half))
        };
        let (w1, e1) = unsafe {
            let ptr = p1.as_mut_ptr();
            (core::slice::from_raw_parts(ptr, n), core::slice::from_raw_parts_mut(ptr.add(n), 2 * half))
        };
        let (w2, e2) = unsafe {
            let ptr = p2.as_mut_ptr();
            (core::slice::from_raw_parts(ptr, n), core::slice::from_raw_parts_mut(ptr.add(n), 2 * half))
        };
        let (a0, b0) = e0.split_at_mut(half);
        let (a1, b1) = e1.split_at_mut(half);
        let (a2, b2) = e2.split_at_mut(half);
        let chunks = par::split_mut(a0, &edges).into_iter().zip(par::split_mut(a1, &edges)).zip(par::split_mut(a2, &edges))
            .zip(par::split_mut(b0, &edges)).zip(par::split_mut(b1, &edges)).zip(par::split_mut(b2, &edges));
        let sums = par::map_each(chunks.zip(&edges), |((((((x0, x1), x2), y0), y1), y2), &(start, end))| unsafe {
            let mut out = [F162::ZERO; 2];
            let mut tile = [B128::ZERO; 64];
            for base in (start..end).step_by(64) {
                let count = (end - base).min(64);
                eq.fill(base, &mut tile[..count]);
                let o = base - start;
                let m = neon::dense_eq_and_message(
                    &tile[..count], l, lp,
                    [&mut x0[o..o + count], &mut x1[o..o + count], &mut x2[o..o + count]],
                    [&mut y0[o..o + count], &mut y1[o..o + count], &mut y2[o..o + count]],
                    [&w0[base..base + count], &w1[base..base + count], &w2[base..base + count]],
                    [&w0[half + base..half + base + count], &w1[half + base..half + base + count], &w2[half + base..half + base + count]],
                );
                out[0] += m[0];
                out[1] += m[1];
            }
            out
        });
        unsafe {
            if p0.len() < need { p0.set_len(need); }
            if p1.len() < need { p1.set_len(need); }
            if p2.len() < need { p2.set_len(need); }
        }
        sums.into_iter().fold([F162::ZERO; 2], |a, b| [a[0] + b[0], a[1] + b[1]])
    }

    fn materialize(&mut self) {
        let t_m0 = std::time::Instant::now();
        self.tail = false;
        self.pending = None;
        let n = self.words.len() >> self.prepared.prefix;
        let len = if self.dense { n + n.min(self.dense_half) } else { n };
        let reserve = len;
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
        let mode = diag_swdense_mode();
        if mode == 0 && len != n {
            self.planes.iter_mut().for_each(|plane| plane.resize(len, 0));
        }
        self.eoff = n;
        DIAG_SW_M_NS.store(t_m0.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
        if mode == 2 && self.dense && n >= 2 && n <= self.dense_half {
            self.pending = Some(self.build_dense_eq_and_message(n));
            self.tail = true;
        }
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
}
