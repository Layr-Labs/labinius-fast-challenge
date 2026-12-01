// E8-shaped Phi24 digit codec. Included into the codec module next to the A2 one.
//
// Same six weights, same kernel lattice K = {r : sum_d W_d r_d = 0 mod M}; only the closest-vector
// metric changes, from the trace form (A2^4 per digit) to Tr(alpha r rbar)/12 with
// alpha = 3 + c1 + c2 + c3, whose Gram matrix on the power basis is E8. The digit sums then have
// E8-shaped covariance, and the reconstruction decides whole octets against E8's 240 roots
// (`sms_e8.rs`), which allows longer chunks at the same certified risk.

/// Gram matrix of Tr(alpha x xbar)/12 on the power basis 1, Y, ..., Y^7 (det 1, min 2: E8).
pub(crate) const E8_GRAM: [[i64; 8]; 8] = [
    [2, 1, 1, 1, 1, 0, 0, 0],
    [1, 2, 1, 1, 1, 1, 0, 0],
    [1, 1, 2, 1, 1, 1, 1, 0],
    [1, 1, 1, 2, 1, 1, 1, 1],
    [1, 1, 1, 1, 2, 1, 1, 1],
    [0, 1, 1, 1, 1, 2, 1, 1],
    [0, 0, 1, 1, 1, 1, 2, 1],
    [0, 0, 0, 1, 1, 1, 1, 2],
];

/// The CVP distance in the E8 metric: sum_d s_d^2 r_d^T G r_d (twice the A2 code's `cost`).
fn e8_dist(v: &[i64; 48]) -> i128 {
    let mut total = 0i128;
    for d in 0..6 {
        let mut q = 0i64;
        for i in 0..8 {
            for j in 0..8 {
                q += v[8 * d + i] * E8_GRAM[i][j] * v[8 * d + j];
            }
        }
        total += (SCALES[d] * SCALES[d]) as i128 * q as i128;
    }
    total
}
fn e8_inner(u: &[i64; 48], v: &[i64; 48]) -> i128 {
    let mut total = 0i128;
    for d in 0..6 {
        let mut q = 0i64;
        for i in 0..8 {
            for j in 0..8 {
                q += u[8 * d + i] * E8_GRAM[i][j] * v[8 * d + j];
            }
        }
        total += (SCALES[d] * SCALES[d]) as i128 * q as i128;
    }
    total
}

/// Gram-Schmidt data of a basis of K in the E8 metric.
pub(crate) struct E8Basis {
    pub(crate) rows: Vec<[i64; 48]>,
    mu: Vec<[f64; 48]>,
    r: Vec<f64>,
    /// `dual[i][j]`: coefficient of target coordinate j (< 8) along b*_i, divided by |b*_i|^2.
    dual: Vec<[f64; 8]>,
}
impl E8Basis {
    pub(crate) fn new(rows: Vec<[i64; 48]>) -> Self {
        let n = rows.len();
        let mut b = E8Basis { rows, mu: vec![[0.0; 48]; n], r: vec![0.0; n], dual: vec![[0.0; 8]; n] };
        b.gs();
        b
    }
    fn gs(&mut self) {
        let n = self.rows.len();
        for i in 0..n {
            for j in 0..i {
                let mut x = e8_inner(&self.rows[i], &self.rows[j]) as f64;
                for k in 0..j {
                    x -= self.mu[j][k] * self.mu[i][k] * self.r[k];
                }
                self.mu[i][j] = x / self.r[j];
            }
            let mut x = e8_dist(&self.rows[i]) as f64;
            for k in 0..i {
                x -= self.mu[i][k] * self.mu[i][k] * self.r[k];
            }
            self.r[i] = x;
            self.mu[i][i] = 1.0;
        }
        // <e_j, b_i>_Q for j < 8 is s_0^2 (G b_i[0..8])_j.
        let mut a = vec![[0.0f64; 8]; n];
        for i in 0..n {
            for j in 0..8 {
                let mut x = 0i64;
                for k in 0..8 {
                    x += E8_GRAM[j][k] * self.rows[i][k];
                }
                let mut y = (SCALES[0] * SCALES[0] * x) as f64;
                for l in 0..i {
                    y -= self.mu[i][l] * a[l][j];
                }
                a[i][j] = y;
            }
        }
        for i in 0..n {
            for j in 0..8 {
                self.dual[i][j] = a[i][j] / self.r[i];
            }
        }
    }
    /// LLL (delta) from row `start`, exact integer rows, Gram-Schmidt recomputed after swaps.
    pub(crate) fn lll(&mut self, delta: f64) {
        let n = self.rows.len();
        let mut k = 1;
        while k < n {
            for j in (0..k).rev() {
                let q = self.mu[k][j].round();
                if q != 0.0 {
                    let qi = q as i64;
                    let bj = self.rows[j];
                    for t in 0..48 {
                        self.rows[k][t] -= qi * bj[t];
                    }
                    for t in 0..=j {
                        let m = self.mu[j][t];
                        self.mu[k][t] -= q * m;
                    }
                }
            }
            self.gs();
            if self.r[k] >= (delta - self.mu[k][k - 1] * self.mu[k][k - 1]) * self.r[k - 1] {
                k += 1;
            } else {
                self.rows.swap(k, k - 1);
                self.gs();
                k = (k - 1).max(1);
            }
        }
    }
    /// Shortest nonzero vector of the projected block [k, h], if shorter than 0.999 |b*_k|^2.
    fn block_svp(&self, k: usize, h: usize, limit: usize) -> Option<Vec<i64>> {
        let m = h - k + 1;
        let r: Vec<f64> = (0..m).map(|i| self.r[k + i]).collect();
        let mu: Vec<Vec<f64>> = (0..m).map(|j| (0..m).map(|i| self.mu[k + j][k + i]).collect()).collect();
        let mut e = Enum { r: &r, mu: &mu, proj: &vec![0.0; m], x: vec![0; m], best: None, bound: 0.999 * self.r[k], nodes: 0, limit, svp: true };
        e.rec(m - 1, 0.0);
        e.best
    }
    /// BKZ with block size `beta`, `tours` tours.
    pub(crate) fn bkz(&mut self, beta: usize, tours: usize, limit: usize) {
        self.lll(0.99);
        let n = self.rows.len();
        for _ in 0..tours {
            let mut changed = false;
            for k in 0..n - 1 {
                let h = (k + beta - 1).min(n - 1);
                if let Some(x) = self.block_svp(k, h, limit) {
                    // Unimodular insertion: Euclid on the coefficients until one is +-1.
                    let mut x = x;
                    loop {
                        let nz: Vec<usize> = (0..x.len()).filter(|&i| x[i] != 0).collect();
                        if nz.len() == 1 {
                            break;
                        }
                        let (mut a, mut bb) = (nz[0], nz[1]);
                        if x[a].abs() < x[bb].abs() {
                            core::mem::swap(&mut a, &mut bb);
                        }
                        let q = x[a] / x[bb];
                        x[a] -= q * x[bb];
                        let ra = self.rows[k + a];
                        for t in 0..48 {
                            self.rows[k + bb][t] += q * ra[t];
                        }
                    }
                    let p = (0..x.len()).find(|&i| x[i] != 0).unwrap();
                    let v = self.rows[k + p];
                    for i in (k..k + p).rev() {
                        self.rows[i + 1] = self.rows[i];
                    }
                    self.rows[k] = v;
                    self.gs();
                    self.lll(0.99);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }
    /// Normalised second moment of Babai's nearest plane, G = (sum r_i / 12 n) / det^(2/n).
    pub(crate) fn babai_g(&self) -> f64 {
        let n = self.rows.len() as f64;
        let logdet: f64 = self.r.iter().map(|x| x.ln()).sum::<f64>() / 2.0;
        self.r.iter().sum::<f64>() / (12.0 * n) / (2.0 * logdet / n).exp()
    }
    pub(crate) fn gs_ratio(&self) -> f64 {
        self.r.iter().cloned().fold(0.0, f64::max) / self.r.iter().cloned().fold(f64::INFINITY, f64::min)
    }
}

/// Closest vector of the coset q + K in the E8 metric: Babai, then Schnorr-Euchner enumeration
/// within the Babai radius, at most `limit` nodes. Returns the 48 digits (residual).
pub(crate) fn e8_encode(q: [i64; 8], b: &E8Basis, limit: usize) -> [i64; 48] {
    let n = b.rows.len();
    let proj: Vec<f64> = (0..n).map(|i| (0..8).map(|j| q[j] as f64 * b.dual[i][j]).sum()).collect();
    let residual = |k: &[i64]| -> [i64; 48] {
        let mut r = [0i64; 48];
        r[..8].copy_from_slice(&q);
        for i in 0..n {
            if k[i] != 0 {
                for j in 0..48 {
                    r[j] -= k[i] * b.rows[i][j];
                }
            }
        }
        r
    };
    let mut k = vec![0i64; n];
    for i in (0..n).rev() {
        let c = proj[i] - (i + 1..n).map(|j| k[j] as f64 * b.mu[j][i]).sum::<f64>();
        k[i] = c.round() as i64;
    }
    let mut best = residual(&k);
    let mut bound = e8_dist(&best) as f64;
    if limit == 0 {
        return best;
    }
    let mu: Vec<Vec<f64>> = (0..n).map(|j| b.mu[j][..n].to_vec()).collect();
    let mut e = Enum { r: &b.r, mu: &mu, proj: &proj, x: vec![0; n], best: None, bound: bound * (1.0 + 1e-9), nodes: 0, limit, svp: false };
    e.rec(n - 1, 0.0);
    if let Some(x) = e.best {
        let r = residual(&x);
        if (e8_dist(&r) as f64) < bound {
            best = r;
        }
    }
    let _ = &mut bound;
    best
}

/// Recursive Schnorr-Euchner enumeration: minimise sum_i r_i (x_i - c_i)^2, c_i = proj_i -
/// sum_{j>i} x_j mu[j][i], below `bound`, visiting at most `limit` nodes. With `svp`, x != 0 and
/// the top coordinate is taken non-negative.
struct Enum<'a> {
    r: &'a [f64],
    mu: &'a [Vec<f64>],
    proj: &'a [f64],
    x: Vec<i64>,
    best: Option<Vec<i64>>,
    bound: f64,
    nodes: usize,
    limit: usize,
    svp: bool,
}
impl Enum<'_> {
    fn rec(&mut self, i: usize, partial: f64) {
        let n = self.x.len();
        let mut c = self.proj[i];
        for j in i + 1..n {
            c -= self.x[j] as f64 * self.mu[j][i];
        }
        let z = c.round() as i64;
        let dir = if c >= z as f64 { 1 } else { -1 };
        let mut s = 0i64;
        let mut misses = 0;
        loop {
            if self.nodes >= self.limit {
                return;
            }
            let off = (s + 1) / 2 * if s % 2 == 1 { dir } else { -dir };
            s += 1;
            let k = z + off;
            if self.svp && i == n - 1 && k < 0 {
                misses += 1;
                if misses >= 2 { return; }
                continue;
            }
            let d = partial + (k as f64 - c) * (k as f64 - c) * self.r[i];
            if d >= self.bound {
                misses += 1;
                if misses >= 2 { return; }
                continue;
            }
            misses = 0;
            self.nodes += 1;
            self.x[i] = k;
            if i == 0 {
                if self.svp && self.x.iter().all(|&v| v == 0) {
                    continue;
                }
                self.bound = d;
                self.best = Some(self.x.clone());
            } else {
                self.rec(i - 1, d);
            }
        }
    }
}

/// Beam search in the E8 metric (the A2 code's `encode_parent_beam`, metric swapped).
pub(crate) fn e8_beam(q:[i64;8],b:&E8Basis,width:usize,budget:usize)->([i64;48],usize){
 if width==0{return (e8_encode(q,b,1048576),0);}assert!(width<=u16::MAX as usize);
 let projection:[f64;48]=std::array::from_fn(|i|(0..8).map(|j|q[j]as f64*b.dual[i][j]).sum());
 let residual=|k:&[i64;48]|{let mut r=[0i64;48];r[..8].copy_from_slice(&q);for i in 0..48{for j in 0..48{r[j]-=k[i]*b.rows[i][j];}}r};
 let mut nearest=[0i64;48];for i in(0..48).rev(){let center=projection[i]-(i+1..48).map(|j|nearest[j]as f64*b.mu[j][i]).sum::<f64>();nearest[i]=center.round()as i64;}
 let mut best=residual(&nearest);let mut bound=e8_dist(&best)as f64;let mut parents=Vec::with_capacity(width);parents.push(ParentBeam{k:[0;48],distance:0.,rank:0});let mut following=Vec::with_capacity(width);let mut candidates=Vec::with_capacity(width*8);let mut order=Vec::with_capacity(width);let mut ranks=vec![0u16;width];let mut generated=0;
 for i in(0..48).rev(){candidates.clear();
  for(parent,state)in parents.iter().enumerate(){let center=projection[i]-(i+1..48).map(|j|state.k[j]as f64*b.mu[j][i]).sum::<f64>();let remaining=bound-state.distance+0.25;if remaining<0.{continue;}let radius=(remaining/b.r[i]).sqrt();let lo=(center-radius).ceil()as i64;let hi=(center+radius).floor()as i64;
   for k in lo..=hi{if generated>=budget{return(best,budget);}generated+=1;let delta=center-k as f64;let distance=state.distance+delta*delta*b.r[i];if distance>bound+0.25{continue;}
    if i==0{let mut path=state.k;path[0]=k;let r=residual(&path);let exact=e8_dist(&r)as f64;if exact<bound{best=r;bound=exact;}}else{candidates.push(ParentCandidate{distance,k,parent:parent as u16,rank:state.rank});}
   }
  }
  if i==0{break;}
  let mut cmp=|a:&ParentCandidate,b:&ParentCandidate|a.distance.total_cmp(&b.distance).then_with(||a.k.cmp(&b.k)).then_with(||a.rank.cmp(&b.rank));if candidates.len()>width{candidates.select_nth_unstable_by(width,&mut cmp);candidates.truncate(width);}candidates.sort_unstable_by(cmp);if candidates.is_empty(){break;}
  order.clear();order.extend(0..candidates.len());order.sort_unstable_by_key(|&j|(candidates[j].k,candidates[j].rank));for(rank,&index)in order.iter().enumerate(){ranks[index]=rank as u16;}
  following.clear();for(index,candidate)in candidates.iter().enumerate(){let mut path=parents[candidate.parent as usize].k;path[i]=candidate.k;following.push(ParentBeam{k:path,distance:candidate.distance,rank:ranks[index]});}std::mem::swap(&mut parents,&mut following);
 }
 (best,generated)
}

/// Pack 6-bit digits in the asset layout (`asset_digit`, `build_digits_e8`).
pub(crate) fn pack6(digits: &[[i8; 6]], elements: usize) -> Vec<u8> {
    let total = 6 * elements * N;
    let mut out = vec![0u8; (total * 6 + 7) / 8 + 1];
    for d in 0..6 {
        for e in 0..elements {
            for m in 0..N {
                let index = (d * elements + e) * N + m;
                let v = digits[e * N + m][d];
                assert!((-32..=31).contains(&v), "6-bit asset digit range");
                let bits = (v as i16 as u16 & 63) as u32;
                let j = index * 6;
                let (k, shift) = (j / 8, j % 8);
                let w = bits << shift;
                out[k] |= w as u8;
                out[k + 1] |= (w >> 8) as u8;
            }
        }
    }
    out.truncate((total * 6 + 7) / 8);
    out
}

/// Offline: E8-metric digits of every public octet (`threads` workers, `limit` nodes each).
pub(crate) fn e8_encode_all(a: &[u128], elements: usize, b: &E8Basis, width: usize, budget: usize, threads: usize) -> Vec<[i8; 6]> {
    let octets = elements * 81;
    let mut out = vec![[0i8; 6]; elements * N];
    let chunks: Vec<(usize, Vec<[i64; 48]>)> = std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|t| {
                s.spawn(move || {
                    let lo = octets * t / threads;
                    let hi = octets * (t + 1) / threads;
                    let mut v = Vec::with_capacity(hi - lo);
                    for o in lo..hi {
                        let (e, j) = (o / 81, o % 81);
                        let q: [i64; 8] = core::array::from_fn(|k| {
                            let x = (a[e * N + j + 81 * k] % (M as u128)) as i64;
                            if x >= M / 2 { x - M } else { x }
                        });
                        let (r, _) = e8_beam(q, b, width, budget);
                        verify_octet(0, q, r);
                        v.push(r);
                    }
                    (lo, v)
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for (lo, v) in chunks {
        for (i, r) in v.into_iter().enumerate() {
            let o = lo + i;
            let (e, j) = (o / 81, o % 81);
            for d in 0..6 {
                for k in 0..8 {
                    assert!(r[8 * d + k].abs() <= 63);
                    out[e * N + j + 81 * k][d] = r[8 * d + k] as i8;
                }
            }
        }
    }
    out
}
