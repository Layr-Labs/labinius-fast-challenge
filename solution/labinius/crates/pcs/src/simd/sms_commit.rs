//! One-witness-NTT commitment modulo 9721 * 55 * 2^16.
//! Five public digit banks of the Eisenstein-pair codec (weights in Z[w], w = X^324) carry the
//! tail; every digit class vanishes at two evaluations modulo 487, so the digit sums of a chunk
//! are recovered from their residues modulo 9721 by zero-syndrome decoding, with exact dot
//! products on demand. The table is always read fresh.
//! Split16 totals preserve the integer result until reduction modulo55*2^16.
use super::*;
use crate::simd::ntt::gen_small;
#[path="sms_phi24_source_bounds.rs"]pub(crate)mod source_bounds;
/// The five-digit Eisenstein-pair codec with zero-syndrome shaping, and its recovery.
#[path="sms_pair_codec.rs"]pub mod pair_codec;
#[path="sms_side_decode.rs"]pub mod side_decode;

pub const P: u16 = 9721;
pub use crate::repair176_runtime::{Public as RepairPublic,Key as RepairKeys};
pub const TAIL_MODULUS:u32=pair_codec::M as u32;
pub const MODULUS:u128=P as u128*TAIL_MODULUS as u128;
pub const STREAMS:usize=6;
pub const DIGITS:usize=STREAMS-1;
const _: () = assert!(DIGITS == pair_codec::DIGITS && side_decode::P == P as i32);
pub const fn digit_weight(d:usize)->(i32,i32){let(u,v)=pair_codec::WEIGHTS[d];(u as i32,v as i32)}
// Digits 0..3 use exact signed word weights; the fifth adds its high-word correction. Certify
// the specialization at compile time.
const _: () = {
    let mut d=0;
    while d<DIGITS {
        let (u,v)=digit_weight(d);
        let weights=[u,v,u+v];
        let mut k=0;
        while k<3 {
            let x=weights[k];
            if d<4 {assert!(x>=i16::MIN as i32 && x<=i16::MAX as i32);}
            let high=(x-x as i16 as i32)/65536;
            assert!(high>=i16::MIN as i32 && high<=i16::MAX as i32);
            k+=1;
        }
        d+=1;
    }
};
/// Pair batches per reconstruction chunk; the build certifies the wrong-accept bound of the
/// public matrix's chunks (`SmsKeyData::risk_per_column`).
pub const CHUNK_PAIRS: usize = 208;
/// `repair.limits` holds, per digit and chunk, the two side syndromes of the integer chunk mean
/// for each of the four classes (`side_decode::mean_side`).
pub const LIMIT_ROWS: usize = 8;
const FOLD_PAIRS:usize=80;
fn folds_in_chunk(np:usize,c:usize)->usize{let r=chunk_range(np,c);(r.end-r.start).div_ceil(FOLD_PAIRS)}
fn folds_in_range(np:usize,r:core::ops::Range<usize>)->usize{(chunk_at(np,r.start)..chunk_at(np,r.end)).map(|c|folds_in_chunk(np,c)).sum()}
/// The index of the chunk that starts at pair batch `b` (a chunk boundary; `np` gives the count).
fn chunk_at(np:usize,b:usize)->usize{let hl=np/2;b/hl*chunks_per_half(np)+(b%hl).div_ceil(CHUNK_PAIRS)}
/// Chunks of each half column: [`CHUNK_PAIRS`] pair batches each and a shorter last one, so
/// that every chunk lies in one half (the commitment's work units are halves).
pub const fn chunks_per_half(np: usize) -> usize {
    (np / 2).div_ceil(CHUNK_PAIRS)
}
/// Chunks of a column of `elements` ring elements.
pub const fn chunk_count(elements: usize) -> usize {
    2 * chunks_per_half(elements / 2)
}
/// The pair batches of chunk `c` of a column of `np` pair batches.
pub fn chunk_range(np: usize, c: usize) -> core::ops::Range<usize> {
    let (h, l) = (c / chunks_per_half(np), c % chunks_per_half(np));
    let start = h * (np / 2) + l * CHUNK_PAIRS;
    start..(start + CHUNK_PAIRS).min((h + 1) * (np / 2))
}
/// Digits reconstructed per chunk: all of them.
pub const CHUNKED: usize = DIGITS;
/// Entries of [`SmsKeys::mur`] for `elements` ring elements per column.
pub const fn mur_len(elements: usize) -> usize {
    CHUNKED * chunk_count(elements) * N
}
/// The mean residue of digit `d`, chunk `chunk`, coefficient `coefficient`.
#[inline(always)]
const fn mean_index(d: usize, chunk: usize, coefficient: usize, chunks: usize) -> usize {
    (d * chunks + chunk) * N + coefficient
}
/// Pair batches transformed in lockstep per accumulator read-modify-write.
pub const LOCK: usize = 8;


/// Centered `2^16 mod q`, the weight [`reduce_vec_c`] gives the high half.
const fn r16c(q: u16) -> i32 {
    (65536 % q as i32) - q as i32
}
const fn acc_after_reduce_c(q: u16) -> i64 {
    32768 * (1 + r16c(q).unsigned_abs() as i64)
}
/// [`red16`]'s bias: the largest multiple of q below 2^31.
const fn bias(q: u16) -> i64 {
    ((1i64 << 31) / q as i64) * q as i64
}
// Eight pairs per native MAC step; the public-key certificate checks its L1 bound.
pub const PP: usize = LOCK;
const _: () = {
    // fold_bias is in [0,P); subtracting a centered mean adds at most P/2.
    // The existing per-period accumulator bound therefore covers the new starts.
    assert!(3 * P as i64 / 2 <= acc_after_reduce_c(P));
    assert!(CHUNK_PAIRS % PP == 0 && (PP % LOCK == 0 || LOCK % PP == 0) && CHUNK_PAIRS % LOCK == 0 && LOCK <= 2 * PP);
    assert!((P as i32 - 1) <= gen_small::TwI::<P, true>::IN_BOUND);
};

const fn qinv16(q: u16) -> u32 {
    let q = q as u32;
    let mut x = q;
    let mut i = 0;
    while i < 4 {
        x = x.wrapping_mul(2u32.wrapping_sub(q.wrapping_mul(x))) & 0xffff;
        i += 1;
    }
    x
}
const fn red16_w(q: u16) -> (i32, i32) {
    let wl = (1u32 << 16) % q as u32;
    let wh = ((1u64 << 32) % q as u64) as u32;
    let qi = qinv16(q);
    (
        (wl | (wh << 16)) as i32,
        (((wl * qi) & 0xffff) | (((wh * qi) & 0xffff) << 16)) as i32,
    )
}
/// A representative of `x mod q` with `|r| < 2q`, lane-wise, for `|x| <= bias(q)`.
#[inline(always)]
unsafe fn red16<const Q: u16>(x: __m512i) -> __m512i {
    let (w, wp) = red16_w(Q);
    let y = _mm512_add_epi32(x, _mm512_set1_epi32(bias(Q) as i32));
    let m = _mm512_mullo_epi16(y, _mm512_set1_epi32(wp));
    let r = _mm512_sub_epi16(
        _mm512_mulhi_epu16(y, _mm512_set1_epi32(w)),
        _mm512_mulhi_epu16(m, _mm512_set1_epi16(Q as i16)),
    );
    _mm512_madd_epi16(r, _mm512_set1_epi16(1))
}
// finish_stream only reads accumulators after a fold. Their signed dword
// range is much smaller than red16's general contract. For s=floor(x/4096),
// round(s*13807/32768) approximates x/P closely enough that x-qhat*P is in
// (-P,P). Multiplication and subtraction still give the exact residue.
const FOLDED_RECIP: i16 = (((1i64 << 27) + P as i64 / 2) / P as i64) as i16;
const _: () = {
    assert!(LOCK == PP);
    let a = acc_after_reduce_c(P);
    let max_s = (a + 4095) / 4096;
    let delta = (FOLDED_RECIP as i64 * P as i64 - (1i64 << 27)).abs();
    let error = 4095 + (max_s * delta + 32767) / 32768 + (P as i64 + 1) / 2;
    assert!(max_s <= i16::MAX as i64 && FOLDED_RECIP > 0);
    assert!((max_s * FOLDED_RECIP as i64 + 16384) / 32768 < 32768);
    assert!(error < P as i64);
};

#[inline(always)]
unsafe fn red_folded(x: __m512i) -> __m512i {
    let s = _mm512_srai_epi32::<12>(x);
    let qhat = _mm512_mulhrs_epi16(s, _mm512_set1_epi16(FOLDED_RECIP));
    // The zero high-word weight discards the high words of s and qhat.
    let product = _mm512_madd_epi16(qhat, _mm512_set1_epi32(P as i32));
    _mm512_sub_epi32(x, product)
}

/// Canonical representative in `[0, Q)` via [`red16`].
#[inline(always)]
unsafe fn canon_red16<const Q: u16>(x: __m512i) -> __m512i {
    let r = red16::<Q>(x);
    let q = _mm512_set1_epi32(Q as i32);
    let q2 = _mm512_set1_epi32(2 * Q as i32);
    let r = _mm512_mask_add_epi32(r, _mm512_cmp_epi32_mask(r, _mm512_setzero_si512(), _MM_CMPINT_LT), r, q2);
    _mm512_mask_sub_epi32(r, _mm512_cmp_epi32_mask(r, q, _MM_CMPINT_NLT), r, q)
}
fn zeroed_slice<T>(n: usize) -> Box<[T]> {
    unsafe {
        let l = std::alloc::Layout::array::<T>(n).unwrap();
        let p = std::alloc::alloc_zeroed(l) as *mut T;
        if p.is_null() {
            std::alloc::handle_alloc_error(l)
        }
        Box::from_raw(core::ptr::slice_from_raw_parts_mut(p, n))
    }
}

// =============================================================================================
// public parameters
// =============================================================================================

/// Words of the pair key per lockstep step: one dword per pair batch per slot and stream.
pub const LOCK_WORDS: usize = N * STREAMS * LOCK;

/// The public data the commitment reads: the keys of all streams in the lockstep layout, the
/// digit chunks' centered mean residues, and the total of the means.
pub struct SmsKeys<'a> {
    /// `pairs[(l * N + j) * STREAMS * LOCK + LOCK s + h]`: for lockstep step `l` (ring elements
    /// `2 LOCK l .. 2 LOCK (l + 1)` of every column), slot `j` and stream `s`, the dword of the
    /// stream's NTT-domain keys of ring elements `2 LOCK l + 2h` (low half) and `+ 1` (high half),
    /// centered. Auxiliary streams include the public per-Phi_6-half scale
    /// consumed by `intt_sms_scaled_batch32_9721`; the base stream is unscaled.
    pub pairs: &'a [u32],
    /// `mur[(chunk*N+slot)*DIGITS+d]`: fold bias minus the scaled NTT mean for digit d.
    pub mur: &'a [i32],
    /// Sum of digit/chunk means multiplied by their fixed public weights in the commitment ring.
    pub mu: &'a [u32],
    /// Ring elements per column.
    pub elements: usize,
    pub repair:Option<RepairKeys<'a>>,
    pub parity:Option<crate::repair_class20_runtime::ParityKey<'a>>,
}

/// Owned [`SmsKeys`] together with the certificate of their recovery.
pub struct SmsKeyData {
    pub pairs: Vec<u32>,
    pub mur: Vec<i32>,
    pub mu: Vec<u32>,
    pub elements: usize,
    /// The smallest `((P - 1) / 2) / sigma` over every chunk, digit and coefficient.
    pub margin: f64,
    /// The same per digit, and where each digit's minimum is (chunk, coefficient, |mean|).
    pub margins: [(f64, usize, usize, i64); DIGITS],
    pub repair:RepairPublic,
    /// Unused by the zero-syndrome recovery (kept empty).
    pub parity:crate::repair_class20_runtime::ParityData,
    /// The wrong-accept bound of one column's recovery (`side_decode::lane_class_risk` summed
    /// over every digit, chunk and class), from the exact class covariances of the public digits.
    pub risk_per_column: f64,
    /// The smallest and largest `sqrt(mu / 3)` over the lane-classes (`side_decode::class_mu`).
    pub sigma_range: (f64, f64),
}

impl SmsKeyData {
    pub fn keys(&self) -> SmsKeys<'_> {
        SmsKeys { pairs: &self.pairs, mur: &self.mur, mu: &self.mu, elements: self.elements, repair:Some(self.repair.key()),parity:None }
    }
}

/// `sum_i M(L)[m][i]^k` over the 512 witness coefficients `i` for `k = 1` and `k = 2`, where
/// `M(L)[m][i]` is coefficient `m` of `X^i L mod X^648 - X^324 + 1`. For `m >= 324` it is
/// `L[m - i] + L[m + 324 - i]`, for `m < 324` it is `L[m - i] - L[m + 648 - i] - L[m + 972 - i]`
/// (`L` zero outside `0..648`): each a function of `x = m - i` alone, so both sums are windows of
/// a prefix sum.
fn moment_rows(l: &[i8; N], s1: &mut [i64; N], s2: &mut [i64; N], cross: &mut [i64; N / 2]) {
    let at = |x: i64| -> i64 { if (0..N as i64).contains(&x) { l[x as usize] as i64 } else { 0 } };
    // x runs over -511 ..= 647; index x + 511.
    const W: usize = 512 + N - 1;
    let mut fh = [0i64; W + 1];
    let mut fh2 = [0i64; W + 1];
    let mut fl = [0i64; W + 1];
    let mut fl2 = [0i64; W + 1];
    // Coefficient m + 324 (m < 324) of X^i L is `at(x + 324) + at(x + 648)` at the same x = m - i,
    // so the pair's cross moment is a window of the prefix sum of g(x) times that.
    let mut flh = [0i64; W + 1];
    for k in 0..W {
        let x = k as i64 - 511;
        let h = at(x) + at(x + 324);
        let g = at(x) - at(x + 648) - at(x + 972);
        let mate = at(x + 324) + at(x + 648);
        fh[k + 1] = fh[k] + h;
        fh2[k + 1] = fh2[k] + h * h;
        fl[k + 1] = fl[k] + g;
        fl2[k + 1] = fl2[k] + g * g;
        flh[k + 1] = flh[k] + g * mate;
    }
    for m in 0..N {
        // x from m - 511 to m: indices m .. m + 512
        let (a, b) = (m, m + 512);
        if m >= 324 {
            s1[m] += fh[b] - fh[a];
            s2[m] += fh2[b] - fh2[a];
        } else {
            s1[m] += fl[b] - fl[a];
            s2[m] += fl2[b] - fl2[a];
            cross[m] += flh[b] - flh[a];
        }
    }
}

impl SmsKeyData {
    /// The keys of the matrix `a` (`elements * 648` coefficients modulo [`MODULUS`]).
    pub fn build(a: &[u128], elements: usize) -> SmsKeyData {
        use crate::key::CommitmentKey;
        use crate::ring::Modulus;
        assert_eq!(a.len(), elements * N);
        assert!((elements / 4) % LOCK == 0 && ((elements / 4) % CHUNK_PAIRS) % LOCK == 0, "whole lockstep steps per chunk");
        let base = Modulus::ALL.into_iter().find(|m| m.prime() == P).unwrap();
        let len_f162 = 4 * elements;
        let dig = pair_codec::build_digits(a, elements);
        let mut keys = Vec::with_capacity(STREAMS);
        keys.push(CommitmentKey::from_coefficients(len_f162, a, MODULUS, base, &[]));
        for d in 0..DIGITS {
            let c: Vec<u128> = dig.iter().map(|v| (v[d] as i64).rem_euclid(P as i64) as u128).collect();
            keys.push(CommitmentKey::from_coefficients(len_f162, &c, P as u128, base, &[]));
        }
        let steps = elements / (2 * LOCK);
        let mut pairs = vec![0u32; steps * LOCK_WORDS];
        for l in 0..steps {
            let j0 = 2 * LOCK * l;
            let (b, lane) = (j0 / 32, j0 % 32);
            for (s, key) in keys.iter().enumerate() {
                let batch = &key.row(0)[b];
                for j in 0..N {
                    for h in 0..LOCK {
                        // Only auxiliary streams use the preconditioned inverse.
                        // The base stream retains its original commitment encoding.
                        let scale = gen_small::sms_key_scales_9721()[usize::from(j >= N / 2)];
                        let scaled = |v: i16| -> u32 {
                            let inverse=vb::SMS_SCALE_INVERSE[j/162]as i64;
                            let multiplier=if s==0{inverse}else{scale as i64*inverse};
                            let x=(v as i64*multiplier).rem_euclid(P as i64);
                            let centered = if x > (P / 2) as i64 { x - P as i64 } else { x };
                            centered as i16 as u16 as u32
                        };
                        let lo = scaled(batch.v[j][lane + 2 * h]);
                        let hi = scaled(batch.v[j][lane + 2 * h + 1]);
                        pairs[(l * N + j) * STREAMS * LOCK + LOCK * s + h] = lo | (hi << 16);
                    }
                }
            }
        }
        certify_relocated_pairs(&pairs);
        // Chunk moments: the ring elements of chunk `c` ([`chunk_range`]) of every column.
        let chunks = chunk_count(elements);
        let ring = |c: usize| { let r = chunk_range(elements / 2, c); 2 * r.start..2 * r.end };
        let mut mean_residues = vec![0i16; mur_len(elements)];
        let mut mu = vec![0i64; N];
        let mut margin = f64::INFINITY;
        let mut margins = [(f64::INFINITY, 0usize, 0usize, 0i64); DIGITS];
        let half = ((P - 1) / 2) as f64;
        let mut repair=RepairPublic{digits:vec![0i8;DIGITS*elements*N],means:vec![0i32;DIGITS*chunks*N],limits:vec![0i16;LIMIT_ROWS*DIGITS*chunks],margin:f64::INFINITY};
        for d in 0..DIGITS{for e in 0..elements{for m in 0..N{repair.digits[(d*elements+e)*N+m]=dig[e*N+m][d];}}}
        for d in 0..DIGITS {
            let (u, v) = digit_weight(d);
            let (u, v) = (u as i64, v as i64);
            for c in 0..chunks {
                let mut s1 = [0i64; N];
                let mut s2 = [0i64; N];
                let mut cross = [0i64; N / 2];
                for j in ring(c) {
                    let l: [i8; N] = core::array::from_fn(|m| dig[j * N + m][d]);
                    moment_rows(&l, &mut s1, &mut s2, &mut cross);
                }
                // The integer mean (s1 / 2): its residues, its side syndromes, and its weighted
                // total in the ring.
                let mean: [i64; N] = core::array::from_fn(|m| s1[m].div_euclid(2));
                for m in 0..N {
                    let sigma = (s2[m] as f64 / 4.0).sqrt();
                    repair.means[(d*chunks+c)*N+m]=i32::try_from(mean[m]).expect("a chunk mean fits i32");
                    if sigma > 0.0 {
                        let z = (half - 0.5) / sigma;
                        margin = margin.min(z);
                        if z < margins[d].0 {
                            margins[d] = (z, c, m, mean[m].abs());
                        }
                    }
                    let r = mean[m].rem_euclid(P as i64);
                    mean_residues[mean_index(d, c, m, chunks)] = if r > (P as i64 - 1) / 2 { (r - P as i64) as i16 } else { r as i16 };
                }
                let side = side_decode::mean_side(&mean);
                for class in 0..4 {
                    for k in 0..2 {
                        repair.limits[((d * chunks + c) * 4 + class) * 2 + k] = side[class][k];
                    }
                }
                // (u + v w)(a + b w) = (u a - v b) + (v a + (u + v) b) w, w = X^324.
                for m in 0..N / 2 {
                    mu[m] += u * mean[m] - v * mean[m + N / 2];
                    mu[m + N / 2] += v * mean[m] + (u + v) * mean[m + N / 2];
                }
            }
        }
        // The recovery certificate: every class's covariance bound, from the public digits alone.
        let jobs: Vec<(usize, usize)> = (0..DIGITS).flat_map(|d| (0..chunks).map(move |c| (d, c))).collect();
        let mus = std::sync::Mutex::new(Vec::with_capacity(jobs.len()));
        let next = std::sync::atomic::AtomicUsize::new(0);
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(jobs.len());
        std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(&(d, c)) = jobs.get(i) else { break };
                    let rows: Vec<Vec<i8>> = ring(c).map(|e| (0..N).map(|m| dig[e * N + m][d]).collect()).collect();
                    let refs: Vec<&[i8]> = rows.iter().map(|r| r.as_slice()).collect();
                    let mu = side_decode::class_mu(&refs);
                    mus.lock().unwrap().push(mu);
                });
            }
        });
        let table = side_decode::pattern_table();
        let (mut risk_per_column, mut sigma_range) = (0.0, (f64::INFINITY, 0.0f64));
        for mu in mus.into_inner().unwrap().into_iter().flatten() {
            risk_per_column += side_decode::lane_class_risk(mu, &table);
            let s = (mu / 3.0).sqrt();
            sigma_range = (sigma_range.0.min(s), sigma_range.1.max(s));
        }
        let mu=mu.into_iter().map(|v|v.rem_euclid(TAIL_MODULUS as i64) as u32).collect();
        let mur = initial_bias_from_means(&mean_residues, elements);
        let parity = crate::repair_class20_runtime::ParityData { elements, words: Vec::new() };
        SmsKeyData { pairs, mur, mu, elements, margin, margins, repair, parity, risk_per_column, sigma_range }
    }
}

/// Move the public coefficient-mean subtraction into the auxiliary NTT streams.
/// The inverse is preconditioned, so the means carry the same half-ring scales
/// as the auxiliary public keys. All data here depends only on the public matrix.
fn initial_bias_from_means(means: &[i16], elements: usize) -> Vec<i32> {
    let chunks = chunk_count(elements);
    assert_eq!(means.len(), mur_len(elements));
    let scales = gen_small::sms_key_scales_9721();
    let mut out = vec![0i32; mur_len(elements)];
    for chunk in 0..chunks {
        let bias = fold_bias(folds_in_chunk(elements/2,chunk));
        for digit in 0..DIGITS {
            let mut batch = Batch32::zero(Representation::Coefficients);
            for m in 0..N {
                batch.v[m][0] = means[mean_index(digit, chunk, m, chunks)];
            }
            unsafe { gen_small::ntt_gen_batch32::<P>(&mut batch); }
            for slot in 0..N {
                let scale = scales[usize::from(slot >= N / 2)] as i64;
                let value = (batch.v[slot][0] as i64 * scale).rem_euclid(P as i64);
                let centered = if value > (P / 2) as i64 { value - P as i64 } else { value };
                out[(chunk * N + slot) * DIGITS + digit] = bias - centered as i32;
            }
        }
    }
    out
}

// =============================================================================================
// the kernel's sink
// =============================================================================================

/// `v[j][s]`: slot `j`, stream `s`, with sixteen column accumulators.
#[repr(C, align(64))]
pub struct SAcc {
    pub v: [[[i32; 16]; STREAMS]; N],
}

#[repr(C, align(64))]
struct Blk27([i16; 27 * 32]);

/// Fold-back constants as memory operands: the `vpmaddwd` weights `(1, r16c)`, the low-word sign
/// bit, and the old masked correction (unused by the two-uop fold).
///
/// The fold is `vpxord` with `0x8000` and `vpmaddwd` with `(1, r16c)`: flipping bit 15 makes the
/// low word, read as signed, `l - 32768` for the unsigned low word `l`, so the result is
/// `x - 32768 (mod q)` with the same bound as [`reduce_vec_c`] (`|r| <= 32768 (1 + |r16c|)`).
/// Every fold therefore subtracts 32768 from every lane; [`fold_bias`] pre-loads each stream with
/// the total of the folds it will take before its next reset, so the residues come out exact.
#[repr(C, align(64))]
struct Fold([i32; 48]);
static FOLD: Fold = Fold({
    let mut f = [0i32; 48];
    let mut i = 0;
    while i < 16 {
        f[i] = 1 | ((r16c(P) as u16 as i32) << 16);
        f[16 + i] = 0x8000;
        f[32 + i] = r16c(P);
        i += 1;
    }
    f
});

// One slot's stream accumulators, round by round, with plain and folded variants.
include!("sms_slot_gen.rs");
include!("sms_wide16_gen.rs");
include!("sms_wide16_s6_gen.rs");
// The fused final inverse pass of the zero-syndrome digit codec.
include!("sms_syndrome.rs");
// The parent SMS module supplies the identical P9721 slot macros.
const _: () = assert!((STREAMS == 7 || STREAMS == 6) && LOCK == 8);

/// Whether a group step prefetches the next step's witness words into L2.
const INPUT_PREFETCH: bool = false;

const PREFETCH_SLOTS: usize = 7;
/// Key prefetch distance of the wide (16-batch) sink: its loop asm hard-codes 4 rows ahead.
const WIDE_PREFETCH_SLOTS: usize = 4;

// Quarter-scaled witnesses and reciprocal public keys preserve every product.
// The64-pair window retains the baseline's statistical accumulation strategy;
// reset it at each128-pair reconstruction chunk. The public-key check certifies
// an eight-pair interval after a fold, not a worst-case64-pair window.
const _: () = assert!(FOLD_PAIRS % LOCK == 0 && FOLD_PAIRS <= CHUNK_PAIRS);

/// The value stream `s` starts from so that its two-uop folds cancel by its next reset: `32768`
/// per fold, modulo `P`. Count the folds of each actual chunk, including short final chunks.
fn fold_bias(folds: usize) -> i32 {
    (folds as u64 * 32768 % P as u64) as i32
}

/// Every slot of stream `s` set to `v`.
#[target_feature(enable = "avx512f")]
unsafe fn fill_stream(a: &mut SAcc, s: usize, v: i32) {
    let p = (a.v.as_mut_ptr() as *mut __m512i).add(s);
    let x = _mm512_set1_epi32(v);
    for j in 0..N {
        _mm512_store_si512(p.add(STREAMS * j), x);
    }
}

/// The eight-batch lockstep sink:27-slot blocks are staged in L1 and the seven
/// accumulators take all eight products in one read-modify-write, folded back when `RED`.
///
/// `FIRST` starts auxiliary streams from their per-slot public bias. It cancels
/// both the fold-back constants and the scaled NTT of the integer chunk mean.
struct Sink<const RED: bool, const FIRST: bool = false> {
    k: *const u32,
    acc: *mut i32,
    b: *const i32,
}
impl<const RED: bool, const FIRST: bool> vb::SliceSink<LOCK> for Sink<RED, FIRST> {
    #[inline(always)]
    unsafe fn rows(&mut self, blk: usize, w: [*const i16; LOCK], r0: usize, r1: usize) {
        // Every producer uses H contiguous 27-vector blocks in wbuf.
        debug_assert!(w.iter().enumerate().all(|(h, &p)| p == w[0].wrapping_add(32 * 27 * h)));
        sink_rows::<RED, FIRST>(self.k, self.acc, self.b, blk, w[0], r0, r1);
    }
    #[inline(always)]
    unsafe fn rows_blk(&mut self, blk: usize, w0: *const i16) {
        sink_rows::<RED, FIRST>(self.k, self.acc, self.b, blk, w0, 0, 27);
    }
}

/// [`Sink::rows`], one copy for every call site: the transform's hot loop and this body together
/// then fit the half of the decoded-uop cache a hyperthread gets.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn sink_rows<const RED: bool, const FIRST: bool>(kp: *const u32, accp: *mut i32, bias: *const i32, blk: usize, w0: *const i16, r0: usize, r1: usize) {
    let s = Sink::<RED, FIRST> { k: kp, acc: accp, b: bias };
    s.rows_inline(blk, w0, r0, r1);
}

impl<const RED: bool, const FIRST: bool> Sink<RED, FIRST> {
    #[inline(always)]
    unsafe fn rows_inline(&self, blk: usize, w0: *const i16, r0: usize, r1: usize) {
        if STREAMS != 7 {
            // The slot asm below is for seven streams.
            sink8_rows_generic::<RED, FIRST>(self.k, self.acc, self.b, blk, w0, r0, r1);
            return;
        }
        for i in r0..r1 {
            let j = 27 * blk + i;
            let x: [__m512i; LOCK] = core::array::from_fn(|h| _mm512_load_si512((w0.add(32 * 27 * h) as *const __m512i).add(i)));
            let k = self.k.add(j * STREAMS * LOCK);
            let a = self.acc.add(j * STREAMS * 16);
            if PREFETCH_SLOTS > 0 {
                let lo = k.wrapping_add(PREFETCH_SLOTS * STREAMS * LOCK) as usize;
                let hi = lo + STREAMS * LOCK * 4;
                let mut p = (lo + 63) & !63;
                while p < hi {
                    _mm_prefetch::<_MM_HINT_T0>(p as *const i8);
                    p += 64;
                }
            }
            macro_rules! call {
                ($m:ident, $mode:ident, $($xn:ident = $xi:expr),*) => {
                    core::arch::asm!(concat!($m!($mode), "/* {f} */"), a = in(reg) a, k = in(reg) k, f = in(reg) FOLD.0.as_ptr(),
                        $($xn = in(zmm_reg) x[$xi],)*
                        out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _,
                        out("zmm26") _, out("zmm27") _, out("zmm28") _, out("zmm29") _, out("k1") _, options(nostack, preserves_flags))
                };
            }
            macro_rules! call_first {
                ($m:ident, $mode:ident, $($xn:ident = $xi:expr),*) => {
                    core::arch::asm!(concat!($m!($mode), "/* {f} */"), a = in(reg) a, k = in(reg) k, f = in(reg) FOLD.0.as_ptr(),
                        b = in(reg) self.b.add(j * DIGITS),
                        $($xn = in(zmm_reg) x[$xi],)*
                        out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _,
                        out("zmm26") _, out("zmm27") _, out("zmm28") _, out("zmm29") _, out("k1") _, options(nostack, preserves_flags))
                };
            }
            if LOCK == 8 {
                if RED && FIRST { call_first!(sms_slot8, reduce_first, x0 = 0, x1 = 1, x2 = 2, x3 = 3, x4 = 4 % LOCK, x5 = 5 % LOCK, x6 = 6 % LOCK, x7 = 7 % LOCK) }
                else if FIRST { call_first!(sms_slot8, plain_first, x0 = 0, x1 = 1, x2 = 2, x3 = 3, x4 = 4 % LOCK, x5 = 5 % LOCK, x6 = 6 % LOCK, x7 = 7 % LOCK) }
                else if RED { call!(sms_slot8, reduce, x0 = 0, x1 = 1, x2 = 2, x3 = 3, x4 = 4 % LOCK, x5 = 5 % LOCK, x6 = 6 % LOCK, x7 = 7 % LOCK) }
                else { call!(sms_slot8, plain, x0 = 0, x1 = 1, x2 = 2, x3 = 3, x4 = 4 % LOCK, x5 = 5 % LOCK, x6 = 6 % LOCK, x7 = 7 % LOCK) }
            } else if LOCK == 16 {
                call!(sms_slot16, reduce, x0 = 0, x1 = 1, x2 = 2, x3 = 3, x4 = 4 % LOCK, x5 = 5 % LOCK, x6 = 6 % LOCK, x7 = 7 % LOCK,
                    x8 = 8 % LOCK, x9 = 9 % LOCK, x10 = 10 % LOCK, x11 = 11 % LOCK, x12 = 12 % LOCK, x13 = 13 % LOCK, x14 = 14 % LOCK, x15 = 15 % LOCK)
            } else {
                if RED { call!(sms_slot4, reduce, x0 = 0, x1 = 1, x2 = 2, x3 = 3) }
                else { call!(sms_slot4, plain, x0 = 0, x1 = 1, x2 = 2, x3 = 3) }
            }
        }
    }
}

/// The eight-batch lockstep sink for any stream count, with intrinsics: the same MACs, fold and
/// first-step biases as the seven-stream slot asm of [`Sink`].
#[inline(always)]
unsafe fn sink8_rows_generic<const RED: bool, const FIRST: bool>(kp: *const u32, accp: *mut i32, bias: *const i32, blk: usize, w0: *const i16, r0: usize, r1: usize) {
    let fold_m = _mm512_load_si512(FOLD.0.as_ptr() as *const __m512i);
    let fold_x = _mm512_load_si512(FOLD.0.as_ptr().add(16) as *const __m512i);
    for i in r0..r1 {
        let j = 27 * blk + i;
        let x: [__m512i; LOCK] = core::array::from_fn(|h| _mm512_load_si512((w0.add(32 * 27 * h) as *const __m512i).add(i)));
        let k = kp.add(j * STREAMS * LOCK);
        let a = (accp as *mut __m512i).add(j * STREAMS);
        for s in 0..STREAMS {
            let mut acc = if FIRST && s > 0 { _mm512_set1_epi32(*bias.add(j * DIGITS + s - 1)) } else { _mm512_load_si512(a.add(s)) };
            for h in 0..LOCK {
                acc = _mm512_dpwssd_epi32(acc, x[h], _mm512_set1_epi32(*k.add(LOCK * s + h) as i32));
            }
            if RED {
                acc = _mm512_madd_epi16(_mm512_xor_si512(acc, fold_x), fold_m);
            }
            _mm512_store_si512(a.add(s), acc);
        }
    }
}

struct WideSinkDyn {
    k: *const u32,
    acc: *mut i32,
    b: *const i32,
    f: unsafe fn(*const u32, *mut i32, *const i32, usize, *const i16),
    /// The slot this unit runs in and its second staging buffer (both null: the unit has its
    /// thread to itself, the producer runs each quarter's tails before its rows).
    slot: *const Slot,
    w2: *mut i16,
    /// With a slot: this step's quarter 0 was staged during the previous step, and the next
    /// step's is to be staged during this one.
    primed: bool,
    prime: bool,
    /// Per column of the group, the table words of the slicing pass the next step runs, which
    /// every `rows` call prefetches a few lines of ([`table_prefetch`]); null: none.
    pf: [*const i8; 16],
}

/// Table lines each wide-sink `rows` call prefetches into L2 for the next step's slicing pass
/// (24 calls a step: the first `24 * TABLE_PF_LINES / 16` of each column's 32 lines). The
/// slicing pass is a burst of sixteen back-to-back slices that otherwise fetches all 512 lines
/// from DRAM only two slices ahead. These few lines per call are issued a step earlier, before
/// the call's lazily run tail block (whose data is already near), so their DRAM latency overlaps
/// the step's compute without holding most of the line fill buffers at once.
const TABLE_PF_LINES: usize = 12;

/// Prefetches lines `TABLE_PF_LINES * blk ..` of the next pass's table words, column-minor
/// (line 0 of every column first), so the earliest batches of the pass arrive first.
#[inline(always)]
unsafe fn table_prefetch(pf: &[*const i8; 16], blk: usize) {
    let v0 = TABLE_PF_LINES * blk;
    for i in 0..TABLE_PF_LINES {
        let v = v0 + i;
        let line = v / 16;
        if line < 32 {
            _mm_prefetch::<_MM_HINT_T1>(pf[v % 16].wrapping_add(64 * line));
        }
    }
}
impl WideSinkDyn {
    /// Before every sink call: a few lines of the next slicing pass's table words, then any
    /// lazily claimed tail block whose output this call reads (so its output is consumed from L1
    /// right after it is written instead of being read back from L2).
    #[inline(always)]
    unsafe fn before_rows(&mut self, blk: usize, w0: *const i16) {
        if !self.pf[0].is_null() {
            table_prefetch(&self.pf, blk);
        }
        if !self.slot.is_null() {
            (*self.slot).lazy_before_rows(w0);
        }
    }
}
impl vb::SliceSink<16> for WideSinkDyn {
    #[inline(always)]
    unsafe fn ahead(&mut self) -> *mut i16 {
        self.w2
    }
    #[inline(always)]
    unsafe fn post_tails(&mut self, k: usize, wbuf: *mut i16) {
        (*self.slot).post(k, wbuf)
    }
    /// Claims the awaited quarter's six tail blocks for lazy execution in `rows`
    /// ([`Slot::claim_lazy`]); falls back to the help-first wait when any block was already
    /// claimed elsewhere (or lazy tails are off).
    #[inline(always)]
    unsafe fn await_tails(&mut self, k: usize) {
        let s = &*self.slot;
        if !s.claim_lazy(k) {
            s.wait(k)
        }
    }
    #[inline(always)]
    unsafe fn primed(&mut self) -> bool {
        self.primed
    }
    #[inline(always)]
    unsafe fn prime(&mut self) -> bool {
        self.prime
    }
    #[inline(always)]
    unsafe fn rows(&mut self, blk: usize, w: [*const i16; 16], r0: usize, r1: usize) {
        debug_assert!(r0 == 0 && r1 == 27);
        debug_assert!(w.iter().enumerate().all(|(h, &p)| p == w[0].wrapping_add(32 * 27 * h)));
        self.before_rows(blk, w[0]);
        (self.f)(self.k, self.acc, self.b, blk, w[0]);
    }
    #[inline(always)]
    unsafe fn rows_blk(&mut self, blk: usize, w0: *const i16) {
        self.before_rows(blk, w0);
        (self.f)(self.k, self.acc, self.b, blk, w0);
    }
}

struct WideSink<const RED: bool, const FIRST: bool = false> {
    k: *const u32,
    acc: *mut i32,
    b: *const i32,
}
impl<const RED: bool, const FIRST: bool> vb::SliceSink<16> for WideSink<RED, FIRST> {
    #[inline(always)]
    unsafe fn rows(&mut self, blk: usize, w: [*const i16; 16], r0: usize, r1: usize) {
        // Every producer uses H contiguous 27-vector blocks in wbuf.
        debug_assert!(w.iter().enumerate().all(|(h, &p)| p == w[0].wrapping_add(32 * 27 * h)));
        wide_sink_rows::<RED, FIRST>(self.k, self.acc, self.b, blk, w[0], r0, r1);
    }
}

/// Full 27-row (`0..27`) [`WideSink::rows`] entry point taking 5 register arguments (no stack
/// spill of `r1 = 27` on the 98,304 indirect calls per commit).
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn wide_sink_blk27<const RED: bool, const FIRST: bool>(kp: *const u32, accp: *mut i32, bias: *const i32, blk: usize, w0: *const i16) {
    let s = WideSink::<RED, FIRST> { k: kp, acc: accp, b: bias };
    s.rows_inline(blk, w0, 0, 27);
}

/// [`WideSink::rows`], one copy for every call site: the transform's hot loop and this body together
/// then fit the half of the decoded-uop cache a hyperthread gets.
#[allow(dead_code)]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn wide_sink_rows<const RED: bool, const FIRST: bool>(kp: *const u32, accp: *mut i32, bias: *const i32, blk: usize, w0: *const i16, r0: usize, r1: usize) {
    let s = WideSink::<RED, FIRST> { k: kp, acc: accp, b: bias };
    s.rows_inline(blk, w0, r0, r1);
}

impl<const RED: bool, const FIRST: bool> WideSink<RED, FIRST> {
    #[inline(always)]
    unsafe fn rows_inline(&self, blk: usize, w0: *const i16, r0: usize, r1: usize) {
        let cnt = r1.saturating_sub(r0);
        if cnt == 0 {
            return;
        }
        if LOCK == 8 {
            wide16_rows::<STREAMS, RED, FIRST>(self.k, self.acc, self.b, blk, w0, r0, r1);
            return;
        }
        for i in r0..r1 {
            let j = 27 * blk + i;
            let x: [__m512i; LOCK] = core::array::from_fn(|h| _mm512_load_si512((w0.add(32 * 27 * h) as *const __m512i).add(i)));
            let k = self.k.add(j * STREAMS * LOCK);
            let a = self.acc.add(j * STREAMS * 16);

            macro_rules! call {
                ($m:ident, $mode:ident, $($xn:ident = $xi:expr),*) => {
                    core::arch::asm!(concat!($m!($mode), "/* {f} */"), a = in(reg) a, k = in(reg) k, f = in(reg) FOLD.0.as_ptr(),
                        $($xn = inout(zmm_reg) x[$xi] => _,)*
                        out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _, out("zmm24") _, out("zmm25") _,
                        out("zmm26") _, out("zmm27") _, out("zmm28") _, out("zmm29") _, out("zmm30") _, out("k1") _, options(nostack, preserves_flags))
                };
            }
            if LOCK == 16 {
                call!(sms_slot16, reduce, x0 = 0, x1 = 1, x2 = 2, x3 = 3, x4 = 4 % LOCK, x5 = 5 % LOCK, x6 = 6 % LOCK, x7 = 7 % LOCK,
                    x8 = 8 % LOCK, x9 = 9 % LOCK, x10 = 10 % LOCK, x11 = 11 % LOCK, x12 = 12 % LOCK, x13 = 13 % LOCK, x14 = 14 % LOCK, x15 = 15 % LOCK)
            } else {
                if RED { call!(sms_slot4, reduce, x0 = 0, x1 = 1, x2 = 2, x3 = 3) }
                else { call!(sms_slot4, plain, x0 = 0, x1 = 1, x2 = 2, x3 = 3) }
            }
        }
    }
}


/// The two-slot wide16 sink over rows `r0..r1` of tail block `blk` for a key image of `S` streams,
/// the base stream and `S - 1` digits: [`sms_wide16!`] for seven, [`sms_wide16_s6!`] for six. The
/// accumulators, keys and biases use `S`-stream strides.
#[inline(always)]
unsafe fn wide16_rows<const S: usize, const RED: bool, const FIRST: bool>(kp: *const u32, accp: *mut i32, bias: *const i32, blk: usize, w0: *const i16, r0: usize, r1: usize) {
    const { assert!(LOCK == 8 && (S == 6 || S == 7)); }
    let cnt = r1.saturating_sub(r0);
    if cnt == 0 {
        return;
    }
    let fold_m = if RED { _mm512_load_si512(FOLD.0.as_ptr() as *const __m512i) } else { _mm512_setzero_si512() };
    let fold_x = if RED { _mm512_load_si512(FOLD.0.as_ptr().add(16) as *const __m512i) } else { _mm512_setzero_si512() };
    let j0 = 27 * blk + r0;
    let a = accp.add(j0 * S * 16);
    let k = kp.add(j0 * S * LOCK);
    let k2 = k.add(N * S * LOCK);
    let b = bias.add(j0 * (S - 1));
    let wl = w0.add(32 * r0 + 4 * 27 * 32);
    let wh = w0.add(32 * r0 + 12 * 27 * 32);
    macro_rules! call {
        ($m:ident, $mode:ident; $($extra:tt)*) => {
            core::arch::asm!(
                $m!($mode),
                a = inout(reg) a => _,
                k = inout(reg) k => _,
                k2 = inout(reg) k2 => _,
                wl = inout(reg) wl => _,
                wh = inout(reg) wh => _,
                cnt = inout(reg) cnt => _,
                $($extra)*
                out("zmm0") _, out("zmm1") _, out("zmm2") _, out("zmm3") _,
                out("zmm4") _, out("zmm5") _, out("zmm6") _, out("zmm7") _,
                out("zmm8") _, out("zmm9") _, out("zmm10") _, out("zmm11") _,
                out("zmm12") _, out("zmm13") _, out("zmm14") _, out("zmm15") _,
                out("zmm16") _, out("zmm17") _, out("zmm18") _, out("zmm19") _,
                out("zmm20") _, out("zmm21") _,
                options(nostack)
            )
        };
    }
    macro_rules! dispatch {
        ($m:ident) => {
            if RED && FIRST { call!($m, reduce_first; b = inout(reg) b => _, in("zmm27") fold_m, in("zmm28") fold_x,); }
            else if FIRST { call!($m, plain_first; b = inout(reg) b => _,); }
            else if RED { call!($m, reduce; in("zmm27") fold_m, in("zmm28") fold_x,); }
            else { call!($m, plain;); }
        };
    }
    let _ = (b, fold_m, fold_x);
    if S == 7 {
        dispatch!(sms_wide16);
    } else {
        dispatch!(sms_wide16_s6);
    }
}

/// A chunk's last step: the sink's MACs and fold, stream 0 back to the accumulators, and the
/// digits packed as `i16` residues into the rows the chunk's reconstruction reads: digits (0, 1),
/// (2, 3) and, for seven streams, (4, 5) into `pend[0..3]`. With six streams digit 4 goes alone into
/// bank `BANK` of `pend[2]` (the even words for 0, the odd ones for 1); the other bank is kept.
#[inline(always)]
unsafe fn wide16_drain_rows<const S: usize, const BANK: usize>(kp: *const u32, accp: *mut i32, pendp: *const i32, blk: usize, w0: *const i16, r0: usize, r1: usize) {
    const { assert!(LOCK == 8 && (S == 6 || S == 7) && BANK < 2 && (S == 6 || BANK == 0)); }
    let cnt = r1.saturating_sub(r0);
    if cnt == 0 {
        return;
    }
    let pend = pendp as *mut Batch32;
    let j0 = 27 * blk + r0;
    let p0 = ((*pend.add(0)).v.as_mut_ptr() as *mut __m512i).add(j0);
    let p1 = ((*pend.add(1)).v.as_mut_ptr() as *mut __m512i).add(j0);
    let p2 = ((*pend.add(2)).v.as_mut_ptr() as *mut __m512i).add(j0);
    let fold_m = _mm512_load_si512(FOLD.0.as_ptr() as *const __m512i);
    let fold_x = _mm512_load_si512(FOLD.0.as_ptr().add(16) as *const __m512i);
    let recip = _mm512_set1_epi16(FOLDED_RECIP);
    let q16 = _mm512_set1_epi16(P as i16);
    let k0 = kp.add(j0 * S * LOCK);
    let k20 = k0.add(N * S * LOCK);
    let a0 = accp.add(j0 * S * 16);
    let wl = w0.add(32 * r0 + 4 * 27 * 32);
    let wh = w0.add(32 * r0 + 12 * 27 * 32);
    let mask_val: u32 = 0xAAAA_AAAA;
    macro_rules! drain {
        ($m:ident, $setup:expr, [$($named:tt)*], [$($regs:tt)*]) => {
            core::arch::asm!(
                concat!($setup, $m!(drain)),
                m = in(reg) mask_val,
                $($named)*
                a = inout(reg) a0 => _,
                k = inout(reg) k0 => _,
                k2 = inout(reg) k20 => _,
                wl = inout(reg) wl => _,
                wh = inout(reg) wh => _,
                p0 = inout(reg) p0 => _,
                p1 = inout(reg) p1 => _,
                p2 = inout(reg) p2 => _,
                cnt = inout(reg) cnt => _,
                in("zmm27") fold_m,
                in("zmm28") fold_x,
                in("zmm29") recip,
                in("zmm30") q16,
                $($regs)*
                out("zmm0") _, out("zmm1") _, out("zmm2") _, out("zmm3") _,
                out("zmm4") _, out("zmm5") _, out("zmm6") _, out("zmm7") _,
                out("zmm8") _, out("zmm9") _, out("zmm10") _, out("zmm11") _,
                out("zmm12") _, out("zmm13") _, out("zmm14") _, out("zmm15") _,
                out("zmm16") _, out("zmm17") _, out("zmm18") _, out("zmm19") _,
                out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _,
                out("zmm24") _, out("zmm25") _, out("zmm26") _,
                out("k1") _, options(nostack)
            )
        };
    }
    if S == 7 {
        drain!(sms_wide16, "kmovd k1, {m:e}\n", [], []);
    } else {
        let bank_mask: u32 = if BANK == 0 { 0x5555_5555 } else { 0xAAAA_AAAA };
        let shift = _mm512_set1_epi32(16 * BANK as i32);
        drain!(sms_wide16_s6, "kmovd k1, {m:e}\nkmovd k2, {bm:e}\n", [bm = in(reg) bank_mask,], [in("zmm31") shift, out("k2") _,]);
    }
}

/// Full 27-row (`0..27`) drain entry point taking 5 register arguments. `BANK` is the bank of
/// `pend[2]` that a lone fifth digit fills (six streams only).
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn wide_sink_blk27_drain<const BANK: usize>(kp: *const u32, accp: *mut i32, pendp: *const i32, blk: usize, w0: *const i16) {
    wide16_drain_rows::<STREAMS, BANK>(kp, accp, pendp, blk, w0, 0, 27);
}

#[allow(dead_code)]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn wide_sink_rows_drain(kp: *const u32, accp: *mut i32, pendp: *const i32, blk: usize, w0: *const i16, r0: usize, r1: usize) {
    wide16_drain_rows::<STREAMS, 0>(kp, accp, pendp, blk, w0, r0, r1);
}

/// [`wide16_rows`] and [`wide16_drain_rows`] for any supported stream count, for the tests.
#[cfg(test)]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn wide16_rows_for_test<const S: usize, const RED: bool, const FIRST: bool>(kp: *const u32, accp: *mut i32, bias: *const i32, blk: usize, w0: *const i16, r0: usize, r1: usize) {
    wide16_rows::<S, RED, FIRST>(kp, accp, bias, blk, w0, r0, r1);
}
#[cfg(test)]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vnni")]
unsafe fn wide16_drain_for_test<const S: usize, const BANK: usize>(kp: *const u32, accp: *mut i32, pendp: *const i32, blk: usize, w0: *const i16, r0: usize, r1: usize) {
    wide16_drain_rows::<S, BANK>(kp, accp, pendp, blk, w0, r0, r1);
}

const PAIR_PACK_PERM: [i64; 8] = [0, 2, 4, 6, 1, 3, 5, 7];

/// Stream `s` of the accumulators modulo 9721 as `i16` representatives (`|r| < 2q`) into lanes
/// `16 half .. 16 half + 16` of `out`. The stream's next chunk starts from the worker's bias
/// instead ([`Sink`] with `FIRST`), so nothing is written back into the accumulator here.
#[allow(dead_code)]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn finish_stream(a: &mut SAcc, s: usize, out: &mut Batch32, half: usize) {
    let p = (a.v.as_mut_ptr() as *mut __m512i).add(s);
    let perm = _mm512_loadu_si512(PAIR_PACK_PERM.as_ptr() as *const __m512i);
    let l0 = 16 * half;
    for k in 0..N / 2 {
        let j = 2 * k;
        let x0 = _mm512_load_si512(p.add(STREAMS * j));
        let x1 = _mm512_load_si512(p.add(STREAMS * (j + 1)));
        let packed = _mm512_packs_epi32(red_folded(x0), red_folded(x1));
        let u = _mm512_permutexvar_epi64(perm, packed);
        _mm256_storeu_si256(out.v[j].as_mut_ptr().add(l0) as *mut __m256i, _mm512_castsi512_si256(u));
        _mm256_storeu_si256(out.v[j + 1].as_mut_ptr().add(l0) as *mut __m256i, _mm512_extracti64x4_epi64::<1>(u));
    }
}

#[allow(dead_code)]
const PAIR_INTERLEAVE_PERM: [i16; 32] = {
    let mut a = [0i16; 32];
    let mut c = 0;
    while c < 16 {
        let lane = 8 * (c / 4) + (c % 4);
        a[2 * c] = lane as i16;
        a[2 * c + 1] = (lane + 4) as i16;
        c += 1;
    }
    a
};

/// Paired version of [`finish_stream`] for one 162-slot quarter `blk`: loads adjacent streams
/// `s0` and `s1` and writes interleaved `[s0_0, s1_0, ..., s0_15, s1_15]` rows directly into
/// `out.v[162*blk..162*(blk+1)]` so the subsequent inverse NTT and reconstruction need no
/// per-coefficient `vpermw` interleave.
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn finish_stream_pair_blk_interleaved(a: &mut SAcc, s0: usize, s1: usize, out: &mut Batch32, blk: usize) {
    let p0 = (a.v.as_mut_ptr() as *mut __m512i).add(s0);
    let p1 = (a.v.as_mut_ptr() as *mut __m512i).add(s1);
    let j0 = 162 * blk;
    let recip = _mm512_set1_epi16(FOLDED_RECIP);
    let q16 = _mm512_set1_epi16(P as i16);
    for j in j0..j0 + 162 {
        let x0 = _mm512_load_si512(p0.add(STREAMS * j));
        let x1 = _mm512_load_si512(p1.add(STREAMS * j));
        let x = _mm512_mask_blend_epi16(0xAAAA_AAAA, x0, _mm512_slli_epi32::<16>(x1));
        let s = _mm512_mask_blend_epi16(0xAAAA_AAAA, _mm512_srai_epi32::<12>(x0), _mm512_slli_epi32::<4>(x1));
        let qh = _mm512_mulhrs_epi16(s, recip);
        let u = _mm512_sub_epi16(x, _mm512_mullo_epi16(qh, q16));
        _mm512_store_si512(out.v[j].as_mut_ptr() as *mut __m512i, u);
    }
}

/// Stream `s` of quarter `blk` as `i16` residues (as [`finish_stream_pair_blk_interleaved`]
/// computes them) into bank `bank` of `out`, word `2 col + bank`, keeping the other bank: a lone
/// digit's half of a paired inverse.
#[allow(dead_code)]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn finish_stream_bank_blk(a: &mut SAcc, s: usize, out: &mut Batch32, blk: usize, bank: usize) {
    let p = (a.v.as_mut_ptr() as *mut __m512i).add(s);
    let recip = _mm512_set1_epi16(FOLDED_RECIP);
    let q16 = _mm512_set1_epi16(P as i16);
    let shift = _mm512_set1_epi32(16 * bank as i32);
    let mask: u32 = if bank == 0 { 0x5555_5555 } else { 0xAAAA_AAAA };
    for j in 162 * blk..162 * (blk + 1) {
        let x = _mm512_load_si512(p.add(STREAMS * j));
        let qh = _mm512_mulhrs_epi16(_mm512_srai_epi32::<12>(x), recip);
        let u = _mm512_sllv_epi32(_mm512_sub_epi16(x, _mm512_mullo_epi16(qh, q16)), shift);
        _mm512_mask_storeu_epi16(out.v[j].as_mut_ptr(), mask, u);
    }
}

// All signed low products of a chunk fit before its carry. Digits 0..3 have no high words, so
// only the fifth digit's pass touches the high words. Residues are hexagon-reduced
// (|o| <= RESIDUE_BOUND): a pair (a, b) adds u a - v b to its low coefficient and
// v a + (u + v) b to its mate.
const RECON_BOUND:i64=side_decode::RESIDUE_BOUND as i64;
const LOW_CHUNK_BOUND:i64={let mut sum=0i64;let mut d=0;while d<DIGITS{let(u,v)=digit_weight(d);let(a,b,s)=((u as i16 as i64).abs(),(v as i16 as i64).abs(),((u+v) as i16 as i64).abs());let(x,y)=(a+b,b+s);sum+=if x>y{x}else{y};d+=1;}sum*RECON_BOUND};
const _:()=assert!(LOW_CHUNK_BOUND+65535<i32::MAX as i64);
const LOW_UPDATE_BOUND:i64=4*RECON_BOUND*32768;
const HIGH_UPDATE_BOUND:i64={let mut largest=0i64;let mut d=0;while d<DIGITS{let(u,v)=digit_weight(d);let w=[u,v,u+v];let mut k=0;while k<3{let hi=((w[k]as i64-w[k]as i16 as i64)/65536).abs();if hi>largest{largest=hi;}k+=1;}d+=1;}4*RECON_BOUND*largest+(LOW_UPDATE_BOUND+131070)/65536};
const HIGH_LIMIT:i64=1<<26;
const _:()={assert!(LOW_UPDATE_BOUND+65535<i32::MAX as i64);assert!((2*chunk_count(4096))as i64*HIGH_UPDATE_BOUND<HIGH_LIMIT);};
// Digits 0..3 take the low-word pass.
const _:()={let mut d=0;while d<4{let(u,v)=digit_weight(d);let w=[u,v,u+v,-v];let mut k=0;while k<4{assert!(w[k]>=i16::MIN as i32&&w[k]<=i16::MAX as i32);k+=1;}d+=1;}};

#[allow(dead_code)]
#[inline(always)]
unsafe fn split_add(lo:__m512i,hi:__m512i,low:__m512i,high:__m512i)->(__m512i,__m512i){
    let x=_mm512_add_epi32(lo,low);
    (_mm512_and_si512(x,_mm512_set1_epi32(65535)),_mm512_add_epi32(hi,_mm512_add_epi32(_mm512_srai_epi32::<16>(x),high)))
}

/// Exact split integer totals: value=low+65536*high. Low is canonical after
/// each complete chunk; the first four digits accumulate signed low words.
#[repr(C, align(64))]
struct Total {
    t: [[i32; 16]; N],
    hi: [[i32;16];N],
}

/// An exact correction of one coefficient's digit sum: `delta` (a nonzero multiple of P) is added
/// to digit `d`'s sum at coefficient `m` of column `col`, and so `W_d delta` to the totals.
#[derive(Clone,Copy)]struct RepairFlag{d:usize,m:usize,col:usize,delta:i32}

/// Add the corrections into the totals (modulo the tail modulus, canonical words).
#[cold]#[inline(never)]
unsafe fn apply_repair_flags(flags:&mut Vec<RepairFlag>,total:&mut Total){
 for flag in flags.drain(..){
  debug_assert!(flag.delta!=0&&flag.delta%P as i32==0);
  let delta=flag.delta as i64;let(u,v)=digit_weight(flag.d);let(u,v)=(u as i64,v as i64);
  let mut add=|m:usize,weight:i64|{let old=total.t[m][flag.col]as i64+65536*total.hi[m][flag.col]as i64;let value=(old+(delta*weight).rem_euclid(TAIL_MODULUS as i64)).rem_euclid(TAIL_MODULUS as i64);total.t[m][flag.col]=(value&65535)as i32;total.hi[m][flag.col]=(value>>16)as i32;};
  // (u + v w)(a + b w) = (u a - v b) + (v a + (u + v) b) w, w = X^324.
  if flag.m<N/2{add(flag.m,u);add(flag.m+N/2,v);}else{add(flag.m-N/2,-v);add(flag.m,u+v);}
 }
}

/// The digit and chunk a bank of a paired inverse holds, if any.
type BankJob=Option<(usize,usize)>;

/// The two side syndromes of the integer mean of digit `d` in chunk `c`, per class.
fn mean_side_of(limits:&[i16],d:usize,c:usize,chunks:usize)->[[i16;2];4]{
 let at=((d*chunks+c)*4)*2;core::array::from_fn(|class|[limits[at+2*class],limits[at+2*class+1]])
}

/// The final inverse pass of one paired inverse with the zero-syndrome recovery: the residues'
/// hexagonal nearest representatives go into the totals with each bank's pair weights, and every
/// lane-class whose syndrome or mass asks for it is decoded (exact dot products on demand).
#[target_feature(enable="avx512f,avx512bw,avx512vl,avx512vnni")]
unsafe fn reconstruct_banks(pd:&mut Batch32,banks:[BankJob;2],keys:&SmsKeys,cols:&[&[B128]],total:&mut Total,g:usize,flags:&mut Vec<RepairFlag>){
 let data=keys.repair.expect("repair public data required");let nc=chunk_count(keys.elements);
 let weights=banks.map(|b|b.map_or((0,0),|(d,_)|digit_weight(d)));
 let sides=banks.map(|b|b.map_or([[0i16;2];4],|(d,c)|mean_side_of(data.limits,d,c,nc)));
 let mut lanes=0u32;for col in 0..g{for bank in 0..2{if banks[bank].is_some(){lanes|=1<<(2*col+bank);}}}
 let mut out=core::mem::MaybeUninit::<SyndromeOut>::uninit();
 let high=banks.iter().flatten().any(|&(d,_)|d>=4);
 if high{ipass_a_syndrome::<true>(pd,weights,&sides,side_decode::PIVOT,side_decode::MASS_LIMIT as u16,lanes,total,&mut *out.as_mut_ptr());}
 else{ipass_a_syndrome::<false>(pd,weights,&sides,side_decode::PIVOT,side_decode::MASS_LIMIT as u16,lanes,total,&mut *out.as_mut_ptr());}
 let out=out.assume_init_ref();
 if out.demand.iter().any(|&m|m!=0){decode_demanded(pd,out,banks,keys,cols,flags);}
}

/// Decode every demanded lane-class of a pass: accepted corrections and revealed coefficients
/// become exact corrections.
#[cold]#[inline(never)]
unsafe fn decode_demanded(pd:&Batch32,out:&SyndromeOut,banks:[BankJob;2],keys:&SmsKeys,cols:&[&[B128]],flags:&mut Vec<RepairFlag>){
 let data=keys.repair.expect("repair public data required");let nc=chunk_count(keys.elements);
 for class in 0..4{let mut mask=out.demand[class];while mask!=0{let w=mask.trailing_zeros()as usize;mask&=mask-1;
  let(bank,col)=(w&1,w>>1);let(d,chunk)=banks[bank].expect("demand on an empty bank");
  let r=chunk_range(keys.elements/2,chunk);let(first,last)=(2*r.start,2*r.end);
  let residues=|site:usize|{let k=4*site+class;(pd.v[k][w]as i32,pd.v[k+N/2][w]as i32)};
  let mut reveal=|c:usize|->i64{crate::repair176_runtime::dot(data.digits,keys.elements,d,c,first,last,cols[col].as_ptr().cast::<u64>())-data.means[(d*nc+chunk)*N+c]as i64};
  let mut fix=|c:usize,delta:i32|{flags.push(RepairFlag{d,m:c,col,delta});#[cfg(test)]crate::repair176_runtime::DELTAS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);};
  side_decode::recover_lane(&residues,class,out.s[class][w]as i32,out.t[class][w]as i32,out.mass[class][w]as i32,&mut reveal,&mut fix);
 }}
}

/// The paired inverses of a chunk: digits (0, 1), (2, 3), and digit 4, which pairs with the
/// digit 4 of the unit's previous or next chunk when there is one (`pend[2]` banks 0 and 1).
const PIECES:[[Option<usize>;2];3]=[[Some(0),Some(1)],[Some(2),Some(3)],[Some(4),None]];

/// Per-worker scratch, allocated once and reused by every group the worker takes.
struct SmsWorker {
    acc: Box<[SAcc]>,
    pend: Box<[Batch32]>,
    total: Box<[Total]>,
    idx: Box<[crate::simd::transpose_f162::SmsR3PairIndex32]>,
    w: Box<[Blk27]>,
    /// A second set of tail blocks, for a unit that stages a quarter ahead (else empty).
    w2: Box<[Blk27]>,
}
impl SmsWorker {
    fn new() -> Self {
        SmsWorker {
            acc: zeroed_slice(1),
            pend: zeroed_slice(3),
            total: zeroed_slice(1),
            idx: zeroed_slice(19),
            // Six padded tail blocks of 16 batches (`r3pair_blk_vecs`): 6 x (16 x 27 + 5) vectors.
            w: zeroed_slice(6 * 16 + 2),
            w2: Vec::new().into_boxed_slice(),
        }
    }
}

/// 16 x 16 u32 transpose: row `s` holds columns `0..16` of slot `j0 + s`; output `c` holds slots
/// `j0 .. j0 + 16` of column `c`.
#[inline(always)]
unsafe fn transpose16x16_u32(r: &[__m512i; 16]) -> [__m512i; 16] {
    let mut u = [[_mm512_setzero_si512(); 4]; 4];
    for q in 0..4 {
        let t0 = _mm512_unpacklo_epi32(r[4 * q], r[4 * q + 1]);
        let t1 = _mm512_unpackhi_epi32(r[4 * q], r[4 * q + 1]);
        let t2 = _mm512_unpacklo_epi32(r[4 * q + 2], r[4 * q + 3]);
        let t3 = _mm512_unpackhi_epi32(r[4 * q + 2], r[4 * q + 3]);
        u[q] = [
            _mm512_unpacklo_epi64(t0, t2),
            _mm512_unpackhi_epi64(t0, t2),
            _mm512_unpacklo_epi64(t1, t3),
            _mm512_unpackhi_epi64(t1, t3),
        ];
    }
    let mut out = [_mm512_setzero_si512(); 16];
    for m in 0..4 {
        let t0 = _mm512_shuffle_i64x2::<0x88>(u[0][m], u[1][m]);
        let t1 = _mm512_shuffle_i64x2::<0xDD>(u[0][m], u[1][m]);
        let t2 = _mm512_shuffle_i64x2::<0x88>(u[2][m], u[3][m]);
        let t3 = _mm512_shuffle_i64x2::<0xDD>(u[2][m], u[3][m]);
        let v = [
            _mm512_shuffle_i64x2::<0x88>(t0, t2),
            _mm512_shuffle_i64x2::<0x88>(t1, t3),
            _mm512_shuffle_i64x2::<0xDD>(t0, t2),
            _mm512_shuffle_i64x2::<0xDD>(t1, t3),
        ];
        for l in 0..4 {
            out[4 * l + m] = v[l];
        }
    }
    out
}

/// What [`write_rows`] writes: a whole column's rows, or one of the parts of its ring-element
/// range ([`parts`]). The first part to finish leaves its raw partial rows (the base residue
/// canonical in `[0, 9721)`, the tail reduced without its means); a middle one adds its own to
/// them; the last adds its own and the means and writes the final rows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum RowsMode {
    Full,
    First,
    Middle,
    Second,
}

/// The group's two rows per column: the base stream canonical in `[0, 9721)` (NTT domain) and the
/// tail modulo TAIL_MODULUS (coefficients); `total` planes are cleared (`acc` stream 0 is always
/// overwritten by `fill_stream` at the start of the next `group` call).
#[target_feature(enable = "avx512f,avx512bw,avx512vl")]
unsafe fn write_rows(acc: &mut SAcc, total: &mut Total, keys: &SmsKeys, gc: usize, dst: *mut [u32; N], mode: RowsMode, corr: i32) {
    debug_assert!((0..P as i32).contains(&corr));
    debug_assert!(keys.mu.len() >= N);
    let zero = _mm512_setzero_si512();
    let corr = _mm512_set1_epi32(corr);
    let mask = _mm512_set1_epi32(TAIL_MODULUS as i32);
    let q = _mm512_set1_epi32(P as i32);
    let pa = acc.v.as_ptr() as *const __m512i;
    let mu_ptr = keys.mu.as_ptr();
    let add_prev = mode == RowsMode::Second || mode == RowsMode::Middle;
    let add_mu = !(mode == RowsMode::First || mode == RowsMode::Middle);
    let mut r0_buf = core::mem::MaybeUninit::<[__m512i; 16]>::uninit();
    let mut rt_buf = core::mem::MaybeUninit::<[__m512i; 16]>::uninit();
    let r0p = r0_buf.as_mut_ptr() as *mut __m512i;
    let rtp = rt_buf.as_mut_ptr() as *mut __m512i;
    let mut j0 = 0;
    while j0 < N {
        let n = 16.min(N - j0);
        for s in 0..n {
            let j = j0 + s;
            let v0 = _mm512_load_si512(pa.add(STREAMS * j));
            let r = _mm512_add_epi32(canon_red16::<P>(v0), corr);
            r0p.add(s).write(_mm512_mask_sub_epi32(r, _mm512_cmp_epi32_mask(r, q, _MM_CMPINT_NLT), r, q));
            let p = total.t[j].as_mut_ptr().cast::<__m512i>();
            let h = total.hi[j].as_mut_ptr().cast::<__m512i>();
            let low = _mm512_load_si512(p);
            let high = reduce_hi55(_mm512_load_si512(h));
            _mm512_store_si512(p, zero);
            _mm512_store_si512(h, zero);
            let mu = if add_mu { *mu_ptr.add(j) as i32 } else { 0 };
            let value = _mm512_add_epi32(_mm512_or_si512(low, _mm512_slli_epi32::<16>(high)), _mm512_set1_epi32(mu));
            rtp.add(s).write(_mm512_mask_sub_epi32(value, _mm512_cmp_epi32_mask(value, mask, _MM_CMPINT_NLT), value, mask));
        }
        if n < 16 {
            for s in n..16 {
                r0p.add(s).write(zero);
                rtp.add(s).write(zero);
            }
        }
        let c0 = transpose16x16_u32(&*r0_buf.as_ptr());
        let ct = transpose16x16_u32(&*rt_buf.as_ptr());
        let m = if n == 16 { 0xFFFF } else { (1u16 << n) - 1 };
        for c in 0..gc {
            let (db, dt) = ((dst.add(2 * c) as *mut i32).add(j0), (dst.add(2 * c + 1) as *mut i32).add(j0));
            let (mut b, mut t) = (c0[c], ct[c]);
            if add_prev {
                b = _mm512_add_epi32(b, _mm512_maskz_loadu_epi32(m, db));
                b = _mm512_mask_sub_epi32(b, _mm512_cmp_epi32_mask(b, q, _MM_CMPINT_NLT), b, q);
                t = _mm512_add_epi32(t, _mm512_maskz_loadu_epi32(m, dt));
                t = _mm512_mask_sub_epi32(t, _mm512_cmp_epu32_mask(t, mask, _MM_CMPINT_NLT), t, mask);
            }
            _mm512_mask_storeu_epi32(db, m, b);
            _mm512_mask_storeu_epi32(dt, m, t);
        }
        j0 += 16;
    }
}

/// Chunks at the end of the second half that [`parts`] cuts into parts of their own, last first.
const END_PARTS: &[usize] = &[2];

/// How [`commit_paired`] balances the commitment's end (`LABINIUS_END`, for A/B measurements):
/// 0 halves whose unstarted chunks idle runners take over (default), 1 [`END_PARTS`], 2 halves.
fn end_mode() -> u8 {
    static M: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *M.get_or_init(|| match std::env::var("LABINIUS_END").as_deref() {
        Ok("parts") => 1,
        Ok("halves") => 2,
        _ => 0,
    })
}

/// A runner's unit as idle runners see it, one word: its group (12 bits), a publication tag (20
/// bits), the end of the chunk it has started (16) and the end of its range (16). The owner moves
/// `next` up a chunk at a time, a thief moves `limit` down; both by compare-and-swap.
fn span_pack(gi: usize, tag: u64, next: usize, limit: usize) -> u64 {
    (gi as u64) << 52 | (tag & 0xF_FFFF) << 32 | (next as u64) << 16 | limit as u64
}
fn span_unpack(s: u64) -> (usize, usize, usize) {
    ((s >> 52) as usize, (s >> 16 & 0xFFFF) as usize, (s & 0xFFFF) as usize)
}

/// Units whose unstarted chunks idle runners took over in the last [`commit_paired`].
pub static STOLEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// Runners of the last [`commit_paired`] unpinned at the end because their unit stopped advancing.
pub static RESCUED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// A unit that has not started a new chunk for this long (a chunk is ~1.2 ms) has lost its CPU.
const STALL: std::time::Duration = std::time::Duration::from_micros(2500);
/// Tests only: runner `n - 1` (0: none) sleeps 200 ms early in its first unit, like a runner
/// whose CPU another task holds.
#[cfg(test)]
static TEST_STALL_WORKER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The parts of a column's pair-batch range that [`commit_paired`] commits as separate work
/// units, handed out in this order for every column group: the first half, then the second half
/// cut at chunk boundaries into ever smaller parts ([`END_PARTS`]). A runner that finds the
/// queue empty waits for the others' last units, so the units at the queue's end are small: a
/// runner that lost CPU time (another process on its CPU) leaves the others less to wait for.
fn parts(np: usize, end_parts: &[usize]) -> Vec<core::ops::Range<usize>> {
    let (hl, cph) = (np / 2, chunks_per_half(np));
    let mut cuts = vec![cph];
    for &n in end_parts {
        let at = *cuts.last().unwrap();
        if at > n {
            cuts.push(at - n);
        }
    }
    cuts.push(0);
    cuts.reverse();
    let at = |c: usize| hl + (c * CHUNK_PAIRS).min(hl);
    let mut out = vec![0..hl];
    out.extend(cuts.windows(2).map(|w| at(w[0])..at(w[1])));
    out
}

/// Where a group writes its rows: in full, or as one part of the column's range under its group's
/// lock, which counts the pair batches already written.
enum RowsOut<'a> {
    Full,
    Part(&'a std::sync::Mutex<usize>),
}

/// Specialized full-group (`g == 16`, `step == 16`) batch slicer for [`group`]: runs all 8 pairs
/// in one AVX-512 call with zero per-batch closure overhead, zero `vzeroupper`s, and zero `g`
/// branch ladders.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn slice_step_r3pair_full16(
    cols16: &mut [*const B128; 16],
    idx: *mut crate::simd::transpose_f162::SmsR3PairIndex32,
    prefetch_next: bool,
) {
    for m in 0..7usize {
        let o0 = idx.add(2 * m);
        crate::simd::transpose_f162::slice_b128_cols16_r3pair_pf_into(cols16, &mut *o0, 16);
        for p in cols16.iter_mut() {
            *p = p.add(8);
        }
        crate::simd::transpose_f162::slice_b128_cols16_r3pair_pair_second_pf_into(cols16, &mut *o0, &mut *o0.add(1), 16);
        for p in cols16.iter_mut() {
            *p = p.add(8);
        }
    }
    let o0 = idx.add(14);
    if prefetch_next {
        crate::simd::transpose_f162::slice_b128_cols16_r3pair_pf_into(cols16, &mut *o0, 16);
        for p in cols16.iter_mut() {
            *p = p.add(8);
        }
        crate::simd::transpose_f162::slice_b128_cols16_r3pair_pair_second_pf_into(cols16, &mut *o0, &mut *o0.add(1), 16);
    } else {
        crate::simd::transpose_f162::slice_b128_cols16_r3pair_pair_first_into(cols16, &mut *o0);
        for p in cols16.iter_mut() {
            *p = p.add(8);
        }
        crate::simd::transpose_f162::slice_b128_cols16_r3pair_pair_second_into(cols16, &mut *o0, &mut *o0.add(1));
    }
    for p in cols16.iter_mut() {
        *p = p.add(8);
    }
}

/// Partial-group (`g < 16`, `step == 16`) batch slicer kept cold out of [`slice_step_r3pair_full16`].
#[cold]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn slice_step_r3pair_partial16(
    cols16: &mut [*const B128; 16],
    g: usize,
    zero_ptr: *const B128,
    idx: *mut crate::simd::transpose_f162::SmsR3PairIndex32,
    prefetch_next: bool,
) {
    for p in &mut cols16[g..] {
        *p = zero_ptr;
    }
    for l in 0..g {
        let p = cols16[l].wrapping_add(8).cast::<i8>();
        _mm_prefetch::<_MM_HINT_T1>(p);
        _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
    }
    for m in 0..8usize {
        if m < 7 {
            for l in 0..g {
                let p = cols16[l].wrapping_add(16).cast::<i8>();
                _mm_prefetch::<_MM_HINT_T1>(p);
                _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
            }
        }
        let o0 = idx.add(2 * m);
        crate::simd::transpose_f162::slice_b128_cols16_r3pair_pair_first_into(cols16, &mut *o0);
        for p in cols16.iter_mut() {
            *p = p.add(8);
        }
        if m < 7 {
            for l in 0..g {
                let p = cols16[l].wrapping_add(16).cast::<i8>();
                _mm_prefetch::<_MM_HINT_T1>(p);
                _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
            }
        } else if prefetch_next {
            for l in 0..g {
                let p = cols16[l].wrapping_add(8).cast::<i8>();
                _mm_prefetch::<_MM_HINT_T1>(p);
                _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
            }
        }
        crate::simd::transpose_f162::slice_b128_cols16_r3pair_pair_second_into(cols16, &mut *o0, &mut *o0.add(1));
        for p in cols16.iter_mut() {
            *p = p.add(8);
        }
    }
}

/// Whether a unit in a slot hands a chunk's reconstruction to its core as background work
/// ([`Slot::f_post`]) instead of running it right after the chunk's drain step. Since a unit runs
/// its own tails (help-first wait) the sibling is almost never free to take it, so the unit ran
/// it itself at the next chunk's drain, 12 steps later, with the drained rows (124 KB) evicted
/// from L2 by the keys streamed meanwhile. Run inline the rows are still hot.
const BACKGROUND_RECON: bool = false;

/// Commits a group of up to 16 columns across the pair batches `range` and writes its `2 g` rows
/// to `dst`. `sync(b_done)` is called at every [`PP`] boundary so hyperthread siblings can share
/// the key stream in L2. `claim(b)` is called at every chunk boundary `b` inside the range before
/// that chunk starts: `false` ends the group there (another runner took the rest). Returns the
/// end reached.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn group<F: FnMut(usize), C: FnMut(usize) -> bool>(cols: &[&[B128]], keys: &SmsKeys, np: usize, range: core::ops::Range<usize>, out: RowsOut, ws: &mut SmsWorker, dst: *mut [u32; N], slot: Option<&Slot>, sync: F, claim: C) -> usize {
    group_ext(cols, keys, np, range, out, ws, dst, slot, false, None, sync, claim).0
}

/// The next unit's columns (pointer and count) and first pair batch, for a cross-unit prime.
type NextCols = Option<(*const &'static [B128], usize, usize)>;

/// [`group`] with cross-unit priming for a unit in a slot. `primed_in`: the range's first step
/// had its first quarter (and its slices) staged by the slot's previous unit. `next_unit` is
/// called once, at the start of the range's last 16-batch step: it takes the slot's next unit
/// and returns its columns and start if that unit's first step (16 batches) is to be staged
/// now; the step's source then slices that unit's first step after its own (the producer's
/// `prime`, exactly as at a chunk end inside a range). Staging writes only the staging buffers
/// and the slices, never the accumulators, totals or rows. Returns the end reached and whether
/// the last step staged the next unit's first quarter.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn group_ext<F: FnMut(usize), C: FnMut(usize) -> bool>(cols: &[&[B128]], keys: &SmsKeys, np: usize, range: core::ops::Range<usize>, out: RowsOut, ws: &mut SmsWorker, dst: *mut [u32; N], slot: Option<&Slot>, primed_in: bool, mut next_unit: Option<&mut dyn FnMut() -> NextCols>, mut sync: F, mut claim: C) -> (usize, bool) {
    let g = cols.len();
    let mut repair_flags=Vec::<RepairFlag>::new();
    assert!(g >= 1 && g <= 16 && (np / 2) % LOCK == 0 && ((np / 2) % CHUNK_PAIRS) % LOCK == 0 && 2 * np == keys.elements);
    let hl = np / 2;
    let aligned = |b: usize| b == np || (b % hl) % CHUNK_PAIRS == 0;
    assert!(range == (0..np) || (aligned(range.start) && aligned(range.end) && range.start < range.end && range.start / hl == (range.end - 1) / hl), "whole chunks of one half");
    static ZERO64: [B128; 8 * 16] = [B128::ZERO; 8 * 16];
    let kbase = keys.pairs.as_ptr();
    // LOCK=8's FIRST sink broadcasts each digit's bias and overwrites all
    // digit accumulators before use. Only the base stream needs a fill here.
    // Other lock sizes and diagnostic modes retain their original initialization.
    let initial_streams = if LOCK == 8 && bench_mode() == 0 { 1 } else { STREAMS };
    for s in 0..initial_streams {
        // Stream 0 runs over the range; the digits' spans are whole chunks of it.
        let b = if s == 0 { fold_bias(folds_in_range(np,range.clone())) } else { fold_bias(1) };
        fill_stream(&mut ws.acc[0], s, b);
    }
    // Each auxiliary stream starts at fold_bias - scaled_NTT(mean) for this chunk.
    let first_chunk = chunk_at(np, range.start);
    let mut bias = keys.mur.as_ptr().add(first_chunk * N * DIGITS);
    let acc = ws.acc[0].v.as_mut_ptr() as *mut i32;
    let w = ws.w.as_mut_ptr() as *mut i16;
    // A unit in a slot stages its quarters one ahead, on two sets of tail blocks.
    let slot_ptr = slot.map_or(core::ptr::null(), |s| s as *const Slot);
    let w2 = if slot.is_some() {
        if ws.w2.is_empty() {
            ws.w2 = zeroed_slice(6 * 16 + 2);
        }
        ws.w2.as_mut_ptr() as *mut i16
    } else {
        core::ptr::null_mut()
    };
    // Whether the step about to start had its quarter 0 staged during the step before it
    // (`primed_in`: the range's first step, by the slot's previous unit).
    debug_assert!(!primed_in || !w2.is_null());
    let mut primed = primed_in;
    // Whether the range's last step staged the next unit's first quarter (cross-unit prime).
    let mut primed_next = false;
    // A unit in a slot that has already claimed the chunk after the current one (at the start of
    // the current chunk's drain step), so the chunk end must not claim again.
    let mut claimed_next = false;
    // The chunk whose digit 4 waits in bank 0 of `pend[2]` for its successor's.
    let mut pending4: Option<usize> = None;
    let mut b=range.start;
    let mut end=range.end;
    while b<end {
        let local=b%hl;let ic=local%CHUNK_PAIRS;
        let limit=(FOLD_PAIRS-ic%FOLD_PAIRS).min(CHUNK_PAIRS-ic).min(hl-local).min(end-b);
        let step=if bench_mode()==0 && limit>=16 {16}else{8};
        // Early claim: a unit in a slot claims the chunk after the current one at the start of
        // the current chunk's last (drain) step instead of after it. The drain step can then
        // stage the next chunk's first quarter like every other step, so the next chunk starts
        // primed instead of with a cold slice + stage + tail bubble (which both slots of a core
        // otherwise hit at the same moment, starving the tails thread). A failed claim ends the
        // range at this chunk's end exactly as before.
        if slot.is_some() && step == 16 && bench_mode() == 0 && b + 16 < end {
            let l = (b + 16) - (b + 15) / hl * hl;
            let starts_chunk = (b - b / hl * hl) % CHUNK_PAIRS == 0;
            if !starts_chunk && (l % CHUNK_PAIRS == 0 || l == hl) {
                if claim(b + 16) {
                    claimed_next = true;
                } else {
                    end = b + 16;
                }
            }
        }
        // The next step's witness words (16 columns x 1 KB, 256 KB apart): the hardware
        // prefetchers only follow some of the sixteen streams, and the table comes from DRAM.
        if INPUT_PREFETCH && b + LOCK < end {
            for l in 0..g {
                let p = cols[l].as_ptr().add(8 * (b + LOCK)) as *const i8;
                for line in 0..(8 * LOCK * 16) / 64 {
                    _mm_prefetch::<_MM_HINT_T1>(p.add(64 * line));
                }
            }
        }
        // Cross-unit prime: at the start of the range's last step a unit in a slot takes its
        // slot's next unit and stages that unit's first quarter during this step, as a chunk end
        // inside a range stages the next chunk's (`claimed_next`). The next unit then starts
        // primed instead of with a cold slice, stage and tail bubble, which the core's two slots
        // (adjacent units over one key range) otherwise hit at the same moment.
        let mut cross: NextCols = None;
        if slot.is_some() && !w2.is_null() && step == 16 && bench_mode() == 0 && b + 16 == end {
            if let Some(f) = next_unit.as_deref_mut() {
                cross = f();
            }
        }
        let idx = ws.idx.as_mut_ptr();
        // A step whose first quarter was staged during the step before it has been sliced: its
        // source only slices the step after it.
        let b_src = if primed { b + step } else { b };
        let mut cols16 = [ZERO64.as_ptr(); 16];
        if g == 16 {
            for l in 0..16 {
                cols16[l] = cols.get_unchecked(l).as_ptr().add(8 * b_src);
            }
        } else {
            for l in 0..g {
                cols16[l] = cols.get_unchecked(l).as_ptr().add(8 * b_src);
            }
        }
        let k = kbase.add((b / LOCK) * LOCK_WORDS);
        // A chunk's first step cancels its public mean in the NTT domain.
        // The FIRST sink overwrites the auxiliary accumulators from that image.
        let first = (b - b / hl * hl) % CHUNK_PAIRS == 0;
        // Fold every64 pairs within a chunk, and at every chunk/half end.
        let fold_now = {let local=b+step-(b/hl)*hl;let in_chunk=(b-(b/hl)*hl)%CHUNK_PAIRS+step;in_chunk%FOLD_PAIRS==0||local%CHUNK_PAIRS==0||local==hl};
        let mode = bench_mode();
        if (mode == 0 || mode == 3) && step == 16 {
            // A chunk's last step drains its MAC sums straight into the three packed rows of
            // its digit pairs (dadon f6db96fd), instead of storing the streams and finishing them.
            let local_chk = (b + step) - ((b + step) - 1) / hl * hl;
            let drain_step = !first && mode != 3 && (local_chk % CHUNK_PAIRS == 0 || local_chk == hl);
            if drain_step {
                // This step drains into the rows the previous chunk's reconstruction reads.
                if let Some(s) = slot {
                    s.f_settle();
                }
            }
            let (f, b_arg): (unsafe fn(*const u32, *mut i32, *const i32, usize, *const i16), *const i32) = if drain_step {
                (if pending4.is_some() { wide_sink_blk27_drain::<1> } else { wide_sink_blk27_drain::<0> }, ws.pend.as_mut_ptr() as *const i32)
            } else {
                let ff = match (fold_now, first) {
                    (true, true) => wide_sink_blk27::<true, true>,
                    (false, true) => wide_sink_blk27::<false, true>,
                    (true, false) => wide_sink_blk27::<true, false>,
                    (false, false) => wide_sink_blk27::<false, false>,
                };
                (ff, bias)
            };
            // A unit that stages a quarter ahead stages the next step's first quarter during this
            // step, unless the step ends its range, or ends its chunk without the next chunk
            // already claimed (claimed early above).
            // A range's last step that took the slot's next unit stages that unit's first quarter.
            let prime = !w2.is_null() && (cross.is_some() || (b + 16 < end && (claimed_next || { let l = (b + 16) - (b + 15) / hl * hl; l % CHUNK_PAIRS != 0 && l != hl })));
            // Spread L2 prefetch ([`table_prefetch`]) of the pass the next step slices: when this
            // step primes, its own source slices `b + 16` and the next step's slices `b + 32`; with
            // a cross-unit prime, the next unit's second step. Hints only: nothing computed changes.
            let pf: [*const i8; 16] = {
                let at: NextCols = if TABLE_PF_LINES == 0 || !prime {
                    None
                } else if let Some((ncp, nn, ns)) = cross {
                    Some((ncp, nn, ns + 16))
                } else if b + 48 <= end {
                    Some((cols.as_ptr() as *const &'static [B128], g, b + 32))
                } else {
                    None
                };
                match at {
                    Some((cp, n, start)) => {
                        let cs = core::slice::from_raw_parts(cp, n);
                        core::array::from_fn(|l| if l < n { cs[l].as_ptr().wrapping_add(8 * start) as *const i8 } else { ZERO64.as_ptr() as *const i8 })
                    }
                    None => [core::ptr::null(); 16],
                }
            };
            // With a cross-unit prime the batch source moves on to the next unit's columns once
            // this step's own slices are done (at once if this step was primed itself): fill
            // call `switch_at` slices the next unit's first step.
            let switch_at = if primed { 0usize } else { 1 };
            let mut calls = 0usize;
            let mut cur_g = g;
            let mut b_cur = b_src;
            let mut fill_all = |dst_idx: *mut crate::simd::transpose_f162::SmsR3PairIndex32| {
                let mut in_next = false;
                if let Some((ncp, nn, ns)) = cross {
                    if calls == switch_at {
                        let ncols = core::slice::from_raw_parts(ncp, nn);
                        cur_g = nn;
                        for l in 0..16 {
                            cols16[l] = if l < nn { ncols[l].as_ptr().add(8 * ns) } else { ZERO64.as_ptr() };
                        }
                    }
                    in_next = calls >= switch_at;
                }
                calls += 1;
                let pf_next = in_next || b_cur + 16 < end;
                if cur_g == 16 {
                    slice_step_r3pair_full16(&mut cols16, dst_idx, pf_next);
                } else {
                    slice_step_r3pair_partial16(&mut cols16, cur_g, ZERO64.as_ptr(), dst_idx, pf_next);
                }
                b_cur += 16;
            };
            vb::ntt_bin_batch32_r3pair_source_batch::<P, 16, true, true, _, _>(
                idx,
                w,
                &mut WideSinkDyn { k, acc, b: b_arg, f, slot: slot_ptr, w2, primed, prime, pf },
                &mut fill_all,
            );
            primed = prime;
            if cross.is_some() {
                primed_next = prime;
            }
        } else {
            // The producer requests each h once, in order. Partial groups use
            // enough zero words for all LOCK pointer advances.
            let mut source = |_h: usize, out: *mut crate::simd::transpose_f162::SmsR3PairIndex32| {
                if _h == 0 {
                    for p in &mut cols16[g..] {
                        *p = ZERO64.as_ptr();
                    }
                }
                if _h == 0 && 1 < step {
                    for l in 0..g {
                        let p = cols16[l].wrapping_add(8).cast::<i8>();
                        _mm_prefetch::<_MM_HINT_T1>(p);
                        _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                    }
                }
                if _h + 2 < step {
                    for l in 0..g {
                        let p = cols16[l].wrapping_add(16).cast::<i8>();
                        _mm_prefetch::<_MM_HINT_T1>(p);
                        _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                    }
                } else if _h + 1 == step && b_src + step < end {
                    for l in 0..g {
                        let p = cols16[l].wrapping_add(8).cast::<i8>();
                        _mm_prefetch::<_MM_HINT_T1>(p);
                        _mm_prefetch::<_MM_HINT_T1>(p.wrapping_add(64));
                    }
                }
                if _h & 1 == 1 {
                    crate::simd::transpose_f162::slice_b128_cols16_r3pair_pair_second_into(&cols16, &mut *out.sub(1), &mut *out);
                } else {
                    crate::simd::transpose_f162::slice_b128_cols16_r3pair_pair_first_into(&cols16, &mut *out);
                }
                for p in &mut cols16 { *p = p.add(8); }
            };
            if mode == 2 || mode == 4 {
                for h in 0..LOCK { source(h, idx.add(h)); }
            }
            if mode == 4 { b+=step; continue; }
            if mode == 1 {
                struct Nop;
                impl vb::SliceSink<LOCK> for Nop { unsafe fn rows(&mut self, _: usize, w: [*const i16; LOCK], _: usize, _: usize) { core::hint::black_box(w); } }
                vb::ntt_bin_batch32_r3pair_source::<P, LOCK, true, true, _, _>(idx, w,&mut Nop, &mut source);
            } else if mode == 2 {
                let mut sk = Sink::<false> { k, acc, b: bias };
                for kk in 0..24 { vb::SliceSink::<LOCK>::rows(&mut sk, kk, core::array::from_fn(|h| w.add(32 * 27 * h) as *const i16), 0, 27); }
            } else if first && fold_now {
                vb::ntt_bin_batch32_r3pair_source::<P, LOCK, true, true, _, _>(idx, w,&mut Sink::<true, true> { k, acc, b: bias }, &mut source);
            } else if first {
                vb::ntt_bin_batch32_r3pair_source::<P, LOCK, true, true, _, _>(idx, w,&mut Sink::<false, true> { k, acc, b: bias }, &mut source);
            } else if fold_now {
                vb::ntt_bin_batch32_r3pair_source::<P, LOCK, true, true, _, _>(idx, w,&mut Sink::<true> { k, acc, b: bias }, &mut source);
            } else {
                vb::ntt_bin_batch32_r3pair_source::<P, LOCK, true, true, _, _>(idx, w,&mut Sink::<false> { k, acc, b: bias }, &mut source);
            }
        }
        sync(b + step);
        // Chunk ends: every CHUNK_PAIRS pair batches into a half, and the half's end.
        let (e, cph) = (b + step, chunks_per_half(np));
        let (eh, local) = ((e - 1) / hl, e - (e - 1) / hl * hl);
        if (local % CHUNK_PAIRS == 0 || local == hl) && mode != 3 {
            let drained = step == 16 && !first;
            let chunk = eh * cph + (local - 1) / CHUNK_PAIRS;
            bias = keys.mur.as_ptr().add((chunk + 1) * N * DIGITS);
            // Digit 4 fills one bank of `pend[2]`: a chunk whose successor this unit also takes
            // leaves it there (bank 0) and the successor inverts both banks together.
            let four = |more: bool, pending: &mut Option<usize>| -> [BankJob; 2] {
                match pending.take() {
                    Some(p) => [Some((4, p)), Some((4, chunk))],
                    None if more => { *pending = Some(chunk); [None, None] }
                    None => [Some((4, chunk)), None],
                }
            };
            let bank4 = usize::from(pending4.is_some());
            // Whether this chunk's drain step already claimed the chunk after it (early claim; the
            // drain step then primed that chunk's first quarter).
            let pre_claimed = core::mem::take(&mut claimed_next);
            // With BACKGROUND_RECON a unit in a slot that goes on with another chunk leaves this
            // chunk's reconstruction to its core as background work (`Slot::f_post`). Otherwise
            // (default) it runs below at once, on the rows the drain step just wrote (still in
            // L2); it touches neither the staging buffers nor the slices, so a primed next step is
            // unaffected.
            if BACKGROUND_RECON {
                if let Some(s) = slot.filter(|_| drained && e < end) {
                    if pre_claimed || claim(e) {
                        s.f_post(FJob {
                            chunk,
                            g,
                            pend: ws.pend.as_mut_ptr(),
                            total: ws.total.as_mut_ptr(),
                            keys: keys as *const SmsKeys as *const SmsKeys<'static>,
                            cols: cols.as_ptr() as *const &'static [B128],
                            ncols: cols.len(),
                            flags: Vec::new(),
                            four: four(true, &mut pending4),
                        });
                        b += step;
                        continue;
                    }
                    end = e;
                }
            }
            let more = e < end && (pre_claimed || claim(e));
            if e < end && !more {
                end = e;
            }
            if let Some(s) = slot {
                // (A chunk's drain step settles the previous chunk's work; this covers any chunk
                // without one.)
                s.f_settle();
            }
            let four = four(more, &mut pending4);
            for (piece, banks) in PIECES.iter().enumerate() {
                let pd = if !drained && piece < 2 { &mut ws.pend[0] } else { &mut ws.pend[piece] };
                let banks = if piece == 2 { four } else { banks.map(|b| b.map(|d| (d, chunk))) };
                for blk in 0..4 {
                    if !drained {
                        match piece {
                            2 => finish_stream_bank_blk(&mut ws.acc[0], 5, pd, blk, bank4),
                            _ => finish_stream_pair_blk_interleaved(&mut ws.acc[0], 1 + 2 * piece, 2 + 2 * piece, pd, blk),
                        }
                    }
                    if banks.iter().any(Option::is_some) {
                        gen_small::intt_sms_scaled_blk_9721(pd, blk);
                    }
                }
                if banks.iter().any(Option::is_some) {
                    reconstruct_banks(pd, banks, keys, cols, &mut ws.total[0], g, &mut repair_flags);
                }
            }
            if !repair_flags.is_empty(){apply_repair_flags(&mut repair_flags,&mut ws.total[0]);}
        }
        b+=step;
    }
    if let Some(s) = slot {
        s.f_settle();
    }
    // Stream 0 started from the bias of the whole range's folds; a range cut short took fewer.
    let corr = (P as i32 - fold_bias(folds_in_range(np, end..range.end))) % P as i32;
    match out {
        RowsOut::Full => write_rows(&mut ws.acc[0], &mut ws.total[0], keys, g, dst, RowsMode::Full, corr),
        RowsOut::Part(state) => {
            let mut done = state.lock().unwrap();
            let len = end - range.start;
            let mode = if *done == 0 { RowsMode::First } else if *done + len < np { RowsMode::Middle } else { RowsMode::Second };
            assert!(*done + len <= np && (*done, len) != (0, np));
            write_rows(&mut ws.acc[0], &mut ws.total[0], keys, g, dst, mode, corr);
            *done += len;
        }
    }
    (end, primed_next)
}

/// Benchmark-only phase isolation (`SMS_MODE`): 0 everything, 1 no accumulation, 2 accumulation
/// only, 3 no chunk reconstruction, 4 slicing only. Results are meaningless unless 0.
#[inline(always)]
fn bench_mode() -> u32 {
    #[cfg(test)]
    {
        static M: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
        *M.get_or_init(|| std::env::var("SMS_MODE").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
    }
    #[cfg(not(test))]
    {
        0
    }
}

/// A batch counter on a cache line of its own.
#[repr(align(128))]
struct Progress(std::sync::atomic::AtomicUsize);
const SIBLING_WAIT: std::time::Duration = std::time::Duration::from_micros(10000);
/// Maximum lead (in pair batches) between two hyperthread siblings on one physical core.
const PAIR_LEAD: usize = 2 * PP;
/// Longest single `umwait` of a waiting sibling, in TSC cycles (a few microseconds): the wait
/// re-checks its partner and its patience at least this often.
const SIBLING_UMWAIT_TSC: u64 = 8_000;

/// Whether the CPU has WAITPKG (`umonitor`/`umwait`, CPUID leaf 7, ECX bit 5).
#[allow(unused_unsafe)]
fn has_waitpkg() -> bool {
    static W: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *W.get_or_init(|| {
        let max = unsafe { core::arch::x86_64::__cpuid(0) }.eax;
        max >= 7 && unsafe { core::arch::x86_64::__cpuid_count(7, 0) }.ecx & (1 << 5) != 0
    })
}

/// Sleeps in C0.1 until `line` is written, `SIBLING_UMWAIT_TSC` cycles pass or an interrupt
/// arrives, unless `ready()` already holds once the monitor is armed (so a write between the
/// caller's test and the arm is not slept through). The two instructions are emitted as their
/// encodings: `umonitor rax` (F3 0F AE F0) and `umwait ecx` (F2 0F AE F1, ecx = 1: C0.1).
#[inline]
unsafe fn umwait_on(line: *const u8, ready: impl Fn() -> bool) {
    core::arch::asm!(".byte 0xf3, 0x0f, 0xae, 0xf0", in("rax") line, options(nostack, preserves_flags));
    if ready() {
        return;
    }
    let deadline = core::arch::x86_64::_rdtsc().wrapping_add(SIBLING_UMWAIT_TSC);
    core::arch::asm!(".byte 0xf2, 0x0f, 0xae, 0xf1", in("ecx") 1u32, in("eax") deadline as u32, in("edx") (deadline >> 32) as u32, options(nostack));
}

/// Diagnostics of the last [`commit_paired`], for the profile line only: per worker, the
/// microseconds from the commitment's start to the end of its last group, and the 16-column
/// groups it ran; and the number of sibling pairs that gave up their coupling.
pub static WORKER_END_US: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];
pub static WORKER_GROUPS: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];
pub static WORKER_START_US: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];
pub static DECOUPLED_PAIRS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
/// When (microseconds into the commitment, shifted by 4) and by which waiting worker (low 4 bits)
/// each pair decoupled.
pub static DECOUPLED_AT: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];

/// The diagnostics above as ` sms_end_us=a/b/.. sms_groups=a/b/.. sms_decoupled=n`.
pub fn worker_report(workers: usize) -> String {
    use std::sync::atomic::Ordering::Relaxed;
    let w = workers.min(16);
    let ends: Vec<String> = (0..w).map(|i| WORKER_END_US[i].load(Relaxed).to_string()).collect();
    let groups: Vec<String> = (0..w).map(|i| WORKER_GROUPS[i].load(Relaxed).to_string()).collect();
    let nd = (DECOUPLED_PAIRS.load(Relaxed) as usize).min(16);
    let at: Vec<String> = (0..nd).map(|i| { let v = DECOUPLED_AT[i].load(Relaxed); format!("{}@{}", v & 15, v >> 4) }).collect();
    let starts: Vec<String> = (0..w).map(|i| WORKER_START_US[i].load(Relaxed).to_string()).collect();
    let cpu: Vec<String> = (0..w).map(|i| WORKER_CPU_US[i].load(Relaxed).to_string()).collect();
    let ivcsw: Vec<String> = (0..w).map(|i| WORKER_IVCSW[i].load(Relaxed).to_string()).collect();
    let faults: Vec<String> = (0..w).map(|i| WORKER_FAULTS[i].load(Relaxed).to_string()).collect();
    let wait: Vec<String> = (0..w).map(|i| WORKER_WAIT_US[i].load(Relaxed).to_string()).collect();
    let vcsw: Vec<String> = (0..w).map(|i| WORKER_VCSW[i].load(Relaxed).to_string()).collect();
    format!(" sms_end_us={} sms_groups={} sms_decoupled={} sms_decoupled_at={} sms_start_us={} sms_cpu_us={} sms_ivcsw={} sms_faults={} sms_wait_us={} sms_vcsw={} sms_stolen={} sms_rescued={}{}", ends.join("/"), groups.join("/"), DECOUPLED_PAIRS.load(Relaxed), at.join("/"), starts.join("/"), cpu.join("/"), ivcsw.join("/"), faults.join("/"), wait.join("/"), vcsw.join("/"), STOLEN.load(Relaxed), RESCUED.load(Relaxed), SYS_DELTA.lock().map(|s| s.clone()).unwrap_or_default())
}

/// Per runner of the last [`commit_paired`]: CPU time it got and involuntary context switches
/// it took during the commitment (a runner whose CPU another process held shows CPU time far
/// below its wall time).
pub static WORKER_CPU_US: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];
pub static WORKER_IVCSW: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];

/// Per runner of the last [`commit_paired`]: page faults it took (minor + major).
pub static WORKER_FAULTS: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];
/// Per runner of the last [`commit_paired`]: microseconds it was runnable but waiting for its
/// CPU (`/proc/thread-self/schedstat`: another task held the CPU), and voluntary switches
/// (blocked: a fault's I/O, a lock).
pub static WORKER_WAIT_US: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];
pub static WORKER_VCSW: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];
/// System-wide deltas over the last [`commit_paired`], read once before and once after it:
/// per CPU (first 16) user, nice, system, irq, softirq and steal ticks from `/proc/stat`, and the
/// [`VM_KEYS`] counters of `/proc/vmstat`. Empty where the files cannot be read.
static SYS_DELTA: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
const VM_KEYS: [&str; 11] = ["pgscan_kswapd", "pgscan_direct", "pgsteal_kswapd", "compact_stall", "compact_daemon_wake", "thp_fault_alloc", "thp_fault_fallback", "nr_dirty", "nr_writeback", "pgpgout", "pgfault"];

/// Whether the commitment collects its profile-only diagnostics (`/proc/stat`, `/proc/vmstat`,
/// the runners' schedstat and rusage). They feed only the profile line, so they are read only
/// when `LABINIUS_SMS_DIAG` is set; the fields are then zero (empty) in normal runs.
fn sms_diag() -> bool {
    static DIAG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *DIAG.get_or_init(|| std::env::var_os("LABINIUS_SMS_DIAG").is_some())
}

/// The counters [`SYS_DELTA`] reports, now.
fn sys_snapshot() -> ([[u64; 6]; 16], usize, [u64; 11]) {
    let mut cpu = [[0u64; 6]; 16];
    let mut ncpu = 0;
    if let Ok(s) = std::fs::read_to_string("/proc/stat") {
        for l in s.lines() {
            let mut f = l.split_whitespace();
            let Some(c) = f.next().and_then(|n| n.strip_prefix("cpu")).and_then(|c| c.parse::<usize>().ok()) else { continue };
            if c < 16 {
                let v: Vec<u64> = f.take(8).map(|x| x.parse().unwrap_or(0)).collect();
                if v.len() == 8 {
                    cpu[c] = [v[0], v[1], v[2], v[5], v[6], v[7]];
                    ncpu = ncpu.max(c + 1);
                }
            }
        }
    }
    let mut vm = [0u64; 11];
    if let Ok(s) = std::fs::read_to_string("/proc/vmstat") {
        for l in s.lines() {
            let mut f = l.split_whitespace();
            if let (Some(k), Some(v)) = (f.next(), f.next()) {
                if let Some(i) = VM_KEYS.iter().position(|&x| x == k) {
                    vm[i] = v.parse().unwrap_or(0);
                }
            }
        }
    }
    (cpu, ncpu, vm)
}

/// ` sms_cpustat=u,n,s,irq,si,st/..` (ticks per CPU) and ` sms_vm=key:delta,..` between two
/// snapshots (gauges such as nr_dirty as their value after).
fn sys_delta(a: &([[u64; 6]; 16], usize, [u64; 11]), b: &([[u64; 6]; 16], usize, [u64; 11])) -> String {
    let cpus: Vec<String> = (0..b.1).map(|c| (0..6).map(|k| b.0[c][k].saturating_sub(a.0[c][k]).to_string()).collect::<Vec<_>>().join(",")).collect();
    let vm: Vec<String> = VM_KEYS.iter().enumerate().map(|(i, k)| {
        let v = if k.starts_with("nr_") { b.2[i] as i64 } else { b.2[i] as i64 - a.2[i] as i64 };
        format!("{k}:{v}")
    }).collect();
    format!(" sms_cpustat={} sms_vm={}", cpus.join("/"), vm.join(","))
}

/// This thread's run-queue wait so far in nanoseconds (0 where unreadable).
fn thread_wait_ns() -> u64 {
    std::fs::read_to_string("/proc/thread-self/schedstat").ok().and_then(|s| s.split_whitespace().nth(1).and_then(|v| v.parse().ok())).unwrap_or(0)
}


/// This thread's (CPU microseconds, involuntary context switches, page faults, voluntary
/// context switches) so far; zeros off Linux.
fn thread_usage() -> (u64, u64, u64, u64) {
    #[cfg(target_os = "linux")]
    {
        // struct rusage on x86-64 Linux: two timevals, then 14 longs; ru_nivcsw is the last.
        #[repr(C)]
        struct Rusage { ut: [i64; 2], st: [i64; 2], rest: [i64; 14] }
        unsafe extern "C" { fn getrusage(who: i32, usage: *mut Rusage) -> i32; }
        let mut r = Rusage { ut: [0; 2], st: [0; 2], rest: [0; 14] };
        if unsafe { getrusage(1, &mut r) } == 0 {
            return ((r.ut[0] + r.st[0]) as u64 * 1_000_000 + (r.ut[1] + r.st[1]) as u64, r.rest[13] as u64, (r.rest[4] + r.rest[5]) as u64, r.rest[12] as u64);
        }
    }
    (0, 0, 0, 0)
}

/// The commitment's work units in the order they are handed out: (column group, pair-batch
/// range), the first half of every group and then the second halves ([`parts`]).
fn unit_schedule(np: usize, groups: usize, mode: u8) -> Vec<(usize, core::ops::Range<usize>)> {
    let parts = parts(np, if mode == 1 { END_PARTS } else { &[] });
    let mut schedule: Vec<(usize, core::ops::Range<usize>)> = Vec::with_capacity(groups * parts.len() + 16);
    let cph = chunks_per_half(np);
    if mode == 0 && parts.len() == 2 && groups >= 8 && cph > 2 {
        let tail_groups = 4usize;
        let sub_chunks = 2usize;
        let head = groups - tail_groups;
        for gi in 0..groups { schedule.push((gi, parts[0].clone())); }
        for gi in 0..head { schedule.push((gi, parts[1].clone())); }
        let hl = np / 2;
        let at = |c: usize| hl + (c * CHUNK_PAIRS).min(hl);
        let mut c = 0usize;
        while c < cph {
            let nc = (c + sub_chunks).min(cph);
            let r = at(c)..at(nc);
            for gi in head..groups { schedule.push((gi, r.clone())); }
            c = nc;
        }
    } else {
        for p in &parts {
            for gi in 0..groups { schedule.push((gi, p.clone())); }
        }
    }
    schedule
}

/// The commitment on sibling pairs: hyperthreads `2k`, `2k + 1` (placed on core `k`) take
/// 16-column work units of one ring-element part ([`parts`]) each and advance through the key
/// within [`PAIR_LEAD`] pair batches of each other, so both read every key line from their core's
/// L2. Units are handed out dynamically, part-major: a coupled pair claims two adjacent units
/// (two column groups, one part, one key range) at a time, the second for the sibling that asks
/// next. A sibling kept waiting longer than [`SIBLING_WAIT`] (descheduled: the host's writeback
/// of the freshly written table, an interrupt) ends the pair's coupling, and from then on each
/// of the two claims units on its own, so a slowed CPU does less of the work instead of holding
/// up the commitment's end. The two parts of a column group may run on different workers; the
/// second to finish writes its rows.
fn commit_paired(keys: &SmsKeys, columns: &[&[B128]], np: usize, workers: usize, placement: Option<&crate::par::CorePlacement>, dst: usize, tail: Option<TailWork>) {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    let g = 16usize;
    let pairs = workers / 2;
    let groups = columns.len().div_ceil(g);
    let mode = end_mode();
    let steal = mode == 0;
    let waitpkg = has_waitpkg();
    let schedule = unit_schedule(np, groups, mode);
    let units = schedule.len();
    assert!(groups < 1 << 12 && np < 1 << 16);
    let locks: Vec<std::sync::Mutex<usize>> = (0..groups).map(|_| std::sync::Mutex::new(0)).collect();
    let complete: Vec<AtomicBool> = (0..groups).map(|_| AtomicBool::new(false)).collect();
    // Per runner: the unit it is running (span_pack; 0: none), and the tags' source.
    let spans: Vec<std::sync::atomic::AtomicU64> = (0..2 * pairs).map(|_| std::sync::atomic::AtomicU64::new(0)).collect();
    let tags = std::sync::atomic::AtomicU64::new(1);
    let tids: Vec<std::sync::atomic::AtomicI32> = (0..2 * pairs).map(|_| std::sync::atomic::AtomicI32::new(0)).collect();
    let moved: Vec<AtomicBool> = (0..2 * pairs).map(|_| AtomicBool::new(false)).collect();
    // Per runner: it has finished its own claims (a runner starved before its first claim counts
    // as busy, so that the end watch can unpin it too).
    let watching: Vec<AtomicBool> = (0..2 * pairs).map(|_| AtomicBool::new(false)).collect();
    let rescue = steal && std::env::var_os("LABINIUS_NO_RESCUE").is_none();
    STOLEN.store(0, Ordering::Relaxed);
    RESCUED.store(0, Ordering::Relaxed);
    let next = AtomicUsize::new(0);
    // Per pair: the unit its last pair claim left for the other sibling.
    let pending: Vec<std::sync::Mutex<Option<usize>>> = (0..pairs).map(|_| std::sync::Mutex::new(None)).collect();
    let done: Vec<Progress> = (0..2 * pairs).map(|_| Progress(AtomicUsize::new(0))).collect();
    let coupled: Vec<AtomicBool> = (0..pairs).map(|_| AtomicBool::new(true)).collect();
    let diag = sms_diag();
    let sys0 = if diag { Some(sys_snapshot()) } else { None };
    let t0 = std::time::Instant::now();
    let taken: Vec<AtomicBool> = (0..2 * pairs).map(|_| AtomicBool::new(false)).collect();
    let started = AtomicUsize::new(0);
    let dispatched = crate::par::pool().try_run_parallel(2 * pairs, |task| {
        // Slots by the CPU each runner finds itself on, so that pinning moves nothing; a runner
        // whose CPU's slot is taken takes one left over.
        let worker = placement.map_or(task, |p| p.claim(&taken));
        if worker < 16 {
            WORKER_START_US[worker].store(t0.elapsed().as_micros() as u32, Ordering::Relaxed);
        }
        let usage0 = if diag { thread_usage() } else { (0, 0, 0, 0) };
        let wait0 = if diag { thread_wait_ns() } else { 0 };
        tids[worker].store(crate::par::thread_id(), Ordering::Relaxed);
        let _guard = placement.and_then(|p| p.pin(worker));
        started.fetch_add(1, Ordering::AcqRel);
        // The scheduler stacks two runners on one CPU while another CPU sits idle and moves one
        // over only at a later tick, so the stacked one would start 1-6 ms late and its sibling
        // would spend SIBLING_WAIT on it. Yielding hands it this CPU for its claim, and its pin
        // moves it to the CPU of the slot left over.
        for _ in 0..4 {
            if placement.is_none() || started.load(Ordering::Acquire) == 2 * pairs {
                break;
            }
            std::thread::yield_now();
        }
        let pair = worker / 2;
        let mine = &done[worker].0;
        let other = &done[worker ^ 1].0;
        let coupled = &coupled[pair];
        let mut ws: Option<SmsWorker> = None;
        let mut ran = 0u32;
        // Pair batches of finished units: the siblings' common clock while they are coupled.
        let mut progressed = 0usize;
        // Runs group `gi` over `range`, published in this runner's span so that idle runners can
        // take its unstarted chunks; returns the end it reached.
        let run = |gi: usize, range: core::ops::Range<usize>, ws: &mut SmsWorker, sync: &mut dyn FnMut(usize)| -> usize {
            let lo = gi * g;
            let n = g.min(columns.len() - lo);
            let span = &spans[worker];
            if steal {
                let first = chunk_range(np, chunk_at(np, range.start)).end;
                span.store(span_pack(gi, tags.fetch_add(1, Ordering::Relaxed), first, range.end), Ordering::Release);
            }
            let end = unsafe {
                group(&columns[lo..lo + n], keys, np, range.clone(), RowsOut::Part(&locks[gi]), ws, (dst as *mut [u32; N]).add(2 * lo), None, |b| sync(b), |e| {
                    // Chunk boundary `e` = the span's next: start the chunk after it unless a
                    // thief has cut the range there.
                    if !steal {
                        return true;
                    }
                    let mut s = span.load(Ordering::Acquire);
                    loop {
                        let (_, next, limit) = span_unpack(s);
                        debug_assert_eq!(next, e);
                        if e >= limit {
                            return false;
                        }
                        let ne = chunk_range(np, chunk_at(np, e)).end;
                        match span.compare_exchange_weak(s, (s & !0xFFFF_0000) | (ne as u64) << 16, Ordering::AcqRel, Ordering::Acquire) {
                            Ok(_) => return true,
                            Err(x) => s = x,
                        }
                    }
                })
            };
            if steal {
                span.store(0, Ordering::Release);
            }
            if tail.is_some() && *locks[gi].lock().unwrap() == np {
                complete[gi].store(true, Ordering::Release);
            }
            end
        };
        loop {
            let unit = {
                let mut left = pending[pair].lock().unwrap();
                match left.take() {
                    Some(u) => Some(u),
                    None => {
                        let two = coupled.load(Ordering::Relaxed);
                        let u = next.fetch_add(if two { 2 } else { 1 }, Ordering::Relaxed);
                        if two && u + 1 < units {
                            *left = Some(u + 1);
                        }
                        (u < units).then_some(u)
                    }
                }
            };
            let Some(u) = unit else { break };
            let (gi, ref range) = schedule[u];
            let ws = ws.get_or_insert_with(SmsWorker::new);
            ran += 1;
            let (from, base) = (range.start, progressed);
            let end = run(gi, range.clone(), ws, &mut |b_done| {
                #[cfg(test)]
                if TEST_STALL_WORKER.load(Ordering::Relaxed) == worker + 1 && ran == 1 && b_done - from <= 16 {
                    std::thread::sleep(std::time::Duration::from_millis(200));
                }
                let d = base + (b_done - from);
                mine.store(d, Ordering::Release);
                if !coupled.load(Ordering::Relaxed) {
                    return;
                }
                let o = other.load(Ordering::Acquire);
                if o + PAIR_LEAD >= d || o + 8 * PAIR_LEAD < d {
                    return;
                }
                // The partner's progress is on a line of its own: with WAITPKG this thread
                // sleeps on that line (its sibling has the core to itself meanwhile) instead of
                // spinning on it. The clock is read once a wait outlasts its first sleep or
                // 64 spins, so short waits do not pay for it.
                let sleep = waitpkg;
                let mut start: Option<std::time::Instant> = None;
                let mut spins = 0u32;
                while other.load(Ordering::Acquire) + PAIR_LEAD < d {
                    if sleep {
                        unsafe { umwait_on(other as *const AtomicUsize as *const u8, || other.load(Ordering::Acquire) + PAIR_LEAD >= d) };
                    } else {
                        core::hint::spin_loop();
                    }
                    spins += 1;
                    if (sleep || spins % 64 == 0) && start.get_or_insert_with(std::time::Instant::now).elapsed() > SIBLING_WAIT {
                        coupled.store(false, Ordering::Relaxed);
                        let k = DECOUPLED_PAIRS.fetch_add(1, Ordering::Relaxed) as usize;
                        if k < 16 {
                            DECOUPLED_AT[k].store(((t0.elapsed().as_micros() as u32) << 4) | worker as u32, Ordering::Relaxed);
                        }
                        return;
                    }
                }
                if sleep {
                    // Stagger the released leader by ~16 us (~half a quarter) in one C0.1 sleep
                    // so SMT siblings execute p5 prefix and p0 tail27/VNNI out of phase.
                    unsafe {
                        core::arch::asm!(".byte 0xf3, 0x0f, 0xae, 0xf0", in("rax") mine as *const AtomicUsize as *const u8, options(nostack, preserves_flags));
                        let deadline = core::arch::x86_64::_rdtsc().wrapping_add(3 * SIBLING_UMWAIT_TSC);
                        core::arch::asm!(".byte 0xf2, 0x0f, 0xae, 0xf1", in("ecx") 1u32, in("eax") deadline as u32, in("edx") (deadline >> 32) as u32, options(nostack));
                    }
                }
            });
            progressed += end - from;
            mine.store(progressed, Ordering::Release);
        }
        // The queue is empty: from here on this runner's sibling does not wait for it. Take the
        // units other pairs' slower siblings have not started, then the unstarted chunks of the
        // unit with the most of them (the later half of them, so a runner that lost its CPU keeps
        // little), until no runner has a chunk left to start.
        mine.store(usize::MAX / 2, Ordering::Release);
        watching[worker].store(true, Ordering::Release);
        // Per runner: its span when this runner last saw it change, and when that was.
        let mut seen: Vec<(u64, std::time::Instant)> = spans.iter().map(|s| (s.load(Ordering::Relaxed), std::time::Instant::now())).collect();
        // When this runner last ran out of work (the profile's end, not the end of its watch).
        let mut out_of_work: Option<u32> = None;
        while steal {
            if let Some(u) = pending.iter().find_map(|p| p.lock().unwrap().take()) {
                let ws = ws.get_or_insert_with(SmsWorker::new);
                ran += 1;
                let (gi, ref range) = schedule[u];
                run(gi, range.clone(), ws, &mut |_| {});
                out_of_work = None;
                continue;
            }
            let mut best: Option<(usize, usize, u64)> = None;
            for (w, sp) in spans.iter().enumerate() {
                let s = sp.load(Ordering::Acquire);
                let (_, next, limit) = span_unpack(s);
                if w != worker && next < limit && best.map_or(true, |(left, _, _)| limit - next > left) {
                    best = Some((limit - next, w, s));
                }
            }
            let Some((_, w, s)) = best else {
                out_of_work.get_or_insert_with(|| t0.elapsed().as_micros() as u32);
                if let Some(tail) = tail {
                    let sib = worker ^ 1;
                    if sib < spans.len() && spans[sib].load(Ordering::Acquire) == 0 && watching[sib].load(Ordering::Acquire) && tail(dst, &complete) {
                        continue;
                    }
                }
                // Nothing left to start. A runner still inside its last chunk whose unit has not
                // advanced for STALL is not running: another task holds its pinned CPU. Unpin it
                // so that it moves to a CPU whose runner is done; yield so that it gets one.
                let mut busy = false;
                for (w, sp) in spans.iter().enumerate() {
                    let s = sp.load(Ordering::Acquire);
                    if w == worker || (s == 0 && watching[w].load(Ordering::Acquire)) {
                        continue;
                    }
                    busy = true;
                    if seen[w].0 != s {
                        seen[w] = (s, std::time::Instant::now());
                    } else if rescue && seen[w].1.elapsed() > STALL && !moved[w].load(Ordering::Acquire) {
                        let tid = tids[w].load(Ordering::Relaxed);
                        if tid > 0 && !moved[w].swap(true, Ordering::AcqRel) && placement.is_some_and(|p| p.release(tid, w)) {
                            RESCUED.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                }
                if !busy || !rescue {
                    break;
                }
                for _ in 0..64 {
                    core::hint::spin_loop();
                }
                std::thread::yield_now();
                continue;
            };
            let (gi, next, limit) = span_unpack(s);
            let mut cuts = vec![next];
            while *cuts.last().unwrap() < limit {
                cuts.push(chunk_range(np, chunk_at(np, *cuts.last().unwrap())).end);
            }
            let k = cuts.len() - 1;
            let split = cuts[k / 2];
            if spans[w].compare_exchange(s, (s & !0xFFFF) | split as u64, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                STOLEN.fetch_add(1, Ordering::Relaxed);
                let ws = ws.get_or_insert_with(SmsWorker::new);
                ran += 1;
                run(gi, split..limit, ws, &mut |_| {});
                out_of_work = None;
            }
        }
        mine.store(usize::MAX / 2, Ordering::Release);
        if worker < 16 {
            WORKER_END_US[worker].store(out_of_work.unwrap_or_else(|| t0.elapsed().as_micros() as u32), Ordering::Relaxed);
            WORKER_GROUPS[worker].store(ran, Ordering::Relaxed);
            if diag {
                let usage = thread_usage();
                WORKER_CPU_US[worker].store((usage.0 - usage0.0) as u32, Ordering::Relaxed);
                WORKER_IVCSW[worker].store((usage.1 - usage0.1) as u32, Ordering::Relaxed);
                WORKER_FAULTS[worker].store((usage.2 - usage0.2) as u32, Ordering::Relaxed);
                WORKER_VCSW[worker].store((usage.3 - usage0.3) as u32, Ordering::Relaxed);
                WORKER_WAIT_US[worker].store((thread_wait_ns().saturating_sub(wait0) / 1000) as u32, Ordering::Relaxed);
            }
        }
    });
    if !dispatched {
        // A busy or single-thread pool cannot run the coupled runner state machine.
        // The original independent full-group algorithm needs no sibling progress.
        let mut ws = SmsWorker::new();
        for gi in 0..groups {
            let c0 = gi * g;
            let gc = g.min(columns.len() - c0);
            unsafe { group(&columns[c0..c0 + gc], keys, np, 0..np, RowsOut::Full,
                &mut ws, (dst as *mut [u32; N]).add(2 * c0), None, |_| {}, |_| true) };
        }
    }
    if let Some(sys0) = sys0 {
        let delta = sys_delta(&sys0, &sys_snapshot());
        if let Ok(mut s) = SYS_DELTA.lock() {
            *s = delta;
        }
    }
}

// =============================================================================================
// two units per core, run by its two hyperthreads together
// =============================================================================================
//
// A step of a unit is slicing, then per quarter the prefix lookups, six tail transforms and the
// sink. Only the tails are pure register arithmetic: with one sibling in them a core's two
// 512-bit ports are 97% busy whatever the other sibling does (lookups, stores, key-bound dot
// products), while two siblings outside the tails leave the ports a quarter idle and slow each
// other down by up to 40%. With one unit per thread the siblings' phases overlap as their
// stagger happens to leave them: one of the two is in the tails 86% of the time.
//
// Here a core's two units belong to both of its threads. A unit runs on a stack of its own. It
// stages each quarter one ahead of the quarter it has consumed (two staging buffers, see
// `SliceSink::ahead`) and posts the staged quarter's six tail blocks as a job for either thread.
// It gives its thread back when it needs a job that is not complete, and goes on, on whichever
// thread picks it up, once it is. The odd hyperthread takes jobs first and unit work only when
// no job is on offer; the even one the other way round, a block at a time when it has no unit
// to run. So one thread of a core is in the tails 93% of the time while the other stages and
// consumes for both units, and neither waits while the core has work of either kind. What is
// computed, and in which order per unit, is unchanged.
//
// Code on a unit's stack can change threads (within its core) at every `Slot::wait`: nothing
// thread-local may be held across one. `group` and the producer hold none.

#[cfg(target_os = "linux")]
core::arch::global_asm!(
    ".pushsection .text.labinius_sms_unit,\"ax\",@progbits",
    ".p2align 4",
    ".globl labinius_sms_unit_switch",
    ".hidden labinius_sms_unit_switch",
    ".type labinius_sms_unit_switch,@function",
    "labinius_sms_unit_switch:",
    "push rbp",
    "push rbx",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "mov qword ptr [rdi], rsp",
    "mov rsp, rsi",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop rbx",
    "pop rbp",
    "ret",
    ".size labinius_sms_unit_switch, . - labinius_sms_unit_switch",
    ".p2align 4",
    ".globl labinius_sms_unit_boot",
    ".hidden labinius_sms_unit_boot",
    ".type labinius_sms_unit_boot,@function",
    "labinius_sms_unit_boot:",
    "and rsp, -16",
    "mov rdi, r12",
    "call r13",
    "ud2",
    ".size labinius_sms_unit_boot, . - labinius_sms_unit_boot",
    ".popsection",
);

#[cfg(target_os = "linux")]
unsafe extern "C" {
    /// Pushes the callee-saved registers, stores the stack pointer to `*save`, loads `to` and
    /// pops them there: returns on the other stack, to whoever saved it. (The vector and mask
    /// registers are caller-saved: nothing lives in them across a call.)
    fn labinius_sms_unit_switch(save: *mut *mut u8, to: *mut u8);
    /// The first return address on a unit's stack: calls `r13(r12)`.
    fn labinius_sms_unit_boot();
}
/// Units only run where [`commit_roles`] exists.
#[cfg(not(target_os = "linux"))]
unsafe fn labinius_sms_unit_switch(_save: *mut *mut u8, _to: *mut u8) {
    unreachable!()
}
#[cfg(not(target_os = "linux"))]
unsafe fn labinius_sms_unit_boot() {
    unreachable!()
}

/// The two saved stack pointers of a unit: its own while it is suspended, and that of the thread
/// running it while it runs.
struct UnitStack {
    unit: *mut u8,
    runner: *mut u8,
    finished: bool,
}

/// What a unit's stack needs to commit it: the commitment's shared state, the slot's index, the
/// column group and the pair-batch range.
struct UnitArgs {
    shared: *const UnitShared<'static>,
    index: usize,
    gi: usize,
    range: core::ops::Range<usize>,
}

struct UnitShared<'a> {
    keys: &'a SmsKeys<'a>,
    columns: &'a [&'a [B128]],
    np: usize,
    dst: usize,
    locks: &'a [std::sync::Mutex<usize>],
    spans: &'a [std::sync::atomic::AtomicU64],
    complete: &'a [std::sync::atomic::AtomicBool],
    /// The work queue: units in hand-out order, the next to hand out, per core the unit its last
    /// claim left for its other slot, and the spans' publication tags.
    schedule: &'a [(usize, core::ops::Range<usize>)],
    next: &'a std::sync::atomic::AtomicUsize,
    pending: &'a [std::sync::Mutex<Option<usize>>],
    tags: &'a std::sync::atomic::AtomicU64,
}

/// A unit for a slot of core `core_idx`: the next of the queue (the core's two slots take
/// adjacent units, two column groups over one key range), then one another core's claim left
/// over, then the later half of the unstarted chunks of the unit with the most. Called by an
/// idle thread for an empty slot, and on a unit's stack at the start of its last step.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn acquire_unit(sh: &UnitShared, core_idx: usize) -> Option<(usize, core::ops::Range<usize>)> {
    use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed};
    let units = sh.schedule.len();
    let unit = {
        let mut left = sh.pending[core_idx].lock().unwrap();
        match left.take() {
            Some(u) => Some(u),
            None if sh.next.load(Relaxed) < units => {
                let u = sh.next.fetch_add(2, Relaxed);
                if u + 1 < units {
                    *left = Some(u + 1);
                }
                (u < units).then_some(u)
            }
            None => None,
        }
    };
    if let Some(u) = unit.or_else(|| sh.pending.iter().find_map(|p| p.lock().unwrap().take())) {
        let (gi, ref range) = sh.schedule[u];
        return Some((gi, range.clone()));
    }
    let np = sh.np;
    let mut best: Option<(usize, usize, u64)> = None;
    for (w, sp) in sh.spans.iter().enumerate() {
        let s = sp.load(Acquire);
        let (_, nx, limit) = span_unpack(s);
        if nx < limit && best.map_or(true, |(left, _, _)| limit - nx > left) {
            best = Some((limit - nx, w, s));
        }
    }
    let (_, w, s) = best?;
    let (gi, nx, limit) = span_unpack(s);
    let mut cuts = vec![nx];
    while *cuts.last().unwrap() < limit {
        cuts.push(chunk_range(np, chunk_at(np, *cuts.last().unwrap())).end);
    }
    let split = cuts[(cuts.len() - 1) / 2];
    if sh.spans[w].compare_exchange(s, (s & !0xFFFF) | split as u64, AcqRel, Relaxed).is_ok() {
        STOLEN.fetch_add(1, Relaxed);
        Some((gi, split..limit))
    } else {
        None
    }
}

/// Publishes slot `index`'s unit (group `gi` over `range`, its first chunk started) as idle
/// threads see it, with a fresh tag.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn publish_span(sh: &UnitShared, index: usize, gi: usize, range: &core::ops::Range<usize>) {
    use std::sync::atomic::Ordering::{Relaxed, Release};
    let first = chunk_range(sh.np, chunk_at(sh.np, range.start)).end;
    sh.spans[index].store(span_pack(gi, sh.tags.fetch_add(1, Relaxed), first, range.end), Release);
}

/// Tail blocks of a quarter, and how many of them a thread takes at a time: the one that takes
/// tails first, all a job has left (one locked instruction per job, behind the stores of a whole
/// job's blocks); the other, which only takes any while it has no unit to run, one.
const TAIL_BLOCKS: u32 = 6;
/// Whether a unit that owns its whole awaited job runs each tail block right before the sink
/// rows that read it ([`Slot::claim_lazy`]) instead of all six before any rows.
const LAZY_TAILS: bool = true;
const TB: usize = TAIL_BLOCKS as usize;
/// The bytes a wide-sink `rows` call reads from its first witness pointer: 16 batches x 27 rows
/// (see `sms_wide16`: every load is within `[w0, w0 + 16 * 27 * 64)`).
const SINK_READ_BYTES: isize = 16 * 27 * 64;

/// A quarter whose six tail blocks its unit claimed at its await without running them yet: the
/// posted staging buffer and quarter, and bit `j` set while block `j` has not run.
#[derive(Clone, Copy)]
struct LazyTails {
    buf: *mut i16,
    k: usize,
    left: u8,
}

static TAIL_SPANS: std::sync::OnceLock<Option<[(isize, isize); TB]>> = std::sync::OnceLock::new();
static TAIL_SPANS_PROBING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Per tail block `j`, the byte span `[lo, hi)` of a posted staging buffer that
/// `vb::r3pair_tail_block::<16>` writes ([`probe_tail_spans`]). The first caller probes; until the
/// probe is done other callers get `None` (no lazy tails) instead of waiting for it.
fn tail_spans() -> Option<&'static [(isize, isize); TB]> {
    if let Some(s) = TAIL_SPANS.get() {
        return s.as_ref();
    }
    if TAIL_SPANS_PROBING.swap(true, std::sync::atomic::Ordering::AcqRel) {
        return None;
    }
    TAIL_SPANS.get_or_init(|| unsafe { probe_tail_spans() }).as_ref()
}

/// Runs each tail block (quarters 0..4) on a scratch staging buffer filled with a fixed
/// pseudo-random pattern and records the lowest and highest 64-byte vector it changed (union
/// over quarters). `None` unless every block writes something and the six spans are disjoint.
unsafe fn probe_tail_spans() -> Option<[(isize, isize); TB]> {
    const BLOCKS: usize = 6 * 16 + 2;
    const VECS: usize = BLOCKS * 27;
    let mut buf: Box<[Blk27]> = zeroed_slice(BLOCKS);
    let mut pattern: Box<[Blk27]> = zeroed_slice(BLOCKS);
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    for b in pattern.iter_mut() {
        for v in b.0.iter_mut() {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            *v = ((s >> 48) as u16 as i16) >> 2;
        }
    }
    let p = buf.as_mut_ptr() as *mut i16;
    let q = pattern.as_ptr() as *const i16;
    let mut spans = [(isize::MAX, isize::MIN); TB];
    for k in 0..4usize {
        for j in 0..TB {
            core::ptr::copy_nonoverlapping(q, p, VECS * 32);
            vb::r3pair_tail_block::<16>(p, k, j);
            let (mut lo, mut hi) = (isize::MAX, isize::MIN);
            for v in 0..VECS {
                let a = core::slice::from_raw_parts(p.add(32 * v) as *const i16, 32);
                let b = core::slice::from_raw_parts(q.add(32 * v), 32);
                if a != b {
                    lo = lo.min(64 * v as isize);
                    hi = hi.max(64 * (v as isize + 1));
                }
            }
            if lo >= hi {
                return None;
            }
            spans[j] = (spans[j].0.min(lo), spans[j].1.max(hi));
        }
    }
    for a in 0..TB {
        for b in a + 1..TB {
            if spans[a].0 < spans[b].1 && spans[b].0 < spans[a].1 {
                return None;
            }
        }
    }
    drop(buf);
    Some(spans)
}
const TAILS_FIRST_TAKES: u32 = 6;
const UNITS_FIRST_TAKES: u32 = 2;
/// Blocks a unit claims at a time of the job it is about to wait on ([`Slot::wait`]): all that
/// are left, in one locked add. The staging data is the unit thread's own (it has just written
/// it), so running the whole job locally beats splitting it with a thread on another core, and
/// one claim per quarter instead of six drops five store-buffer drains, `done` stores and event
/// counts per quarter. Blocks the sibling already took stay its own (the wait then suspends).
const HELP_TAKES: u32 = TAIL_BLOCKS;
/// A slot holds no unit; a thread is inside its unit; its unit is suspended on a posted job.
const SLOT_EMPTY: u32 = 0;
const SLOT_RUNNING: u32 = 1;
const SLOT_WAITING: u32 = 2;
/// TSC cycles after which a suspended unit whose job is complete may be resumed by the thread
/// that did not run it last although that one is not busy elsewhere (it lost its CPU).
const FOREIGN_RESUME_TSC: isize = 2_000_000;
/// Bytes of a unit's stack and of the guard page below it.
const UNIT_STACK: usize = 512 << 10;
const UNIT_GUARD: usize = 4096;

/// One hyperthread's event counter on a 128-byte line pair of its own. Only its own thread
/// writes it; the other thread of the core reads it (and sleeps on it) only while it has nothing
/// to do. So the counting stores stay in the writer's L1 even where the two "siblings" are
/// separate cores: no false sharing with the sibling's counter, and no RFO stall at the next
/// locked block claim.
#[repr(align(128))]
struct EventLine(std::sync::atomic::AtomicUsize);

/// A core's two event counters, one per hyperthread: each counts what it does that its sibling
/// may be waiting for (a posted or completed job, a unit suspended or finished) with a plain
/// store, after the stores that make it visible; an idle thread sleeps on its sibling's.
struct CoreEvents([EventLine; 2]);

impl CoreEvents {
    /// Bumps hyperthread `me`'s own counter (a plain load and store on its private line).
    #[inline(always)]
    fn count(&self, me: usize) {
        use std::sync::atomic::Ordering::{Relaxed, Release};
        let c = &self.0[me].0;
        c.store(c.load(Relaxed).wrapping_add(1), Release);
    }
}

/// A posted chunk reconstruction: no job; its next piece (low bits) is ready / running; done.
const FJ_NONE: u32 = 0;
const FJ_READY: u32 = 0x10;
const FJ_BUSY: u32 = 0x20;
const FJ_DONE: u32 = 0x40;
const FJ_PIECE: u32 = 0xf;

/// What a chunk's reconstruction needs once its unit has gone on: the drained rows of its three
/// digit pairs, the unit's totals, and what the repair of flagged coefficients reads.
struct FJob {
    chunk: usize,
    g: usize,
    pend: *mut Batch32,
    total: *mut Total,
    keys: *const SmsKeys<'static>,
    cols: *const &'static [B128],
    ncols: usize,
    flags: Vec<RepairFlag>,
    /// The banks of the digit-4 inverse (`pend[2]`); none: deferred to the next chunk.
    four: [BankJob; 2],
}

impl FJob {
    fn none() -> Self {
        FJob { chunk: 0, g: 0, pend: core::ptr::null_mut(), total: core::ptr::null_mut(), keys: core::ptr::null(), cols: core::ptr::null(), ncols: 0, flags: Vec::new(), four: [None, None] }
    }
}

/// Piece `piece` of a chunk's reconstruction (its paired inverse [`PIECES`]), exactly as `group` runs it
/// inline (the inverse blocks, then the pass that adds into the totals), and after the last
/// piece the repair of the flagged coefficients. The pieces run one at a time, in order.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn f_piece(j: &mut FJob, piece: usize) {
    let pd = &mut *j.pend.add(piece);
    let banks = if piece == 2 { j.four } else { PIECES[piece].map(|b| b.map(|d| (d, j.chunk))) };
    let keys = &*j.keys;
    let cols = core::slice::from_raw_parts(j.cols, j.ncols);
    if banks.iter().any(Option::is_some) {
        for blk in 0..4 {
            gen_small::intt_sms_scaled_blk_9721(pd, blk);
        }
        reconstruct_banks(pd, banks, keys, cols, &mut *j.total, j.g, &mut j.flags);
    }
    if piece == PIECES.len() - 1 && !j.flags.is_empty() {
        apply_repair_flags(&mut j.flags, &mut *j.total);
    }
}

/// A posted quarter of a unit: its six tail blocks, handed out in runs to either hyperthread of
/// the unit's core.
#[repr(align(64))]
struct TailJob {
    /// Blocks handed out so far (six or more: none left): the one word both threads write, one
    /// locked add per run of blocks.
    next: std::sync::atomic::AtomicU32,
    /// Blocks finished by the even and by the odd hyperthread (each written by its own only).
    done: [std::sync::atomic::AtomicU32; 2],
    quarter: std::sync::atomic::AtomicUsize,
    blocks: std::sync::atomic::AtomicPtr<i16>,
    /// The posting's number on its core: older jobs go first.
    seq: std::sync::atomic::AtomicUsize,
}

impl TailJob {
    fn new() -> Self {
        use std::sync::atomic::{AtomicPtr, AtomicU32, AtomicUsize};
        TailJob {
            next: AtomicU32::new(TAIL_BLOCKS),
            done: [AtomicU32::new(TAIL_BLOCKS), AtomicU32::new(0)],
            quarter: AtomicUsize::new(0),
            blocks: AtomicPtr::new(core::ptr::null_mut()),
            seq: AtomicUsize::new(0),
        }
    }

    /// Whether all six blocks are done.
    #[inline(always)]
    fn complete(&self) -> bool {
        use std::sync::atomic::Ordering::Acquire;
        self.done[0].load(Acquire) + self.done[1].load(Acquire) == TAIL_BLOCKS
    }

    /// Runs up to `want` of the job's blocks, if any is left to hand out, as hyperthread `me` of
    /// the core, and counts an event.
    #[inline]
    unsafe fn run(&self, me: usize, want: u32, events: &CoreEvents) -> bool {
        use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
        if self.next.load(Acquire) >= TAIL_BLOCKS {
            return false;
        }
        let n = self.next.fetch_add(want, AcqRel);
        if n >= TAIL_BLOCKS {
            return false;
        }
        let end = (n + want).min(TAIL_BLOCKS);
        // Written before `next` went to zero for this posting, so read after the claim.
        let (wbuf, k) = (self.blocks.load(Relaxed), self.quarter.load(Relaxed));
        for j in n..end {
            vb::r3pair_tail_block_next::<16>(wbuf, k, j as usize, j + 1 < end);
        }
        self.done[me].store(self.done[me].load(Relaxed) + (end - n), Release);
        events.count(me);
        true
    }
}

/// One of a core's two units and its posted jobs. Only the thread that moved `state` to
/// [`SLOT_RUNNING`] touches the unit's stack, arguments and scratch.
#[repr(align(128))]
struct Slot {
    state: std::sync::atomic::AtomicU32,
    /// Which of its two jobs the suspended unit needs complete before it can go on.
    waits_on: std::sync::atomic::AtomicU32,
    /// Quarter `k`'s tails are job `k & 1`: the quarter being staged or awaited and the one before.
    jobs: [TailJob; 2],
    /// The hyperthread (0 or 1 of its core) inside the unit, and the core's event counters.
    on: std::sync::atomic::AtomicU32,
    events: *const CoreEvents,
    /// The unit's posted chunk reconstruction ([`FJob`]): [`FJ_NONE`], [`FJ_READY`] or
    /// [`FJ_BUSY`] with the piece (digit pair) to run or running in the low bits, or [`FJ_DONE`].
    fj: std::sync::atomic::AtomicU32,
    fj_args: core::cell::UnsafeCell<FJob>,
    stack: core::cell::UnsafeCell<UnitStack>,
    top: *mut u8,
    unit: core::cell::UnsafeCell<Option<UnitArgs>>,
    ws: core::cell::UnsafeCell<Option<SmsWorker>>,
    /// Per job: its quarter's lazily claimed tail blocks not yet run ([`Slot::claim_lazy`]).
    lazy: core::cell::UnsafeCell<[LazyTails; 2]>,
    #[cfg(test)]
    test_stall: std::sync::atomic::AtomicBool,
}
unsafe impl Sync for Slot {}
unsafe impl Send for Slot {}

impl Slot {
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    fn new(events: *const CoreEvents, top: *mut u8) -> Self {
        Slot {
            state: std::sync::atomic::AtomicU32::new(SLOT_EMPTY),
            waits_on: std::sync::atomic::AtomicU32::new(0),
            jobs: [TailJob::new(), TailJob::new()],
            on: std::sync::atomic::AtomicU32::new(0),
            events,
            fj: std::sync::atomic::AtomicU32::new(FJ_NONE),
            fj_args: core::cell::UnsafeCell::new(FJob::none()),
            stack: core::cell::UnsafeCell::new(UnitStack { unit: core::ptr::null_mut(), runner: core::ptr::null_mut(), finished: true }),
            top,
            unit: core::cell::UnsafeCell::new(None),
            ws: core::cell::UnsafeCell::new(None),
            lazy: core::cell::UnsafeCell::new([LazyTails { buf: core::ptr::null_mut(), k: 0, left: 0 }; 2]),
            #[cfg(test)]
            test_stall: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// Called on the unit's stack: quarter `k`'s six blocks are staged at `wbuf`, from now on
    /// either thread of the core may run their tails. The job's previous quarter is consumed.
    #[inline]
    unsafe fn post(&self, k: usize, wbuf: *mut i16) {
        use std::sync::atomic::Ordering::{Relaxed, Release};
        // A quarter lazily claimed on this job before has had all its rows: its staging buffer
        // was restaged for this one, so whatever it left unrun is not needed.
        (*self.lazy.get())[k & 1].left = 0;
        let (job, events, me) = (&self.jobs[k & 1], &*self.events, self.on.load(Relaxed) as usize);
        job.quarter.store(k, Relaxed);
        job.blocks.store(wbuf, Relaxed);
        job.done[0].store(0, Relaxed);
        job.done[1].store(0, Relaxed);
        // Later than every job posted before it on this core (the invariant TSC is common to
        // both threads), without reading the sibling's event line on every post.
        job.seq.store(core::arch::x86_64::_rdtsc() as usize, Relaxed);
        job.next.store(0, Release);
        events.count(me);
    }

    /// Called on the unit's stack: returns once quarter `k`'s tails are complete, on whichever
    /// thread of the core resumes the unit if it has to give its thread back meanwhile. The fast
    /// path (job complete) stays inline in the producer; the help path is out of line.
    #[inline]
    unsafe fn wait(&self, k: usize) {
        if !self.jobs[k & 1].complete() {
            self.help_then_wait(k & 1);
        }
    }

    /// Help-first wait on job `job`: the thread running the unit (`self.on`, read now since the
    /// unit may have changed threads since its last wait) claims in one locked add
    /// ([`HELP_TAKES`]) and runs every block of the awaited job that no thread has claimed yet,
    /// on the staging data it has
    /// just written (still in its own caches). Only blocks still in flight on the sibling make it
    /// give its thread back ([`Slot::suspend`]); the runner resumes it only once the job is
    /// complete, so this returns only with the job complete. Nothing thread-local is held across
    /// the suspend.
    #[inline(never)]
    unsafe fn help_then_wait(&self, job: usize) {
        use std::sync::atomic::Ordering::{Acquire, Relaxed};
        let j = &self.jobs[job];
        #[cfg(test)]
        if self.test_stall.load(Acquire) {
            // Tests: the injected stall goes through the suspend path as before.
            self.suspend(job);
            return;
        }
        let (me, events) = (self.on.load(Relaxed) as usize, &*self.events);
        // Each successful claim advances `next`; a failed one finds it at TAIL_BLOCKS or past.
        while j.next.load(Acquire) < TAIL_BLOCKS {
            j.run(me, HELP_TAKES, events);
        }
        if !j.complete() {
            self.suspend(job);
        }
    }

    /// Called on the unit's stack at its await of quarter `k`: if no thread has claimed any of
    /// the job's blocks, claims all six in one compare-and-swap and records them as lazy, to run
    /// one at a time right before the sink rows that read them ([`Slot::lazy_before_rows`]).
    /// Returns `false` (the caller then waits as before) if lazy tails are off or unprobed yet,
    /// or another thread got a block first.
    #[inline]
    unsafe fn claim_lazy(&self, k: usize) -> bool {
        use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed};
        if !LAZY_TAILS {
            return false;
        }
        #[cfg(test)]
        if self.test_stall.load(Acquire) {
            return false;
        }
        let i = k & 1;
        let job = &self.jobs[i];
        if job.next.load(Acquire) != 0 || tail_spans().is_none() {
            return false;
        }
        if job.next.compare_exchange(0, TAIL_BLOCKS, AcqRel, Acquire).is_err() {
            return false;
        }
        (*self.lazy.get())[i] = LazyTails { buf: job.blocks.load(Relaxed), k: job.quarter.load(Relaxed), left: (1u8 << TAIL_BLOCKS) - 1 };
        true
    }

    /// Called on the unit's stack before every sink `rows` call: runs any lazily claimed tail
    /// block whose output the call reads (fast path: nothing pending).
    #[inline(always)]
    unsafe fn lazy_before_rows(&self, w0: *const i16) {
        let pending = {
            let l = &*self.lazy.get();
            l[0].left | l[1].left
        };
        if pending != 0 {
            self.lazy_trigger(w0);
        }
    }

    /// Runs every pending lazy tail block whose probed write span ([`tail_spans`]) overlaps the
    /// bytes `[w0, w0 + SINK_READ_BYTES)` the sink is about to read, and counts it done.
    #[inline(never)]
    unsafe fn lazy_trigger(&self, w0: *const i16) {
        use std::sync::atomic::Ordering::{Relaxed, Release};
        let spans = match TAIL_SPANS.get() {
            Some(Some(s)) => Some(s),
            _ => None,
        };
        let me = self.on.load(Relaxed) as usize;
        let lazy = &mut *self.lazy.get();
        for i in 0..2 {
            let e = lazy[i];
            if e.left == 0 {
                continue;
            }
            let lo = (w0 as isize).wrapping_sub(e.buf as isize);
            let hi = lo.wrapping_add(SINK_READ_BYTES);
            let mut left = e.left;
            for j in 0..TB {
                // Without spans (unreachable: entries exist only once probed) run them all.
                let hit = match spans {
                    Some(s) => s[j].0 < hi && lo < s[j].1,
                    None => true,
                };
                if left & (1u8 << j) != 0 && hit {
                    vb::r3pair_tail_block::<16>(e.buf, e.k, j);
                    left &= !(1u8 << j);
                    let d = &self.jobs[i].done[me];
                    d.store(d.load(Relaxed) + 1, Release);
                }
            }
            lazy[i].left = left;
        }
    }

    #[inline(never)]
    unsafe fn suspend(&self, job: usize) {
        #[cfg(test)]
        if self.test_stall.swap(false, std::sync::atomic::Ordering::AcqRel) {
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        self.waits_on.store(job as u32, std::sync::atomic::Ordering::Relaxed);
        let st = self.stack.get();
        labinius_sms_unit_switch(&mut (*st).unit, (*st).runner);
    }

    /// Called on the unit's stack at a chunk end: the chunk's reconstruction (three pieces, one
    /// per digit pair, in order) becomes background work for either thread of the core.
    unsafe fn f_post(&self, job: FJob) {
        use std::sync::atomic::Ordering::{Relaxed, Release};
        debug_assert_eq!(self.fj.load(Relaxed), FJ_NONE);
        *self.fj_args.get() = job;
        self.fj.store(FJ_READY, Release);
        (*self.events).count(self.on.load(Relaxed) as usize);
    }

    /// Runs the posted reconstruction's next piece, if one is ready, on the calling thread
    /// (hyperthread `me` of the core); returns whether it ran one.
    unsafe fn f_step(&self, me: usize) -> bool {
        use std::sync::atomic::Ordering::{AcqRel, Acquire, Release};
        let s = self.fj.load(Acquire);
        if s & FJ_READY == 0 || self.fj.compare_exchange(s, (s & FJ_PIECE) | FJ_BUSY, AcqRel, Acquire).is_err() {
            return false;
        }
        let piece = (s & FJ_PIECE) as usize;
        f_piece(&mut *self.fj_args.get(), piece);
        self.fj.store(if piece + 1 < 3 { FJ_READY | (piece as u32 + 1) } else { FJ_DONE }, Release);
        (*self.events).count(me);
        true
    }

    /// Called on the unit's stack before it drains into the rows the reconstruction reads, and
    /// before its own rows: runs what is left of the posted reconstruction, or waits for the
    /// piece the sibling is running.
    unsafe fn f_settle(&self) {
        use std::sync::atomic::Ordering::{Acquire, Relaxed};
        loop {
            let s = self.fj.load(Acquire);
            if s == FJ_NONE {
                return;
            }
            if s == FJ_DONE {
                self.fj.store(FJ_NONE, Relaxed);
                return;
            }
            if s & FJ_READY != 0 {
                self.f_step(self.on.load(Relaxed) as usize);
            } else if has_waitpkg() {
                umwait_on(&self.fj as *const std::sync::atomic::AtomicU32 as *const u8, || self.fj.load(Acquire) & FJ_BUSY == 0);
            } else {
                core::hint::spin_loop();
            }
        }
    }

    /// Whether the suspended unit's awaited job is complete (settled only for the slot's holder).
    #[inline]
    fn ready(&self) -> bool {
        self.jobs[self.waits_on.load(std::sync::atomic::Ordering::Relaxed) as usize & 1].complete()
    }

    /// Puts a unit on the slot's stack; the caller holds the slot ([`SLOT_RUNNING`]).
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    unsafe fn load(&self, args: UnitArgs) {
        *self.unit.get() = Some(args);
        // Six popped registers (r12: the slot, r13: the entry), the boot address, a pad.
        let sp = self.top.sub(64) as *mut usize;
        for i in 0..8 {
            *sp.add(i) = 0;
        }
        *sp.add(2) = unit_main as usize;
        *sp.add(3) = self as *const Slot as usize;
        *sp.add(6) = labinius_sms_unit_boot as usize;
        let st = self.stack.get();
        (*st).unit = sp as *mut u8;
        (*st).finished = false;
    }

    /// Runs the slot's unit on the calling thread (hyperthread `me` of the core) until it has to
    /// wait for a job or ends; the caller holds the slot. Leaves the slot [`SLOT_WAITING`] or
    /// [`SLOT_EMPTY`].
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    unsafe fn run(&self, me: usize) {
        use std::sync::atomic::Ordering::{Relaxed, Release};
        let st = self.stack.get();
        self.on.store(me as u32, Relaxed);
        labinius_sms_unit_switch(&mut (*st).runner, (*st).unit);
        self.state.store(if (*st).finished { SLOT_EMPTY } else { SLOT_WAITING }, Release);
        (*self.events).count(me);
    }
}

/// A unit's stack starts here (through `labinius_sms_unit_boot`): commits the slot's units with
/// [`group_ext`], whose sink gives the thread back whenever it needs a job that is not complete,
/// and never returns. At the start of a unit's last step it takes the slot's next unit
/// ([`acquire_unit`]) and publishes its span (the old span has no chunk left to claim or steal
/// by then). The last step stages the next unit's first quarter, and the next unit runs here, on
/// the same stack, scratch and jobs, starting primed. Without a next unit the slot empties.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
unsafe extern "C" fn unit_main(arg: *mut u8) -> ! {
    use std::sync::atomic::Ordering::{AcqRel, Acquire, Release};
    let slot = &*(arg as *const Slot);
    let u = (*slot.unit.get()).take().expect("a unit to run");
    let sh = &*u.shared;
    let (g, np) = (16usize, sh.np);
    let (index, core_idx) = (u.index, u.index / 2);
    let span = &sh.spans[index];
    let ws = (*slot.ws.get()).get_or_insert_with(SmsWorker::new);
    let (mut gi, mut range, mut primed) = (u.gi, u.range, false);
    loop {
        let lo = gi * g;
        let n = g.min(sh.columns.len() - lo);
        let mut ahead: Option<(usize, core::ops::Range<usize>)> = None;
        let primed_next = {
            let mut next_unit = || -> NextCols {
                let (ngi, nrange) = acquire_unit(sh, core_idx)?;
                publish_span(sh, index, ngi, &nrange);
                let nlo = ngi * g;
                let nn = g.min(sh.columns.len() - nlo);
                let first = chunk_range(np, chunk_at(np, nrange.start));
                let start = nrange.start;
                ahead = Some((ngi, nrange));
                // Only a first step of 16 pair batches is primed (always at the fixed shape).
                (first.end - first.start >= 16).then(|| (sh.columns[nlo..nlo + nn].as_ptr(), nn, start))
            };
            group_ext(&sh.columns[lo..lo + n], sh.keys, np, range.clone(), RowsOut::Part(&sh.locks[gi]), ws, (sh.dst as *mut [u32; N]).add(2 * lo), Some(slot), primed, Some(&mut next_unit as &mut dyn FnMut() -> NextCols), |_| {}, |e| {
                // Chunk boundary `e` = the span's next: start the chunk after it unless a thief
                // has cut the range there.
                let mut s = span.load(Acquire);
                loop {
                    let (_, next, limit) = span_unpack(s);
                    debug_assert_eq!(next, e);
                    if e >= limit {
                        return false;
                    }
                    let ne = chunk_range(np, chunk_at(np, e)).end;
                    match span.compare_exchange_weak(s, (s & !0xFFFF_0000) | (ne as u64) << 16, AcqRel, Acquire) {
                        Ok(_) => return true,
                        Err(x) => s = x,
                    }
                }
            })
            .1
        };
        if ahead.is_none() {
            span.store(0, Release);
        }
        if *sh.locks[gi].lock().unwrap() == np {
            sh.complete[gi].store(true, Release);
        }
        let Some((ngi, nrange)) = ahead else { break };
        gi = ngi;
        range = nrange;
        primed = primed_next;
    }
    let st = slot.stack.get();
    (*st).finished = true;
    labinius_sms_unit_switch(&mut (*st).unit, (*st).runner);
    std::process::abort()
}

/// Whether sibling pairs share their core's two units ([`commit_roles`]) or take one unit per
/// hyperthread ([`commit_paired`]: `LABINIUS_ROLES=0`, for A/B measurements).
#[cfg(target_os = "linux")]
fn roles_enabled() -> bool {
    static R: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *R.get_or_init(|| std::env::var("LABINIUS_ROLES").map_or(true, |v| v != "0"))
}

/// The commitment with two units per core (see above), with the units, their claims, the
/// stealing of unstarted chunks and the unpinning of stalled cores of [`commit_paired`]:
/// `false` if the units' stacks cannot be mapped or the pool is busy (nothing has been
/// committed then).
#[cfg(target_os = "linux")]
fn commit_roles(keys: &SmsKeys, columns: &[&[B128]], np: usize, workers: usize, placement: &crate::par::CorePlacement, dst: usize, tail_work: Option<TailWork>) -> bool {
    use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicUsize};
    unsafe extern "C" {
        fn mmap(addr: *mut core::ffi::c_void, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut core::ffi::c_void;
        fn munmap(addr: *mut core::ffi::c_void, len: usize) -> i32;
        fn mprotect(addr: *mut core::ffi::c_void, len: usize, prot: i32) -> i32;
    }
    let cores = workers / 2;
    let groups = columns.len().div_ceil(16);
    let schedule = unit_schedule(np, groups, 0);
    assert!(groups < 1 << 12 && np < 1 << 16);
    // The units' stacks: one mapping (pages come as they are touched), a guard page below each.
    let per = UNIT_GUARD + UNIT_STACK;
    // PROT_READ | PROT_WRITE; MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE.
    let map = unsafe { mmap(core::ptr::null_mut(), 2 * cores * per, 3, 0x2 | 0x20 | 0x4000, -1, 0) };
    if map as isize == -1 || map.is_null() {
        return false;
    }
    for s in 0..2 * cores {
        unsafe { mprotect((map as usize + s * per) as *mut core::ffi::c_void, UNIT_GUARD, 0) };
    }
    let locks: Vec<std::sync::Mutex<usize>> = (0..groups).map(|_| std::sync::Mutex::new(0)).collect();
    let complete: Vec<AtomicBool> = (0..groups).map(|_| AtomicBool::new(false)).collect();
    // Per slot: the unit it holds as idle threads see it (span_pack; 0: none).
    let spans: Vec<AtomicU64> = (0..2 * cores).map(|_| AtomicU64::new(0)).collect();
    let tags = AtomicU64::new(1);
    let events: Vec<CoreEvents> = (0..cores).map(|_| CoreEvents([EventLine(AtomicUsize::new(1)), EventLine(AtomicUsize::new(1))])).collect();
    let slots: Vec<Slot> = (0..2 * cores).map(|s| Slot::new(&events[s / 2], (map as usize + (s + 1) * per) as *mut u8)).collect();
    let next = AtomicUsize::new(0);
    // Per core: the unit its last claim left for its other slot.
    let pending: Vec<std::sync::Mutex<Option<usize>>> = (0..cores).map(|_| std::sync::Mutex::new(None)).collect();
    let shared = UnitShared { keys, columns, np, dst, locks: &locks, spans: &spans, complete: &complete, schedule: &schedule, next: &next, pending: &pending, tags: &tags };
    let shared_ptr = &shared as *const UnitShared as *const UnitShared<'static> as usize;
    let tids: Vec<AtomicI32> = (0..2 * cores).map(|_| AtomicI32::new(0)).collect();
    let moved: Vec<AtomicBool> = (0..2 * cores).map(|_| AtomicBool::new(false)).collect();
    let rescue = std::env::var_os("LABINIUS_NO_RESCUE").is_none();
    let waitpkg = has_waitpkg();
    STOLEN.store(0, Relaxed);
    RESCUED.store(0, Relaxed);
    DECOUPLED_PAIRS.store(0, Relaxed);
    let t0 = std::time::Instant::now();
    let taken: Vec<AtomicBool> = (0..2 * cores).map(|_| AtomicBool::new(false)).collect();
    let started = AtomicUsize::new(0);
    let dispatched = crate::par::pool().try_run_parallel(2 * cores, |_task| {
        let worker = placement.claim(&taken);
        if worker < 16 {
            WORKER_START_US[worker].store(t0.elapsed().as_micros() as u32, Relaxed);
        }
        tids[worker].store(crate::par::thread_id(), Relaxed);
        let _guard = placement.pin(worker);
        started.fetch_add(1, AcqRel);
        // See `commit_paired`: a runner stacked on a busy CPU gets it here, and its pin moves it.
        for _ in 0..4 {
            if started.load(Acquire) == 2 * cores {
                break;
            }
            std::thread::yield_now();
        }
        let (core, me) = (worker / 2, worker & 1);
        let tails_first = me == 1;
        let want = if tails_first { TAILS_FIRST_TAKES } else { UNITS_FIRST_TAKES };
        let mine = &slots[2 * core..2 * core + 2];
        let events = &events[core];
        // What the sibling counts: this thread sleeps on it when it finds nothing to do.
        let event = &events.0[me ^ 1].0;
        let mut ran = 0u32;
        let sh = unsafe { &*(shared_ptr as *const UnitShared<'static>) };
        // A unit for a slot of this core ([`acquire_unit`]: queue, left-over claims, steals).
        let acquire = || acquire_unit(sh, core);
        // Tail blocks of the core's oldest posted job that has one left.
        let tail = || -> bool {
            let mut best: Option<(&TailJob, usize)> = None;
            for s in mine {
                for job in &s.jobs {
                    if job.next.load(Acquire) < TAIL_BLOCKS {
                        let q = job.seq.load(Relaxed);
                        if best.map_or(true, |(_, b)| q < b) {
                            best = Some((job, q));
                        }
                    }
                }
            }
            best.is_some_and(|(job, _)| unsafe { job.run(me, want, events) })
        };
        // A stretch of unit work: a suspended unit whose awaited job is complete, or a new unit
        // for an empty slot. A suspended unit is resumed by the thread that ran it last: its
        // working set (accumulators, staging, totals: ~1 MB) is in that thread's caches, and
        // where a core's two threads do not share L1/L2 the other one would pull it over (and the
        // unit would bounce between them quarter by quarter). The other thread takes it only
        // while its runner is inside the core's other unit, or once its job has long been posted
        // (a runner that lost its CPU). A thread whose own unit is suspended starts no other
        // unit: the sibling is finishing that unit's tails and this thread resumes it next.
        let advance = |ran: &mut u32| -> bool {
            let mut pick: Option<(usize, bool, usize)> = None;
            let mut own_waiting = false;
            for (i, s) in mine.iter().enumerate() {
                if s.state.load(Acquire) != SLOT_WAITING {
                    continue;
                }
                let runner = s.on.load(Relaxed) as usize;
                let own = runner == me;
                own_waiting |= own;
                if !s.ready() {
                    continue;
                }
                let q = s.jobs[s.waits_on.load(Relaxed) as usize & 1].seq.load(Relaxed);
                if !own {
                    let other = &mine[i ^ 1];
                    let runner_busy = other.state.load(Acquire) == SLOT_RUNNING && other.on.load(Relaxed) as usize == runner;
                    #[allow(unused_unsafe)]
                    let now = unsafe { core::arch::x86_64::_rdtsc() } as usize;
                    if !runner_busy && (now.wrapping_sub(q) as isize) < FOREIGN_RESUME_TSC {
                        continue;
                    }
                }
                if pick.map_or(true, |(_, po, pq)| (own && !po) || (own == po && q < pq)) {
                    pick = Some((i, own, q));
                }
            }
            if let Some((i, _, _)) = pick {
                let s = &mine[i];
                if s.state.compare_exchange(SLOT_WAITING, SLOT_RUNNING, AcqRel, Acquire).is_ok() {
                    // The slot is this thread's now, what its unit waits on is settled: the
                    // sibling may have run it on to its next wait since the test above.
                    if s.ready() {
                        unsafe { s.run(me) };
                    } else {
                        s.state.store(SLOT_WAITING, Release);
                    }
                }
                return true;
            }
            if own_waiting {
                return false;
            }
            for i in 0..2 {
                let s = &mine[i];
                if s.state.load(Acquire) == SLOT_EMPTY && s.state.compare_exchange(SLOT_EMPTY, SLOT_RUNNING, AcqRel, Acquire).is_ok() {
                    let Some((gi, range)) = acquire() else {
                        s.state.store(SLOT_EMPTY, Release);
                        events.count(me);
                        return false;
                    };
                    let index = 2 * core + i;
                    publish_span(sh, index, gi, &range);
                    *ran += 1;
                    #[cfg(test)]
                    if TEST_STALL_WORKER.load(Relaxed) == worker + 1 && *ran == 1 {
                        s.test_stall.store(true, Release);
                    }
                    unsafe {
                        s.load(UnitArgs { shared: shared_ptr as *const UnitShared<'static>, index, gi, range });
                        s.run(me);
                    }
                    return true;
                }
            }
            false
        };
        // Per slot of the commitment: its span when this runner last saw it change, and when.
        let mut seen: Vec<(u64, std::time::Instant)> = spans.iter().map(|s| (s.load(Relaxed), std::time::Instant::now())).collect();
        let mut out_of_work: Option<u32> = None;
        loop {
            let before = event.load(Acquire);
            // A posted reconstruction piece: before single tail blocks for the thread that takes
            // unit work first, after tails and unit work for the other.
            let fjob = || mine.iter().any(|s| unsafe { s.f_step(me) });
            // Unit work first for both threads: a unit this thread can run (its own resumed, or a
            // new one, which at the end steals unstarted chunks from other cores) before tail
            // blocks of the sibling's unit, whose data lives in the sibling's caches. Tail help
            // remains for a thread that has nothing else to do.
            let _ = tails_first;
            let did = advance(&mut ran) || fjob() || tail();
            if did {
                out_of_work = None;
                continue;
            }
            if mine.iter().any(|s| s.state.load(Acquire) != SLOT_EMPTY) {
                // The sibling is inside the core's only runnable unit, or about to complete the
                // job a unit waits for: until its next event.
                if waitpkg {
                    unsafe { umwait_on(event as *const AtomicUsize as *const u8, || event.load(Acquire) != before) };
                } else {
                    core::hint::spin_loop();
                }
                continue;
            }
            // The core has no unit and found none to take: the work the caller has for idle
            // cores. Then, a slot elsewhere whose unit has not started a chunk for STALL has a
            // thread that is not running: unpin its core's two.
            out_of_work.get_or_insert_with(|| t0.elapsed().as_micros() as u32);
            if tail_work.is_some_and(|work| work(dst, &complete)) {
                continue;
            }
            let mut busy = false;
            for (w, sp) in spans.iter().enumerate() {
                let s = sp.load(Acquire);
                if s == 0 {
                    continue;
                }
                busy = true;
                if seen[w].0 != s {
                    seen[w] = (s, std::time::Instant::now());
                } else if rescue && seen[w].1.elapsed() > STALL {
                    for t in [w & !1, w | 1] {
                        if !moved[t].swap(true, AcqRel) {
                            let tid = tids[t].load(Relaxed);
                            if tid > 0 && placement.release(tid, t) {
                                RESCUED.fetch_add(1, Relaxed);
                            }
                        }
                    }
                }
            }
            if !busy || !rescue {
                break;
            }
            for _ in 0..64 {
                core::hint::spin_loop();
            }
            std::thread::yield_now();
        }
        if worker < 16 {
            WORKER_END_US[worker].store(out_of_work.unwrap_or_else(|| t0.elapsed().as_micros() as u32), Relaxed);
            WORKER_GROUPS[worker].store(ran, Relaxed);
        }
    });
    // The slots and their units' scratch (about 1 MB per slot) are left allocated like the
    // stacks below: freeing the large buffers munmaps them, a TLB shootdown on every CPU between
    // the commitment and the next phase, on the critical path. The prover exits through `_exit`.
    core::mem::forget(slots);
    // The unit stacks (2 * cores * (UNIT_GUARD + UNIT_STACK), about 4 MB) are left mapped: an
    // munmap here is a TLB shootdown on every CPU between the commitment and the partials, on
    // the critical path. The prover exits through `_exit`, which tears the mapping down with the
    // rest of the address space.
    let _ = (map, per);
    // A busy or single-thread pool ran nothing: the caller's other path has the fallback.
    dispatched
}

/// The commitment's rows: `rows[2c]` is column `c` modulo 9721 in the NTT domain (canonical),
/// `rows[2c + 1]` its coefficients modulo TAIL_MODULUS.
pub type TailWork<'a> = &'a (dyn Fn(usize, &[std::sync::atomic::AtomicBool]) -> bool + Sync);

pub fn commit_columns_rows(keys: &SmsKeys, columns: &[&[B128]], workers: usize) -> Vec<[u32; N]> {
    commit_columns_rows_with_tail(keys, columns, workers, None)
}

pub fn commit_columns_rows_with_tail(keys: &SmsKeys, columns: &[&[B128]], workers: usize, tail: Option<TailWork>) -> Vec<[u32; N]> {
    commit_columns_rows_impl(keys, columns, workers, tail, None)
}

pub fn commit_columns_rows_prealloc(keys: &SmsKeys, columns: &[&[B128]], workers: usize, tail: Option<TailWork>, prealloc: Vec<[u32; N]>) -> Vec<[u32; N]> {
    commit_columns_rows_impl(keys, columns, workers, tail, Some(prealloc))
}

fn commit_columns_rows_impl(keys: &SmsKeys, columns: &[&[B128]], workers: usize, tail: Option<TailWork>, prealloc: Option<Vec<[u32; N]>>) -> Vec<[u32; N]> {
    assert!((DIGITS/2*chunk_count(keys.elements))as i64*HIGH_UPDATE_BOUND<HIGH_LIMIT,"split-total bound");
    assert!(!columns.is_empty(), "at least one witness column");
    let len = columns[0].len();
    for c in columns {
        assert_eq!(c.len(), len);
    }
    assert_eq!(len % 8, 0);
    let np = len / 8;
    assert_eq!(keys.elements, 2 * np);
    assert_eq!(keys.pairs.len(), (np / LOCK) * LOCK_WORDS);
    let g = 16usize;
    let groups = columns.len().div_ceil(g);
    let (mut rows, prefaulted) = match prealloc {
        Some(v) if v.capacity() >= columns.len() * 2 => (v, true),
        _ => (Vec::with_capacity(columns.len() * 2), false),
    };
    let dst = rows.as_mut_ptr() as usize;
    if !prefaulted {
        // Pre-fault each 2 MiB huge page once so 8 workers in write_rows do not race on do_huge_pmd_anonymous_page.
        let total_bytes = columns.len() * 2 * core::mem::size_of::<[u32; N]>();
        let pages = total_bytes.div_ceil(2 << 20);
        if pages > 1 && workers > 1 {
            let runners = pages.min(workers);
            crate::par::pool().run(runners, |p| {
                let mut idx = p;
                while idx < pages {
                    unsafe { core::ptr::write_volatile((dst + (idx << 21)) as *mut u8, 0) };
                    idx += runners;
                }
            });
        } else {
            let mut off = 0usize;
            while off < total_bytes {
                unsafe { core::ptr::write_volatile((dst + off) as *mut u8, 0) };
                off += 2 << 20;
            }
        }
    }
    let paired = if workers >= 2 && workers % 2 == 0 && groups > 1 { crate::par::CorePlacement::for_sibling_pairs(workers) } else { None };
    if let Some(placement) = paired {
        #[cfg(target_os = "linux")]
        let shared = end_mode() == 0 && roles_enabled() && commit_roles(keys, columns, np, workers, &placement, dst, tail);
        #[cfg(not(target_os = "linux"))]
        let shared = false;
        if !shared {
            commit_paired(keys, columns, np, workers, Some(&placement), dst, tail);
        }
    } else {
        let workers = workers.clamp(1, groups);
        let next = std::sync::atomic::AtomicUsize::new(0);
        let placement = crate::par::CorePlacement::for_logical(workers).or_else(|| crate::par::CorePlacement::for_workers(workers));
        crate::par::pool().run(workers, |worker| {
            let _guard = placement.as_ref().and_then(|p| p.pin(worker));
            let mut ws: Option<SmsWorker> = None;
            loop {
                let gi = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if gi >= groups {
                    break;
                }
                let c0 = gi * g;
                let gc = g.min(columns.len() - c0);
                let ws = ws.get_or_insert_with(SmsWorker::new);
                unsafe { group(&columns[c0..c0 + gc], keys, np, 0..np, RowsOut::Full, ws, (dst as *mut [u32; N]).add(2 * c0), None, |_| {}, |_| true) };
            }
        });
    }
    unsafe { rows.set_len(columns.len() * 2) };
    rows
}

/// Column `c`'s coefficients modulo [`MODULUS`] from its two rows (reference recombination).
pub fn column_coefficients(base: &[u32; N], tail: &[u32; N]) -> Vec<u64> {
    let mut out = vec![0i16; N];
    crate::bd::coefficients_from_rows(P, &[base], &mut out);
    let inv = inv_tail();
    (0..N)
        .map(|i| {
            let r = (out[i] as i64).rem_euclid(P as i64) as u64;
            let t = tail[i] as u64;
            // v=t+TAIL_MODULUS*k with v congruent to r modulo P
            let k = ((r + P as u64 - t % P as u64) % P as u64) * inv % P as u64;
            t + k*TAIL_MODULUS as u64
        })
        .collect()
}
/// Compute this fixed inverse in CTFE: a const fn alone can still execute a
/// search each time the runtime CRT lift calls it.
pub const TAIL_INVERSE: u64 = {
    let t = TAIL_MODULUS as u64 % P as u64;
    let mut x = 1u64;
    while (x * t) % P as u64 != 1 {
        x += 1;
        assert!(x < P as u64, "tail and NTT moduli must be coprime");
    }
    x
};
const _: () = assert!((TAIL_INVERSE * TAIL_MODULUS as u64) % P as u64 == 1);
/// Inverse of the selected tail modulus modulo 9721.
pub const fn inv_tail() -> u64 {
    TAIL_INVERSE
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xorshift(state: &mut u64) -> u64 {
        *state ^= *state << 13;
        *state ^= *state >> 7;
        *state ^= *state << 17;
        *state
    }

    /// `t = sum_j A_j s_j mod Q` straight from the coefficients.
    const DIGIT_BOUND: i8 = pair_codec::CAP as i8;
    fn reference(a: &[u128], col: &[B128]) -> Vec<u64> {
        let q = MODULUS;
        let elements = col.len() / 4;
        let mut acc = vec![0u128; 2 * N];
        for j in 0..elements {
            let aj = &a[j * N..(j + 1) * N];
            for c in 0..512 {
                let (bit, k) = (c / 4, c % 4);
                if (col[4 * j + k].0 >> bit) & 1 == 1 {
                    for m in 0..N {
                        acc[c + m] = (acc[c + m] + aj[m]) % q;
                    }
                }
            }
        }
        for k in (N..2 * N).rev() {
            let v = acc[k];
            acc[k - 324] = (acc[k - 324] + v) % q;
            acc[k - 648] = (acc[k - 648] + q - v) % q;
        }
        acc[..N].iter().map(|&x| x as u64).collect()
    }

    #[test]
    fn high_reduction_exhaustive_domain(){
        let mut base=-HIGH_LIMIT;
        while base<=HIGH_LIMIT{let values:[i32;16]=core::array::from_fn(|i|(base+i as i64)as i32);let mut got=[0i32;16];unsafe{_mm512_storeu_si512(got.as_mut_ptr().cast(),reduce_hi55(_mm512_loadu_si512(values.as_ptr().cast())));}
            for i in 0..16{assert_eq!(got[i],values[i].rem_euclid(55));}base+=16;
        }
    }

    #[test]
    fn split_totals_preserve_exact_long_sums(){
        let mut seed=0x628d54a7c13e90bf;
        for trial in 0..1000{let mut lo:[i32;16]=core::array::from_fn(|i|if i%2==0{0}else{65535});let mut hi=[0i32;16];let mut expected:Vec<i64>=lo.iter().map(|&v|v as i64).collect();
            for step in 0..48{let low:[i32;16]=core::array::from_fn(|i|if step==0{if i%2==0{LOW_UPDATE_BOUND as i32}else{-LOW_UPDATE_BOUND as i32}}else{(xorshift(&mut seed)%(2*LOW_UPDATE_BOUND+1)as u64)as i64 as i32-LOW_UPDATE_BOUND as i32});let high:[i32;16]=core::array::from_fn(|_|if step%3==2{(xorshift(&mut seed)%2200001)as i32-1100000}else{0});
                for i in 0..16{expected[i]+=low[i]as i64+65536*high[i]as i64;}
                unsafe{let(a,b)=split_add(_mm512_loadu_si512(lo.as_ptr().cast()),_mm512_loadu_si512(hi.as_ptr().cast()),_mm512_loadu_si512(low.as_ptr().cast()),_mm512_loadu_si512(high.as_ptr().cast()));_mm512_storeu_si512(lo.as_mut_ptr().cast(),a);_mm512_storeu_si512(hi.as_mut_ptr().cast(),b);let mut reduced=[0i32;16];_mm512_storeu_si512(reduced.as_mut_ptr().cast(),reduce_hi55(b));for i in 0..16{assert!((0..65536).contains(&lo[i]));assert_eq!(lo[i]as i64+65536*hi[i]as i64,expected[i],"trial{trial}step{step}");assert_eq!(lo[i]as i64+65536*reduced[i]as i64,expected[i].rem_euclid(TAIL_MODULUS as i64));}}
            }
        }
    }

    #[test]
    fn moments_match_direct() {
        let mut s = 0x77u64;
        let l: [i8; N] = core::array::from_fn(|_| ((xorshift(&mut s) % (2 * DIGIT_BOUND as u64 + 1)) as i64 - DIGIT_BOUND as i64) as i8);
        let mut s1 = [0i64; N];
        let mut s2 = [0i64; N];
        let mut cr = [0i64; N / 2];
        moment_rows(&l, &mut s1, &mut s2, &mut cr);
        let mut d1 = [0i64; N];
        let mut d2 = [0i64; N];
        let mut dc = [0i64; N / 2];
        for i in 0..512 {
            let mut k = vec![0i64; 2 * N];
            for m in 0..N {
                k[m + i] = l[m] as i64;
            }
            for j in (N..2 * N).rev() {
                let v = k[j];
                k[j - 324] += v;
                k[j - 648] -= v;
            }
            for m in 0..N {
                d1[m] += k[m];
                d2[m] += k[m] * k[m];
            }
            for m in 0..N / 2 {
                dc[m] += k[m] * k[m + N / 2];
            }
        }
        assert_eq!(s1, d1);
        assert_eq!(s2, d2);
        assert_eq!(cr, dc);
    }

    #[test]
    fn folded_reduction_exhaustive_domain() {
        if !std::is_x86_feature_detected!("avx512bw") { return; }
        let limit = acc_after_reduce_c(P) as i32;
        let mut base = -limit;
        while base <= limit {
            let words: [i32; 16] = core::array::from_fn(|lane| (base + lane as i32).min(limit));
            let mut got = [0i32; 16];
            unsafe {
                let x = _mm512_loadu_si512(words.as_ptr().cast());
                _mm512_storeu_si512(got.as_mut_ptr().cast(), red_folded(x));
            }
            for lane in 0..16 {
                assert!(got[lane].abs() < P as i32, "x={}, r={}", words[lane], got[lane]);
                assert_eq!((words[lane] - got[lane]) % P as i32, 0,
                    "x={}, r={}", words[lane], got[lane]);
            }
            base += 16;
        }
    }

    #[test]
    fn transformed_mean_bias_matches_coefficient_subtraction() {
        let mut state = 0x6fe3b97d28a19541u64;
        for elements in [512usize, 640, 1024] {
            let chunks = chunk_count(elements);
            let means: Vec<i16> = (0..mur_len(elements)).map(|_| (xorshift(&mut state) % P as u64) as i16 - (P / 2) as i16).collect();
            let biases = initial_bias_from_means(&means, elements);
            let scales = gen_small::sms_key_scales_9721();
            for chunk in 0..chunks { for digit in 0..DIGITS {
                let mut batch = Batch32::zero(Representation::Coefficients);
                let x: [i16; N] = core::array::from_fn(|_| (xorshift(&mut state) % P as u64) as i16 - (P / 2) as i16);
                for m in 0..N { batch.v[m][0] = x[m]; }
                unsafe { gen_small::ntt_gen_batch32::<P>(&mut batch); }
                let fold = fold_bias(folds_in_chunk(elements/2,chunk));
                for slot in 0..N {
                    let value = batch.v[slot][0] as i64 * scales[usize::from(slot >= N / 2)] as i64
                        + (biases[(chunk * N + slot) * DIGITS + digit] - fold) as i64;
                    let value = value.rem_euclid(P as i64);
                    batch.v[slot][0] = if value > (P / 2) as i64 { (value - P as i64) as i16 } else { value as i16 };
                }
                unsafe { gen_small::intt_sms_scaled_batch32_9721(&mut batch); }
                for m in 0..N {
                    let expected = (x[m] as i64 - means[mean_index(digit, chunk, m, chunks)] as i64 + (P / 2) as i64)
                        .rem_euclid(P as i64) - (P / 2) as i64;
                    assert_eq!(batch.v[m][0] as i64, expected, "elements={elements} chunk={chunk} digit={digit} m={m}");
                }
            } }
        }
    }

    #[test]
    fn parts_cover_the_column_in_whole_chunks() {
        for np in [256usize, 512, 1024, 2048, 4096] {
            let ps = parts(np, END_PARTS);
            assert_eq!(ps[0], 0..np / 2);
            assert!(ps.windows(2).all(|w| w[0].end == w[1].start && w[1].start < w[1].end), "{np}: {ps:?}");
            assert_eq!(ps.last().unwrap().end, np);
            let cuts: Vec<usize> = (0..chunk_count(2 * np)).map(|c| chunk_range(np, c).start).collect();
            assert!(ps.iter().all(|r| cuts.contains(&r.start)), "{np}: {ps:?}");
            assert_eq!(ps.iter().map(|r| folds_in_range(np, r.clone())).sum::<usize>(), folds_in_range(np, 0..np));
        }
        assert_eq!(parts(2048, &[]), vec![0..1024, 1024..2048]);
    }

    #[test]
    fn commitment_matches_reference() {
        commitment_matches_reference_at(512, 7.5); // exact chunk boundary
        commitment_matches_reference_at(640, 7.5); // full and short chunks in each half
        commitment_matches_reference_at(1024, 7.5); // multiple full chunks
        commitment_matches_reference_at(2048, 7.5); // three chunks per half: three parts
    }

    fn commitment_matches_reference_at(elements: usize, floor: f64) {
        let ncols = 37usize;
        let mut s = 0x9e3779b97f4a7c15u64;
        let a: Vec<u128> = (0..elements * N).map(|_| ((xorshift(&mut s) as u128) << 64 | xorshift(&mut s) as u128) % MODULUS).collect();
        let data = SmsKeyData::build(&a, elements);
        eprintln!("sigma {:?}, wrong-accept bound per column {:.3e}", data.sigma_range, data.risk_per_column);
        let _ = floor; // The recovery certificate is the wrong-accept bound.
        let len = 4 * elements;
        let words: Vec<B128> = (0..len * ncols).map(|_| B128(((xorshift(&mut s) as u128) << 64) | xorshift(&mut s) as u128)).collect();
        let cols: Vec<&[B128]> = words.chunks_exact(len).collect();
        let keys = data.keys();
        for workers in [1usize, 3, 4, 8] {
            crate::repair176_runtime::reset();
            let rows = commit_columns_rows(&keys, &cols, workers);
            eprintln!("{elements} elements, {workers} workers: corrections {:?}", crate::repair176_runtime::counts());
            for c in [0usize, 1, 15, 16, 31, 36] {
                let got = column_coefficients(&rows[2 * c], &rows[2 * c + 1]);
                let want = reference(&a, cols[c]);
                assert!(got == want, "column {c} with {workers} workers differs");
            }
        }
    }
    #[test]
    fn groups_cut_at_chunk_boundaries_add_up_to_the_whole() {
        let elements = 2048usize;
        let np = elements / 2;
        let mut s = 0xc47a11u64;
        let a: Vec<u128> = (0..elements * N).map(|_| ((xorshift(&mut s) as u128) << 64 | xorshift(&mut s) as u128) % MODULUS).collect();
        let data = SmsKeyData::build(&a, elements);
        let keys = data.keys();
        let len = 4 * elements;
        let g = 16usize;
        let words: Vec<B128> = (0..len * g).map(|_| B128(((xorshift(&mut s) as u128) << 64) | xorshift(&mut s) as u128)).collect();
        let cols: Vec<&[B128]> = words.chunks_exact(len).collect();
        let mut ws = SmsWorker::new();
        let mut want = vec![[0u32; N]; 2 * g];
        unsafe { group(&cols, &keys, np, 0..np, RowsOut::Full, &mut ws, want.as_mut_ptr(), None, |_| {}, |_| true) };
        let bounds: Vec<usize> = (0..chunk_count(elements)).map(|c| chunk_range(np, c).start).chain([np]).collect();
        let hl = np / 2;
        for &cut in bounds.iter().filter(|&&b| b != 0 && b != hl && b != np) {
            let (h0, h1) = if cut < hl { (0..hl, hl..np) } else { (hl..np, 0..hl) };
            for order in 0..3 {
                let lock = std::sync::Mutex::new(0usize);
                let mut got = vec![[0u32; N]; 2 * g];
                // The cut half: its head (stopped at `cut` by the claim), and its tail.
                let pieces = [(h0.clone(), cut), (cut..h0.end, np), (h1.clone(), np)];
                for i in 0..3 {
                    let (r, stop) = pieces[(i + order) % 3].clone();
                    let end = unsafe { group(&cols, &keys, np, r.clone(), RowsOut::Part(&lock), &mut ws, got.as_mut_ptr(), None, |_| {}, |e| e < stop) };
                    assert_eq!(end, if stop < r.end { stop } else { r.end });
                }
                for c in 0..g {
                    assert!(column_coefficients(&got[2 * c], &got[2 * c + 1]) == column_coefficients(&want[2 * c], &want[2 * c + 1]), "column {c} differs, cut {cut} order {order}");
                }
            }
        }
    }

    /// A runner stalled inside its first unit has its unstarted chunks taken over by the idle
    /// runners at the queue's end, and the rows equal those of an unstalled commitment.
    #[test]
    fn stalled_runners_chunks_are_taken_over_with_identical_rows() {
        use std::sync::atomic::Ordering::Relaxed;
        let elements = 12 * CHUNK_PAIRS; assert_eq!(chunks_per_half(elements / 2), 3); // three chunks per half: a first-unit stall leaves one to take over
        let ncols = 80usize;
        let mut s = 0x57ea1u64;
        let a: Vec<u128> = (0..elements * N).map(|_| ((xorshift(&mut s) as u128) << 64 | xorshift(&mut s) as u128) % MODULUS).collect();
        let data = SmsKeyData::build(&a, elements);
        let len = 4 * elements;
        let words: Vec<B128> = (0..len * ncols).map(|_| B128(((xorshift(&mut s) as u128) << 64) | xorshift(&mut s) as u128)).collect();
        let cols: Vec<&[B128]> = words.chunks_exact(len).collect();
        let keys = data.keys();
        let want = commit_columns_rows(&keys, &cols, 1);
        let mut stolen = 0;
        for stall in [2usize, 5] {
            // A test running alongside may hold the pool (the commitment then runs inline).
            for _ in 0..5 {
                TEST_STALL_WORKER.store(stall, Relaxed);
                let got = commit_columns_rows(&keys, &cols, 8);
                TEST_STALL_WORKER.store(0, Relaxed);
                for c in 0..ncols {
                    assert!(column_coefficients(&got[2 * c], &got[2 * c + 1]) == column_coefficients(&want[2 * c], &want[2 * c + 1]), "column {c} differs with runner {} stalled", stall - 1);
                }
                let n = STOLEN.load(Relaxed);
                if n > 0 {
                    stolen += n;
                    break;
                }
            }
        }
        if crate::par::CorePlacement::for_sibling_pairs(8).is_some() {
            assert!(stolen >= 2, "no chunks were taken over");
        } else {
            eprintln!("no 4-core x 2-thread placement here: take-over not exercised");
        }
    }

    #[test]fn rep176_forced_alias_matches_schoolbook(){
      // A digit sum forced far from its mean (up to 9000, beyond P/2) must still come out exact:
      // the zero-syndrome decoder corrects the wrap or reveals it.
      let elements=1024;let mut seed=0x1765a9721u64;let a:Vec<u128>=(0..elements*N).map(|_|((xorshift(&mut seed)as u128)<<64|xorshift(&mut seed)as u128)%MODULUS).collect();let data=SmsKeyData::build(&a,elements);let keys=data.keys();let nc=chunk_count(elements);let range=chunk_range(elements/2,0);let(first,last)=(2*range.start,2*range.end);
      let(mut ran,mut skipped)=(0usize,0usize);
      for region in 0..8{for digit in 0..DIGITS{for sign in[-1i64,1]{for far in[true,false]{let m=81*region+if digit%2==0{0}else{80};let bound=9000i64;let target=sign*if far{bound-64}else{5700};let mean=data.repair.means[(digit*nc)*N+m]as i64;let mut actual=-mean;let mut words=vec![B128(0);4*elements];
       'choose:for i in 0..512{for e in first..last{let l=&data.repair.digits[(digit*elements+e)*N..(digit*elements+e+1)*N];let at=|x:i64|if(0..N as i64).contains(&x){l[x as usize]as i64}else{0};let x=m as i64-i as i64;let coefficient=if m<N/2{at(x)-at(x+648)-at(x+972)}else{at(x)+at(x+324)};if sign*coefficient>0{words[4*e+i%4].0|=1u128<<(i/4);actual+=coefficient;if sign*actual>=sign*target{break 'choose;}}}}
       assert!(actual.abs()>5625&&actual.abs()<=bound);let scalar=unsafe{crate::repair176_runtime::dot(&data.repair.digits,elements,digit,m,first,last,words.as_ptr().cast())}-mean;assert_eq!(scalar,actual);
       ran+=1;
       crate::repair176_runtime::reset();let got=commit_columns_rows(&keys,&[&words],1);let counts=crate::repair176_runtime::counts();if counts.1>0{skipped+=1;}let got=column_coefficients(&got[0],&got[1]);let want=reference(&a,&words);assert_eq!(got,want,"region={region} digit={digit} sign={sign} far={far}");
      }}}}
      eprintln!("forced aliases: ran {ran}, corrected by the decoder in {skipped}");
      assert!(ran>=128&&skipped>=32,"forced aliases: ran {ran}, corrected {skipped}");
    }


    #[test]fn nested_dispatch_matches_independent_groups(){let elements=32;let mut state=0x248648u64;let a:Vec<u128>=(0..elements*N).map(|_|((xorshift(&mut state)as u128)<<64|xorshift(&mut state)as u128)%MODULUS).collect();let data=SmsKeyData::build(&a,elements);let keys=data.keys();let words:Vec<B128>=(0..4*elements*33).map(|_|B128((xorshift(&mut state)as u128)<<64|xorshift(&mut state)as u128)).collect();for n in[1usize,17,33]{let cols:Vec<&[B128]>=words[..4*elements*n].chunks_exact(4*elements).collect();let expected=commit_columns_rows(&keys,&cols,1);for col in[0usize,n-1]{assert_eq!(column_coefficients(&expected[2*col],&expected[2*col+1]),reference(&a,cols[col]));}for workers in[1usize,8]{crate::par::pool().run(2,|outer|if outer==0{assert_eq!(commit_columns_rows(&keys,&cols,workers),expected,"nested workers={workers} ncols={n}");});}}}

    #[test]
    fn r3pair_source_glue_full_and_partial_groups_match_reference() {
        // Exercise `ntt_bin_batch32_r3pair_source_batch`, rolled `BAND0_ROW0_BARRETT`, 5-arg
        // `wide_sink_blk27` / `wide_sink_blk27_drain`, `slice_step_r3pair_full16`, and
        // `slice_step_r3pair_partial16` across full (`g = 16`) and partial (`g = 1, 7, 15`)
        // groups, multi-step priming + chunk-end drain (`elements = 256`, `np = 128`), and both
        // `ahead` (`commit_roles` with 8 workers) and synchronous (`workers = 1`) paths.
        let mut state = 0x1122_3344_5566_7788u64;
        let elements = 256usize;
        let a: Vec<u128> = (0..elements * N)
            .map(|_| (((xorshift(&mut state) as u128) << 64) | xorshift(&mut state) as u128) % MODULUS)
            .collect();
        let data = SmsKeyData::build(&a, elements);
        let keys = data.keys();
        let max_cols = 31usize;
        let words: Vec<B128> = (0..4 * elements * max_cols)
            .map(|_| B128(((xorshift(&mut state) as u128) << 64) | xorshift(&mut state) as u128))
            .collect();
        for ncols in [1usize, 7, 15, 16, 17, 31] {
            let cols: Vec<&[B128]> = words[..4 * elements * ncols].chunks_exact(4 * elements).collect();
            let single = commit_columns_rows(&keys, &cols, 1);
            let par = commit_columns_rows(&keys, &cols, 8);
            assert_eq!(par, single, "r3pair glue mismatch ncols={ncols}");
            for col in [0usize, ncols / 2, ncols - 1] {
                assert_eq!(
                    column_coefficients(&single[2 * col], &single[2 * col + 1]),
                    reference(&a, cols[col]),
                    "reference mismatch ncols={ncols} col={col}"
                );
            }
        }
    }
}

#[cfg(test)]
mod bench {
    use super::*;
    /// Full-shape timing against the hybrid commitment (`cargo test --release -- --ignored sms_bench --nocapture`).
    #[test]
    #[ignore]
    fn sms_bench() {
        let elements = 4096usize;
        let ncols = 1024usize;
        let mut s = 0x9e3779b97f4a7c15u64;
        let mut next = || { s ^= s << 13; s ^= s >> 7; s ^= s << 17; s };
        let a: Vec<u128> = (0..elements * N).map(|_| ((next() as u128) << 64 | next() as u128) % MODULUS).collect();
        let t = std::time::Instant::now();
        let data = SmsKeyData::build(&a, elements);
        eprintln!("keys {:?} margin {:.2}", t.elapsed(), data.margin);
        let len = 4 * elements;
        let words: Vec<B128> = (0..len * ncols).map(|_| B128(((next() as u128) << 64) | next() as u128)).collect();
        let cols: Vec<&[B128]> = words.chunks_exact(len).collect();
        let keys = data.keys();
        let workers = std::env::var("SMS_WORKERS").ok().and_then(|v| v.parse().ok()).unwrap_or(crate::par::threads());
        let _ = crate::par::pool();
        let reps: usize = std::env::var("SMS_REPS").ok().and_then(|v| v.parse().ok()).unwrap_or(7);
        let mut ts = Vec::new();
        let mut chk = 0u32;
        for _ in 0..reps {
            let t = std::time::Instant::now();
            let rows = commit_columns_rows(&keys, &cols, workers);
            ts.push(t.elapsed().as_secs_f64() * 1e3);
            chk ^= rows[1][0];
        }
        ts.sort_by(|a, b| a.partial_cmp(b).unwrap());
        eprintln!("sms commit min {:.1} med {:.1} ms ({chk})", ts[0], ts[ts.len() / 2]);
        if std::env::var_os("SMS_ONLY").is_some() {return;}
        let base = crate::key::CommitmentKey::random(len, 11, crate::ring::Modulus::Q3889_FS_S, &[crate::ring::Modulus::Q9721_FS_S]);
        let tail = crate::key::CommitmentKey::random(len, 12, crate::ring::Modulus::Q3889_FS_S, &[crate::ring::Modulus::Q9721_FS_S]);
        let pk = super::super::hybrid::pair_keys(&base, &tail, workers);
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let rows = super::super::hybrid::commit_columns_rows_pairs(&pk, &cols, workers);
            eprintln!("hybrid commit {:?} ({})", t.elapsed(), rows[2][0]);
        }
    }
}

#[cfg(test)]
mod bench_parts {
    use super::*;
    #[test]
    #[ignore]
    fn sms_parts_bench() {
        let mut b = zeroed_slice::<Batch32>(1);
        let mut s = 7u64;
        for j in 0..N { for l in 0..32 { s ^= s << 13; s ^= s >> 7; s ^= s << 17; b[0].v[j][l] = ((s % 19441) as i32 - 9720) as i16; } }
        let n = 20000;
        let t = std::time::Instant::now();
        for _ in 0..n {
            b[0].representation = Representation::Ntt;
            unsafe { gen_small::intt_gen_batch32::<P>(&mut b[0]) };
            for j in 0..N { b[0].v[j][0] = b[0].v[j][0].wrapping_mul(3) % 9721; }
        }
        let dt = t.elapsed().as_secs_f64() / n as f64;
        eprintln!("intt_gen_batch32::<9721>: {:.2} us = {:.0} cycles at 3.5 GHz", dt * 1e6, dt * 3.5e9);
        let mut acc = zeroed_slice::<SAcc>(1);
        let t = std::time::Instant::now();
        for _ in 0..n {
            unsafe { finish_stream(&mut acc[0], 3, &mut b[0], 1) };
        }
        let dt = t.elapsed().as_secs_f64() / n as f64;
        eprintln!("finish_stream: {:.2} us", dt * 1e6);
    }
}


/// For |x|<2^26, the float quotient estimate has error below one. Integer
/// correction gives the exact residue; the full bounded range is regression-tested.
#[target_feature(enable="avx512f")]
unsafe fn reduce_hi55(x:__m512i)->__m512i {
 let m=_mm512_set1_epi32(55);
 let q=_mm512_cvt_roundps_epi32::<{_MM_FROUND_TO_NEG_INF|_MM_FROUND_NO_EXC}>(_mm512_mul_ps(_mm512_cvtepi32_ps(x),_mm512_set1_ps(1.0/55.0)));
 let r=_mm512_sub_epi32(x,_mm512_mullo_epi32(q,m));
 let r=_mm512_mask_add_epi32(r,_mm512_cmplt_epi32_mask(r,_mm512_setzero_si512()),r,m);
 _mm512_mask_sub_epi32(r,_mm512_cmp_epi32_mask(r,m,_MM_CMPINT_NLT),r,m)
}

pub(crate) fn certify_relocated_pairs(pairs:&[u32]){assert_eq!(pairs.len()%LOCK,0);for(stripe,p)in pairs.chunks_exact(LOCK).enumerate(){let coefficient=(stripe/STREAMS)%N;let bound=source_bounds::BOUNDS[coefficient];assert!(bound>0&&bound<=vb::SMS_SOURCE_BOUND);let norm=p.iter().map(|&x|(x as i16 as i64).abs()+((x>>16)as i16 as i64).abs()).sum::<i64>();assert!(bound*norm+acc_after_reduce_c(P)+32768<=bias(P),"public key exceeds relocated 8-pair step range: coefficient={coefficient} bound={bound} norm={norm}");}}

#[cfg(test)]mod fold_window_tests {
 use super::*;
 #[test]fn counts_short_chunk_folds(){
  assert_eq!(folds_in_chunk(320,0),2);assert_eq!(folds_in_chunk(320,1),2);
  assert_eq!(folds_in_range(320,0..160),2);assert_eq!(folds_in_range(320,160..320),2);assert_eq!(folds_in_range(320,0..320),4);
  assert_eq!(folds_in_range(256,0..256),4);assert_eq!(folds_in_range(512,0..512),8);
 }
 #[test]#[should_panic(expected="public key exceeds relocated 8-pair step range")]
 fn rejects_insufficient_public_step_margin(){
  certify_relocated_pairs(&vec![4860u32|(4860u32<<16);N*STREAMS*LOCK]);
 }
}
#[cfg(test)]mod wide16_guards{
 use super::*;
 #[repr(C,align(64))]#[derive(Clone,Copy)]struct Z([i32;16]);
 fn rng(s:&mut u64)->u64{*s^=*s<<13;*s^=*s>>7;*s^=*s<<17;*s}
 unsafe fn check<const RED:bool,const FIRST:bool>(){
  // The seven-stream layout; the stream-generic sink has its own tests.
  if STREAMS!=7{return;}
  let mut state=0x648972132176u64;let r=(65536i64%9721)as i64;let r=if r>9721/2{r-9721}else{r};
  for case in 0..8{
   let w:Vec<Z>=(0..27*16+2).map(|_|{let a:[i16;32]=core::array::from_fn(|i|match case{0=>0,1=>31296,2=>-31296,3=>i16::MAX,4=>i16::MIN,5=>if i%2==0{i16::MIN}else{i16::MAX},6=>0x5555,_=>rng(&mut state)as i16});Z(core::mem::transmute(a))}).collect();
   let keys:Vec<u32>=(0..2*N*STREAMS*LOCK).map(|_|match case{0=>0,1=>4860u32|((-4860i16 as u16 as u32)<<16),2=>(-4860i16 as u16 as u32)|(4860u32<<16),3=>0x7fff7fff,4=>0x80008000,5=>0x80007fff,6=>0xffff0001,_=>rng(&mut state)as u32}).collect();let bias:Vec<i32>=(0..N*DIGITS).map(|_|match case{3=>i32::MAX,4=>i32::MIN,_=>rng(&mut state)as i32}).collect();
   for blk in[0usize,7,23]{for(r0,r1)in[(0usize,27usize),(1,27),(0,26),(3,25),(13,14),(4,4),(26,27)]{
    let init:Vec<Z>=(0..N*STREAMS+2).map(|_|Z(core::array::from_fn(|_|match case{3=>i32::MAX,4=>i32::MIN,_=>rng(&mut state)as i32}))).collect();let mut changed=init.clone();let mut scalar=init.clone();
    super::wide_sink_rows::<RED,FIRST>(keys.as_ptr(),changed.as_mut_ptr().add(1).cast(),bias.as_ptr(),blk,w.as_ptr().add(1).cast(),r0,r1);
    for i in r0..r1{let j=27*blk+i;for s in 0..7{for lane in 0..16{let initial=if FIRST&&s>0{bias[j*6+s-1]}else{init[1+j*7+s].0[lane]};let mut sum=initial as i64;for h in 0..16{let a=w[1+h*27+i].0[lane]as u32;let k=keys[(h/8)*LOCK_WORDS+j*7*8+s*8+h%8];let x0=a as u16 as i16 as i64;let x1=(a>>16)as u16 as i16 as i64;let k0=k as u16 as i16 as i64;let k1=(k>>16)as u16 as i16 as i64;sum+=x0*k0+x1*k1;}let value=sum as i32;scalar[1+j*7+s].0[lane]=if RED{let z=(value as u32)^0x8000;let lo=z as u16 as i16 as i64;let hi=(z>>16)as u16 as i16 as i64;(lo+r*hi)as i32}else{value};}}}
    let bad_new=changed.iter().zip(&scalar).position(|(a,b)|a.0!=b.0);assert!(bad_new.is_none(),"new/scalar red={RED} first={FIRST} case={case} blk={blk} rows={r0}..{r1} at={bad_new:?}");
   }}
  }
 }
 #[test]fn wide16_matches_independent_wrapping_reference(){unsafe{check::<false,false>();check::<false,true>();check::<true,false>();check::<true,true>();}}
 #[test]fn wide16_drain_matches_reduce_and_finish(){unsafe{
  // The seven-stream layout's three digit pairs; the stream-generic drain has its own tests.
  if STREAMS!=7{return;}
  let mut state=0x92a4_17c3_55e1_0987u64;
  for case in 0..8{
   let w:Vec<Z>=(0..27*16+2).map(|_|{let a:[i16;32]=core::array::from_fn(|i|match case{0=>0,1=>31296,2=>-31296,3=>i16::MAX,4=>i16::MIN,5=>if i%2==0{i16::MIN}else{i16::MAX},6=>0x5555,_=>rng(&mut state)as i16});Z(core::mem::transmute(a))}).collect();
   let keys:Vec<u32>=(0..2*N*STREAMS*LOCK).map(|_|match case{0=>0,1=>4860u32|((-4860i16 as u16 as u32)<<16),2=>(-4860i16 as u16 as u32)|(4860u32<<16),3=>0x7fff7fff,4=>0x80008000,5=>0x80007fff,6=>0xffff0001,_=>rng(&mut state)as u32}).collect();
   let bias:Vec<i32>=vec![0;N*DIGITS];
   let poison=0x5a3ci16;
   for blk in[0usize,7,23]{for(r0,r1)in[(0usize,27usize),(1,27),(0,26),(3,25),(13,14),(4,4),(26,27)]{
    let init:Vec<Z>=(0..N*STREAMS+2).map(|_|Z(core::array::from_fn(|_|match case{3=>i32::MAX,4=>i32::MIN,_=>rng(&mut state)as i32}))).collect();
    let mut got_acc=init.clone();
    let mut ref_acc=init.clone();
    let mut got_pend=zeroed_slice::<Batch32>(3);
    for b in got_pend.iter_mut(){for r in b.v.iter_mut(){r.fill(poison);}}
    super::wide_sink_rows_drain(keys.as_ptr(),got_acc.as_mut_ptr().add(1).cast(),got_pend.as_mut_ptr() as *const i32,blk,w.as_ptr().add(1).cast(),r0,r1);
    super::wide_sink_rows::<true,false>(keys.as_ptr(),ref_acc.as_mut_ptr().add(1).cast(),bias.as_ptr(),blk,w.as_ptr().add(1).cast(),r0,r1);
    let mut ref_sacc=zeroed_slice::<SAcc>(1);
    for j in 0..N{for s in 0..STREAMS{ref_sacc[0].v[j][s]=ref_acc[1+j*STREAMS+s].0;}}
    let mut ref_pend=zeroed_slice::<Batch32>(3);
    for d in 0..3{for q in 0..4{super::finish_stream_pair_blk_interleaved(&mut ref_sacc[0],1+2*d,2+2*d,&mut ref_pend[d],q);}}
    assert_eq!(got_acc[0].0,init[0].0);
    assert_eq!(got_acc[N*STREAMS+1].0,init[N*STREAMS+1].0);
    for j in 0..N{
     let in_range=j>=27*blk+r0 && j<27*blk+r1;
     let want_s0=if in_range{ref_acc[1+j*STREAMS].0}else{init[1+j*STREAMS].0};
     assert_eq!(got_acc[1+j*STREAMS].0,want_s0,"s0 case={case} blk={blk} rows={r0}..{r1} j={j}");
     for s in 1..STREAMS{
      assert_eq!(got_acc[1+j*STREAMS+s].0,init[1+j*STREAMS+s].0,"s{s} untouched case={case} blk={blk} rows={r0}..{r1} j={j}");
     }
     for d in 0..3{
      if in_range{
       assert_eq!(got_pend[d].v[j],ref_pend[d].v[j],"pend[{d}] case={case} blk={blk} rows={r0}..{r1} j={j}");
      }else{
       assert!(got_pend[d].v[j].iter().all(|&x|x==poison),"pend[{d}] poison case={case} blk={blk} rows={r0}..{r1} j={j}");
      }
     }
    }
   }}
  }
 }}
}

#[cfg(test)]mod wide16_schedule_guards{
 use super::*;
 #[test]fn scheduling_preserves_original_fold_and_chunk_boundaries(){
  for half in (8usize..=2048).step_by(8){for start in[0usize,half]{let end=start+half;let mut b=start;let mut boundaries=Vec::new();let mut chunks=Vec::new();while b<end{let local=b%half;let ic=local%CHUNK_PAIRS;let limit=(FOLD_PAIRS-ic%FOLD_PAIRS).min(CHUNK_PAIRS-ic).min(half-local).min(end-b);let step=if limit>=16{16}else{8};assert!(step<=limit);assert!(step<=PAIR_LEAD);let e=b+step;let local=e-start;let ic=(b-start)%CHUNK_PAIRS+step;if ic%FOLD_PAIRS==0||local%CHUNK_PAIRS==0||local==half{boundaries.push(e);}if local%CHUNK_PAIRS==0||local==half{chunks.push(e);}b=e;}
  let old:Vec<_>=(start..end).step_by(8).map(|b|b+8).filter(|&e|{let local=e-start;let ic=(e-8-start)%CHUNK_PAIRS+8;ic%FOLD_PAIRS==0||local%CHUNK_PAIRS==0||local==half}).collect();assert_eq!(boundaries,old);assert_eq!(chunks,(start..end).step_by(8).map(|b|b+8).filter(|&e|(e-start)%CHUNK_PAIRS==0||e==end).collect::<Vec<_>>());
  }}
 }
}


#[cfg(test)]
mod wide16_streams {
    //! The stream-generic wide16 sink and drain against a scalar reference, for the six- and
    //! seven-stream key images (local layouts, independent of [`STREAMS`]).
    use super::*;
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    struct Z([i32; 16]);
    fn rng(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }
    fn witness(case: usize, state: &mut u64) -> Vec<Z> {
        (0..27 * 16 + 2)
            .map(|_| {
                let a: [i16; 32] = core::array::from_fn(|i| match case {
                    0 => 0,
                    1 => 31296,
                    2 => -31296,
                    3 => i16::MAX,
                    4 => i16::MIN,
                    5 => if i % 2 == 0 { i16::MIN } else { i16::MAX },
                    6 => 0x5555,
                    _ => rng(state) as i16,
                });
                Z(unsafe { core::mem::transmute(a) })
            })
            .collect()
    }
    fn keys(s: usize, case: usize, state: &mut u64) -> Vec<u32> {
        (0..2 * N * s * LOCK)
            .map(|_| match case {
                0 => 0,
                1 => 4860u32 | ((-4860i16 as u16 as u32) << 16),
                2 => (-4860i16 as u16 as u32) | (4860u32 << 16),
                3 => 0x7fff7fff,
                4 => 0x80008000,
                5 => 0x80007fff,
                6 => 0xffff0001,
                _ => rng(state) as u32,
            })
            .collect()
    }
    /// The accumulator of slot `j`, stream `s`, lane `lane` after the sink (before any fold).
    fn mac(s_count: usize, w: &[Z], keys: &[u32], init: i32, i: usize, j: usize, s: usize, lane: usize) -> i32 {
        let mut sum = init as i64;
        for h in 0..16 {
            let a = w[1 + h * 27 + i].0[lane] as u32;
            let k = keys[(h / 8) * N * s_count * LOCK + j * s_count * LOCK + s * LOCK + h % 8];
            let (x0, x1) = (a as u16 as i16 as i64, (a >> 16) as u16 as i16 as i64);
            let (k0, k1) = (k as u16 as i16 as i64, (k >> 16) as u16 as i16 as i64);
            sum += x0 * k0 + x1 * k1;
        }
        sum as i32
    }
    fn fold(value: i32) -> i32 {
        let r = 65536i64 % P as i64;
        let r = if r > P as i64 / 2 { r - P as i64 } else { r };
        let z = (value as u32) ^ 0x8000;
        (z as u16 as i16 as i64 + r * (z >> 16) as u16 as i16 as i64) as i32
    }
    /// The drain's `i16` residue of a folded accumulator, op for op.
    fn residue(x: i32) -> i16 {
        let s = (x >> 12) as i16 as i32;
        let qh = ((s * FOLDED_RECIP as i32 + 0x4000) >> 15) as i16;
        (x as i16).wrapping_sub(qh.wrapping_mul(P as i16))
    }
    const SPANS: [(usize, usize); 7] = [(0, 27), (1, 27), (0, 26), (3, 25), (13, 14), (4, 4), (26, 27)];

    unsafe fn sink<const S: usize, const RED: bool, const FIRST: bool>() {
        let mut state = 0x6489_7213_2176u64 ^ (S as u64) << 40;
        for case in 0..8 {
            let w = witness(case, &mut state);
            let keys = keys(S, case, &mut state);
            let bias: Vec<i32> = (0..N * (S - 1)).map(|_| match case { 3 => i32::MAX, 4 => i32::MIN, _ => rng(&mut state) as i32 }).collect();
            for blk in [0usize, 7, 23] {
                for (r0, r1) in SPANS {
                    let init: Vec<Z> = (0..N * S + 2).map(|_| Z(core::array::from_fn(|_| match case { 3 => i32::MAX, 4 => i32::MIN, _ => rng(&mut state) as i32 }))).collect();
                    let mut got = init.clone();
                    let mut want = init.clone();
                    wide16_rows_for_test::<S, RED, FIRST>(keys.as_ptr(), got.as_mut_ptr().add(1).cast(), bias.as_ptr(), blk, w.as_ptr().add(1).cast(), r0, r1);
                    for i in r0..r1 {
                        let j = 27 * blk + i;
                        for s in 0..S {
                            for lane in 0..16 {
                                let start = if FIRST && s > 0 { bias[j * (S - 1) + s - 1] } else { init[1 + j * S + s].0[lane] };
                                let v = mac(S, &w, &keys, start, i, j, s, lane);
                                want[1 + j * S + s].0[lane] = if RED { fold(v) } else { v };
                            }
                        }
                    }
                    let bad = got.iter().zip(&want).position(|(a, b)| a.0 != b.0);
                    assert!(bad.is_none(), "S={S} red={RED} first={FIRST} case={case} blk={blk} rows={r0}..{r1} at={bad:?}");
                }
            }
        }
    }

    unsafe fn drain<const S: usize, const BANK: usize>() {
        let mut state = 0x92a4_17c3_55e1_0987u64 ^ (S as u64) << 40 ^ (BANK as u64) << 48;
        let poison = 0x5a3ci16;
        for case in 0..8 {
            let w = witness(case, &mut state);
            let keys = keys(S, case, &mut state);
            for blk in [0usize, 7, 23] {
                for (r0, r1) in SPANS {
                    let init: Vec<Z> = (0..N * S + 2).map(|_| Z(core::array::from_fn(|_| match case { 3 => i32::MAX, 4 => i32::MIN, _ => rng(&mut state) as i32 }))).collect();
                    let mut got = init.clone();
                    let mut pend = zeroed_slice::<Batch32>(3);
                    for b in pend.iter_mut() {
                        for r in b.v.iter_mut() {
                            r.fill(poison);
                        }
                    }
                    wide16_drain_for_test::<S, BANK>(keys.as_ptr(), got.as_mut_ptr().add(1).cast(), pend.as_ptr() as *const i32, blk, w.as_ptr().add(1).cast(), r0, r1);
                    assert_eq!(got[0].0, init[0].0);
                    assert_eq!(got[N * S + 1].0, init[N * S + 1].0);
                    for j in 0..N {
                        let i = j % 27;
                        let in_range = j >= 27 * blk + r0 && j < 27 * blk + r1;
                        let folded = |s: usize, lane: usize| fold(mac(S, &w, &keys, init[1 + j * S + s].0[lane], i, j, s, lane));
                        for lane in 0..16 {
                            let want0 = if in_range { folded(0, lane) } else { init[1 + j * S].0[lane] };
                            assert_eq!(got[1 + j * S].0[lane], want0, "s0 S={S} case={case} blk={blk} rows={r0}..{r1} j={j}");
                        }
                        for s in 1..S {
                            assert_eq!(got[1 + j * S + s].0, init[1 + j * S + s].0, "s{s} untouched S={S} case={case} j={j}");
                        }
                        for d in 0..3 {
                            let want: [i16; 32] = core::array::from_fn(|word| {
                                let (lane, bank) = (word / 2, word % 2);
                                let s = 1 + 2 * d + bank;
                                if !in_range || (S == 6 && d == 2 && bank != BANK) {
                                    poison
                                } else if S == 6 && d == 2 {
                                    residue(folded(5, lane))
                                } else {
                                    residue(folded(s, lane))
                                }
                            });
                            assert_eq!(pend[d].v[j], want, "pend[{d}] S={S} bank={BANK} case={case} blk={blk} rows={r0}..{r1} j={j}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn six_and_seven_streams_match_the_scalar_sink() {
        unsafe {
            sink::<6, false, false>();
            sink::<6, false, true>();
            sink::<6, true, false>();
            sink::<6, true, true>();
            sink::<7, false, false>();
            sink::<7, false, true>();
            sink::<7, true, false>();
            sink::<7, true, true>();
        }
    }

    /// The intrinsics eight-batch sink against the seven-stream slot asm.
    unsafe fn sink8<const RED: bool, const FIRST: bool>() {
        let mut state = 0x7a51_93e2_0c4d_1186u64;
        for case in 0..8 {
            let w = witness(case, &mut state);
            let keys = keys(STREAMS, case, &mut state);
            let bias: Vec<i32> = (0..N * DIGITS).map(|_| rng(&mut state) as i32).collect();
            for blk in [0usize, 7, 23] {
                for (r0, r1) in SPANS {
                    let init: Vec<Z> = (0..N * STREAMS + 2).map(|_| Z(core::array::from_fn(|_| rng(&mut state) as i32))).collect();
                    let mut got = init.clone();
                    let mut want = init.clone();
                    sink8_rows_generic::<RED, FIRST>(keys.as_ptr(), got.as_mut_ptr().add(1).cast(), bias.as_ptr(), blk, w.as_ptr().add(1).cast(), r0, r1);
                    super::sink_rows::<RED, FIRST>(keys.as_ptr(), want.as_mut_ptr().add(1).cast(), bias.as_ptr(), blk, w.as_ptr().add(1).cast(), r0, r1);
                    let bad = got.iter().zip(&want).position(|(a, b)| a.0 != b.0);
                    assert!(bad.is_none(), "sink8 red={RED} first={FIRST} case={case} blk={blk} rows={r0}..{r1} at={bad:?}");
                }
            }
        }
    }

    #[test]
    fn generic_eight_batch_sink_matches_the_slot_asm() {
        unsafe {
            sink8::<false, false>();
            sink8::<false, true>();
            sink8::<true, false>();
            sink8::<true, true>();
        }
    }

    #[test]
    fn bank_finish_matches_the_pair_finish() {
        unsafe {
            let mut state = 0x3c1e_a5f0_7d92_4b68u64;
            let mut acc = zeroed_slice::<SAcc>(1);
            for row in acc[0].v.iter_mut() {
                for stream in row.iter_mut() {
                    for x in stream.iter_mut() {
                        // Folded accumulators: a residue plus a few multiples of 2^16.
                        *x = (rng(&mut state) % 400_000) as i32 - 200_000;
                    }
                }
            }
            let poison = 0x1d2ei16;
            for blk in 0..4 {
                let mut pair = zeroed_slice::<Batch32>(1);
                finish_stream_pair_blk_interleaved(&mut acc[0], 1, 2, &mut pair[0], blk);
                for bank in 0..2 {
                    let mut got = zeroed_slice::<Batch32>(1);
                    for r in got[0].v.iter_mut() {
                        r.fill(poison);
                    }
                    finish_stream_bank_blk(&mut acc[0], 1 + bank, &mut got[0], blk, bank);
                    for j in 0..N {
                        for word in 0..32 {
                            let want = if j / 162 == blk && word % 2 == bank { pair[0].v[j][word] } else { poison };
                            assert_eq!(got[0].v[j][word], want, "blk={blk} bank={bank} j={j} word={word}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn six_and_seven_stream_drains_match_the_scalar_packing() {
        unsafe {
            drain::<6, 0>();
            drain::<6, 1>();
            drain::<7, 0>();
        }
    }
}
