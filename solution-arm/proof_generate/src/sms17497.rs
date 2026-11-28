// Fixed prime-17497 commitment path. The producer and sink descriptors share a
// 128-transform sweep with eight columns and the native 648-slot ring order.
use super::*;
use super::sms::{view, map_image, moment_rows, pass_words, prefetch_words_l1,
                 prefetch_words, PF_T, PF_L1, flush16, pin_worker};
use crate::ntt::{centered, for_blocks};
#[path = "lattice17497.rs"]
mod lattice;
#[path = "forward17497.rs"]
mod forward;
#[path = "sink17497.rs"]
mod sink;
#[path = "inverse17497/inverse.rs"]
mod inverse;
use sink::{CHUNK, DIGITS, LOCK, ROWS, SWEEP, NarrowedDigits};

const PB: usize = 2;
const P1: u32 = PRIMES[PB];
pub const MODULUS: u128 = P1 as u128 * TAIL as u128;
const TAIL: u32 = lattice::M as u32;
const SEARCH: usize = 512;
const MIN_MARGIN: f64 = 7.675;
const BUILD_MARGIN: f64 = 7.675;
const MAX_COLUMN_FAILURE: f64 = 2.3490248627439213e-8;
const FLUSH: usize = 3;
const _: () = assert!(P1 == 17497 && MODULUS == 36_693_868_544);
const _: () = assert!(FLUSH * (P1 as usize / 2) <= i16::MAX as usize);

#[inline]
const fn idx(s: usize, r: usize) -> usize {
    (s * ROWS + r) * 4
}

pub fn element_digits(coefficients: &[u128], out: &mut [i16]) {
    assert_eq!(coefficients.len(), N);
    assert_eq!(out.len(), DIGITS*N);
    for j in 0..N/2 {
        let a = (coefficients[j] % TAIL as u128) as i64;
        let b = (coefficients[j+N/2] % TAIL as u128) as i64;
        let center = |x: i64| (x + TAIL as i64 / 2) % TAIL as i64 - TAIL as i64 / 2;
        let digits = lattice::encode_fixed(center(a), center(b), SEARCH);
        let mut x = 0;
        let mut y = 0;
        for (d,&(u,v)) in lattice::WEIGHTS.iter().enumerate() {
            let (u,v) = (i64::from(u),i64::from(v));
            let lo = digits[2*d];
            let hi = digits[2*d+1];
            assert!(lo.abs() <= i64::from(lattice::MAX_DIGIT_ABS) &&
                    hi.abs() <= i64::from(lattice::MAX_DIGIT_ABS));
            out[d*N+j] = lo as i16;
            out[d*N+j+N/2] = hi as i16;
            x += u*lo - v*hi;
            y += v*lo + (u+v)*hi;
        }
        assert_eq!((x-a).rem_euclid(TAIL as i64), 0);
        assert_eq!((y-b).rem_euclid(TAIL as i64), 0);
    }
}

/// Keep the paired inverse's untouched level-three output for flagged rows.
#[inline(always)]
unsafe fn digit_pair(
    inputs: [&inverse::Row; 2], scratch: [&mut inverse::Row; 2],
    first: usize, ctx: &Repair, dev: &mut [int32x4_t], dev16: &mut [int16x8_t],
) {
    let [y0, y1] = scratch;
    let dv = dev.as_mut_ptr();
    let d16 = dev16.as_mut_ptr();
    let means = [ctx.a.mean_residues(ctx.c, first), ctx.a.mean_residues(ctx.c, first+1)];
    let mut top = [vdupq_n_u16(0); 2];
    inverse::inverse_io::<2, false>([&mut *y0, &mut *y1],
        |h,s| *inputs[h].get_unchecked(s),
        |h,s,raw,k| {
            let v = inverse::center(vsubq_s16(raw, vld1q_dup_s16(means[h].as_ptr().add(s))),k);
            top[h] = vmaxq_u16(top[h], vreinterpretq_u16_s16(vabsq_s16(v)));
            let at = d16.add((first+h)*N+s);
            *at = vaddq_s16(*at,v);
        });
    for (h,y) in [y0,y1].into_iter().enumerate() {
        let d=first+h;
        let gate=ctx.a.threshold[ctx.c*DIGITS+d];
        if vmaxvq_u16(top[h]) >= gate as u16 {
            replay_digit(y, means[h], gate, d, ctx, dv.add(2*d*N), d16.add(d*N));
        }
    }
}

#[cold]
#[inline(never)]
unsafe fn replay_digit(
    y: &inverse::Row, means: &[i16], gate: i16, digit: usize, ctx: &Repair,
    dv: *mut int32x4_t, d16: *mut int16x8_t,
) {
    let gate=vdupq_n_s16(gate);
    inverse::replay(y, |s,raw,k| {
        let mut v=inverse::center(vsubq_s16(raw,vld1q_dup_s16(means.as_ptr().add(s))),k);
        *d16.add(s)=vsubq_s16(*d16.add(s),v);
        let flag=vcgeq_s16(vabsq_s16(v),gate);
        if vmaxvq_u16(flag)!=0 {
            v=repair_lanes(ctx,digit,s,v,flag,dv);
        }
        *dv.add(2*s)=vaddw_s16(*dv.add(2*s),vget_low_s16(v));
        *dv.add(2*s+1)=vaddw_high_s16(*dv.add(2*s+1),v);
    });
}

/// A full pair shares each key chunk. The last odd or partial batch uses the
/// same transform, digit pairs and exact recovery with zero-padded columns.
unsafe fn sums_batches<const B: usize>(
    words: [&[(*const u8, usize); LANES]; B], a: &SmsMatrix,
    nib: &mut [uint8x16_t; GROUPS], xs: &mut [[int16x8_t; N]; SWEEP],
    sc: &mut [int16x8_t; GROUPS], acc: [&mut [int64x2_t]; B],
    narrowed: &mut [NarrowedDigits; 2], mut y: [&mut inverse::Row; B],
    dev: [&mut [int32x4_t]; B], dev16: [&mut [int16x8_t]; B],
) {
    for t in 0..B {
        dev16[t].fill(vdupq_n_s16(0));
        for s in 0..N {
            acc[t][idx(s,0)..][..4].fill(vdupq_n_s64(0));
        }
    }
    for e in (0..a.elements).step_by(CHUNK) {
        let end=(e+CHUNK).min(a.elements);
        let count=(end-e).div_ceil(LOCK)*LOCK;
        let keys=a.data.as_ptr().add(e/LOCK*N*ROWS*LOCK);
        for t in 0..B {
            for (i,x) in xs.iter_mut().take(count).enumerate() {
                if i+PF_L1 < count { prefetch_words_l1(words[t],e,i+PF_L1); }
                let ahead=i+PF_T;
                if ahead < count {
                    prefetch_words(words[t],e,ahead);
                } else if t+1 < B {
                    prefetch_words(words[t+1],e,ahead-count);
                } else {
                    prefetch_words(words[0],end,ahead-count);
                }
                let at=pass_words(words[t],a.elements,e,i);
                indices_asm(&at,nib);
                forward::forward17497(nib,sc,x);
            }
            sink::sink_terminal::<true>(xs,keys,acc[t],count/LOCK,&mut narrowed[t]);
        }
        let c=e/CHUNK;
        for t in 0..B {
            let ctx=Repair {words:words[t],a,c};
            for d in (0..DIGITS).step_by(2) {
                let inputs=[&narrowed[t][d],&narrowed[t][d+1]];
                digit_pair(inputs,[&mut *y[t],&mut xs[0]],d,&ctx,dev[t],dev16[t]);
            }
            if (c+1)%FLUSH==0||end==a.elements {
                flush16(dev[t],dev16[t]);
            }
        }
    }
    for t in 0..B {
        inverse::inverse_io::<1,true>([&mut xs[0]],
             |_,s| sink::narrow_digit(acc[t],s,0),
             |_,s,raw,k| y[t][s]=inverse::center(raw,k));
    }
}

pub struct SmsMatrix {
    pub elements: usize,
    pub data: std::borrow::Cow<'static, [i16]>,
    /// `mean_residues[(c DIGITS + d) N + coefficient]`, followed by the base bias row.
    pub mean_residues: std::borrow::Cow<'static, [i16]>,
    /// `sum_{d, c} W_d mean_{d,c} mod M`, by coefficient.
    pub mu: std::borrow::Cow<'static, [u32]>,
    /// The digit rows in the coefficient domain, `digits[(m DIGITS + d) N + coefficient]`
    /// (`|digit| <= 42`), read only by [`repair`].
    pub digits: std::borrow::Cow<'static, [i8]>,
    /// The exact integer mean `floor(S1 / 2)` of each chunk's digit sums,
    /// `mean_int[(c DIGITS + d) N + coefficient]`.
    pub mean_int: std::borrow::Cow<'static, [i32]>,
    /// Per chunk and digit, `P - B` (0 if `B >= P`): a centered residue at least this large in
    /// magnitude is ambiguous and recomputed exactly ([`repair`]); below it, it is the only
    /// value in `[-B, B]` with its residue.
    pub threshold: std::borrow::Cow<'static, [i16]>,
    /// The smallest recovery margin `(B - 1/2) / sigma` in standard deviations.
    pub margin: f64,
    /// Hoeffding union bound on one column's reconstruction failing, for uniform random bits.
    pub column_failure: f64,
}

static KEY: std::sync::OnceLock<(usize, usize, usize)> = std::sync::OnceLock::new();

/// Maps the key image for [`SmsMatrix::from_images`]. With `LABINIUS_KEY_IN_PLACE` set, or when
/// the executable cannot be mapped that way, the loader's mapping is read instead.
pub fn map_key(image: &'static [u8]) {
    if image.is_empty() || std::env::var_os("LABINIUS_KEY_IN_PLACE").is_some() {
        return;
    }
    if let Some(at) = map_image(image) {
        let _ = KEY.set((image.as_ptr() as usize, at, image.len()));
    }
}

/// `image` (bytes of this executable's file) mapped from `/proc/self/exe` at an address congruent
/// to its file offset modulo 2 MiB, with `MADV_HUGEPAGE`; `None` if anything is not as expected.
/// [`map_key`]'s mapping of `image`, if there is one.
pub(super) fn key_copy(image: &'static [u8]) -> Option<&'static [u8]> {
    // SAFETY: the mapping holds `len` bytes of the read-only executable and is never unmapped.
    KEY.get().filter(|(src, _, len)| *src == image.as_ptr() as usize && *len == image.len())
        .map(|&(_, at, len)| unsafe { core::slice::from_raw_parts(at as *const u8, len) })
}

/// Work a commit thread does between two of its batch pairs: called with the thread's index and
/// the number of pairs it has finished. The prover's output uses it to pre-fault the proof file a
/// piece at a time ([`commit`] keeps every core busy from its first microsecond to its last, so
/// there is no idle core to do that on).
pub static BETWEEN: std::sync::OnceLock<Box<dyn Fn(usize, usize) + Send + Sync>> = std::sync::OnceLock::new();

impl SmsMatrix {
    /// The matrix from build-time images of [`matrix`]`(elements)`: `data`, `mean_residues`
    /// (i16) and `mu` (u32), little-endian, and `meta` = margin and column failure bound (f64).
    pub fn from_images(data: &'static [u8], means: &'static [u8], mu: &'static [u8], meta: &'static [u8], digits: &'static [u8], mean_int: &'static [u8], threshold: &'static [u8], elements: usize) -> Option<SmsMatrix> {
        let chunks = elements.div_ceil(CHUNK);
        let data = key_copy(data).unwrap_or(data);
        let data = view::<i16>(data, ROWS * elements.div_ceil(LOCK) * LOCK * N)?;
        let mean_residues = view::<i16>(means, (chunks * DIGITS + 1) * N)?;
        let mu = view::<u32>(mu, N)?;
        let digits = view::<i8>(digits, elements * DIGITS * N)?;
        let mean_int = view::<i32>(mean_int, chunks * DIGITS * N)?;
        let threshold = view::<i16>(threshold, chunks * DIGITS)?;
        if meta.len() != 16 {
            return None;
        }
        let margin = f64::from_le_bytes(meta[..8].try_into().ok()?);
        let column_failure = f64::from_le_bytes(meta[8..].try_into().ok()?);
        if !(margin >= MIN_MARGIN && column_failure <= MAX_COLUMN_FAILURE) {
            return None;
        }
        use std::borrow::Cow::Borrowed;
        Some(SmsMatrix { elements, data: Borrowed(data), mean_residues: Borrowed(mean_residues), mu: Borrowed(mu), digits: Borrowed(digits), mean_int: Borrowed(mean_int), threshold: Borrowed(threshold), margin, column_failure })
    }

    /// The seven images [`SmsMatrix::from_images`] reads.
    pub fn images(&self) -> [Vec<u8>; 7] {
        let mut meta = self.margin.to_le_bytes().to_vec();
        meta.extend_from_slice(&self.column_failure.to_le_bytes());
        [
            self.data.iter().flat_map(|v| v.to_le_bytes()).collect(),
            self.mean_residues.iter().flat_map(|v| v.to_le_bytes()).collect(),
            self.mu.iter().flat_map(|v| v.to_le_bytes()).collect(),
            meta,
            self.digits.iter().map(|&v| v as u8).collect(),
            self.mean_int.iter().flat_map(|v| v.to_le_bytes()).collect(),
            self.threshold.iter().flat_map(|v| v.to_le_bytes()).collect(),
        ]
    }

    #[inline]
    fn affine_base(&self) -> &[i16; N] {
        self.mean_residues[self.elements.div_ceil(CHUNK) * DIGITS * N..].try_into().unwrap()
    }

    #[inline]
    fn mean_residues(&self, c: usize, d: usize) -> &[i16] {
        &self.mean_residues[(c * DIGITS + d) * N..][..N]
    }
}

/// `acc += W_d e` in `R`, `acc` and `e` by coefficient.
fn add_weighted(acc: &mut [i64], d: usize, e: &[i64]) {
    let (u, v) = lattice::WEIGHTS[d];
    let (u, v) = (u as i64, v as i64);
    for m in 0..N / 2 {
        acc[m] += u * e[m];
        acc[m + N / 2] += v * e[m];
    }
    for m in N / 2..N {
        acc[m - N / 2] -= v * e[m];
        acc[m] += (u + v) * e[m];
    }
}

/// The SMS matrix over `elements` elements, built on `workers` threads.
pub fn matrix(elements: usize, workers: usize) -> SmsMatrix {
    let p = P1;
    // coefficient rows: A mod p centered, then the four digit rows
    let mut raw = vec![0i16; ROWS * N * elements];
    for_blocks(&mut raw, ROWS * N, 1, workers, |first, block| {
        let mut c = vec![0u128; N];
        for (e, rows) in block.chunks_exact_mut(ROWS * N).enumerate() {
            crate::rq::ajtai_element(MODULUS, elements, first + e, &mut c);
            for (o, &v) in rows[..N].iter_mut().zip(&c) {
                *o = centered((v % p as u128) as i64, p);
            }
            element_digits(&c, &mut rows[N..]);
        }
    });
    // chunk moments
    let chunks = elements.div_ceil(CHUNK);
    let mut moments = vec![0i64; chunks * DIGITS * 2 * N];
    for_blocks(&mut moments, 2 * N, 1, workers, |first, block| {
        for (i, out) in block.chunks_exact_mut(2 * N).enumerate() {
            let (c, d) = ((first + i) / DIGITS, (first + i) % DIGITS);
            let (s1, s2) = out.split_at_mut(N);
            for m in c * CHUNK..((c + 1) * CHUNK).min(elements) {
                moment_rows(&raw[(ROWS * m + 1 + d) * N..][..N], s1, s2);
            }
        }
    });
    // Per chunk and digit, the recovery bound `B`: the largest `ceil(Z sigma + 1/2)` over the
    // coefficients, `Z` = [`BUILD_MARGIN`]. A deviation `S - mean` within `[-B, B]` is recovered
    // exactly: from its residue when that is below `P - B` in magnitude, else by [`repair`].
    let mut margin = f64::INFINITY;
    let mut column_failure = 0f64;
    let mut mean_residues = vec![0i16; (chunks * DIGITS + 1) * N];
    let mut mean_int = vec![0i32; chunks * DIGITS * N];
    let mut threshold = vec![0i16; chunks * DIGITS];
    let mut mu = vec![0i64; N];
    for c in 0..chunks {
        for d in 0..DIGITS {
            let (s1, s2) = moments[(c * DIGITS + d) * 2 * N..][..2 * N].split_at(N);
            let mut mean = vec![0i64; N];
            let mut bound = 0i64;
            for k in 0..N {
                // mean s1 / 2, variance s2 / 4
                mean[k] = s1[k].div_euclid(2);
                let sigma = (s2[k] as f64 / 4.0).sqrt();
                bound = bound.max((BUILD_MARGIN * sigma + 0.5).ceil() as i64 + 1);
                mean_residues[(c * DIGITS + d) * N + k] = centered(mean[k], p);
                mean_int[(c * DIGITS + d) * N + k] = i32::try_from(mean[k]).expect("a chunk mean fits i32");
            }
            for k in 0..N {
                let sigma = (s2[k] as f64 / 4.0).sqrt();
                if sigma > 0.0 {
                    let z = (bound as f64 - 0.5) / sigma;
                    margin = margin.min(z);
                    column_failure += 2.0 * (-z * z / 2.0).exp();
                }
            }
            threshold[c * DIGITS + d] = (p as i64 - bound).max(0) as i16;
            add_weighted(&mut mu, d, &mean);
        }
    }
    assert!(margin >= MIN_MARGIN, "SMS recovery margin {margin} below {MIN_MARGIN}");
    assert!(column_failure <= MAX_COLUMN_FAILURE, "SMS column failure bound {column_failure:e} above {MAX_COLUMN_FAILURE:e}");
    let digits: Vec<i8> = (0..elements * DIGITS * N)
        .map(|i| {
            let (m, rest) = (i / (DIGITS * N), i % (DIGITS * N));
            i8::try_from(raw[(ROWS * m + 1) * N + rest]).expect("a digit fits i8")
        })
        .collect();
    let mu = mu.into_iter().map(|v| v.rem_euclid(TAIL as i64) as u32).collect();
    // the transformed rows, eight elements per vector
    let mut data = vec![0i16; elements.div_ceil(LOCK) * N * ROWS * LOCK];
    let raw = &raw;
    for_blocks(&mut data, N * ROWS * LOCK, 1, workers, |first, block| {
        let mut lanes = vec![[0i16; 8]; N];
        let lanes: &mut [[i16; 8]; N] = (&mut lanes[..]).try_into().unwrap();
        for (g, batch) in block.chunks_exact_mut(N * ROWS * LOCK).enumerate() {
            let base = (first + g) * LOCK;
            let here = (elements - base).min(LOCK);
            for r in 0..ROWS {
                for (j, slot) in lanes.iter_mut().enumerate() {
                    for (e, s) in slot.iter_mut().enumerate() {
                        *s = if e < here { raw[(ROWS * (base + e) + r) * N + j] } else { 0 };
                    }
                }
                super::transform_general(PB, lanes);
                for (j, l) in lanes.iter().enumerate() {
                    // The weighted witness front multiplies this quarter by its
                    // public scale. Cancel it on all transformed key rows.
                    let scale = KEY_SCALE * i64::from(forward::QUARTER_INVERSE[j / (N / 4)]);
                    for e in 0..here {
                        batch[(j * ROWS + r) * LOCK + e] = -centered(l[e] as i64 * scale, p);
                    }
                }
            }
        }
    });
    apply_affine_bias(&data, elements, &mut mean_residues);
    use std::borrow::Cow::Owned;
    SmsMatrix { elements, data: Owned(data), mean_residues: Owned(mean_residues), mu: Owned(mu), digits: Owned(digits), mean_int: Owned(mean_int), threshold: Owned(threshold), margin, column_failure }
}

/// Invert gamma times a folded-scaled key row sum. The result is a
/// coefficient-domain bias, using the same folded inverse as digit recovery.
fn coefficient_bias(slot_sum: &[i64; N]) -> [i16; N] {
    let mut out = [0; N];
    unsafe {
        let mut scratch = [vdupq_n_s16(0); N];
        inverse::inverse_io::<1, true>([&mut scratch],
            |_, s| vdupq_n_s16(centered(slot_sum[s] * i64::from(forward::AFFINE_BIAS[s]), P1)),
            |_, s, raw, k| out[s] = vgetq_lane_s16::<0>(inverse::center(raw, k)));
    }
    out
}

/// Fix only the folded residue means and base. The integer means and the
/// original repair still describe the unshifted binary witness.
fn apply_affine_bias(data: &[i16], elements: usize, means: &mut [i16]) {
    let chunks = elements.div_ceil(CHUNK);
    let mut base = [0i64; N];
    for c in 0..chunks {
        let begin = c * CHUNK;
        let end = ((c + 1) * CHUNK).min(elements);
        assert_eq!(begin % LOCK, 0);
        let first = begin / LOCK;
        let last = end.div_ceil(LOCK);
        let mut sums = [[0i64; N]; ROWS];
        for tile in data[first * N * ROWS * LOCK..last * N * ROWS * LOCK].chunks_exact(N * ROWS * LOCK) {
            // The existing data builder zeroes nonexistent key elements in a tile.
            for (s, slot) in tile.chunks_exact(ROWS * LOCK).enumerate() {
                for (r, keys) in slot.chunks_exact(LOCK).enumerate() {
                    sums[r][s] += keys.iter().map(|&x| i64::from(x)).sum::<i64>();
                }
            }
        }
        for s in 0..N {
            base[s] += sums[0][s];
        }
        for d in 0..DIGITS {
            let delta = coefficient_bias(&sums[d + 1]);
            let row = &mut means[(c * DIGITS + d) * N..][..N];
            for s in 0..N {
                row[s] = centered(i64::from(row[s]) + i64::from(delta[s]), P1);
            }
        }
    }
    means[chunks * DIGITS * N..][..N].copy_from_slice(&coefficient_bias(&base));
}

/// `324^-1 mod p` (`324 = 2^2 3^4`, [`super::FOLD`], the product of the radices), carried by every
/// transformed key row: the slot sums then carry it too, and [`super::inverse_folded`] (no `1 / r`)
/// inverts them to the same coefficients as [`super::inverse`] of the unscaled sums. The
/// certificate's moments, the means and `mu` are of the coefficient rows and do not change; only
/// the key image does.
const KEY_SCALE: i64 = crate::ntt::pow_mod(super::FOLD as u64, P1 as u64 - 2, P1 as u64) as i64;
const _: () = assert!(KEY_SCALE * super::FOLD as i64 % P1 as i64 == 1 && KEY_SCALE == 17443);

/// What [`repair`] needs at a chunk end: the batch's column words, the matrix and the chunk.
struct Repair<'a> {
    words: &'a [(*const u8, usize); LANES],
    a: &'a SmsMatrix,
    c: usize,
}

/// The flagged lanes of slot `s`'s deviations `v` (digit `d`) recomputed exactly and added to
/// their `dev` lanes; returned with those lanes zeroed, so the caller's ordinary sum skips them.
#[cold]
#[inline(never)]
unsafe fn repair_lanes(ctx: &Repair, d: usize, s: usize, v: int16x8_t, flag: uint16x8_t, dv: *mut int32x4_t) -> int16x8_t {
    let mut lanes = [0i16; 8];
    vst1q_s16(lanes.as_mut_ptr(), v);
    let mut flags = [0u16; 8];
    vst1q_u16(flags.as_mut_ptr(), flag);
    let mut sums = [[0i32; 4]; 2];
    vst1q_s32(sums[0].as_mut_ptr(), *dv.add(2 * s));
    vst1q_s32(sums[1].as_mut_ptr(), *dv.add(2 * s + 1));
    for lane in 0..8 {
        if flags[lane] != 0 {
            let exact = repair(ctx.words[lane], ctx.a, ctx.c, d, s);
            debug_assert_eq!((exact - lanes[lane] as i64).rem_euclid(P1 as i64), 0, "the exact deviation has the residue's class");
            sums[lane / 4][lane % 4] += i32::try_from(exact).expect("a chunk deviation fits i32");
            lanes[lane] = 0;
        }
    }
    *dv.add(2 * s) = vld1q_s32(sums[0].as_ptr());
    *dv.add(2 * s + 1) = vld1q_s32(sums[1].as_ptr());
    vld1q_s16(lanes.as_ptr())
}

/// Front padding of [`repair`]'s reversed digit row: at least `N` and a multiple of 16.
const REPAIR_PRE: usize = 656;

/// `sum` of the signed byte products of `a` and `b` in four `i32` lanes (`SDOT`).
#[inline(always)]
unsafe fn sdot(mut acc: int32x4_t, a: int8x16_t, b: int8x16_t) -> int32x4_t {
    core::arch::asm!("sdot {acc:v}.4s, {a:v}.16b, {b:v}.16b", acc = inout(vreg) acc, a = in(vreg) a, b = in(vreg) b,
        options(pure, nomem, nostack, preserves_flags));
    acc
}

/// The exact deviation `S - mean` of coefficient `k` of digit `d`'s chunk-`c` sum
/// `S = sum_m (L_{d,m} s_m)[k]` over the chunk's elements `m`, for the column whose element `m`
/// has its four witness words at `col.0 + m col.1` (coefficient `4 q + j` is bit `q` of word `j`).
/// Coefficient `k` of `X^i L` is `L[k - i] - L[k + 648 - i] - L[k + 972 - i]` for `k < 324` and
/// `L[k - i] + L[k + 324 - i]` for `k >= 324` (`L` zero outside `0..648`), so per element the
/// weights of the 512 witness coefficients are windows of the reversed digit row.
#[cold]
#[inline(never)]
pub unsafe fn repair(col: (*const u8, usize), a: &SmsMatrix, c: usize, d: usize, k: usize) -> i64 {
    const PRE: usize = REPAIR_PRE;
    const _: () = assert!(PRE >= N && PRE % 16 == 0 && 3 * (lattice::MAX_DIGIT_ABS as i32) <= i8::MAX as i32);
    // buf[PRE + j] = L[N - 1 - j]; zero elsewhere, so L[x] = buf[PRE + N - 1 - x] for any x the
    // windows reach (x in -511 .. 1158)
    let mut buf = [0i8; PRE + N + 512 + 16];
    let mut mask = [0i8; 512];
    let bits: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
    let bits = vld1q_u8(bits.as_ptr());
    let start = c * CHUNK;
    let end = ((c + 1) * CHUNK).min(a.elements);
    let (o1, o2, o3) = if k < N / 2 {
        (PRE + N - 1 - k, PRE - 1 - k, PRE - (N / 2 + 1) - k)
    } else {
        (PRE + N - 1 - k, PRE + N / 2 - 1 - k, 0)
    };
    let mut acc = vdupq_n_s32(0);
    for m in start..end {
        let w = col.0.add(m * col.1);
        let wv: [uint8x16_t; 4] = core::array::from_fn(|j| vld1q_u8(w.add(16 * j)));
        // mask[4 q + j] = -1 where bit q of word j is set
        for ch in 0..8u8 {
            let idx = vcombine_u8(vdup_n_u8(2 * ch), vdup_n_u8(2 * ch + 1));
            let v = uint8x16x4_t(
                vtstq_u8(vqtbl1q_u8(wv[0], idx), bits),
                vtstq_u8(vqtbl1q_u8(wv[1], idx), bits),
                vtstq_u8(vqtbl1q_u8(wv[2], idx), bits),
                vtstq_u8(vqtbl1q_u8(wv[3], idx), bits),
            );
            vst4q_u8(mask.as_mut_ptr().add(64 * ch as usize) as *mut u8, v);
        }
        let l = a.digits.as_ptr().add((m * DIGITS + d) * N);
        for t in 0..N / 8 {
            let v = vrev64_s8(vld1_s8(l.add(8 * t)));
            vst1_s8(buf.as_mut_ptr().add(PRE + N - 8 - 8 * t), v);
        }
        let b = buf.as_ptr();
        for v in 0..32 {
            let i = 16 * v;
            let w1 = vld1q_s8(b.add(o1 + i));
            let wt = if k < N / 2 {
                vsubq_s8(vsubq_s8(w1, vld1q_s8(b.add(o2 + i))), vld1q_s8(b.add(o3 + i)))
            } else {
                vaddq_s8(w1, vld1q_s8(b.add(o2 + i)))
            };
            acc = sdot(acc, wt, vld1q_s8(mask.as_ptr().add(i)));
        }
    }
    // the masks are -1: acc holds -S
    -(vaddlvq_s32(acc)) - a.mean_int[(c * DIGITS + d) * N + k] as i64
}

#[repr(C)]
struct Scratch {
    xs: [[int16x8_t; N]; SWEEP],
    /// The transform scratch: the table front and levels 4-5 run here (L1-resident, reused for every
    /// transform) and level 6 writes the sweep buffer out of place ([`pass_d_out`]).
    sc: [int16x8_t; GROUPS],
    acc: [int64x2_t; ROWS * 4 * N],
    dev: [int32x4_t; DIGITS * 2 * N],
    acc2: [int64x2_t; ROWS * 4 * N],
    narrowed: [NarrowedDigits; 2],
    dev2: [int32x4_t; DIGITS * 2 * N],
    /// The 16-bit deviation sums of the two batches between [`flush16`]s.
    dev16: [[int16x8_t; DIGITS * N]; 2],
    y2: [int16x8_t; N],
    nib: [uint8x16_t; N / 4],
    y: [int16x8_t; N],
    tail: [[i64; LANES]; N],
}

const ARENA: usize = 4 << 20;
const _: () = assert!(core::mem::size_of::<Scratch>() <= ARENA, "the scratch fits the arena");

struct Arena(*mut Scratch);

impl Arena {
    fn layout() -> std::alloc::Layout {
        std::alloc::Layout::from_size_align(ARENA.max(core::mem::size_of::<Scratch>()), core::mem::align_of::<Scratch>())
            .expect("the scratch layout")
    }

    fn new() -> Self {
        let layout = Self::layout();
        let p = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Scratch;
        if p.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        Arena(p)
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        unsafe { std::alloc::dealloc(self.0 as *mut u8, Self::layout()) }
    }
}

#[inline]
fn crt(r: u32, t: i64) -> u64 {
    const INV: u64 = {
        // 17497^-1 mod M by the extended Euclidean algorithm
        let (mut a, mut b) = (P1 as i64, TAIL as i64);
        let (mut x0, mut x1) = (1i64, 0i64);
        while b != 0 {
            let q = a / b;
            (a, b) = (b, a - q * b);
            (x0, x1) = (x1, x0 - q * x1);
        }
        assert!(a == 1);
        x0.rem_euclid(TAIL as i64) as u64
    };
    const _: () = assert!(P1 as u64 * INV % TAIL as u64 == 1);
    const _: () = assert!(P1 < TAIL && MODULUS < 1 << 63);
    let k = (t - r as i64).rem_euclid(TAIL as i64) as u64 * INV % TAIL as u64;
    r as u64 + P1 as u64 * k
}

pub fn commit(values: &[B128], a: &SmsMatrix, workers: usize, q: u128, out: &mut [u8], hook: bool) {
    let len = 4 * a.elements;
    assert_eq!(values.len() % len, 0);
    let columns = values.len() / len;
    // `MODULUS < 2^40`: five wire bytes per coefficient, a constant so the stores are fixed-size.
    const W: usize = 5;
    const _: () = assert!(MODULUS < 1 << (8 * W) && MODULUS >= 1 << (8 * (W - 1)));
    assert_eq!(crate::rq::coefficient_bytes(q), W);
    let width = W;
    assert_eq!(out.len(), columns * N * width);
    for_blocks(out, N * width, LANES, workers, |first, block| unsafe {
        pin_worker(first * workers / columns);
        let arena = Arena::new();
        let Scratch { xs, sc, acc, dev, acc2, dev2, dev16, narrowed, y2, nib, y, tail } = &mut *arena.0;
        let p = P1 as i16;
        let base_bias = a.affine_base();
        let count = block.len() / (N * width);
        let batch_words = |b: usize| -> [(*const u8, usize); LANES] {
            let col0 = first + LANES * b;
            let here = (count - LANES * b).min(LANES);
            core::array::from_fn(|c| {
                if c < here {
                    (values[(col0 + c) * len..].as_ptr() as *const u8, 64)
                } else {
                    (ZERO_WORDS.as_ptr() as *const u8, 0)
                }
            })
        };
        let batches = count.div_ceil(LANES);
        let mut targets: Vec<&mut [u8]> = block.chunks_mut(LANES * N * width).collect();
        for b in 0..batches {
            // pairs of batches share one key sweep; the second one's results wait in `*2`
            if b % 2 == 0 {
                dev.fill(vdupq_n_s32(0));
                if b + 1 < batches {
                    dev2.fill(vdupq_n_s32(0));
                    let (w0, w1) = (batch_words(b), batch_words(b + 1));
                    let [d16a, d16b] = dev16;
                    sums_batches::<2>([&w0, &w1], a, nib, xs, sc,
                        [&mut acc[..], &mut acc2[..]], narrowed, [&mut *y, &mut *y2],
                        [&mut dev[..], &mut dev2[..]], [&mut d16a[..], &mut d16b[..]]);
                } else {
                    sums_batches::<1>([&batch_words(b)], a, nib, xs, sc,
                        [&mut acc[..]], narrowed, [&mut *y], [&mut dev[..]], [&mut dev16[0][..]]);
                }
            } else {
                core::mem::swap(dev, dev2);
                core::mem::swap(y, y2);
            }
            let target = &mut *targets[b];
            // The base row's centered residues (`|x| <= (p - 1) / 2`, [`super::inverse`]) to
            // `[0, p)` lane-wise, eight columns per vector: `+ p` where negative, as `rem_euclid`.
            let pv = vdupq_n_s16(p);
            let mut base = [[0u16; LANES]; N];
            for (k, b) in base.iter_mut().enumerate() {
                // Both centered terms are within 8748. One conditional +p normalizes.
                let v = vsubq_s16(y[k], vld1q_dup_s16(base_bias.as_ptr().add(k)));
                let v = vaddq_s16(v, vandq_s16(vreinterpretq_s16_u16(vcltzq_s16(v)), pv));
                vst1q_u16(b.as_mut_ptr(), vreinterpretq_u16_s16(v));
            }
            // `tail = mu + sum_d W_d dev_d` ([`add_weighted`]'s map) for the eight columns at
            let tail = &mut *tail;
            for k in 0..N / 2 {
                let h = k + N / 2;
                let mut lo = [vdupq_n_s64(a.mu[k] as i64); 4];
                let mut hi = [vdupq_n_s64(a.mu[h] as i64); 4];
                for d in 0..DIGITS {
                    let (u, v) = lattice::WEIGHTS[d];
                    let w = u + v;
                    for half in 0..2 {
                        let x = dev[d * 2 * N + 2 * k + half];
                        let y = dev[d * 2 * N + 2 * h + half];
                        let (xl, yl) = (vget_low_s32(x), vget_low_s32(y));
                        let (i, j) = (2 * half, 2 * half + 1);
                        lo[i] = vmlal_n_s32(lo[i], xl, u);
                        lo[j] = vmlal_high_n_s32(lo[j], x, u);
                        lo[i] = vmlsl_n_s32(lo[i], yl, v);
                        lo[j] = vmlsl_high_n_s32(lo[j], y, v);
                        hi[i] = vmlal_n_s32(hi[i], xl, v);
                        hi[j] = vmlal_high_n_s32(hi[j], x, v);
                        hi[i] = vmlal_n_s32(hi[i], yl, w);
                        hi[j] = vmlal_high_n_s32(hi[j], y, w);
                    }
                }
                for q in 0..4 {
                    vst1q_s64(tail[k].as_mut_ptr().add(2 * q), lo[q]);
                    vst1q_s64(tail[h].as_mut_ptr().add(2 * q), hi[q]);
                }
            }
            // a partial batch has fewer than eight columns in `target`: only those lanes are written
            for (c, column) in target.chunks_exact_mut(N * width).enumerate() {
                let (slots, _) = column.as_chunks_mut::<W>();
                for (k, slot) in slots.iter_mut().enumerate() {
                    let v = crt(base[k][c] as u32, tail[k][c]);
                    slot[..4].copy_from_slice(&(v as u32).to_le_bytes());
                    slot[4] = (v >> 32) as u8;
                }
            }
            if b % 2 == 1 && hook {
                if let Some(between) = super::sms::BETWEEN.get() {
                    between(first * workers / columns, (b + 1) / 2);
                }
            }
        }
    });
}

