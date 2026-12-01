//! The folding step of `Pi_fold`, on top of the commitment, entirely in the 648-slot NTT domain
//! of `R_648`.
//!
//! # The algebra
//!
//! A witness of `r` chunks `W_0, .., W_{r-1}`, each `len_ring` elements of
//! `R_648 = Z_q[X]/(X^648 - X^324 + 1)`, is committed under one key `A` to the `r` elements
//! `C_j = sum_i A_i W_{j,i}`. A challenge `c_j` is a short signed element of the subring
//! `R_162 = Z_q[Z]/Phi_243(Z)`, embedded into `R_648` as `c_j(-X^4)` (coefficient of `X^{4m}` is
//! `(-1)^m c_{j,m}`, everything else zero — the embedding of "The lift is a ring extension of
//! degree 4"). The folded witness and its commitment are
//!
//! ```text
//!     v = sum_j c_j W_j   (len_ring elements),        A v = sum_j c_j C_j,
//! ```
//! the second identity by `R_648`-linearity of `A`. Both sides are slot-wise in the NTT domain:
//! `NTT(v)[u] = sum_j NTT(c_j)[u] NTT(W_j)[u]`, one scalar per challenge per slot. Multiplication
//! by a subring element acts on the four `R_162` components of an element alike, so the whole
//! fold is a single length-`r` inner product per slot with no ring multiplication anywhere.
//!
//! # What it costs
//!
//! [`CommitmentKey::commit_into_aux`](crate::ring::CommitmentKey::commit_into_aux) already left
//! `NTT_3889(W)` in memory, so the fold never transforms the witness again: it reads that
//! transform once, which is the DRAM floor of the step. Every chunk contributes one `vpmaddwd`
//! per slot vector into an accumulator of 82 944 B per batch position, and [`G`] positions at a
//! time take all the chunks, so the accumulator stays in L2 whatever `len_ring` is (5.3 MB for
//! all 64 positions of `len_ring = 2048`, swept once per chunk pair, was the L3 traffic of the
//! step: 100.8 -> 68.1 ms on the i7-11850H, at the DRAM floor). The small transform's own lazy
//! reduction (`|W| <= 7.5 q`) survives untouched into the products, and each group's
//! accumulator is folded back exactly, `x = l + (h + c) R mod q`, every [`FOLD_PERIOD`] chunks.
//!
//! Only the base limb's transform is kept, and the prover stops there: `v` is inverted back to
//! coefficients modulo the base prime, where it becomes a genuine small-integer vector. The
//! verifier is the one that transforms it forward again modulo every limb (`ntt::gen_small`,
//! `ntt::gen_large` above `2^14`, or `ntt::gen_quad` for a quadratic-slot one) and
//! recomputes `A v`.
//!
//! # The base limb is any of the seven
//!
//! Nothing above depends on the tree the base limb's `R_648` has. The transform the commitment
//! keeps is 648 rows either way — the 648 linear slots of a splitting prime, or the two
//! coefficients of each of the 324 quadratic leaves — and the *challenge* is what decides whether
//! the slot-wise product is a scalar one:
//!
//! `c` enters `R_648` as `c(-X^4)`, a polynomial in `X^4`. Modulo a quadratic leaf `X^2 - psi'^u`
//! that is `X^4 = psi'^{2u}`, a constant, so the leaf image of a challenge is the *scalar*
//! `c(-theta^v)` and its `X`-coefficient row vanishes. Multiplying a witness leaf `w_0 + w_1 X`
//! by it is `c w_0 + c w_1 X`: the same one `vpmaddwd` per slot vector as for a splitting base,
//! once the scalar is written into both rows of the leaf ([`duplicate_leaf_scalars`]). The
//! degree-2 product with its bilinear rank 3 is the *commitment's* problem, where `A` is uniform
//! ([`crate::simd::commit`]'s `MacQ`), not the fold's.
//!
//! What does change with the base is the accumulation bound: `|W|` is the binary kernel's
//! declared output bound for that prime — 6.96 q for 2917, 7.50 for 3889, 3.17 for 4861, 2.29 for
//! 9721, 1.94 for 12637, 1.79 and 1.58 for the two above `2^14` — and `|c|` is `(q-1)/2`, so
//! [`fold_period`] is per prime and runs from 64 chunks down to 4. The inverse transform back to
//! coefficients is that tree's ([`intt_gen_batch32`], `ntt::gen_large`'s, or
//! `ntt::gen_quad`'s).
use crate::challenge::ShortChallenge;
use crate::key::AuxData;
use crate::limb::{dispatch_limb, is_quad};
use crate::params::{quadratic_slots, N, QS, QS_LARGE, QS_QUAD, QUAD_CLASS_SLOT, QUAD_SLOTS};
use crate::ring::{Batch32, Representation, RingElement, BASE_PRIME, N162, PRIMES, SLOT_648};
use crate::simd::commit as cm;
use crate::simd::slots as sl;
use crate::simd::ntt::bin_large as vl;
use crate::simd::ntt::gen_small::{self as vg, intt_gen_batch32, ntt_gen_batch32};
use crate::simd::ntt::gen_large as vgl;
use crate::simd::ntt::gen_quad::{self as vgq, intt_quad_gen_batch32, ntt_quad_gen_batch32};
use core::arch::x86_64::*;
use std::sync::OnceLock;

/// The default base limb, the prime the witness transform is kept in unless [`crate::Params`]
/// names another.
pub const Q1: u16 = BASE_PRIME;
/// The second prime of the default limb list, reached — like every additional limb — by an
/// inverse transform of `v` and a forward one on `len_ring / 32` batches.
pub const Q2: u16 = PRIMES[1];

// =============================================================================================
// the accumulation bound
// =============================================================================================

/// Bound on one lane of the kept transform: the base kernel's declared output bound, whichever
/// tree it runs ([`cm::w_bound`] for a splitting prime, [`cm::w_bound_quad`] for a quadratic
/// one).
pub const fn witness_bound(q: u16) -> i64 {
    if quadratic_slots(q) {
        cm::w_bound_quad(q)
    } else {
        cm::w_bound(q)
    }
}

/// What one chunk adds to one accumulator lane: `|W| <= witness_bound(q)` times `|c| <= (q-1)/2`
/// (a fully reduced centered challenge slot, [`cm::a_bound`]) — one product, unlike the
/// commitment's four, because a lane of this accumulator carries one ring element rather than
/// four.
pub const fn fold_per_chunk(q: u16) -> i64 {
    witness_bound(q) * cm::a_bound(q)
}

/// Chunks accumulated between two fold-backs of a base limb's accumulator.
///
/// `|acc| <= acc_after_reduce + P * fold_per_chunk` must fit `i32`; for `q = 3889` that is
/// `2^15 (1 + 3312) + P * 29167 * 1944 = 108 560 384 + P * 56 700 648`, so `P = 32` (1 923 013 120)
/// fits and `P = 64` does not. The chunks are accumulated in pairs, so the period must be even.
pub const fn fold_period(q: u16) -> usize {
    cm::period_for(q, fold_per_chunk(q))
}

/// The default base's period, and the constant the module comment quotes.
pub const FOLD_PERIOD: usize = fold_period(Q1);

const fn fits(q: u16, p: usize) -> bool {
    cm::acc_after_reduce(q) + (p as i64) * fold_per_chunk(q) <= i32::MAX as i64
}
const _: () = assert!(FOLD_PERIOD == 32);
const _: () = assert!(fits(Q1, FOLD_PERIOD));
const _: () = assert!(!fits(Q1, 2 * FOLD_PERIOD));
const _: () = {
    let mut i = 0;
    while i < 3 {
        assert!(fits(QS_QUAD[i], fold_period(QS_QUAD[i])) && fold_period(QS_QUAD[i]) % 2 == 0);
        i += 1;
    }
    let mut i = 0;
    while i < 2 {
        assert!(fits(QS[i], fold_period(QS[i])) && fold_period(QS[i]) % 2 == 0);
        assert!(fits(QS_LARGE[i], fold_period(QS_LARGE[i])) && fold_period(QS_LARGE[i]) % 2 == 0);
        i += 1;
    }
};

/// Batches of `A v` between two fold-backs of a splitting limb's accumulator: both operands are
/// centered, so a lane grows by `4 ((q-1)/2)^2` per batch. 128 for 3889 and 16 for 9721, where
/// the whole product used to run unreduced over the eight batches of the basic shape; 4 for the
/// two primes above `2^14`, which is what forces the fold-back to exist at all.
pub const fn av_period(q: u16) -> usize {
    cm::period_for(q, 4 * cm::a_bound(q) * cm::a_bound(q))
}

const fn av_fits(q: u16) -> bool {
    cm::acc_after_reduce(q) + (av_period(q) as i64) * 4 * cm::a_bound(q) * cm::a_bound(q)
        <= i32::MAX as i64
}
const _: () = {
    let mut i = 0;
    while i < 2 {
        assert!(av_fits(PRIMES[i]) && av_period(PRIMES[i]) >= 1);
        assert!(av_fits(QS_LARGE[i]) && av_period(QS_LARGE[i]) >= 1);
        i += 1;
    }
};

// =============================================================================================
// small vector helpers
// =============================================================================================

/// `floor(2^43 / q)`, the Barrett magic of [`barrett_u31`].
const fn barrett_magic(q: u16) -> u64 {
    (1u64 << 43) / q as u64
}

/// The multiple of `q` added before [`barrett_u31`] to make a folded-back lane non-negative:
/// the smallest one at least [`cm::acc_after_reduce`], so the sum is in `[0, 2 shift_up]`.
const fn shift_up(q: u16) -> i32 {
    let a = cm::acc_after_reduce(q);
    let k = (a + q as i64 - 1) / q as i64;
    (k * q as i64) as i32
}

/// What [`barrett_u31`] needs of a base limb: the shifted lane is a non-negative i32, and the
/// 32x32 product against the magic stays inside the 64-bit lane it is formed in. `2 shift_up` is
/// `2^15 (1 + 2^16 mod q)` rounded up to a multiple of q, so it is largest for 17497
/// (855 million, `2^29.7`) and 9721 (473 million); the products are `2^59` at worst.
const fn drain_fits(q: u16) -> bool {
    let p = 2 * shift_up(q) as u64;
    p < (1u64 << 31) && p * barrett_magic(q) < (1u64 << 63)
}
const _: () = {
    let mut i = 0;
    while i < 3 {
        assert!(drain_fits(QS_QUAD[i]));
        i += 1;
    }
    let mut i = 0;
    while i < 2 {
        assert!(drain_fits(QS[i]) && drain_fits(QS_LARGE[i]));
        i += 1;
    }
};

/// `p mod q` for `0 <= p < 2^31` with `p * barrett_magic(q) < 2^63` ([`drain_fits`]), 16 lanes at
/// a time: the quotient estimate is short by at most `p / 2^43 < 1`, so one conditional subtract
/// finishes it.
#[inline(always)]
unsafe fn barrett_u31<const Q: u16>(p: __m512i) -> __m512i {
    let q = _mm512_set1_epi32(Q as i32);
    let mag = _mm512_set1_epi64(barrett_magic(Q) as i64);
    let lo = _mm512_set1_epi64(0xFFFF_FFFFu32 as i64);
    let he = _mm512_srli_epi64::<43>(_mm512_mul_epu32(_mm512_and_si512(p, lo), mag));
    let ho = _mm512_srli_epi64::<43>(_mm512_mul_epu32(_mm512_srli_epi64::<32>(p), mag));
    let t = _mm512_or_si512(he, _mm512_slli_epi64::<32>(ho));
    let r = _mm512_sub_epi32(p, _mm512_mullo_epi32(t, q));
    _mm512_min_epu32(r, _mm512_sub_epi32(r, q))
}

/// Declared output bound of the generic-input kernel of `q` — `ntt::gen_small` for a splitting
/// prime, `ntt::gen_quad` for a quadratic-slot one.
pub const fn gen_bound(q: u16) -> i32 {
    if q == 3889 {
        13231
    } else if q == 9721 {
        20652
    } else if vl::is_large(q) {
        vgl::output_bound(q)
    } else {
        vgq::output_bound(q)
    }
}
const _: () = assert!(gen_bound(3889) == vg::Tw::<3889>::OUTPUT_BOUND);
const _: () = assert!(gen_bound(9721) == vg::Tw::<9721>::OUTPUT_BOUND);

/// The shift [`center_epi16`] uses: the smallest power of two `K` with `K q >= gen_bound(q)`
/// (4 for 3889, 9721 and 4861, 8 for 2917, 2 for 12637, and 1 for 17497 and 19441, whose generic
/// kernel reduces its own output for exactly this reason: at `q = 19441` even `K = 2` puts
/// `K q + gen_bound` outside a u16 lane).
pub const fn center_k(q: u16) -> u32 {
    let mut k = 1u32;
    while (k * q as u32) < gen_bound(q) as u32 {
        k *= 2;
    }
    k
}

/// `K q + gen_bound(q)` must stay inside a u16 lane, which is what makes the unsigned trick work.
const fn center_fits(q: u16) -> bool {
    center_k(q) * q as u32 + gen_bound(q) as u32 <= 65535
}
const _: () = assert!(center_fits(3889) && center_fits(9721));
const _: () = assert!(center_fits(2917) && center_fits(4861) && center_fits(12637));
const _: () = assert!(center_fits(QS_LARGE[0]) && center_fits(QS_LARGE[1]));
const _: () = assert!(center_k(QS_LARGE[0]) == 1 && center_k(QS_LARGE[1]) == 1);

/// `x mod q` centered into `[-(q-1)/2, (q-1)/2]` for 32 i16 lanes with `|x| <= K q`: shift by
/// `K q` into `[0, 2 K q) < 2^16`, `log2 K + 1` unsigned conditional subtracts, then the
/// centering subtract.
#[inline(always)]
unsafe fn center_epi16<const Q: u16>(x: __m512i) -> __m512i {
    let q = Q as u32;
    let mut k = center_k(Q);
    let mut v = _mm512_add_epi16(x, _mm512_set1_epi16((k * q) as i16));
    while k >= 1 {
        let s = _mm512_sub_epi16(v, _mm512_set1_epi16((k * q) as i16));
        v = _mm512_min_epu16(v, s);
        k /= 2;
    }
    let hi = _mm512_cmpgt_epu16_mask(v, _mm512_set1_epi16(((q - 1) / 2) as i16));
    _mm512_mask_sub_epi16(v, hi, v, _mm512_set1_epi16(q as i16))
}

/// Every slot of a batch fully reduced and centered (`|v| <= (q-1)/2`); the input must satisfy
/// `|v| <= center_k(Q) * q`, which every generic kernel's output bound does.
#[target_feature(enable = "avx512f,avx512bw")]
pub(crate) unsafe fn center_batch<const Q: u16>(b: &mut Batch32) {
    for j in 0..N {
        let p = b.v[j].as_mut_ptr() as *mut __m512i;
        _mm512_store_si512(p, center_epi16::<Q>(_mm512_load_si512(p as *const __m512i)));
    }
}

// =============================================================================================
// the challenges
// =============================================================================================

/// The `r` challenges transformed, packed so that the scalar pair `(c_{2i}[u], c_{2i+1}[u])` is
/// one dword — a `vpbroadcastd` memory operand, and exactly the operand `vpmaddwd` wants against
/// two interleaved witness rows.
pub(crate) struct ChallengeNtt {
    /// `pair[i][u]` = `c_{2i}[u] as u16 | (c_{2i+1}[u] as u16) << 16`.
    pair: Vec<[u32; N]>,
}

/// The `r` challenges embedded as `c(-X^4)` into as many `Batch32` of coefficients as they need.
fn embed(challenges: &[ShortChallenge]) -> Vec<Batch32> {
    let nb = challenges.len().div_ceil(32);
    let mut out: Vec<Batch32> = (0..nb)
        .map(|_| Batch32::zero(Representation::Coefficients))
        .collect();
    for (j, c) in challenges.iter().enumerate() {
        for i in 0..c.weight {
            let m = c.positions[i] as usize;
            let co = 1 - 2 * ((c.signs >> i) & 1) as i16;
            out[j / 32].v[4 * m][j % 32] = if m % 2 == 0 { co } else { -co };
        }
    }
    out
}

/// Which generic-input kernel a splitting prime runs, as an associated const so the choice is
/// made before the branches are emitted.
struct Gen<const Q: u16>;

impl<const Q: u16> Gen<Q> {
    const LARGE: bool = vl::is_large(Q);
}

/// `NTT(b)` for a splitting prime, fully reduced and centered: `ntt::gen_small` below `2^14`,
/// `ntt::gen_large` above it.
///
/// # Safety
/// AVX-512 F/BW/VL/VBMI; `b` holds coefficients with `|x| <= q`.
#[inline(always)]
unsafe fn forward_split<const Q: u16>(b: &mut Batch32) {
    if Gen::<Q>::LARGE {
        vgl::ntt_gen_batch32::<Q>(b);
    } else {
        ntt_gen_batch32::<Q>(b);
    }
    center_batch::<Q>(b);
}

/// Transform the embedded challenges modulo `Q` and fully reduce them to centered slots, which is
/// what the accumulation bound of [`FOLD_PERIOD`] assumes.
pub(crate) fn challenge_ntt<const Q: u16>(challenges: &[ShortChallenge]) -> ChallengeNtt {
    let mut bs = slots(challenges);
    unsafe {
        for b in bs.iter_mut() {
            forward_split::<Q>(b);
        }
    }
    pack(&bs, challenges.len())
}

/// Each leaf's scalar written into both of the leaf's rows.
///
/// `c(-X^4)` is a polynomial in `X^4`, and `X^4 = psi'^{2u}` in the leaf `X^2 - psi'^u`, so a
/// challenge's leaf image is the scalar `c(-theta^v)`: row `2j+1` of its transform is zero and
/// row `2j` carries the scalar. Copying it up makes the leaf product `c (w_0 + w_1 X)` the same
/// row-wise multiply a splitting limb's slot product is.
fn duplicate_leaf_scalars(b: &mut Batch32) {
    for j in 0..QUAD_SLOTS {
        debug_assert!(
            b.v[2 * j + 1] == [0i16; 32],
            "a challenge leaf is not a scalar"
        );
        b.v[2 * j + 1] = b.v[2 * j];
    }
}

/// The challenge transform a quadratic-slot *base* limb folds against.
pub(crate) fn challenge_ntt_quad_base<const Q: u16>(challenges: &[ShortChallenge]) -> ChallengeNtt {
    let mut bs = slots(challenges);
    unsafe {
        for b in bs.iter_mut() {
            ntt_quad_gen_batch32::<Q>(b);
            center_batch::<Q>(b);
        }
    }
    bs.iter_mut().for_each(duplicate_leaf_scalars);
    pack(&bs, challenges.len())
}

pub(crate) fn challenge_batches(q: u16, challenges: &[ShortChallenge]) -> Vec<Batch32> {
    let mut bs = slots(challenges);
    forward_limb(q, &mut bs);
    bs
}

fn slots(challenges: &[ShortChallenge]) -> Vec<Batch32> {
    let r = challenges.len();
    assert!(
        r >= 2 && r % 2 == 0,
        "the fold pairs the chunks: r must be even"
    );
    embed(challenges)
}

/// The transformed batches read out per challenge and packed into the dword pairs the
/// accumulation wants.
fn pack(bs: &[Batch32], r: usize) -> ChallengeNtt {
    let mut pair = vec![[0u32; N]; r / 2];
    for i in 0..r / 2 {
        for u in 0..N {
            let lo = bs[(2 * i) / 32].v[u][(2 * i) % 32] as u16;
            let hi = bs[(2 * i + 1) / 32].v[u][(2 * i + 1) % 32] as u16;
            pair[i][u] = lo as u32 | ((hi as u32) << 16);
        }
    }
    ChallengeNtt { pair }
}

// =============================================================================================
// the accumulator
// =============================================================================================

/// One 64-byte aligned accumulator vector.
#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct AccVec([i32; 16]);

/// `acc[(b * 648 + u) * 2 + h]`: batch position `b` inside a chunk, slot `u`, half `h`.
///
/// Half 0 is `vpunpcklwd` of the two witness rows, half 1 is `vpunpckhwd`, so lane `t` of half
/// `h` carries ring element [`lane_of`]`(h, t)` of the chunk. The permutation is undone once, when
/// the accumulator is read out.
const fn lane_of(h: usize, t: usize) -> usize {
    8 * (t / 4) + 4 * h + t % 4
}

/// The `vpermi2d` indices that undo [`lane_of`]: `NAT[k]` gathers lanes `16k .. 16k+16` of the
/// natural element order out of (half 0, half 1).
const NAT: [[i32; 16]; 2] = {
    let mut nat = [[0i32; 16]; 2];
    let mut h = 0;
    while h < 2 {
        let mut t = 0;
        while t < 16 {
            let p = lane_of(h, t);
            nat[p / 16][p % 16] = (16 * h + t) as i32;
            t += 1;
        }
        h += 1;
    }
    nat
};

/// Two consecutive chunks into the accumulator of one batch position: 648 slot vectors, one
/// `vpunpck` and one `vpmaddwd` per half.
///
/// The two witness rows and the accumulator are three plain forward streams, which is all the
/// hardware prefetcher needs: one `prefetcht1` per slot aimed one step ahead (as
/// `simd::commit` does for `A`) measured 4.96 ms against 4.26 ms with none — unlike the
/// commitment, this loop has no compute to hide the extra fill-buffer pressure behind.
///
/// # Safety
/// `w0`, `w1` and `acc` cover 648 vectors (`acc` 648 pairs).
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn accumulate_pair(w0: *const i16, w1: *const i16, cp: *const u32, acc: *mut i32) {
    for u in 0..N {
        let a = _mm512_load_si512(w0.add(32 * u) as *const __m512i);
        let b = _mm512_load_si512(w1.add(32 * u) as *const __m512i);
        let c = _mm512_set1_epi32(*cp.add(u) as i32);
        let lo = _mm512_madd_epi16(_mm512_unpacklo_epi16(a, b), c);
        let hi = _mm512_madd_epi16(_mm512_unpackhi_epi16(a, b), c);
        let d = acc.add(32 * u);
        _mm512_store_si512(
            d as *mut __m512i,
            _mm512_add_epi32(_mm512_load_si512(d as *const __m512i), lo),
        );
        _mm512_store_si512(
            d.add(16) as *mut __m512i,
            _mm512_add_epi32(_mm512_load_si512(d.add(16) as *const __m512i), hi),
        );
    }
}

/// The exact fold-back of [`crate::simd::commit`] over one batch position's accumulator.
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn fold_back<const Q: u16>(acc: *mut i32, vecs: usize) {
    for j in 0..vecs {
        let p = acc.add(16 * j);
        _mm512_store_si512(
            p as *mut __m512i,
            cm::reduce_vec::<Q>(_mm512_load_si512(p as *const __m512i)),
        );
    }
}

/// The accumulator of one batch position, folded back a last time, reduced to `[0, q)` and
/// written out in the natural element order as centered slots of `out`.
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn drain<const Q: u16>(acc: *const i32, out: &mut Batch32) {
    let up = _mm512_set1_epi32(shift_up(Q));
    let half = _mm512_set1_epi32((Q as i32 - 1) / 2);
    let q = _mm512_set1_epi32(Q as i32);
    let i0 = _mm512_loadu_si512(NAT[0].as_ptr() as *const __m512i);
    let i1 = _mm512_loadu_si512(NAT[1].as_ptr() as *const __m512i);
    for u in 0..N {
        let p = acc.add(32 * u);
        let lo = cm::reduce_vec::<Q>(_mm512_load_si512(p as *const __m512i));
        let hi = cm::reduce_vec::<Q>(_mm512_load_si512(p.add(16) as *const __m512i));
        let lo = barrett_u31::<Q>(_mm512_add_epi32(lo, up));
        let hi = barrett_u31::<Q>(_mm512_add_epi32(hi, up));
        let n0 = _mm512_permutex2var_epi32(lo, i0, hi);
        let n1 = _mm512_permutex2var_epi32(lo, i1, hi);
        let c0 = _mm512_mask_sub_epi32(n0, _mm512_cmpgt_epi32_mask(n0, half), n0, q);
        let c1 = _mm512_mask_sub_epi32(n1, _mm512_cmpgt_epi32_mask(n1, half), n1, q);
        let d = out.v[u].as_mut_ptr();
        _mm256_storeu_si256(d as *mut __m256i, _mm512_cvtepi32_epi16(c0));
        _mm256_storeu_si256(d.add(16) as *mut __m256i, _mm512_cvtepi32_epi16(c1));
    }
}

/// Batch positions accumulated together: 324 KB of accumulator, and `2 G` witness streams.
const G: usize = 4;

/// `v_ntt = sum_j c_j o W_j` modulo the base prime `Q`, centered, one `Batch32` per batch
/// position.
fn accumulate<const Q: u16>(w: &AuxData, ch: &ChallengeNtt, bpc: usize) -> Vec<Batch32> {
    let pairs = ch.pair.len();
    let g = G.min(bpc);
    let starts: Vec<usize> = (0..bpc).step_by(g).collect();
    let mut out: Vec<Batch32> = (0..bpc)
        .map(|_| Batch32::zero(Representation::Ntt))
        .collect();
    // Each `b0` group streams a disjoint set of batch positions and writes a disjoint slice of
    // `out`. The address is a usize so the worker is `Send`.
    let out_addr = out.as_mut_ptr() as usize;
    let stride = std::mem::size_of::<Batch32>();
    std::thread::scope(|scope| {
        for b0 in starts {
            let w = w;
            let ch = ch;
            scope.spawn(move || {
                let mut acc = vec![AccVec([0i32; 16]); g * N * 2];
                let base = acc.as_mut_ptr() as *mut i32;
                unsafe {
                    for i in 0..pairs {
                        for b in 0..g {
                            let row = |j: usize| {
                                w.batch(j * bpc + b0 + b).v.as_ptr() as *const i16
                            };
                            accumulate_pair(
                                row(2 * i),
                                row(2 * i + 1),
                                ch.pair[i].as_ptr(),
                                base.add(32 * N * b),
                            );
                        }
                        if (2 * (i + 1)) % fold_period(Q) == 0 {
                            fold_back::<Q>(base, g * N * 2);
                        }
                    }
                    for b in 0..g {
                        let dst = &mut *((out_addr + (b0 + b) * stride) as *mut Batch32);
                        drain::<Q>(base.add(32 * N * b), dst);
                    }
                }
            });
        }
    });
    out
}

// =============================================================================================
// A v
// =============================================================================================

/// `y[u] = sum_i A_i[u] v_i[u] mod q`, the commitment of the folded witness, on the commitment's
/// own packed accumulator: `|v| <= (q-1)/2` and `|A| <= (q-1)/2`, folded back every
/// [`av_period`] batches.
pub(crate) fn a_times_v<const Q: u16>(a: &[Batch32], v: &[Batch32]) -> [u32; N] {
    assert_eq!(a.len(), v.len());
    let mut acc = cm::Acc::zero();
    let ap = acc.v.as_mut_ptr() as *mut i32;
    unsafe {
        for b in 0..a.len() {
            let ar = a[b].v.as_ptr() as *const i16;
            cm::mac_batch::<false>(v[b].v.as_ptr() as *const i16, ar, ar as *const i8, ap);
            if (b + 1) % av_period(Q) == 0 {
                cm::reduce_acc::<Q>(ap);
            }
        }
    }
    cm::finish::<Q>(&acc)
}

/// The same for a quadratic-slot limb, on the quadratic accumulator of
/// [`crate::simd::commit`]: three sums per leaf, combined into the leaf's two rows at the end.
/// `|v| <= (q-1)/2` and `|A| <= (q-1)/2`, so the fold-back periods are the wider [`av_period`]
/// ones rather than the commitment's.
pub(crate) fn a_times_v_quad<const Q: u16>(a: &[Batch32], v: &[Batch32]) -> [u32; N] {
    assert_eq!(a.len(), v.len());
    let mut acc = cm::QuadAcc::zero();
    let (p01, p2) = (
        acc.p01.as_mut_ptr() as *mut i32,
        acc.p2.as_mut_ptr() as *mut i32,
    );
    unsafe {
        for b in 0..a.len() {
            let ar = a[b].v.as_ptr() as *const i16;
            cm::mac_quad_batch::<Q, false>(
                v[b].v.as_ptr() as *const i16,
                ar,
                ar as *const i8,
                p01,
                p2,
            );
            if (b + 1) % av_period_quad(Q) == 0 {
                cm::reduce_quad_acc::<Q>(&mut acc);
            }
        }
    }
    cm::finish_quad::<Q>(&acc)
}

/// Batches of `A v` between two fold-backs of a quadratic limb's accumulators: both operands are
/// centered (`(q-1)/2`), so the widest lane grows by `16 ((q-1)/2)^2` per batch (the Karatsuba
/// `P_2`) or `8 ((q-1)/2)^2` (the schoolbook one).
pub const fn av_period_quad(q: u16) -> usize {
    let per = if cm::karatsuba(q) {
        16 * cm::a_bound(q) * cm::a_bound(q)
    } else {
        8 * cm::a_bound(q) * cm::a_bound(q)
    };
    cm::period_for(q, per)
}
const _: () = assert!(av_period_quad(2917) >= 1 && av_period_quad(4861) >= 1);
const _: () = assert!(av_period_quad(12637) >= 1);

// =============================================================================================
// the fold
// =============================================================================================

/// The inverse transform of a splitting base limb: `ntt::gen_small` below `2^14`,
/// `ntt::gen_large` above it, chosen before the branches are emitted.
///
/// # Safety
/// AVX-512 F/BW/VL/VBMI; `b` is a centered transform.
#[inline(always)]
unsafe fn inverse_split<const Q: u16>(b: &mut Batch32) {
    if Gen::<Q>::LARGE {
        vgl::intt_gen_batch32::<Q>(b);
    } else {
        intt_gen_batch32::<Q>(b);
    }
}

/// Run `f` on each batch from several threads. Batches are disjoint; the pointer is a `usize`
/// because `*mut Batch32` is not `Send`.
fn parallel_batches(vb: &mut [Batch32], f: impl Fn(&mut Batch32) + Sync) {
    let n = vb.len();
    if n == 0 {
        return;
    }
    let threads = std::thread::available_parallelism()
        .map(|p| p.get())
        .unwrap_or(1)
        .clamp(1, 8)
        .min(n);
    let addr = vb.as_mut_ptr() as usize;
    let stride = std::mem::size_of::<Batch32>();
    crate::par::pool().run(threads, |t| {
        let mut i = t;
        while i < n {
            unsafe {
                f(&mut *((addr + i * stride) as *mut Batch32));
            }
            i += threads;
        }
    });
}

/// The fold over a splitting base limb: transform the challenges, accumulate, invert.
fn fold_split<const Q: u16>(
    aux: &AuxData,
    challenges: &[ShortChallenge],
    bpc: usize,
) -> Vec<Batch32> {
    let ch = challenge_ntt::<Q>(challenges);
    let mut vb = accumulate::<Q>(aux, &ch, bpc);
    parallel_batches(&mut vb, |b| unsafe { inverse_split::<Q>(b) });
    vb
}

/// The same over a quadratic-slot base limb.
fn fold_quad<const Q: u16>(
    aux: &AuxData,
    challenges: &[ShortChallenge],
    bpc: usize,
) -> Vec<Batch32> {
    let ch = challenge_ntt_quad_base::<Q>(challenges);
    let mut vb = accumulate::<Q>(aux, &ch, bpc);
    parallel_batches(&mut vb, |b| unsafe { intt_quad_gen_batch32::<Q>(b) });
    vb
}

/// `v = sum_j c_j W_j`, in coefficient form modulo the base prime, centered — the amortised
/// witness.
///
/// Stage (a) embeds the challenges as `c(-X^4)` and transforms them modulo the base limb, (b) is
/// the slot-wise inner product over the kept witness (the 85 MB stream), (c) is the base limb's
/// inverse transform, whose output is already fully reduced and centered, so `v` is the true
/// integer vector: a coefficient is a sum of `r w` signed 0/1 terms, standard deviation
/// `sqrt(r w / 2)`, two orders below `q/2` for the narrowest base there is (2917, `q/2 = 1458.5`).
pub(crate) fn fold_witness(
    aux: &AuxData,
    challenges: &[ShortChallenge],
    bpc: usize,
    q: u16,
) -> Vec<RingElement> {
    assert_eq!(challenges.len(), aux.chunks(), "one challenge per chunk");
    assert_eq!(
        bpc,
        aux.batches_per_chunk(),
        "the key and the chunks disagree"
    );
    let vb = dispatch_limb!(
        q,
        split |Q| fold_split::<Q>(aux, challenges, bpc),
        quad |Q| fold_quad::<Q>(aux, challenges, bpc),
    );
    (0..32 * bpc).map(|i| vb[i / 32].get(i % 32)).collect()
}

const QUAD_COMPONENT_SLOT: [[u16; N162]; 4] = {
    let mut m = [[0u16; N162]; 4];
    let mut s = 0;
    while s < N162 {
        m[0][s] = 2 * QUAD_CLASS_SLOT[0][s];
        m[1][s] = 2 * QUAD_CLASS_SLOT[0][s] + 1;
        m[2][s] = 2 * QUAD_CLASS_SLOT[1][s];
        m[3][s] = 2 * QUAD_CLASS_SLOT[1][s] + 1;
        s += 1;
    }
    m
};

const _: () = {
    let mut seen = [false; N];
    let mut t = 0;
    while t < 4 {
        let mut s = 0;
        while s < N162 {
            let u = QUAD_COMPONENT_SLOT[t][s] as usize;
            assert!(!seen[u]);
            seen[u] = true;
            s += 1;
        }
        t += 1;
    }
};

pub(crate) fn component_slots(quad: bool) -> &'static [[u16; N162]; 4] {
    if quad {
        &QUAD_COMPONENT_SLOT
    } else {
        &SLOT_648
    }
}

/// `NTT(v)` for one limb, in place on centered coefficient batches, fully reduced and centered.
pub(crate) fn forward_limb(q: u16, bs: &mut [Batch32]) {
    unsafe {
        for b in bs.iter_mut() {
            b.representation = Representation::Coefficients;
            dispatch_limb!(
                q,
                split |Q| forward_split::<Q>(b),
                quad |Q| {
                    ntt_quad_gen_batch32::<Q>(b);
                    center_batch::<Q>(b);
                },
            )
        }
    }
}

/// `A v` for one limb, dispatched on its prime.
pub(crate) fn a_times_v_limb(q: u16, a: &[Batch32], v: &[Batch32]) -> [u32; N] {
    dispatch_limb!(
        q,
        split |Q| a_times_v::<Q>(a, v),
        quad |Q| a_times_v_quad::<Q>(a, v),
    )
}

fn a_times_v_fwd<const Q: u16>(a: &[Batch32], v: &[Batch32]) -> [u32; N] {
    assert_eq!(a.len(), v.len());
    let mut acc = cm::Acc::zero();
    let ap = acc.v.as_mut_ptr() as *mut i32;
    let mut w = Box::new(Batch32::zero(Representation::Coefficients));
    unsafe {
        for b in 0..a.len() {
            w.v.copy_from_slice(&v[b].v);
            w.representation = Representation::Coefficients;
            forward_split::<Q>(&mut w);
            let ar = a[b].v.as_ptr() as *const i16;
            cm::mac_batch::<false>(w.v.as_ptr() as *const i16, ar, ar as *const i8, ap);
            if (b + 1) % av_period(Q) == 0 {
                cm::reduce_acc::<Q>(ap);
            }
        }
    }
    cm::finish::<Q>(&acc)
}

fn a_times_v_fwd_quad<const Q: u16>(a: &[Batch32], v: &[Batch32]) -> [u32; N] {
    assert_eq!(a.len(), v.len());
    let mut acc = cm::QuadAcc::zero();
    let (p01, p2) = (
        acc.p01.as_mut_ptr() as *mut i32,
        acc.p2.as_mut_ptr() as *mut i32,
    );
    let mut w = Box::new(Batch32::zero(Representation::Coefficients));
    unsafe {
        for b in 0..a.len() {
            w.v.copy_from_slice(&v[b].v);
            w.representation = Representation::Coefficients;
            ntt_quad_gen_batch32::<Q>(&mut w);
            center_batch::<Q>(&mut w);
            let ar = a[b].v.as_ptr() as *const i16;
            cm::mac_quad_batch::<Q, false>(
                w.v.as_ptr() as *const i16,
                ar,
                ar as *const i8,
                p01,
                p2,
            );
            if (b + 1) % av_period_quad(Q) == 0 {
                cm::reduce_quad_acc::<Q>(&mut acc);
            }
        }
    }
    cm::finish_quad::<Q>(&acc)
}

pub(crate) fn a_times_v_forward(q: u16, a: &[Batch32], v: &[Batch32]) -> [u32; N] {
    dispatch_limb!(
        q,
        split |Q| a_times_v_fwd::<Q>(a, v),
        quad |Q| a_times_v_fwd_quad::<Q>(a, v),
    )
}

static SLOT_TABLES: [OnceLock<Box<sl::SlotTable>>; crate::limb::LIMBS] =
    [const { OnceLock::new() }; crate::limb::LIMBS];

fn slot_prime_index(q: u16) -> usize {
    crate::limb::PRIMES
        .iter()
        .position(|&p| p == q)
        .unwrap_or_else(|| unreachable!("no limb with q = {q}"))
}

fn build_slot_table(q: u16) -> Box<sl::SlotTable> {
    let units: Vec<ShortChallenge> = (0..N162)
        .map(|p| {
            let mut c = ShortChallenge::zero();
            c.positions[0] = p as u8;
            c.weight = 1;
            c
        })
        .collect();
    let quad = is_quad(q);
    let mut bs = challenge_batches(q, &units);
    if quad {
        bs.iter_mut().for_each(duplicate_leaf_scalars);
    }
    let map = component_slots(quad);
    let mut t = sl::SlotTable::zero();
    for p in 0..N162 {
        for s in 0..N162 {
            let x = bs[p / 32].v[map[0][s] as usize][p % 32];
            t.rows[2 * p][s] = x;
            t.rows[2 * p + 1][s] = -x;
        }
    }
    t
}

fn slot_table(q: u16) -> &'static sl::SlotTable {
    SLOT_TABLES[slot_prime_index(q)].get_or_init(|| build_slot_table(q))
}

fn fold_columns_limb<const Q: u16>(
    challenges: &[ShortChallenge],
    columns: &[[*const i16; 4]],
    out: &mut [[i16; N162]; 4],
) {
    let table = slot_table(Q);
    let mut acc = [sl::SlotAcc::zero(); 4];
    let mut ch = sl::Ch::zero();
    let period = sl::slot_period(Q);
    unsafe {
        for (j, c) in challenges.iter().enumerate() {
            sl::challenge_slots::<Q>(table, c, &mut ch);
            for (t, a) in acc.iter_mut().enumerate() {
                sl::mac_slots(a, &ch, columns[j][t]);
            }
            if (j + 1) % period == 0 {
                for a in acc.iter_mut() {
                    sl::reduce_slots::<Q>(a);
                }
            }
        }
        for (t, a) in acc.iter().enumerate() {
            sl::finish_slots::<Q>(a, &mut out[t]);
        }
    }
}

pub(crate) fn fold_columns_slots(
    q: u16,
    challenges: &[ShortChallenge],
    columns: &[[*const i16; 4]],
    out: &mut [[i16; N162]; 4],
) {
    dispatch_limb!(q, |Q| fold_columns_limb::<Q>(challenges, columns, out))
}

// =============================================================================================
// the streaming fold: the transform regenerated from the words instead of kept
// =============================================================================================
//
// At the challenge's shape the kept base-limb transform is `columns * bpc` batches of 41472
// bytes — 5.4 GB for 2^24 words — written once with non-temporal stores, faulted in, read once
// here and freed at exit. One binary transform of a batch is a few hundred cycles per ring
// element, so regenerating it from the words costs less than streaming it, and the prover's
// footprint drops to the words themselves.
//
// The accumulation is [`accumulate`]'s exactly: the same `accumulate_pair` over the same
// lazily reduced kernel output (`ntt_bin_batch32` writes the values `MacKeep` streamed out), the
// same fold-back cadence, the same `drain` and inverse transform, so the fold is bit for bit the
// one the kept transform gives. Each worker owns a run of batch positions and regenerates the
// `(column, position)` transforms it needs, so every transform is computed exactly once.

use crate::fields::scalar::B128;
use crate::simd::ntt::bin_asm as vb;
use crate::simd::ntt::bin_quad as vq;
use crate::simd::transpose_f162::{slice_b128_into, BinaryIndex32};

/// The binary transform of a base limb's tree, as a type so that a splitting prime only ever
/// instantiates the splitting kernels and a quadratic-slot prime only the quadratic one (the
/// kernels' tables are built at compile time for their own class of prime).
trait WordTransform {
    /// `NTT_q(w)` of the 32 binary ring elements `idx` indexes, lazily reduced, in `out`.
    ///
    /// # Safety
    /// AVX-512 F/BW/VL/VBMI/VBMI2/VNNI and GFNI.
    unsafe fn transform(idx: &BinaryIndex32, out: &mut Batch32);
}

struct SplitTransform<const Q: u16>;
struct QuadTransform<const Q: u16>;

impl<const Q: u16> WordTransform for SplitTransform<Q> {
    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
    unsafe fn transform(idx: &BinaryIndex32, out: &mut Batch32) {
        if Gen::<Q>::LARGE {
            vl::ntt_bin_batch32::<Q>(idx, out);
        } else {
            vb::ntt_bin_batch32::<Q>(idx, out);
        }
    }
}

impl<const Q: u16> WordTransform for QuadTransform<Q> {
    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
    unsafe fn transform(idx: &BinaryIndex32, out: &mut Batch32) {
        vq::ntt_quad_bin_batch32::<Q>(idx, out);
    }
}

/// `NTT_q(w)` of the 32 binary ring elements formed by `words`, lazily reduced, in `out`.
///
/// # Safety
/// AVX-512 F/BW/VL/VBMI/VBMI2/VNNI and GFNI.
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn transform_words<T: WordTransform>(
    words: &[B128; 128],
    idx: &mut BinaryIndex32,
    out: &mut Batch32,
) {
    slice_b128_into(words, idx);
    T::transform(idx, out);
}

/// [`accumulate`] with the witness transform regenerated from `words`: `v_ntt` modulo `Q`,
/// centered, one `Batch32` per batch position. `words` is `columns` columns of `128 * bpc`
/// words each.
fn accumulate_streaming<const Q: u16, T: WordTransform>(
    words: &[B128],
    columns: usize,
    ch: &ChallengeNtt,
    bpc: usize,
    workers: usize,
) -> Vec<Batch32> {
    let pairs = ch.pair.len();
    assert_eq!(2 * pairs, columns, "one challenge per column, paired");
    let column_words = 128 * bpc;
    assert_eq!(words.len(), columns * column_words, "the words are not whole columns");
    let g = G.min(bpc);
    let groups: Vec<usize> = (0..bpc).step_by(g).collect();
    let workers = workers.clamp(1, groups.len());
    let mut out: Vec<Batch32> = (0..bpc)
        .map(|_| Batch32::zero(Representation::Ntt))
        .collect();
    let out_addr = out.as_mut_ptr() as usize;
    let stride = std::mem::size_of::<Batch32>();
    let next = std::sync::atomic::AtomicUsize::new(0);
    crate::par::pool().run(workers, |_| {
        let mut acc = vec![AccVec([0i32; 16]); g * N * 2];
        let base = acc.as_mut_ptr() as *mut i32;
        let mut idx = BinaryIndex32::zero();
        let mut w0 = Box::new(Batch32::zero(Representation::Ntt));
        let mut w1 = Box::new(Batch32::zero(Representation::Ntt));
        loop {
            let gi = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if gi >= groups.len() {
                break;
            }
            let b0 = groups[gi];
            let gb = g.min(bpc - b0);
            for v in acc.iter_mut() {
                *v = AccVec([0i32; 16]);
            }
            unsafe {
                for i in 0..pairs {
                    for b in 0..gb {
                        let at = |j: usize| {
                            let start = j * column_words + 128 * (b0 + b);
                            &*(words.as_ptr().add(start) as *const [B128; 128])
                        };
                        transform_words::<T>(at(2 * i), &mut idx, &mut w0);
                        transform_words::<T>(at(2 * i + 1), &mut idx, &mut w1);
                        accumulate_pair(
                            w0.v.as_ptr() as *const i16,
                            w1.v.as_ptr() as *const i16,
                            ch.pair[i].as_ptr(),
                            base.add(32 * N * b),
                        );
                    }
                    if (2 * (i + 1)) % fold_period(Q) == 0 {
                        fold_back::<Q>(base, gb * N * 2);
                    }
                }
                for b in 0..gb {
                    let dst = &mut *((out_addr + (b0 + b) * stride) as *mut Batch32);
                    drain::<Q>(base.add(32 * N * b), dst);
                }
            }
        }
    });
    out
}

fn fold_split_streaming<const Q: u16>(
    words: &[B128],
    columns: usize,
    challenges: &[ShortChallenge],
    bpc: usize,
    workers: usize,
) -> Vec<Batch32> {
    let ch = challenge_ntt::<Q>(challenges);
    let mut vb = accumulate_streaming::<Q, SplitTransform<Q>>(words, columns, &ch, bpc, workers);
    parallel_batches(&mut vb, |b| unsafe { inverse_split::<Q>(b) });
    vb
}

fn fold_quad_streaming<const Q: u16>(
    words: &[B128],
    columns: usize,
    challenges: &[ShortChallenge],
    bpc: usize,
    workers: usize,
) -> Vec<Batch32> {
    let ch = challenge_ntt_quad_base::<Q>(challenges);
    let mut vb = accumulate_streaming::<Q, QuadTransform<Q>>(words, columns, &ch, bpc, workers);
    parallel_batches(&mut vb, |b| unsafe { intt_quad_gen_batch32::<Q>(b) });
    vb
}

/// [`fold_witness`] from the `B128` words the witness was lifted from, with the base-limb
/// transform regenerated on the fly rather than read from an [`AuxData`]: the same `v`, in
/// coefficient form modulo the base prime `q`, centered. `words` is `columns` columns of
/// `128 * bpc` words; `workers` bounds the threads.
pub fn fold_witness_streaming(
    words: &[B128],
    columns: usize,
    challenges: &[ShortChallenge],
    bpc: usize,
    q: u16,
    workers: usize,
) -> Vec<RingElement> {
    assert_eq!(challenges.len(), columns, "one challenge per column");
    assert!(bpc > 0 && words.len() == columns * 128 * bpc, "the words are not whole columns");
    let vb = dispatch_limb!(
        q,
        split |Q| fold_split_streaming::<Q>(words, columns, challenges, bpc, workers),
        quad |Q| fold_quad_streaming::<Q>(words, columns, challenges, bpc, workers),
    );
    (0..32 * bpc).map(|i| vb[i / 32].get(i % 32)).collect()
}

// =============================================================================================
// the fold from the words with bit-sliced counters
// =============================================================================================
//
// [`crate::fold_bits`] computes `v` without any transform: a few vector operations per
// challenge term on 512-lane bit planes of the words. This is the driver: the GFNI transpose of
// the library feeds the planes, the blocks go out over the pool, and two runtime checks guard
// the result — the GFNI transposer is compared with the portable one on one block (and
// replaced by it if they differ), and one batch position of the fold is recomputed through the
// transform path by the caller (`fold_witness_positions`) and compared.

use crate::fold_bits::{self as fb, Challenge, Lanes, Transposer};
use crate::simd::transpose_f162::transpose8x8_q;
use crate::fields::bitmat::{transpose_tile, GF_IDENT};

/// The library's GFNI tile transpose, continued to bit planes: per 64-word tile the byte
/// transpose, the 8x8 bit transpose of every qword (`gf2p8affine` by the identity), and an 8x8
/// byte transpose, which leaves qword `t` of vector `k` holding bit `8 k + t` of the tile's
/// 64 words in `word_at` order; a qword transpose across the eight tiles then assembles each
/// plane's 512 lanes.
///
/// Which plane index a given (`k`, `t`) lands on depends on the affine's bit convention, so the
/// driver derives the plane permutation at run time against the portable transposer.
pub struct Gfni {
    /// `plane[q]` is produced at raw index `perm[q]`.
    perm: [u8; fb::WORD_BITS],
    /// The word lane `l` carries.
    map: fn(usize) -> usize,
}

impl Gfni {
    /// A transposer validated against the portable one on `sample` (512 words), under each
    /// candidate lane order: `None` when no lane order and permutation of its raw planes
    /// reproduces the portable planes.
    pub fn validated(sample: &[u128]) -> Option<Gfni> {
        assert!(sample.len() >= fb::LANES);
        let mut raw = [fb::V::zero(); fb::WORD_BITS];
        unsafe { gfni_raw_planes(sample.as_ptr(), &mut raw) };
        let raw_words: Vec<[u64; 8]> = raw.iter().map(|v| v.words()).collect();
        let candidates: [fn(usize) -> usize; 2] = [fb::lane_word_reversed8, fb::lane_word];
        'maps: for map in candidates {
            let mut want = [fb::V::zero(); fb::WORD_BITS];
            unsafe { fb::portable_planes(sample.as_ptr(), &mut want, map) };
            let mut perm = [0u8; fb::WORD_BITS];
            let mut used = [false; fb::WORD_BITS];
            for (q, w) in want.iter().enumerate() {
                let w = w.words();
                let Some(at) = (0..fb::WORD_BITS).find(|&i| !used[i] && raw_words[i] == w) else {
                    continue 'maps;
                };
                used[at] = true;
                perm[q] = at as u8;
            }
            return Some(Gfni { perm, map });
        }
        None
    }
}

/// The raw planes of the GFNI path, before the permutation.
///
/// # Safety
/// AVX-512 F/BW/VBMI and GFNI; `words` addresses 512 readable `u128`.
#[target_feature(enable = "avx512f,avx512bw,avx512vbmi,gfni")]
unsafe fn gfni_raw_planes(words: *const u128, out: &mut [fb::V; fb::WORD_BITS]) {
    // Byte (8 t + i) of the output takes byte (8 i + t) of the input: an 8x8 byte transpose.
    let idx: [u8; 64] = core::array::from_fn(|o| (8 * (o % 8) + o / 8) as u8);
    let t8 = _mm512_loadu_si512(idx.as_ptr() as *const __m512i);
    let ident = _mm512_set1_epi64(GF_IDENT);
    let mut u = [[_mm512_setzero_si512(); 16]; 8];
    let mut xp = [_mm512_setzero_si512(); 16];
    for tile in 0..8 {
        transpose_tile(words.add(64 * tile) as *const u8, &mut xp);
        for k in 0..16 {
            let bits = _mm512_gf2p8affine_epi64_epi8::<0>(ident, xp[k]);
            u[tile][k] = _mm512_permutexvar_epi8(t8, bits);
        }
    }
    for k in 0..16 {
        let o = transpose8x8_q(core::array::from_fn(|tile| u[tile][k]));
        for t in 0..8 {
            out[8 * k + t] = fb::V(o[t]);
        }
    }
}

impl Transposer for Gfni {
    unsafe fn planes<L: Lanes>(&self, words: *const u128, out: &mut [L; fb::WORD_BITS]) {
        let mut raw = [fb::V::zero(); fb::WORD_BITS];
        gfni_raw_planes(words, &mut raw);
        for q in 0..fb::WORD_BITS {
            out[q] = L::from_words(raw[self.perm[q] as usize].words());
        }
    }
    fn lane_word(&self, l: usize) -> usize {
        (self.map)(l)
    }
}

/// `v = sum_j c_j W_j` from the words with the bit-sliced counters, in coefficient form,
/// centered: the same elements [`fold_witness_streaming`] returns. `words` is `columns`
/// columns of `column_words` words (a multiple of 512). Blocks of 128 elements go out over the
/// pool.
pub fn fold_witness_bits(
    words: &[B128],
    columns: usize,
    column_words: usize,
    challenges: &[ShortChallenge],
) -> Vec<RingElement> {
    assert_eq!(challenges.len(), columns, "one challenge per column");
    assert!(column_words % fb::LANES == 0 && words.len() == columns * column_words);
    let cs: Vec<Challenge> = challenges
        .iter()
        .map(|c| Challenge {
            positions: c.positions,
            signs: c.signs,
            weight: c.weight,
        })
        .collect();
    let raw = words.as_ptr() as usize;
    let elements = column_words / 4;
    let blocks = elements / fb::BLOCK_ELEMENTS;
    let reach = fb::Reach::of(&cs);
    let mut out: Vec<[i16; N]> = vec![[0i16; N]; elements];
    let out_addr = out.as_mut_ptr() as usize;
    let sample = &words[..fb::LANES];
    let gfni = Gfni::validated(unsafe { core::slice::from_raw_parts(sample.as_ptr() as *const u128, fb::LANES) });
    FOLD_USED_GFNI.store(gfni.is_some(), std::sync::atomic::Ordering::Relaxed);
    let run_block = |block: usize| {
        let chunk = unsafe {
            core::slice::from_raw_parts_mut(
                (out_addr as *mut [i16; N]).add(block * fb::BLOCK_ELEMENTS),
                fb::BLOCK_ELEMENTS,
            )
        };
        let raw = raw as *const u128;
        unsafe {
            match &gfni {
                Some(t) => fb::fold_block::<fb::V, Gfni>(raw, columns, column_words, &cs, &reach, block, t, chunk),
                None => fb::fold_block::<fb::V, fb::Portable>(raw, columns, column_words, &cs, &reach, block, &fb::Portable, chunk),
            }
        }
    };
    crate::par::pool().run(blocks, run_block);
    out.into_iter()
        .map(|v| RingElement {
            v,
            representation: Representation::Coefficients,
        })
        .collect()
}

/// Whether the last [`fold_witness_bits`] ran on the GFNI transposer (else the portable one),
/// for the profile line.
pub static FOLD_USED_GFNI: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// [`fold_witness_streaming`] restricted to the batch positions `positions` (32 ring elements
/// each): element `32 b + i` of the fold for `b` in `positions`, in order — the transform path's
/// answer, for checking another path against.
pub fn fold_witness_positions(
    words: &[B128],
    columns: usize,
    challenges: &[ShortChallenge],
    bpc: usize,
    q: u16,
    positions: core::ops::Range<usize>,
) -> Vec<RingElement> {
    assert_eq!(challenges.len(), columns, "one challenge per column");
    assert!(bpc > 0 && words.len() == columns * 128 * bpc && positions.end <= bpc);
    let vb = dispatch_limb!(
        q,
        split |Q| {
            let ch = challenge_ntt::<Q>(challenges);
            let mut vb = accumulate_streaming_positions::<Q, SplitTransform<Q>>(words, columns, &ch, bpc, positions.clone());
            parallel_batches(&mut vb, |b| unsafe { inverse_split::<Q>(b) });
            vb
        },
        quad |Q| {
            let ch = challenge_ntt_quad_base::<Q>(challenges);
            let mut vb = accumulate_streaming_positions::<Q, QuadTransform<Q>>(words, columns, &ch, bpc, positions.clone());
            parallel_batches(&mut vb, |b| unsafe { intt_quad_gen_batch32::<Q>(b) });
            vb
        },
    );
    (0..32 * vb.len()).map(|i| vb[i / 32].get(i % 32)).collect()
}

/// [`accumulate_streaming`] over the batch positions `positions` only, one position per task.
fn accumulate_streaming_positions<const Q: u16, T: WordTransform>(
    words: &[B128],
    columns: usize,
    ch: &ChallengeNtt,
    bpc: usize,
    positions: core::ops::Range<usize>,
) -> Vec<Batch32> {
    let pairs = ch.pair.len();
    assert_eq!(2 * pairs, columns, "one challenge per column, paired");
    let column_words = 128 * bpc;
    let n = positions.len();
    let mut out: Vec<Batch32> = (0..n).map(|_| Batch32::zero(Representation::Ntt)).collect();
    let out_addr = out.as_mut_ptr() as usize;
    let stride = std::mem::size_of::<Batch32>();
    let first = positions.start;
    crate::par::pool().run(n, |i| {
        let b = first + i;
        let mut acc = vec![AccVec([0i32; 16]); N * 2];
        let base = acc.as_mut_ptr() as *mut i32;
        let mut idx = BinaryIndex32::zero();
        let mut w0 = Box::new(Batch32::zero(Representation::Ntt));
        let mut w1 = Box::new(Batch32::zero(Representation::Ntt));
        unsafe {
            for p in 0..pairs {
                let at = |j: usize| {
                    let start = j * column_words + 128 * b;
                    &*(words.as_ptr().add(start) as *const [B128; 128])
                };
                transform_words::<T>(at(2 * p), &mut idx, &mut w0);
                transform_words::<T>(at(2 * p + 1), &mut idx, &mut w1);
                accumulate_pair(
                    w0.v.as_ptr() as *const i16,
                    w1.v.as_ptr() as *const i16,
                    ch.pair[p].as_ptr(),
                    base,
                );
                if (2 * (p + 1)) % fold_period(Q) == 0 {
                    fold_back::<Q>(base, N * 2);
                }
            }
            let dst = &mut *((out_addr + i * stride) as *mut Batch32);
            drain::<Q>(base, dst);
        }
    });
    out
}

/// Exact integer fold directly from the binary words, using 512-lane bit-sliced counters.
/// Shapes without whole 512-word blocks or with more than 32767 challenge terms retain the
/// NTT implementation. For honest challenge instances the exact coefficients equal its
/// centered residues; this path performs no modular reconstruction.
/// Diagnostics of the last bitsliced fold, for the profile line only: per worker, the
/// microseconds from the fold's dispatch to the end of its last task, and the tasks it ran.
pub static FOLD_END_US: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];
pub static FOLD_TASKS: [std::sync::atomic::AtomicU32; 16] = [const { std::sync::atomic::AtomicU32::new(0) }; 16];
/// The teams of hyperthread siblings the last bitsliced fold ran as (0: independent workers),
/// and how many team members stopped waiting for a stalled sibling and finished on their own.
pub static FOLD_TEAMS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub static FOLD_DETACHED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// The diagnostics above as ` fold_end_us=a/b/.. fold_tasks=a/b/.. fold_teams=n fold_detached=n`.
pub fn fold_report(workers: usize) -> String {
    use std::sync::atomic::Ordering::Relaxed;
    let w = workers.min(16);
    let ends: Vec<String> = (0..w).map(|i| FOLD_END_US[i].load(Relaxed).to_string()).collect();
    let tasks: Vec<String> = (0..w).map(|i| FOLD_TASKS[i].load(Relaxed).to_string()).collect();
    format!(" fold_end_us={} fold_tasks={} fold_teams={} fold_detached={}", ends.join("/"), tasks.join("/"),
        FOLD_TEAMS.load(Relaxed), FOLD_DETACHED.load(Relaxed))
}

pub fn fold_witness_bitsliced(
    words: &[B128],
    columns: usize,
    challenges: &[ShortChallenge],
    bpc: usize,
    q: u16,
    workers: usize,
) -> Vec<RingElement> {
    assert_eq!(challenges.len(), columns, "one challenge per column");
    assert!(bpc > 0 && words.len() == columns * 128 * bpc, "the words are not whole columns");
    if bpc % 4 != 0 || !bitsliced::fits(challenges) {
        return fold_witness_streaming(words, columns, challenges, bpc, q, workers);
    }
    bitsliced::fold_words(words, challenges, 128 * bpc, workers)
}

/// Allocate and free the fold's medium-sized buffers (the schedule of every column group, and
/// every worker's planes and counters) so that the allocator's free lists hold faulted memory
/// of their size classes when the fold runs: the fold otherwise carves fresh huge-page chunks
/// and faults them inside its timed window (about 0.2 ms of its plan on gx86b). Meant for idle
/// worker time before the fold; a no-op for correctness.
pub fn prewarm(columns: usize, workers: usize) {
    bitsliced::prewarm(columns, workers);
}

/// Compute the exact integer fold directly as little-endian `i32` coefficients.
/// Returns `false` without changing `dst` when the general streaming path is required.
/// Each worker owns complete, disjoint blocks of the destination until it returns.
pub fn fold_witness_bitsliced_into(
    words: &[B128], columns: usize, challenges: &[ShortChallenge], bpc: usize,
    workers: usize, dst: &mut [i32],
) -> bool {
    assert_eq!(challenges.len(), columns, "one challenge per column");
    assert!(bpc > 0 && words.len() == columns * 128 * bpc, "the words are not whole columns");
    assert_eq!(dst.len(), bpc * 32 * N, "the destination has one word per coefficient");
    if !cfg!(target_endian = "little") || bpc % 4 != 0 || !bitsliced::fits(challenges) {
        return false;
    }
    bitsliced::fold_words_into(words, challenges, 128 * bpc, workers, dst);
    true
}

/// Fused challenge sampling + plan + exact bit-sliced integer fold directly into little-endian
/// `i32` wire coefficients: draws the exact same `columns` challenges as
/// [`crate::challenge::sample_short_challenges_parallel`] in-place per 16-column group inside the
/// fold's single pool dispatch (eliminating the `challenges -> fold` barrier, `Vec<ShortChallenge>`
/// bounce, and `PLAN_READY` wait), and advances `transcript` by `columns` samples on success.
/// Returns `false` without modifying `transcript` or `dst` when the general path is required.
pub fn fold_witness_bitsliced_from_transcript_into(
    words: &[B128],
    columns: usize,
    transcript: &mut crate::challenge::Transcript,
    weight: usize,
    bound: f64,
    bpc: usize,
    workers: usize,
    dst: &mut [i32],
) -> bool {
    assert!(bpc > 0 && words.len() == columns * 128 * bpc, "the words are not whole columns");
    assert_eq!(dst.len(), bpc * 32 * N, "the destination has one word per coefficient");
    if !cfg!(target_endian = "little")
        || columns == 0
        || bpc % 4 != 0
        || !bitsliced::fits_weight(columns, weight)
    {
        return false;
    }
    bitsliced::fold_words_from_transcript_into(words, columns, transcript, weight, bound, 128 * bpc, workers, dst);
    transcript.skip(columns as u64);
    true
}

// Exact fold of the binary witness, independent of commitment-modulus arithmetic.
mod bitsliced {
    //! Integer convolution in Z[Y]/(Y^243 + 1), followed by reduction modulo
    //! Y^162 - Y^81 + 1. Since (Y^81 + 1)(Y^162 - Y^81 + 1) = Y^243 + 1,
    //! this gives exactly the original ring product, with no probabilistic reconstruction.
    //!
    //! A negative bit contribution is accumulated as its complement, with a scalar bias removed
    //! at the end: -b = (1-b)-1. The complement is never stored: a slot pair's negative terms
    //! are scheduled apart from its positive ones, and their leaf full adders take the carry of
    //! the complemented inputs (the sum of two complemented inputs is the sum of the direct
    //! ones). Every negative entry, guard and padding reads included, adds one to the bias of
    //! both its slots. The counter's low six bits use a 64-input carry-save tree (two ternlogs
    //! per full adder); the carry into bit six ripples through the remaining nine bits once per
    //! 64 inputs. The 15-bit counter cannot overflow when the total challenge weight plus the
    //! padding ([`fits`]) is at most 32767.
    use super::{B128, Representation, RingElement, ShortChallenge};
    use crate::fields::bitmat;
    use crate::simd::transpose_f162::transpose8x8_q;
    use core::arch::x86_64::*;

    const LANES: usize = 512;
    const SLOTS: usize = 243;
    /// Schedule entries ahead of use that the accumulation prefetches the planes of: the planes
    /// (264 KB per worker) live in L2, and each entry's two vectors are otherwise demand misses.
    const PF_AHEAD: usize = 0;
    const BITS: usize = 15;
    /// Columns per group: 16 * 129 planes, about 129 KiB per plane buffer. Larger groups
    /// amortize the schedule and partial carry-save trees; smaller ones keep more of the
    /// planes' lines in L1 from one slot pair to the next, which reads them again two lines on
    /// (a team's two members share the 48 KiB L1, and a pair of a 16-column group reads 472
    /// lines per member). Of the accumulation's plane reads, 11 % hit L1 with 32 columns, 25 %
    /// with 16 and 50 % with 8, where twice the pair calls cost what the hits save: 16 measured
    /// 0.3 ms per fold faster than 32, and 8 like 16. The qword offsets remain in u16:
    /// `(GUARD + COL_GROUP * STRIDE) * 8 <= 65535`.
    const COL_GROUP: usize = 16;
    /// Parts of the column groups per block in the fold's dynamic task hand-out.
    const PARTS: usize = 2;
    /// Planes per column: the 128 direct planes and a zero guard, which is also the next
    /// column's leading guard. Every term's 128-plane run is flanked by zero planes, so a window
    /// of two consecutive slots reads a zero wherever the term does not reach, with no edge
    /// cases in the schedule.
    const STRIDE: usize = 129;
    /// Plane index of column `j`'s first direct plane; `GUARD + j * STRIDE - 1` is its leading
    /// zero guard, and planes 0 and 1 (the padding pair of a short chunk) are both zero.
    const GUARD: usize = 2;
    /// Slot pairs `(2q, 2q + 1)`; the odd slot of the last pair (243) is a dummy.
    const PAIRS: usize = SLOTS.div_ceil(2);
    /// Entries of one sign of a slot pair are padded to a multiple of this, with offset 0 (a
    /// zero plane): the tail of a list then has four shapes instead of sixteen, and the
    /// branches on the other twelve cost more than the full adders of three or four zero
    /// entries (8 measured 0.1 to 0.2 ms per fold faster than 2, and 16 slower than 8).
    const PAD_TO: usize = 8;
    /// Entries a group's schedule may add to a slot pair beyond one per term: padding of its
    /// positive and of its negative entries to multiples of [`PAD_TO`].
    const PAD_PER_GROUP: usize = 2 * (PAD_TO - 1);
    // The offsets use x86's scale-8 addressing directly, avoiding a shift per input.
    const _: () = assert!((GUARD + COL_GROUP * STRIDE) * 8 <= u16::MAX as usize);

    /// Entries a group's schedule may hold at most: a term's run of 128 slots meets at most 65
    /// slot pairs (its wrap is part of the same 128), plus the padding of both signs of every
    /// pair. Allocating every group's schedule at this capacity puts them all in one size class
    /// of the prover's allocator, where [`prewarm`] leaves faulted blocks; with the fill's slack
    /// at least 64 KB, the smallest of those classes (a smaller block comes from the system
    /// allocator, trimmed and faulted again for every fold).
    fn terms_capacity(columns: usize, weight: usize) -> usize {
        (columns * weight * 65 + PAD_PER_GROUP * PAIRS + PF_AHEAD).max((1 << 15) - FILL_SLACK)
    }

    pub(super) fn prewarm(columns: usize, workers: usize) {
        let groups = columns.div_ceil(COL_GROUP);
        let cap = terms_capacity(COL_GROUP, crate::challenge::DEFAULT_WEIGHT) + FILL_SLACK;
        let mut terms: Vec<Vec<u16>> = Vec::with_capacity(groups);
        for _ in 0..groups {
            let mut v: Vec<u16> = Vec::with_capacity(cap);
            touch(v.as_mut_ptr() as *mut u8, cap * 2);
            terms.push(v);
        }
        let teams = (workers / 2).max(1);
        let mut vectors: Vec<Vec<__m512i>> = Vec::with_capacity(3 * teams);
        // Two plane buffers per team ([`Team`]).
        for _ in 0..2 * teams {
            let mut v: Vec<__m512i> = Vec::with_capacity(GUARD + COL_GROUP * STRIDE);
            touch(v.as_mut_ptr() as *mut u8, (GUARD + COL_GROUP * STRIDE) * 64);
            vectors.push(v);
        }
        for _ in 0..teams {
            let mut v: Vec<__m512i> = Vec::with_capacity(2 * PAIRS * BITS);
            touch(v.as_mut_ptr() as *mut u8, (2 * PAIRS * BITS) * 64);
            vectors.push(v);
        }
        drop(terms);
        drop(vectors);
    }

    /// Fault every page of a fresh block in (a byte per 4 KB; the allocator's huge-page chunks
    /// are faulted as a whole, this covers 4 KB-page fallbacks).
    fn touch(p: *mut u8, bytes: usize) {
        let mut at = 0;
        while at < bytes {
            unsafe { core::ptr::write_volatile(p.add(at), 0) };
            at += 4096;
        }
    }

    /// Whether the counters cannot overflow: a slot's counter adds at most one entry per
    /// challenge term and the padding of every group.
    pub(super) fn fits(challenges: &[ShortChallenge]) -> bool {
        let weight: usize = challenges.iter().map(|c| c.weight).sum();
        weight + PAD_PER_GROUP * challenges.len().div_ceil(COL_GROUP) <= i16::MAX as usize
    }

    pub(super) fn fits_weight(columns: usize, weight: usize) -> bool {
        weight <= crate::challenge::MAX_WEIGHT
            && weight <= crate::ring::N162
            && columns
                .saturating_mul(weight)
                .saturating_add(PAD_PER_GROUP * columns.div_ceil(COL_GROUP))
                <= i16::MAX as usize
    }

    struct Group {
        first: usize,
        columns: usize,
        /// `terms[offsets[q] .. mid[q]]` and `terms[mid[q] .. offsets[q + 1]]` are the
        /// positive and the negative entries of slot pair `q`, each padded to a multiple of
        /// [`PAD_TO`] with offset 0 (planes 0 and 1 are zero): whole 64-input chunks, then
        /// binary tail trees of sizes 32, 16, 8.
        offsets: [u32; PAIRS + 1],
        mid: [u32; PAIRS],
        /// Precomputed `Stream::per` for each slot pair `q` when a team member slices `GROUP / 2`
        /// columns during this group's accumulation (even `q` for `h = 0`, odd `q` for `h = 1`).
        stream_per: [u8; PAIRS],
        terms: Vec<u16>,
    }

    /// Precompute the exact `Stream::per` sequence used by [`run_team`] when a member slices
    /// `columns` columns alongside accumulating this group's schedule, writing directly into `out`.
    unsafe fn compute_stream_per_into(
        offsets: &[u32; PAIRS + 1],
        mid: &[u32; PAIRS],
        columns: usize,
        out: *mut u8,
    ) {
        if columns == 0 {
            core::ptr::write_bytes(out, 0, PAIRS);
            return;
        }
        let chunks_of = |q: usize| {
            (mid[q] - offsets[q]) as usize / 32 + (offsets[q + 1] - mid[q]) as usize / 32
        };
        let lines = (LANES / 4) * columns;
        for h in 0..2 {
            let pairs = (h..PAIRS).step_by(2);
            let chunks: usize = pairs.clone().map(chunks_of).sum();
            if chunks == 0 {
                for q in pairs {
                    out.add(q).write(0);
                }
                continue;
            }
            let (mut sliced, mut requested) = (0usize, 0usize);
            let mut stream_rem = 0usize;
            let mut per = 0usize;
            let (mut chunks_done, mut lines_done) = (0usize, 0usize);
            for q in pairs {
                let ahead = if h == 1 && sliced == 0 { 1 } else { STREAM_AHEAD };
                if sliced < columns && stream_rem == 0 && (requested == columns || requested >= sliced + ahead) {
                    sliced = requested;
                }
                if stream_rem == 0 && requested < columns && requested < sliced + STREAM_AHEAD {
                    stream_rem = LANES / 4;
                    requested += 1;
                }
                let here = chunks_of(q);
                if here != 0 {
                    let target = (lines * (chunks_done + here) * 9).div_ceil(chunks * 8).min(lines);
                    per = target.saturating_sub(lines_done).div_ceil(here).min(STREAM_MAX);
                    chunks_done += here;
                }
                out.add(q).write(per as u8);
                let used = stream_rem.min(here * per);
                stream_rem -= used;
                lines_done += used;
            }
        }
    }

    /// In `R_162 = Z[Y]/(Y^162 - Y^81 + 1)`, `1 - Y^81 = -Y^162`, so a pair of positions
    /// `(p, p + 81)` with opposite effective signs (equal challenge sign bits, since their
    /// parities differ) collapses into one negated term at `p + 162`.
    #[inline]
    fn lag81_pairs(c: &ShortChallenge) -> (u32, u32) {
        let mut upper = [u8::MAX; 81];
        for t in 0..c.weight {
            let p = c.positions[t] as usize;
            assert!(p < 162);
            if p >= 81 {
                upper[p - 81] = t as u8;
            }
        }
        let (mut moved, mut removed) = (0u32, 0u32);
        for t in 0..c.weight {
            let p = c.positions[t] as usize;
            if p < 81 {
                let j = upper[p];
                if j != u8::MAX && ((c.signs >> t) ^ (c.signs >> j)) & 1 == 0 {
                    moved |= 1 << t;
                    removed |= 1 << j;
                    upper[p] = u8::MAX;
                }
            }
        }
        (moved, removed)
    }

    /// Entries the pair-major fill may store past the schedule's end: one vector of offsets.
    const FILL_SLACK: usize = 32;

    /// Per-worker reusable stack scratch for [`plan_group_into`].
    /// `PLAN_STACK_CAP = 544` covers every `GROUP = 16, weight <= MAX_WEIGHT (32)`
    /// (`16 * 32 = 512`, `cap <= 544`) without heap allocation while keeping each worker's
    /// scratch compact (~6.5 KiB).
    const PLAN_STACK_CAP: usize = 544;

    #[repr(C, align(64))]
    struct PlanScratch {
        qa: [[u16; PLAN_STACK_CAP]; 2],
        qb: [[u16; PLAN_STACK_CAP]; 2],
        cc: [[u16; PLAN_STACK_CAP]; 2],
    }

    /// Pair-major AVX-512 compress loop: writes every `(q, sign)` range from pre-extracted
    /// `(qa, qb, cc)` run arrays into `terms`.
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi2,popcnt")]
    #[inline]
    unsafe fn fill_pair_major_runs(
        qa_ptr: [*mut u16; 2],
        qb_ptr: [*mut u16; 2],
        cc_ptr: [*mut u16; 2],
        len: [usize; 2],
        offsets: &[u32; PAIRS + 1],
        mid: &[u32; PAIRS],
        terms: *mut u16,
    ) {
        const _: () = assert!(PAD_TO <= 8 && FILL_SLACK >= 8);
        // Zero only the trailing lanes past `len[s]` (`<= 32` u16s) so inactive padding has
        // `qa == qb == 0` (always fails `a <= q && q < b`).
        let zero512 = _mm512_setzero_si512();
        for s in 0..2 {
            _mm512_storeu_si512(qa_ptr[s].add(len[s]) as *mut __m512i, zero512);
            _mm512_storeu_si512(qb_ptr[s].add(len[s]) as *mut __m512i, zero512);
            _mm512_storeu_si512(cc_ptr[s].add(len[s]) as *mut __m512i, zero512);
        }
        let vecs = [len[0].div_ceil(32), len[1].div_ceil(32)];
        let zero128 = _mm_setzero_si128();
        for q in 0..PAIRS {
            let qv = _mm512_set1_epi16(q as i16);
            let add = _mm512_set1_epi16((16 * q) as i16);
            for s in 0..2 {
                let (start, limit) = if s == 0 {
                    (offsets[q] as usize, mid[q] as usize)
                } else {
                    (mid[q] as usize, offsets[q + 1] as usize)
                };
                let mut dst = terms.add(start);
                let (pa, pb, pc) = (qa_ptr[s] as *const u16, qb_ptr[s] as *const u16, cc_ptr[s] as *const u16);
                for k in 0..vecs[s] {
                    let a = _mm512_loadu_si512(pa.add(32 * k) as *const __m512i);
                    let b = _mm512_loadu_si512(pb.add(32 * k) as *const __m512i);
                    let hit = _mm512_mask_cmplt_epu16_mask(_mm512_cmple_epu16_mask(a, qv), qv, b);
                    if hit == 0 {
                        continue;
                    }
                    let v = _mm512_add_epi16(_mm512_loadu_si512(pc.add(32 * k) as *const __m512i), add);
                    _mm512_storeu_si512(dst as *mut __m512i, _mm512_maskz_compress_epi16(hit, v));
                    dst = dst.add(hit.count_ones() as usize);
                }
                let filled = dst.offset_from(terms.add(start)) as usize;
                assert!(filled <= limit - start && filled + PAD_TO > limit - start, "the schedule's counts disagree");
                // Zero the `0..PAD_TO-1` (<= 7) trailing padding entries in one 128-bit store;
                // excess zero bytes past `limit` are overwritten by the next range or live in `FILL_SLACK`.
                _mm_storeu_si128(dst as *mut __m128i, zero128);
            }
        }
    }

    /// Shared body for [`plan_group_into`] and [`plan_group_into_heap`]: extracts runs and range
    /// counts in one pass over `cs`, populates `*dst` in-place with no intermediate `Group` copy
    /// or dead zero-fills, and accumulates per-pair negative counts directly into `neg_acc`.
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi2,popcnt")]
    #[inline]
    unsafe fn plan_group_with_buf<const GROUP: usize>(
        g: usize,
        cs: &[ShortChallenge],
        dst: *mut Group,
        neg_acc: &mut [i32; PAIRS],
        qa_ptr: [*mut u16; 2],
        qb_ptr: [*mut u16; 2],
        cc_ptr: [*mut u16; 2],
        cap: usize,
        weight: usize,
    ) {
        let mut count_diff = [[0i32; PAIRS + 1]; 2];
        let mut len = [0usize; 2];
        for (j, c) in cs.iter().enumerate() {
            let column = GUARD + j * STRIDE;
            let (moved, removed) = lag81_pairs(c);
            for t in 0..c.weight {
                if (removed >> t) & 1 != 0 {
                    continue;
                }
                let is_moved = (moved >> t) & 1 != 0;
                let m = c.positions[t] as usize + if is_moved { 162 } else { 0 };
                let negative = ((c.signs >> t) & 1 != 0) ^ (m % 2 != 0) ^ is_moved;
                let end = (m + 128).min(SLOTS);
                let qa = m / 2;
                let qb = (end + 1) / 2;
                let s = negative as usize;
                count_diff[s][qa] += 1;
                count_diff[s][qb] -= 1;
                let i = len[s];
                debug_assert!(i < cap - 32);
                *qa_ptr[s].add(i) = qa as u16;
                *qb_ptr[s].add(i) = qb as u16;
                *cc_ptr[s].add(i) = (8 * column).wrapping_sub(8 * m) as u16;
                len[s] = i + 1;
                let wrap = (m + 128).saturating_sub(SLOTS);
                if wrap != 0 {
                    let wqb = (wrap + 1) / 2;
                    let ws = (!negative) as usize;
                    count_diff[ws][0] += 1;
                    count_diff[ws][wqb] -= 1;
                    let wi = len[ws];
                    debug_assert!(wi < cap - 32);
                    *qa_ptr[ws].add(wi) = 0;
                    *qb_ptr[ws].add(wi) = wqb as u16;
                    *cc_ptr[ws].add(wi) = (8 * (column + (end - m))) as u16;
                    len[ws] = wi + 1;
                }
            }
        }
        core::ptr::addr_of_mut!((*dst).first).write(g * GROUP);
        core::ptr::addr_of_mut!((*dst).columns).write(cs.len());
        let offsets_ptr = core::ptr::addr_of_mut!((*dst).offsets) as *mut u32;
        let mid_ptr = core::ptr::addr_of_mut!((*dst).mid) as *mut u32;
        offsets_ptr.write(0);
        let mut cur = 0usize;
        let mut count = [0i32; 2];
        for q in 0..PAIRS {
            count[0] += count_diff[0][q];
            count[1] += count_diff[1][q];
            debug_assert!(count[0] >= 0 && count[1] >= 0);
            let pos = (count[0] as usize).next_multiple_of(PAD_TO);
            let neg = (count[1] as usize).next_multiple_of(PAD_TO);
            let m_off = cur + pos;
            let next_off = m_off + neg;
            mid_ptr.add(q).write(m_off as u32);
            offsets_ptr.add(q + 1).write(next_off as u32);
            neg_acc[q] += neg as i32;
            cur = next_off;
        }
        assert!(cur <= u32::MAX as usize);
        let offsets_ref = &*core::ptr::addr_of!((*dst).offsets);
        let mid_ref = &*core::ptr::addr_of!((*dst).mid);
        compute_stream_per_into(offsets_ref, mid_ref, GROUP / 2, core::ptr::addr_of_mut!((*dst).stream_per) as *mut u8);
        let total_terms = cur;
        let tcap = (total_terms + PF_AHEAD).max(terms_capacity(GROUP, weight.max(crate::challenge::DEFAULT_WEIGHT)));
        let mut terms: Vec<u16> = Vec::with_capacity(tcap + FILL_SLACK);
        let terms_ptr = terms.as_mut_ptr();
        fill_pair_major_runs(qa_ptr, qb_ptr, cc_ptr, len, offsets_ref, mid_ref, terms_ptr);
        if PF_AHEAD != 0 {
            core::ptr::write_bytes(terms_ptr.add(total_terms), 0, PF_AHEAD);
        }
        terms.set_len(total_terms + PF_AHEAD);
        core::ptr::addr_of_mut!((*dst).terms).write(terms);
    }

    #[cold]
    #[inline(never)]
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi2,popcnt")]
    unsafe fn plan_group_into_heap<const GROUP: usize>(
        g: usize,
        cs: &[ShortChallenge],
        dst: *mut Group,
        neg_acc: &mut [i32; PAIRS],
        cap: usize,
        weight: usize,
    ) {
        let mut heap_qa = [Vec::<u16>::with_capacity(cap), Vec::<u16>::with_capacity(cap)];
        let mut heap_qb = [Vec::<u16>::with_capacity(cap), Vec::<u16>::with_capacity(cap)];
        let mut heap_cc = [Vec::<u16>::with_capacity(cap), Vec::<u16>::with_capacity(cap)];
        plan_group_with_buf::<GROUP>(
            g,
            cs,
            dst,
            neg_acc,
            [heap_qa[0].as_mut_ptr(), heap_qa[1].as_mut_ptr()],
            [heap_qb[0].as_mut_ptr(), heap_qb[1].as_mut_ptr()],
            [heap_cc[0].as_mut_ptr(), heap_cc[1].as_mut_ptr()],
            cap,
            weight,
        );
    }

    /// Build column group `g`'s schedule directly into `*dst` using a caller-owned reusable
    /// [`PlanScratch`], accumulating per-pair negative counts into `neg_acc`.
    #[inline(never)]
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi2,popcnt")]
    unsafe fn plan_group_into<const GROUP: usize>(
        g: usize,
        cs: &[ShortChallenge],
        dst: *mut Group,
        neg_acc: &mut [i32; PAIRS],
        scratch: &mut core::mem::MaybeUninit<PlanScratch>,
    ) {
        let mut n = 0usize;
        let mut weight = 0usize;
        for c in cs {
            assert!(c.weight <= c.positions.len());
            n += c.weight;
            weight = weight.max(c.weight);
        }
        let cap = n.next_multiple_of(32) + 32;
        if cap > PLAN_STACK_CAP {
            plan_group_into_heap::<GROUP>(g, cs, dst, neg_acc, cap, weight);
            return;
        }
        let sp = scratch.as_mut_ptr();
        let qa0 = core::ptr::addr_of_mut!((*sp).qa) as *mut u16;
        let qb0 = core::ptr::addr_of_mut!((*sp).qb) as *mut u16;
        let cc0 = core::ptr::addr_of_mut!((*sp).cc) as *mut u16;
        plan_group_with_buf::<GROUP>(
            g,
            cs,
            dst,
            neg_acc,
            [qa0, qa0.add(PLAN_STACK_CAP)],
            [qb0, qb0.add(PLAN_STACK_CAP)],
            [cc0, cc0.add(PLAN_STACK_CAP)],
            cap,
            weight,
        );
    }

    #[cfg(test)]
    fn plan_group<const GROUP: usize>(g: usize, cs: &[ShortChallenge]) -> (Group, [i32; PAIRS]) {
        let mut dst = core::mem::MaybeUninit::<Group>::uninit();
        let mut neg = [0i32; PAIRS];
        let mut scratch = core::mem::MaybeUninit::<PlanScratch>::uninit();
        unsafe {
            plan_group_into::<GROUP>(g, cs, dst.as_mut_ptr(), &mut neg, &mut scratch);
            (dst.assume_init(), neg)
        }
    }

    #[cfg(test)]
    #[target_feature(enable = "avx512f,avx512bw,avx512vbmi2,popcnt")]
    unsafe fn fill_pair_major(
        cs: &[ShortChallenge],
        paired: &[(u32, u32)],
        offsets: &[usize; PAIRS + 1],
        mid: &[usize; PAIRS],
        terms: *mut u16,
    ) {
        let n: usize = cs.iter().map(|c| c.weight).sum();
        let cap = n.next_multiple_of(32) + 32;
        let mut heap_qa = [Vec::<u16>::with_capacity(cap), Vec::<u16>::with_capacity(cap)];
        let mut heap_qb = [Vec::<u16>::with_capacity(cap), Vec::<u16>::with_capacity(cap)];
        let mut heap_cc = [Vec::<u16>::with_capacity(cap), Vec::<u16>::with_capacity(cap)];
        let qa_ptr = [heap_qa[0].as_mut_ptr(), heap_qa[1].as_mut_ptr()];
        let qb_ptr = [heap_qb[0].as_mut_ptr(), heap_qb[1].as_mut_ptr()];
        let cc_ptr = [heap_cc[0].as_mut_ptr(), heap_cc[1].as_mut_ptr()];
        let mut len = [0usize; 2];
        for (j, c) in cs.iter().enumerate() {
            let column = GUARD + j * STRIDE;
            let (moved, removed) = paired[j];
            for t in 0..c.weight {
                if (removed >> t) & 1 != 0 {
                    continue;
                }
                let is_moved = (moved >> t) & 1 != 0;
                let m = c.positions[t] as usize + if is_moved { 162 } else { 0 };
                let negative = ((c.signs >> t) & 1 != 0) ^ (m % 2 != 0) ^ is_moved;
                let end = (m + 128).min(SLOTS);
                let s = negative as usize;
                let i = len[s];
                *qa_ptr[s].add(i) = (m / 2) as u16;
                *qb_ptr[s].add(i) = ((end + 1) / 2) as u16;
                *cc_ptr[s].add(i) = (8 * column).wrapping_sub(8 * m) as u16;
                len[s] = i + 1;
                let wrap = (m + 128).saturating_sub(SLOTS);
                if wrap != 0 {
                    let ws = (!negative) as usize;
                    let wi = len[ws];
                    *qa_ptr[ws].add(wi) = 0;
                    *qb_ptr[ws].add(wi) = ((wrap + 1) / 2) as u16;
                    *cc_ptr[ws].add(wi) = (8 * (column + (end - m))) as u16;
                    len[ws] = wi + 1;
                }
            }
        }
        let offsets32: [u32; PAIRS + 1] = core::array::from_fn(|i| offsets[i] as u32);
        let mid32: [u32; PAIRS] = core::array::from_fn(|i| mid[i] as u32);
        fill_pair_major_runs(qa_ptr, qb_ptr, cc_ptr, len, &offsets32, &mid32, terms);
    }

    struct SyncSlot<T>(core::cell::UnsafeCell<T>);
    unsafe impl<T: Send> Sync for SyncSlot<T> {}

    /// Panic-safe in-place backing storage for column groups built concurrently by workers.
    struct InitGroups {
        buf: Vec<core::mem::MaybeUninit<Group>>,
        init: Vec<std::sync::atomic::AtomicBool>,
    }

    // Each group slot `g` is exclusively written by the single worker that claims `g`, then
    // published via a Release barrier before any worker reads `as_slice()`.
    unsafe impl Sync for InitGroups {}

    impl InitGroups {
        fn new(jobs: usize) -> Self {
            let mut buf = Vec::with_capacity(jobs);
            unsafe { buf.set_len(jobs) };
            let init = (0..jobs).map(|_| std::sync::atomic::AtomicBool::new(false)).collect();
            Self { buf, init }
        }

        #[inline]
        fn slot_ptr(&self, g: usize) -> *mut Group {
            self.buf.as_ptr().wrapping_add(g) as *mut Group
        }

        #[inline]
        fn mark_init(&self, g: usize) {
            self.init[g].store(true, std::sync::atomic::Ordering::Release);
        }

        #[inline]
        unsafe fn as_slice(&self) -> &[Group] {
            core::slice::from_raw_parts(self.buf.as_ptr() as *const Group, self.buf.len())
        }
    }

    impl Drop for InitGroups {
        fn drop(&mut self) {
            for (slot, ready) in self.buf.iter_mut().zip(self.init.iter_mut()) {
                if *ready.get_mut() {
                    unsafe { slot.assume_init_drop() };
                }
            }
        }
    }

    #[derive(Clone, Copy)]
    enum ChallengeSource<'a> {
        Slice(&'a [ShortChallenge]),
        Transcript {
            transcript: &'a crate::challenge::Transcript,
            columns: usize,
            weight: usize,
            bound: f64,
        },
    }

    impl ChallengeSource<'_> {
        #[inline]
        fn len(&self) -> usize {
            match *self {
                ChallengeSource::Slice(cs) => cs.len(),
                ChallengeSource::Transcript { columns, .. } => columns,
            }
        }

        #[inline]
        unsafe fn plan_group<const GROUP: usize>(
            &self,
            g: usize,
            dst: *mut Group,
            neg_acc: &mut [i32; PAIRS],
            scratch: &mut core::mem::MaybeUninit<PlanScratch>,
        ) {
            let first = g * GROUP;
            let last = (first + GROUP).min(self.len());
            match *self {
                ChallengeSource::Slice(cs) => {
                    plan_group_into::<GROUP>(g, &cs[first..last], dst, neg_acc, scratch);
                }
                ChallengeSource::Transcript { transcript, weight, bound, .. } => {
                    let count = last - first;
                    let mut local = core::mem::MaybeUninit::<[ShortChallenge; GROUP]>::uninit();
                    let ptr = local.as_mut_ptr() as *mut ShortChallenge;
                    for j in 0..count {
                        ptr.add(j).write(transcript.sample_short_challenge_at((first + j) as u64, weight, bound));
                    }
                    let slice = core::slice::from_raw_parts(ptr as *const ShortChallenge, count);
                    plan_group_into::<GROUP>(g, slice, dst, neg_acc, scratch);
                }
            }
        }
    }

    #[cfg(test)]
    fn plan<const GROUP: usize>(challenges: &[ShortChallenge], workers: usize) -> (InitGroups, [i32; SLOTS]) {
        plan_source::<GROUP>(ChallengeSource::Slice(challenges), workers)
    }

    fn plan_source<const GROUP: usize>(source: ChallengeSource<'_>, workers: usize) -> (InitGroups, [i32; SLOTS]) {
        use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering::Relaxed};
        let jobs = source.len().div_ceil(GROUP);
        let groups = InitGroups::new(jobs);
        let mut negatives = [0i32; PAIRS];
        if jobs < 4 || workers <= 1 {
            let mut scratch = core::mem::MaybeUninit::<PlanScratch>::uninit();
            for g in 0..jobs {
                unsafe {
                    source.plan_group::<GROUP>(g, groups.slot_ptr(g), &mut negatives, &mut scratch);
                }
                groups.mark_init(g);
            }
        } else {
            let next = AtomicUsize::new(0);
            let global_neg: [AtomicI32; PAIRS] = core::array::from_fn(|_| AtomicI32::new(0));
            let (groups_ref, next_ref, global_neg_ref) = (&groups, &next, &global_neg);
            crate::par::pool().run(workers.min(jobs), |_| unsafe {
                let mut scratch = core::mem::MaybeUninit::<PlanScratch>::uninit();
                let mut local_neg = [0i32; PAIRS];
                loop {
                    let g = next_ref.fetch_add(1, Relaxed);
                    if g >= jobs {
                        break;
                    }
                    source.plan_group::<GROUP>(g, groups_ref.slot_ptr(g), &mut local_neg, &mut scratch);
                    groups_ref.mark_init(g);
                }
                for q in 0..PAIRS {
                    if local_neg[q] != 0 {
                        global_neg_ref[q].fetch_add(local_neg[q], Relaxed);
                    }
                }
            });
            for q in 0..PAIRS {
                negatives[q] = global_neg[q].load(Relaxed);
            }
        }
        let mut bias = [0i32; SLOTS];
        for q in 0..PAIRS {
            let v = negatives[q];
            bias[2 * q] = v;
            if 2 * q + 1 < SLOTS {
                bias[2 * q + 1] = v;
            }
        }
        (groups, bias)
    }

    #[repr(C, align(64))]
    struct Aligned<T>(T);

    /// The planes of 64 words (a tile, 16 vectors of four words): vector `y` of the result holds
    /// in qword `k` the tile's 64 lanes of the plane of bit `k` of byte `y`.
    ///
    /// Four rounds of byte interleaves bring byte `y` of the 64 words into vector `y`. Round `r`
    /// pairs the vectors whose slot numbers differ in bit `3 - r`: the low interleave takes the
    /// low eight bytes of every word of both, the high one the high eight, so the top bit of a
    /// byte's position within its word becomes the slot bit, and the position turns from
    /// `(p3 p2 p1 p0)` into `(p2 p1 p0 v)` with `v` the old slot bit. After the four rounds the
    /// position is the old slot number and the slot is the byte position: exactly what
    /// exchanging the position bits 3, 2, 1, 0 with the slot bits one at a time gives (a qword
    /// interleave, then a shift and a blend each of dwords, words and bytes: seven operations
    /// per vector where this takes four, 384 fewer per 8 KB slice). The interleaves all want
    /// the shuffle port; the sibling's counters, which the slicing runs beside, take the other.
    /// Then the bit transpose of every qword (GFNI) and the byte transpose of the vector
    /// ([`PERM`]).
    #[inline(always)]
    unsafe fn tile_planes(src: *const B128, perm: __m512i, ident: __m512i) -> [__m512i; 16] {
        let mut z: [__m512i; 16] = core::array::from_fn(|i| {
            _mm512_loadu_si512((src as *const u8).add(64 * i) as *const __m512i)
        });
        macro_rules! weave {
            ($a:literal, $b:literal) => {{
                let (a, b) = (z[$a], z[$b]);
                z[$a] = _mm512_unpacklo_epi8(a, b);
                z[$b] = _mm512_unpackhi_epi8(a, b);
            }};
        }
        weave!(0, 8); weave!(1, 9); weave!(2, 10); weave!(3, 11);
        weave!(4, 12); weave!(5, 13); weave!(6, 14); weave!(7, 15);
        weave!(0, 4); weave!(1, 5); weave!(2, 6); weave!(3, 7);
        weave!(8, 12); weave!(9, 13); weave!(10, 14); weave!(11, 15);
        weave!(0, 2); weave!(1, 3); weave!(4, 6); weave!(5, 7);
        weave!(8, 10); weave!(9, 11); weave!(12, 14); weave!(13, 15);
        weave!(0, 1); weave!(2, 3); weave!(4, 5); weave!(6, 7);
        weave!(8, 9); weave!(10, 11); weave!(12, 13); weave!(14, 15);
        core::array::from_fn(|i| _mm512_permutexvar_epi8(perm, _mm512_gf2p8affine_epi64_epi8::<0>(ident, z[i])))
    }

    // Byte transpose inside each vector, and its inverse with reversed GFNI matrix rows and
    // qwords pre-ordered `[0, 4, 1, 5, 2, 6, 3, 7]` so `vpunpcklbw`/`vpunpckhbw` emit the
    // natural 64-lane order directly without a follow-up `vpermt2q`.
    const PERM: Aligned<[u8; 64]> = Aligned({
        let mut a = [0; 64];
        let mut i = 0;
        while i < 64 {
            a[i] = (8 * (i % 8) + i / 8) as u8;
            i += 1;
        }
        a
    });
    const BACK: Aligned<[u8; 64]> = Aligned({
        let mut a = [0; 64];
        let mut i = 0;
        while i < 64 {
            let q = i / 8;
            let src_q = (q / 2) + 4 * (q % 2);
            a[i] = (8 * (7 - i % 8) + src_q) as u8;
            i += 1;
        }
        a
    });

    /// Whether [`slice`] folds [`PERM`] into the first round of its qword transpose: one
    /// two-source byte permute per pair of rows instead of a byte permute per row plus a qword
    /// unpack, 128 fewer shuffle-port operations per 8 KB column-block (about 1/8 of slicing).
    /// Lane l corresponds to this source word. GFNI reverses the eight matrix rows; the byte
    /// transpose uses bitmat's public word permutation. No permutation is needed in the hot loop;
    /// [`write_block`] relies on its shape (lane `64 g + 16 k + r` is word `64 g + 4 (r ^ 7) + k`).
    #[cfg_attr(not(test), allow(dead_code))]
    fn word_of(l: usize) -> usize {
        64 * (l / 64) + bitmat::word_at((l % 64 & !7) + 7 - l % 8)
    }

    /// The 128 planes of a block of 512 words to `out`; the guard planes around them are the
    /// caller's.
    ///
    /// The tiles' vectors ([`tile_planes`]) wait for the transpose across the eight tiles in the
    /// planes' own lines: plane `8y + t` first holds tile `t`'s vector of byte `y`. A buffer of
    /// their own was another 8 KB through L1 for every slice, on top of the 8 KB read and the
    /// 8 KB written, and L1 is where the accumulation finds a quarter of its lines again
    /// ([`COL_GROUP`]): the fold measured 0.5 ms slower with it.
    ///
    /// With `AHEAD`, the 8 KB the next call slices (`next`, any readable address) are prefetched
    /// a tile at a time: the blocks of a group are 256 KB apart, two fresh pages each, which the
    /// hardware prefetchers only start on after the first misses, and the table comes from DRAM.
    /// Without, the caller has requested this call's lines itself ([`Stream`]).
    #[inline(never)]
    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
    unsafe fn slice<const AHEAD: bool>(words: *const B128, out: *mut __m512i, next: *const B128) {
        let perm = _mm512_load_si512(PERM.0.as_ptr() as *const __m512i);
        let ident = _mm512_set1_epi64(bitmat::GF_IDENT);
        for t in 0..8 {
            if AHEAD {
                for i in 0..16 {
                    _mm_prefetch::<{ _MM_HINT_T2 }>((next as *const i8).add(1024 * t + 64 * i));
                }
            }
            let z = tile_planes(words.add(64 * t), perm, ident);
            for y in 0..16 {
                _mm512_store_si512(out.add(8 * y + t), z[y]);
            }
        }
        // An 8x8 qword transpose of rows `8y + t`, with its outer 256-bit exchange done by the
        // loads (`vinserti64x4` from memory is not bound to port 5, `vshufi64x2` is).
        let pick_lo = _mm512_setr_epi64(0, 1, 8, 9, 4, 5, 12, 13);
        let pick_hi = _mm512_setr_epi64(2, 3, 10, 11, 6, 7, 14, 15);
        for y in 0..16 {
            let row = out.add(8 * y);
            // `m[h][t]` = qwords `4h..4h + 4` of row `t`, then of row `t + 4`. All of it is
            // loaded before the first store, which overwrites the rows.
            let m: [[__m512i; 4]; 2] = core::array::from_fn(|h| {
                core::array::from_fn(|t| {
                    let lo = _mm256_load_si256((row.add(t) as *const __m256i).add(h));
                    let hi = (row.add(t + 4) as *const __m256i).add(h);
                    _mm512_inserti64x4::<1>(_mm512_castsi256_si512(lo), _mm256_load_si256(hi))
                })
            });
            for h in 0..2 {
                let a = _mm512_unpacklo_epi64(m[h][0], m[h][1]);
                let b = _mm512_unpacklo_epi64(m[h][2], m[h][3]);
                let c = _mm512_unpackhi_epi64(m[h][0], m[h][1]);
                let d = _mm512_unpackhi_epi64(m[h][2], m[h][3]);
                let x = row.add(4 * h);
                _mm512_store_si512(x, _mm512_permutex2var_epi64(a, pick_lo, b));
                _mm512_store_si512(x.add(1), _mm512_permutex2var_epi64(c, pick_lo, d));
                _mm512_store_si512(x.add(2), _mm512_permutex2var_epi64(a, pick_hi, b));
                _mm512_store_si512(x.add(3), _mm512_permutex2var_epi64(c, pick_hi, d));
            }
        }
    }

    /// Three equally weighted bit planes -> sum and double-weight carry.
    #[inline(always)]
    unsafe fn csa(sum: &mut __m512i, a: __m512i, b: __m512i) -> __m512i {
        // `vpternlogq` overwrites its first operand, so taking both outputs from the three
        // originals costs a register copy per full adder. Instead the sum is formed in place
        // and the carry is read off `(a, sum', b)`: with `sum = sum' ^ a ^ b`, the majority is
        // `a` when `a == b` and `!sum'` otherwise, truth table 0xb2. The carry can then land on
        // `a` or `b`, both dead afterwards.
        *sum = _mm512_ternarylogic_epi64::<0x96>(*sum, a, b);
        _mm512_ternarylogic_epi64::<0xb2>(a, *sum, b)
    }

    /// [`csa`] of `sum` and the complements of `a` and `b`: the sum is the same (the two
    /// complements cancel), and the carry `maj(sum, !a, !b)` is `!a` when `a == b` and the
    /// complement of the new sum otherwise, truth table 0x17 on `(a, sum', b)`.
    #[inline(always)]
    unsafe fn csa_neg(sum: &mut __m512i, a: __m512i, b: __m512i) -> __m512i {
        *sum = _mm512_ternarylogic_epi64::<0x96>(*sum, a, b);
        _mm512_ternarylogic_epi64::<0x17>(a, *sum, b)
    }

    // Isolate the counter's register allocation from the transpose's many vector constants.
    #[allow(dead_code)]
    #[inline(never)]
    unsafe fn accumulate(planes: *const __m512i, terms: &[u16], acc: *mut __m512i) {
        let planes = planes as *const u64;
        let mut b0 = _mm512_load_si512(acc);
        let mut b1 = _mm512_load_si512(acc.add(1));
        let mut b2 = _mm512_load_si512(acc.add(2));
        let mut b3 = _mm512_load_si512(acc.add(3));
        let mut b4 = _mm512_load_si512(acc.add(4));
        let mut b5 = _mm512_load_si512(acc.add(5));
        let mut b6 = _mm512_load_si512(acc.add(6));
        let mut b7 = _mm512_load_si512(acc.add(7));
        let mut b8 = _mm512_load_si512(acc.add(8));
        let mut b9 = _mm512_load_si512(acc.add(9));
        let mut b10 = _mm512_load_si512(acc.add(10));
        let mut b11 = _mm512_load_si512(acc.add(11));
        let mut b12 = _mm512_load_si512(acc.add(12));
        let mut b13 = _mm512_load_si512(acc.add(13));
        let mut b14 = _mm512_load_si512(acc.add(14));
        for input in terms.chunks_exact(64) {
            let t = input.as_ptr();
            macro_rules! two {
                ($off:expr) => {{
                    let a = _mm512_load_si512(planes.add(*t.add($off) as usize) as *const __m512i);
                    let b = _mm512_load_si512(planes.add(*t.add($off + 1) as usize) as *const __m512i);
                    csa(&mut b0, a, b)
                }};
            }
            macro_rules! four {
                ($off:expr) => {{ let a = two!($off); let b = two!($off + 2); csa(&mut b1, a, b) }};
            }
            macro_rules! eight {
                ($off:expr) => {{ let a = four!($off); let b = four!($off + 4); csa(&mut b2, a, b) }};
            }
            macro_rules! sixteen {
                ($off:expr) => {{ let a = eight!($off); let b = eight!($off + 8); csa(&mut b3, a, b) }};
            }
            macro_rules! thirty_two {
                ($off:expr) => {{ let a = sixteen!($off); let b = sixteen!($off + 16); csa(&mut b4, a, b) }};
            }
            let a = thirty_two!(0);
            let b = thirty_two!(32);
            let mut carry = csa(&mut b5, a, b);
            macro_rules! ripple {
                ($bit:ident) => {{
                    let old = $bit;
                    $bit = _mm512_xor_si512(old, carry);
                    carry = _mm512_and_si512(old, carry);
                }};
            }
            ripple!(b6); ripple!(b7); ripple!(b8); ripple!(b9);
            ripple!(b10); ripple!(b11); ripple!(b12); ripple!(b13);
            b14 = _mm512_xor_si512(b14, carry);
        }
        _mm512_store_si512(acc, b0);
        _mm512_store_si512(acc.add(1), b1);
        _mm512_store_si512(acc.add(2), b2);
        _mm512_store_si512(acc.add(3), b3);
        _mm512_store_si512(acc.add(4), b4);
        _mm512_store_si512(acc.add(5), b5);
        _mm512_store_si512(acc.add(6), b6);
        _mm512_store_si512(acc.add(7), b7);
        _mm512_store_si512(acc.add(8), b8);
        _mm512_store_si512(acc.add(9), b9);
        _mm512_store_si512(acc.add(10), b10);
        _mm512_store_si512(acc.add(11), b11);
        _mm512_store_si512(acc.add(12), b12);
        _mm512_store_si512(acc.add(13), b13);
        _mm512_store_si512(acc.add(14), b14);
    }

    /// Table lines a team member requests while it accumulates: the lines `at .. end` of a
    /// column it slices later, `per` of them per 32-entry chunk of the accumulation.
    struct Stream {
        at: *const i8,
        end: *const i8,
        /// Lines requested per chunk, at most [`STREAM_MAX`]: the member sets it before every
        /// slot pair so that the requests keep pace with its chunks (see [`run_team`]).
        per: usize,
    }

    impl Stream {
        const fn none() -> Stream {
            Stream { at: core::ptr::null(), end: core::ptr::null(), per: 0 }
        }
    }

    /// Most lines of the [`Stream`] requested per 32-entry chunk; a member's columns spread
    /// over its chunks come to two or three. They go to L2 and come from DRAM; each occupies a
    /// line fill buffer for the round trip, and the accumulation's own L2 reads need those too.
    /// A slot pair's share requested in one burst cost the accumulation 3.4 ms, and a steady 8
    /// per chunk 0.5 ms more than 4.
    const STREAM_MAX: usize = 16;

    /// General fallback for [`accumulate_pair`]: handles unaligned lengths (`len % 8 != 0`) or
    /// oversized schedules requiring mid-call weight-64 flushes (`div_ceil(pos, 64) + div_ceil(neg, 64) > 7`).
    /// Tail-called before any vector registers are loaded so the common path stays spill-free and compact.
    #[cold]
    #[inline(never)]
    #[target_feature(enable = "avx512f")]
    unsafe fn accumulate_pair_general<const FIRST: bool>(planes: *const __m512i, pos: &[u16], neg: &[u16], acc: *mut __m512i, stream: &mut Stream) {
        let planes = planes as *const u64;
        let (even, odd) = (acc, acc.add(BITS));
        let zero = _mm512_setzero_si512();
        let mut s0: [__m512i; 6] = if FIRST { [zero; 6] } else { core::array::from_fn(|b| _mm512_load_si512(even.add(b))) };
        let mut s1: [__m512i; 6] = if FIRST { [zero; 6] } else { core::array::from_fn(|b| _mm512_load_si512(odd.add(b))) };
        let (mut h0, mut h1) = ([zero; 3], [zero; 3]);
        let mut pending = 0usize;
        let mut flushed = false;
        macro_rules! flush {
            ($slot:ident, $h:ident) => {{
                let p = $slot.add(6);
                let m6 = _mm512_load_si512(p);
                _mm512_store_si512(p, _mm512_xor_si512(m6, $h[0]));
                let mut carry = _mm512_and_si512(m6, $h[0]);
                let p = $slot.add(7);
                let m7 = _mm512_load_si512(p);
                let x = _mm512_ternarylogic_epi64::<0x96>(m7, $h[1], carry);
                _mm512_store_si512(p, x);
                carry = _mm512_ternarylogic_epi64::<0xb2>($h[1], x, carry);
                let p = $slot.add(8);
                let m8 = _mm512_load_si512(p);
                let x = _mm512_ternarylogic_epi64::<0x96>(m8, $h[2], carry);
                _mm512_store_si512(p, x);
                carry = _mm512_ternarylogic_epi64::<0xb2>($h[2], x, carry);
                for b in 9..BITS - 1 {
                    if _mm512_test_epi64_mask(carry, carry) == 0 { break; }
                    let p = $slot.add(b);
                    let old = _mm512_load_si512(p);
                    _mm512_store_si512(p, _mm512_xor_si512(old, carry));
                    carry = _mm512_and_si512(old, carry);
                }
                if _mm512_test_epi64_mask(carry, carry) != 0 {
                    let p = $slot.add(BITS - 1);
                    _mm512_store_si512(p, _mm512_xor_si512(_mm512_load_si512(p), carry));
                }
            }};
        }
        let mut t: *const u16;
        macro_rules! two {
            ($off:expr, $leaf:ident) => {{
                if PF_AHEAD > 0 {
                    let fa = planes.add(*t.add($off + PF_AHEAD) as usize) as *const i8;
                    let fb = planes.add(*t.add($off + 1 + PF_AHEAD) as usize) as *const i8;
                    _mm_prefetch::<_MM_HINT_T0>(fa);
                    _mm_prefetch::<_MM_HINT_T0>(fa.add(64));
                    _mm_prefetch::<_MM_HINT_T0>(fb);
                    _mm_prefetch::<_MM_HINT_T0>(fb.add(64));
                }
                let pa = planes.add(*t.add($off) as usize);
                let pb = planes.add(*t.add($off + 1) as usize);
                let a0 = _mm512_load_si512(pa as *const __m512i);
                let b0 = _mm512_load_si512(pb as *const __m512i);
                let a1 = _mm512_load_si512(pa.add(8) as *const __m512i);
                let b1 = _mm512_load_si512(pb.add(8) as *const __m512i);
                ($leaf(&mut s0[0], a0, b0), $leaf(&mut s1[0], a1, b1))
            }};
        }
        macro_rules! level {
            ($bit:literal, $lower:ident, $off:expr, $leaf:ident) => {{
                let (x0, x1) = $lower!($off, $leaf);
                let (y0, y1) = $lower!($off + (1 << $bit), $leaf);
                (csa(&mut s0[$bit], x0, y0), csa(&mut s1[$bit], x1, y1))
            }};
        }
        macro_rules! four { ($off:expr, $leaf:ident) => { level!(1, two, $off, $leaf) }; }
        macro_rules! eight { ($off:expr, $leaf:ident) => { level!(2, four, $off, $leaf) }; }
        macro_rules! sixteen { ($off:expr, $leaf:ident) => { level!(3, eight, $off, $leaf) }; }
        macro_rules! thirty_two { ($off:expr, $leaf:ident) => { level!(4, sixteen, $off, $leaf) }; }
        macro_rules! add_carry64 {
            ($c0:expr, $c1:expr) => {{
                let (c0, c1) = ($c0, $c1);
                let u0 = _mm512_and_si512(h0[0], c0);
                let v0 = _mm512_and_si512(h0[1], u0);
                h0[0] = _mm512_xor_si512(h0[0], c0);
                h0[1] = _mm512_xor_si512(h0[1], u0);
                h0[2] = _mm512_xor_si512(h0[2], v0);
                let u1 = _mm512_and_si512(h1[0], c1);
                let v1 = _mm512_and_si512(h1[1], u1);
                h1[0] = _mm512_xor_si512(h1[0], c1);
                h1[1] = _mm512_xor_si512(h1[1], u1);
                h1[2] = _mm512_xor_si512(h1[2], v1);
            }};
        }
        macro_rules! step_pending {
            () => {{
                pending += 1;
                if pending == 7 {
                    if FIRST && !flushed {
                        for b in 0..3 {
                            _mm512_store_si512(even.add(6 + b), h0[b]);
                            _mm512_store_si512(odd.add(6 + b), h1[b]);
                        }
                        for b in 9..BITS {
                            _mm512_store_si512(even.add(b), zero);
                            _mm512_store_si512(odd.add(b), zero);
                        }
                        flushed = true;
                    } else {
                        flush!(even, h0);
                        flush!(odd, h1);
                    }
                    h0 = [zero; 3];
                    h1 = [zero; 3];
                    pending = 0;
                }
            }};
        }
        macro_rules! entries {
            ($terms:expr, $leaf:ident) => {{
                let terms: &[u16] = $terms;
                let (mut p32_0, mut p32_1, mut has32) = (zero, zero, false);
                for input in terms.chunks_exact(32) {
                    t = input.as_ptr();
                    if stream.at < stream.end {
                        let n = stream.per.min((stream.end as usize - stream.at as usize) / 64);
                        for k in 0..n {
                            _mm_prefetch::<_MM_HINT_T1>(stream.at.add(64 * k));
                        }
                        stream.at = stream.at.add(64 * n);
                    }
                    let (y0, y1) = thirty_two!(0, $leaf);
                    if !has32 {
                        p32_0 = y0;
                        p32_1 = y1;
                        has32 = true;
                    } else {
                        let (c0, c1) = (csa(&mut s0[5], p32_0, y0), csa(&mut s1[5], p32_1, y1));
                        has32 = false;
                        add_carry64!(c0, c1);
                        step_pending!();
                    }
                }
                let rest = terms.chunks_exact(32).remainder();
                debug_assert!(rest.len() % 2 == 0);
                if !rest.is_empty() || has32 {
                    t = rest.as_ptr();
                    let n = rest.len();
                    let (mut c0, mut c1, mut has) = (zero, zero, false);
                    macro_rules! merge {
                        ($bit:literal, $tree:ident, $adv:literal) => {{
                            if n & (1 << $bit) != 0 {
                                let (x0, x1) = $tree!(0, $leaf);
                                if $adv != 0 { t = t.add($adv); }
                                if has {
                                    c0 = csa(&mut s0[$bit], c0, x0);
                                    c1 = csa(&mut s1[$bit], c1, x1);
                                } else {
                                    let (u0, u1) = (_mm512_and_si512(s0[$bit], x0), _mm512_and_si512(s1[$bit], x1));
                                    s0[$bit] = _mm512_xor_si512(s0[$bit], x0);
                                    s1[$bit] = _mm512_xor_si512(s1[$bit], x1);
                                    (c0, c1, has) = (u0, u1, true);
                                }
                            } else if has {
                                let (u0, u1) = (_mm512_and_si512(s0[$bit], c0), _mm512_and_si512(s1[$bit], c1));
                                s0[$bit] = _mm512_xor_si512(s0[$bit], c0);
                                s1[$bit] = _mm512_xor_si512(s1[$bit], c1);
                                (c0, c1) = (u0, u1);
                            }
                        }};
                    }
                    merge!(1, two, 2);
                    merge!(2, four, 4);
                    merge!(3, eight, 8);
                    merge!(4, sixteen, 0);
                    if has32 {
                        if has {
                            c0 = csa(&mut s0[5], c0, p32_0);
                            c1 = csa(&mut s1[5], c1, p32_1);
                        } else {
                            let (u0, u1) = (_mm512_and_si512(s0[5], p32_0), _mm512_and_si512(s1[5], p32_1));
                            s0[5] = _mm512_xor_si512(s0[5], p32_0);
                            s1[5] = _mm512_xor_si512(s1[5], p32_1);
                            (c0, c1) = (u0, u1);
                        }
                    } else if has {
                        let (u0, u1) = (_mm512_and_si512(s0[5], c0), _mm512_and_si512(s1[5], c1));
                        s0[5] = _mm512_xor_si512(s0[5], c0);
                        s1[5] = _mm512_xor_si512(s1[5], c1);
                        (c0, c1) = (u0, u1);
                    }
                    add_carry64!(c0, c1);
                    step_pending!();
                }
            }};
        }
        entries!(pos, csa);
        entries!(neg, csa_neg);
        if FIRST && !flushed {
            for b in 0..3 {
                _mm512_store_si512(even.add(6 + b), h0[b]);
                _mm512_store_si512(odd.add(6 + b), h1[b]);
            }
            for b in 9..BITS {
                _mm512_store_si512(even.add(b), zero);
                _mm512_store_si512(odd.add(b), zero);
            }
        } else if pending != 0 {
            flush!(even, h0);
            flush!(odd, h1);
        }
        for b in 0..6 {
            _mm512_store_si512(even.add(b), s0[b]);
            _mm512_store_si512(odd.add(b), s1[b]);
        }
    }

    /// Two consecutive slots at once: every scheduled offset is the plane of the even slot, and
    /// the odd slot's plane is the next one, so one scalar offset serves two vector loads. Each
    /// slot keeps the six low counter bits of a 64-input tree in registers, plus a three-bit
    /// counter of the trees' weight-64 carries (`0..=7`); for every `PAD_TO = 8` group where
    /// `div_ceil(pos, 64) + div_ceil(neg, 64) <= 7` (all normal `COL_GROUP = 16` groups), no
    /// mid-call flush or sub-8 remainder tree is ever needed, keeping the entire kernel compact and
    /// spill-free in the DSB while requesting `stream` lines via a 4-instruction prefetch loop.
    #[inline(always)]
    unsafe fn accumulate_pair_inner<const FIRST: bool>(
        planes: *const __m512i,
        pos: &[u16],
        neg: &[u16],
        acc: *mut __m512i,
        stream: &mut Stream,
    ) {
        if ((pos.len() | neg.len()) & 7) != 0 || pos.len().div_ceil(64) + neg.len().div_ceil(64) > 7 {
            return accumulate_pair_general::<FIRST>(planes, pos, neg, acc, stream);
        }
        let planes = planes as *const u64;
        let (even, odd) = (acc, acc.add(BITS));
        let zero = _mm512_setzero_si512();
        let mut s0: [__m512i; 6] = if FIRST { [zero; 6] } else { core::array::from_fn(|b| _mm512_load_si512(even.add(b))) };
        let mut s1: [__m512i; 6] = if FIRST { [zero; 6] } else { core::array::from_fn(|b| _mm512_load_si512(odd.add(b))) };
        let (mut h0, mut h1) = ([zero; 3], [zero; 3]);
        let mut t: *const u16;
        macro_rules! two {
            ($off:expr, $leaf:ident) => {{
                if PF_AHEAD > 0 {
                    let fa = planes.add(*t.add($off + PF_AHEAD) as usize) as *const i8;
                    let fb = planes.add(*t.add($off + 1 + PF_AHEAD) as usize) as *const i8;
                    _mm_prefetch::<_MM_HINT_T0>(fa);
                    _mm_prefetch::<_MM_HINT_T0>(fa.add(64));
                    _mm_prefetch::<_MM_HINT_T0>(fb);
                    _mm_prefetch::<_MM_HINT_T0>(fb.add(64));
                }
                let pa = planes.add(*t.add($off) as usize);
                let pb = planes.add(*t.add($off + 1) as usize);
                let a0 = _mm512_load_si512(pa as *const __m512i);
                let b0 = _mm512_load_si512(pb as *const __m512i);
                let a1 = _mm512_load_si512(pa.add(8) as *const __m512i);
                let b1 = _mm512_load_si512(pb.add(8) as *const __m512i);
                ($leaf(&mut s0[0], a0, b0), $leaf(&mut s1[0], a1, b1))
            }};
        }
        macro_rules! level {
            ($bit:literal, $lower:ident, $off:expr, $leaf:ident) => {{
                let (x0, x1) = $lower!($off, $leaf);
                let (y0, y1) = $lower!($off + (1 << $bit), $leaf);
                (csa(&mut s0[$bit], x0, y0), csa(&mut s1[$bit], x1, y1))
            }};
        }
        macro_rules! four { ($off:expr, $leaf:ident) => { level!(1, two, $off, $leaf) }; }
        macro_rules! eight { ($off:expr, $leaf:ident) => { level!(2, four, $off, $leaf) }; }
        macro_rules! sixteen { ($off:expr, $leaf:ident) => { level!(3, eight, $off, $leaf) }; }
        macro_rules! thirty_two { ($off:expr, $leaf:ident) => { level!(4, sixteen, $off, $leaf) }; }
        macro_rules! add_carry64 {
            ($c0:expr, $c1:expr) => {{
                let (c0, c1) = ($c0, $c1);
                let u0 = _mm512_and_si512(h0[0], c0);
                let v0 = _mm512_and_si512(h0[1], u0);
                h0[0] = _mm512_xor_si512(h0[0], c0);
                h0[1] = _mm512_xor_si512(h0[1], u0);
                h0[2] = _mm512_xor_si512(h0[2], v0);
                let u1 = _mm512_and_si512(h1[0], c1);
                let v1 = _mm512_and_si512(h1[1], u1);
                h1[0] = _mm512_xor_si512(h1[0], c1);
                h1[1] = _mm512_xor_si512(h1[1], u1);
                h1[2] = _mm512_xor_si512(h1[2], v1);
            }};
        }
        macro_rules! entries {
            ($terms:expr, $leaf:ident) => {{
                let terms: &[u16] = $terms;
                let (mut p32_0, mut p32_1, mut has32) = (zero, zero, false);
                for input in terms.chunks_exact(32) {
                    t = input.as_ptr();
                    if stream.at < stream.end {
                        let n = stream.per.min((stream.end as usize - stream.at as usize) / 64);
                        if n != 0 {
                            let mut p = stream.at;
                            core::arch::asm!(
                                "2:",
                                "prefetcht1 [{p}]",
                                "add {p}, 64",
                                "dec {rem}",
                                "jnz 2b",
                                p = inout(reg) p,
                                rem = inout(reg) n => _,
                                options(nostack, readonly),
                            );
                            stream.at = p;
                        }
                    }
                    let (y0, y1) = thirty_two!(0, $leaf);
                    if !has32 {
                        p32_0 = y0;
                        p32_1 = y1;
                        has32 = true;
                    } else {
                        let (c0, c1) = (csa(&mut s0[5], p32_0, y0), csa(&mut s1[5], p32_1, y1));
                        p32_0 = zero;
                        p32_1 = zero;
                        has32 = false;
                        add_carry64!(c0, c1);
                    }
                }
                let rest = terms.chunks_exact(32).remainder();
                if !rest.is_empty() || has32 {
                    t = rest.as_ptr();
                    let n = rest.len();
                    let (mut c0, mut c1) = (zero, zero);
                    if n & 8 != 0 {
                        let (x0, x1) = eight!(0, $leaf);
                        t = t.add(8);
                        c0 = _mm512_and_si512(s0[3], x0);
                        s0[3] = _mm512_xor_si512(s0[3], x0);
                        c1 = _mm512_and_si512(s1[3], x1);
                        s1[3] = _mm512_xor_si512(s1[3], x1);
                    }
                    let (mut x0, mut x1) = (zero, zero);
                    if n & 16 != 0 {
                        (x0, x1) = sixteen!(0, $leaf);
                    }
                    // `csa(s, 0, x)` and `csa(s, c, 0)` reduce identically to half-adders, and
                    // `p32 == 0` whenever `!has32`, so bits 4 and 5 merge without `has`/`has32`
                    // branches or jump-threaded tail copies.
                    c0 = csa(&mut s0[4], c0, x0);
                    c1 = csa(&mut s1[4], c1, x1);
                    c0 = csa(&mut s0[5], c0, p32_0);
                    c1 = csa(&mut s1[5], c1, p32_1);
                    add_carry64!(c0, c1);
                }
            }};
        }
        entries!(pos, csa);
        entries!(neg, csa_neg);
        if FIRST {
            for b in 0..3 {
                _mm512_store_si512(even.add(6 + b), h0[b]);
                _mm512_store_si512(odd.add(6 + b), h1[b]);
            }
            for b in 9..BITS {
                _mm512_store_si512(even.add(b), zero);
                _mm512_store_si512(odd.add(b), zero);
            }
        } else if !pos.is_empty() || !neg.is_empty() {
            // Interleave even and odd slot carry-flushes for ILP. Across 512 lanes, carry into
            // bits 9 and 10 is nearly certain after the first group, so bits 6..=10 run
            // branchlessly and bits 11..BITS use a single compact shared-mask ripple loop.
            let m6_0 = _mm512_load_si512(even.add(6));
            let m6_1 = _mm512_load_si512(odd.add(6));
            _mm512_store_si512(even.add(6), _mm512_xor_si512(m6_0, h0[0]));
            _mm512_store_si512(odd.add(6), _mm512_xor_si512(m6_1, h1[0]));
            let mut c0 = _mm512_and_si512(m6_0, h0[0]);
            let mut c1 = _mm512_and_si512(m6_1, h1[0]);

            let m7_0 = _mm512_load_si512(even.add(7));
            let m7_1 = _mm512_load_si512(odd.add(7));
            let x7_0 = _mm512_ternarylogic_epi64::<0x96>(m7_0, h0[1], c0);
            let x7_1 = _mm512_ternarylogic_epi64::<0x96>(m7_1, h1[1], c1);
            _mm512_store_si512(even.add(7), x7_0);
            _mm512_store_si512(odd.add(7), x7_1);
            c0 = _mm512_ternarylogic_epi64::<0xb2>(h0[1], x7_0, c0);
            c1 = _mm512_ternarylogic_epi64::<0xb2>(h1[1], x7_1, c1);

            let m8_0 = _mm512_load_si512(even.add(8));
            let m8_1 = _mm512_load_si512(odd.add(8));
            let x8_0 = _mm512_ternarylogic_epi64::<0x96>(m8_0, h0[2], c0);
            let x8_1 = _mm512_ternarylogic_epi64::<0x96>(m8_1, h1[2], c1);
            _mm512_store_si512(even.add(8), x8_0);
            _mm512_store_si512(odd.add(8), x8_1);
            c0 = _mm512_ternarylogic_epi64::<0xb2>(h0[2], x8_0, c0);
            c1 = _mm512_ternarylogic_epi64::<0xb2>(h1[2], x8_1, c1);

            for b in 9..=10 {
                let e_old = _mm512_load_si512(even.add(b));
                let o_old = _mm512_load_si512(odd.add(b));
                _mm512_store_si512(even.add(b), _mm512_xor_si512(e_old, c0));
                _mm512_store_si512(odd.add(b), _mm512_xor_si512(o_old, c1));
                c0 = _mm512_and_si512(e_old, c0);
                c1 = _mm512_and_si512(o_old, c1);
            }
            let any = _mm512_or_si512(c0, c1);
            if _mm512_test_epi64_mask(any, any) != 0 {
                let mut b = 11usize;
                let mut end = BITS;
                core::arch::asm!("/* {0} */", inout(reg) end, options(pure, nomem, nostack, preserves_flags));
                loop {
                    let e_old = _mm512_load_si512(even.add(b));
                    let o_old = _mm512_load_si512(odd.add(b));
                    _mm512_store_si512(even.add(b), _mm512_xor_si512(e_old, c0));
                    _mm512_store_si512(odd.add(b), _mm512_xor_si512(o_old, c1));
                    b += 1;
                    if b == end {
                        break;
                    }
                    c0 = _mm512_and_si512(e_old, c0);
                    c1 = _mm512_and_si512(o_old, c1);
                    let any = _mm512_or_si512(c0, c1);
                    if _mm512_test_epi64_mask(any, any) == 0 {
                        break;
                    }
                }
            }
        }
        for b in 0..6 {
            _mm512_store_si512(even.add(b), s0[b]);
            _mm512_store_si512(odd.add(b), s1[b]);
        }
    }

    /// Out-of-line entry for fallback paths. The fixed-shape paired team loop inlines the same
    /// body once around all of its slot pairs, avoiding a call prologue/epilogue for every pair.
    #[target_feature(enable = "avx512f")]
    #[inline(never)]
    unsafe fn accumulate_pair<const FIRST: bool>(
        planes: *const __m512i,
        pos: &[u16],
        neg: &[u16],
        acc: *mut __m512i,
        stream: &mut Stream,
    ) {
        accumulate_pair_inner::<FIRST>(planes, pos, neg, acc, stream)
    }

    /// Inverse bit transpose to 512 ordinary 16-bit lane counts.
    /// `out` addresses 512 writable `i16` values; they need not be initialized.
    #[inline(always)]
    unsafe fn unslice(acc: *const __m512i, out: *mut i16) {
        let zero = _mm512_setzero_si512();
        let lo = transpose8x8_q(core::array::from_fn(|b| _mm512_load_si512(acc.add(b))));
        let hi = transpose8x8_q(core::array::from_fn(|b| {
            if b == 7 { zero } else { _mm512_load_si512(acc.add(8 + b)) }
        }));
        let perm = _mm512_load_si512(BACK.0.as_ptr() as *const __m512i);
        let ident = _mm512_set1_epi64(bitmat::GF_IDENT);
        for t in 0..8 {
            let l = _mm512_gf2p8affine_epi64_epi8::<0>(ident, _mm512_permutexvar_epi8(perm, lo[t]));
            let h = _mm512_gf2p8affine_epi64_epi8::<0>(ident, _mm512_permutexvar_epi8(perm, hi[t]));
            let dst = out.add(64 * t) as *mut __m512i;
            _mm512_storeu_si512(dst, _mm512_unpacklo_epi8(l, h));
            _mm512_storeu_si512(dst.add(1), _mm512_unpackhi_epi8(l, h));
        }
    }

    /// Coefficient slots of `R_162`: slot `s` of the output takes counter `s` minus counter
    /// `162 + s` below 81 and counter `s` plus counter `s + 81` from 81 on.
    const OUT_SLOTS: usize = 162;

    /// `vpermt2w` indices interleaving a 64-lane group's four components: `[word_of]` puts
    /// component `k` of element `16 g + (r ^ 7)` on lane `64 g + 16 k + r`, so half `h` of the
    /// result holds, in qword `j`, the four components of element `16 g + 8 h + 7 - j`.
    static INTERLEAVE: Aligned<[[u16; 32]; 2]> = Aligned({
        let mut a = [[0u16; 32]; 2];
        let mut h = 0;
        while h < 2 {
            let mut p = 0;
            while p < 32 {
                a[h][p] = (16 * (p % 4) + 8 * h + p / 4) as u16;
                p += 1;
            }
            h += 1;
        }
        a
    });

    /// A block's 243 counters, reduced modulo `Y^162 - Y^81 + 1` and with the bias removed, as
    /// its 128 ring elements at `output` (uninitialised memory, every field written).
    ///
    /// Per output slot and 64-lane group the four components interleave into one qword per
    /// element, and eight consecutive slots transpose into one 64-byte store per element. Each
    /// counter minus its bias is exact in an i16 lane (both are at most 32767); the combination
    /// is formed both wrapping and saturating, and any difference is the overflow the scalar
    /// reference reports.
    ///
    /// # Safety
    /// `acc` holds the 243 slots' counters; `output` addresses 128 writable elements.
    #[cfg(test)]
    #[inline(never)]
    unsafe fn write_block(
        acc: *const __m512i,
        counts: &mut [[i16; LANES]],
        bias: &[i32; SLOTS],
        output: *mut RingElement,
    ) {
        debug_assert!(counts.len() >= SLOTS);
        for s in 0..SLOTS {
            unslice(acc.add(s * BITS), counts[s].as_mut_ptr());
        }
        write_counts(counts, None, bias, output);
    }

    /// The output stage of [`write_block`] from counts already unsliced (and optionally summed
    /// with `other` from the other part of the column groups).
    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
    unsafe fn write_counts(
        counts: &[[i16; LANES]],
        other: Option<&[[i16; LANES]]>,
        bias: &[i32; SLOTS],
        output: *mut RingElement,
    ) {
        debug_assert!(counts.len() >= SLOTS && other.map_or(true, |o| o.len() >= SLOTS));
        for e in 0..LANES / 4 {
            core::ptr::addr_of_mut!((*output.add(e)).representation).write(Representation::Coefficients);
        }
        let idx0 = _mm512_load_si512(INTERLEAVE.0[0].as_ptr() as *const __m512i);
        let idx1 = _mm512_load_si512(INTERLEAVE.0[1].as_ptr() as *const __m512i);
        let counts_ptr = counts.as_ptr();
        let other_ptr = other.map_or(core::ptr::null(), |o| o.as_ptr());
        let mut overflow = 0u32;
        for s0 in (0..OUT_SLOTS).step_by(8) {
            let n = (OUT_SLOTS - s0).min(8);
            let mask = ((1u32 << n) - 1) as __mmask8;
            for g in 0..LANES / 64 {
                macro_rules! row {
                    ($ds:literal) => {{
                        let s = (s0 + $ds).min(OUT_SLOTS - 1);
                        let below = s < 81;
                        let t = if below { 162 + s } else { s + 81 };
                        let bs = _mm512_set1_epi16(*bias.get_unchecked(s) as i16);
                        let bt = _mm512_set1_epi16(*bias.get_unchecked(t) as i16);
                        let cs_base = (*counts_ptr.add(s)).as_ptr().add(64 * g);
                        let ct_base = (*counts_ptr.add(t)).as_ptr().add(64 * g);
                        let mut cs0 = _mm512_loadu_si512(cs_base as *const __m512i);
                        let mut ct0 = _mm512_loadu_si512(ct_base as *const __m512i);
                        let mut cs1 = _mm512_loadu_si512(cs_base.add(32) as *const __m512i);
                        let mut ct1 = _mm512_loadu_si512(ct_base.add(32) as *const __m512i);
                        if !other_ptr.is_null() {
                            let os_base = (*other_ptr.add(s)).as_ptr().add(64 * g);
                            let ot_base = (*other_ptr.add(t)).as_ptr().add(64 * g);
                            cs0 = _mm512_add_epi16(cs0, _mm512_loadu_si512(os_base as *const __m512i));
                            ct0 = _mm512_add_epi16(ct0, _mm512_loadu_si512(ot_base as *const __m512i));
                            cs1 = _mm512_add_epi16(cs1, _mm512_loadu_si512(os_base.add(32) as *const __m512i));
                            ct1 = _mm512_add_epi16(ct1, _mm512_loadu_si512(ot_base.add(32) as *const __m512i));
                        }
                        let x0 = _mm512_sub_epi16(cs0, bs);
                        let y0 = if below { _mm512_sub_epi16(bt, ct0) } else { _mm512_sub_epi16(ct0, bt) };
                        let v0 = _mm512_add_epi16(x0, y0);
                        overflow |= _mm512_cmpneq_epi16_mask(v0, _mm512_adds_epi16(x0, y0));

                        let x1 = _mm512_sub_epi16(cs1, bs);
                        let y1 = if below { _mm512_sub_epi16(bt, ct1) } else { _mm512_sub_epi16(ct1, bt) };
                        let v1 = _mm512_add_epi16(x1, y1);
                        overflow |= _mm512_cmpneq_epi16_mask(v1, _mm512_adds_epi16(x1, y1));

                        (
                            _mm512_permutex2var_epi16(v0, idx0, v1),
                            _mm512_permutex2var_epi16(v0, idx1, v1),
                        )
                    }};
                }
                let (r0_0, r1_0) = row!(0);
                let (r0_1, r1_1) = row!(1);
                let (r0_2, r1_2) = row!(2);
                let (r0_3, r1_3) = row!(3);
                let (r0_4, r1_4) = row!(4);
                let (r0_5, r1_5) = row!(5);
                let (r0_6, r1_6) = row!(6);
                let (r0_7, r1_7) = row!(7);
                for (h, rows) in [
                    [r0_0, r0_1, r0_2, r0_3, r0_4, r0_5, r0_6, r0_7],
                    [r1_0, r1_1, r1_2, r1_3, r1_4, r1_5, r1_6, r1_7],
                ]
                .into_iter()
                .enumerate()
                {
                    let t = transpose8x8_q(rows);
                    for j in 0..8 {
                        let e = 16 * g + 8 * h + 7 - j;
                        let dst = (core::ptr::addr_of_mut!((*output.add(e)).v) as *mut i16).add(4 * s0);
                        if n == 8 {
                            _mm512_storeu_si512(dst as *mut __m512i, t[j]);
                        } else {
                            _mm512_mask_storeu_epi64(dst as *mut i64, mask, t[j]);
                        }
                    }
                }
            }
        }
        assert!(overflow == 0, "integer fold overflow");
    }

    // Direct full-accumulator output from PR162; valid only for the one-part path.
    #[inline(never)]
    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
    unsafe fn write_acc<const WIRE: bool>(
        acc: *const __m512i,
        bias: &[i32; SLOTS],
        output: usize,
        slots: core::ops::Range<usize>,
    ) {
        if !WIRE && slots.start == 0 {
            let output = output as *mut RingElement;
            for e in 0..LANES / 4 {
                core::ptr::addr_of_mut!((*output.add(e)).representation).write(Representation::Coefficients);
            }
        }
        let zero = _mm512_setzero_si512();
        let perm = _mm512_load_si512(BACK.0.as_ptr() as *const __m512i);
        let ident = _mm512_set1_epi64(bitmat::GF_IDENT);
        let idx0 = _mm512_load_si512(INTERLEAVE.0[0].as_ptr() as *const __m512i);
        let idx1 = _mm512_load_si512(INTERLEAVE.0[1].as_ptr() as *const __m512i);
        #[cfg(test)]
        let mut overflow = 0u32;
        // Allocate the 8-slot transpose buffers once as `MaybeUninit`, eliminating four
        // `memset(4096)` + `vzeroupper` calls per `s0` step and fusing `s`/`t` bias subtraction
        // into the `ds` loop so stack traffic drops 4x (8 KiB `r0/r1` vs 16 KiB `s/t`).
        let mut r0_all = core::mem::MaybeUninit::<[__m512i; 8 * (LANES / 64)]>::uninit();
        let mut r1_all = core::mem::MaybeUninit::<[__m512i; 8 * (LANES / 64)]>::uninit();
        let mut x0_buf = core::mem::MaybeUninit::<[__m512i; LANES / 64]>::uninit();
        let mut x1_buf = core::mem::MaybeUninit::<[__m512i; LANES / 64]>::uninit();
        let r0_ptr = r0_all.as_mut_ptr() as *mut __m512i;
        let r1_ptr = r1_all.as_mut_ptr() as *mut __m512i;
        let x0_ptr = x0_buf.as_mut_ptr() as *mut __m512i;
        let x1_ptr = x1_buf.as_mut_ptr() as *mut __m512i;
        // `slots` starts at a multiple of 8: each step writes slots s0 .. s0 + 8 of every element.
        for s0 in slots.step_by(8) {
            let n = (OUT_SLOTS - s0).min(8);
            let mask = ((1u32 << n) - 1) as __mmask8;
            for ds in 0..8 {
                let s = (s0 + ds).min(OUT_SLOTS - 1);
                let below = s < 81;
                let t = if below { 162 + s } else { s + 81 };
                let as_ptr = acc.add(s * BITS);
                let at_ptr = acc.add(t * BITS);
                let bs = _mm512_set1_epi16(*bias.get_unchecked(s) as i16);
                let bt = _mm512_set1_epi16(*bias.get_unchecked(t) as i16);

                let s_lo = transpose8x8_q(core::array::from_fn(|b| _mm512_load_si512(as_ptr.add(b))));
                let s_hi = transpose8x8_q(core::array::from_fn(|b| {
                    if b == 7 { zero } else { _mm512_load_si512(as_ptr.add(8 + b)) }
                }));
                for g in 0..LANES / 64 {
                    let sl = _mm512_gf2p8affine_epi64_epi8::<0>(ident, _mm512_permutexvar_epi8(perm, s_lo[g]));
                    let sh = _mm512_gf2p8affine_epi64_epi8::<0>(ident, _mm512_permutexvar_epi8(perm, s_hi[g]));
                    x0_ptr.add(g).write(_mm512_sub_epi16(_mm512_unpacklo_epi8(sl, sh), bs));
                    x1_ptr.add(g).write(_mm512_sub_epi16(_mm512_unpackhi_epi8(sl, sh), bs));
                }

                let t_lo = transpose8x8_q(core::array::from_fn(|b| _mm512_load_si512(at_ptr.add(b))));
                let t_hi = transpose8x8_q(core::array::from_fn(|b| {
                    if b == 7 { zero } else { _mm512_load_si512(at_ptr.add(8 + b)) }
                }));
                for g in 0..LANES / 64 {
                    let tl = _mm512_gf2p8affine_epi64_epi8::<0>(ident, _mm512_permutexvar_epi8(perm, t_lo[g]));
                    let th = _mm512_gf2p8affine_epi64_epi8::<0>(ident, _mm512_permutexvar_epi8(perm, t_hi[g]));
                    let ct0 = _mm512_unpacklo_epi8(tl, th);
                    let ct1 = _mm512_unpackhi_epi8(tl, th);
                    let y0 = if below { _mm512_sub_epi16(bt, ct0) } else { _mm512_sub_epi16(ct0, bt) };
                    let y1 = if below { _mm512_sub_epi16(bt, ct1) } else { _mm512_sub_epi16(ct1, bt) };
                    let xv0 = x0_ptr.add(g).read();
                    let xv1 = x1_ptr.add(g).read();
                    let v0 = _mm512_add_epi16(xv0, y0);
                    #[cfg(test)]
                    {
                        overflow |= _mm512_cmpneq_epi16_mask(v0, _mm512_adds_epi16(xv0, y0));
                    }
                    let v1 = _mm512_add_epi16(xv1, y1);
                    #[cfg(test)]
                    {
                        overflow |= _mm512_cmpneq_epi16_mask(v1, _mm512_adds_epi16(xv1, y1));
                    }
                    r0_ptr.add(8 * g + ds).write(_mm512_permutex2var_epi16(v0, idx0, v1));
                    r1_ptr.add(8 * g + ds).write(_mm512_permutex2var_epi16(v0, idx1, v1));
                }
            }
            for g in 0..LANES / 64 {
                let r0_buf: [__m512i; 8] = core::array::from_fn(|ds| r0_ptr.add(8 * g + ds).read());
                let r1_buf: [__m512i; 8] = core::array::from_fn(|ds| r1_ptr.add(8 * g + ds).read());
                for (h, rows) in [r0_buf, r1_buf].into_iter().enumerate() {
                    let t = transpose8x8_q(rows);
                    for j in 0..8 {
                        let e = 16 * g + 8 * h + 7 - j;
                        if WIRE {
                            let dst = (output as *mut i32).add(crate::params::N * e + 4 * s0);
                            let valid = 4 * n;
                            let lo = _mm512_cvtepi16_epi32(_mm512_castsi512_si256(t[j]));
                            let ml = ((1u32 << valid.min(16)) - 1) as __mmask16;
                            _mm512_mask_storeu_epi32(dst, ml, lo);
                            // The last slot group contains only eight coefficients. Do not
                            // form a pointer beyond the allocation even for a zero-mask store.
                            if valid > 16 {
                                let hi = _mm512_cvtepi16_epi32(_mm512_extracti64x4_epi64::<1>(t[j]));
                                let mh = ((1u32 << (valid - 16)) - 1) as __mmask16;
                                _mm512_mask_storeu_epi32(dst.add(16), mh, hi);
                            }
                        } else {
                            let output = output as *mut RingElement;
                            let dst = (core::ptr::addr_of_mut!((*output.add(e)).v) as *mut i16).add(4 * s0);
                            if n == 8 {
                                _mm512_storeu_si512(dst as *mut __m512i, t[j]);
                            } else {
                                _mm512_mask_storeu_epi64(dst as *mut i64, mask, t[j]);
                            }
                        }
                    }
                }
            }
        }
        #[cfg(test)]
        assert!(overflow == 0, "integer fold overflow");
    }

    /// Allocate capacity for `SLOTS` counts; `unslice` initializes every lane before `set_len`.
    #[inline]
    fn uninit_counts() -> Vec<[i16; LANES]> {
        Vec::with_capacity(SLOTS)
    }

    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
    unsafe fn run_worker<const GROUP: usize, const FUSED: bool, const WIRE: bool>(
        worker: usize,
        words: &[B128],
        column_words: usize,
        groups: &[Group],
        bias: &[i32; SLOTS],
        cuts: &[usize],
        parts: usize,
        tasks: usize,
        pending: &[std::sync::Mutex<Option<Vec<[i16; LANES]>>>],
        free: &std::sync::Mutex<Vec<Vec<[i16; LANES]>>>,
        next: &std::sync::atomic::AtomicUsize,
        out_addr: usize,
        #[cfg(test)] profile: bool,
    ) -> u32 {
        assert!(!WIRE || FUSED, "wire output requires a whole block");
        let mut ran = 0u32;
        #[cfg(test)]
        let mut times = [std::time::Duration::ZERO; 3];
        #[cfg(not(test))]
        let _ = worker;
        let zero = _mm512_setzero_si512();
        // Zero everywhere the columns do not write: the guards and the padding pair.
        let mut planes: Vec<__m512i> = Vec::with_capacity(GUARD + GROUP * STRIDE);
        planes.as_mut_ptr().write(zero);
        planes.as_mut_ptr().add(1).write(zero);
        for j in 0..GROUP {
            planes.as_mut_ptr().add(GUARD + j * STRIDE + 128).write(zero);
        }
        let mut acc: Vec<__m512i> = Vec::with_capacity(2 * PAIRS * BITS);
        let mut counts = if FUSED { Vec::new() } else { uninit_counts() };
        loop {
            let task = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if task >= tasks {
                break;
            }
            ran += 1;
            let (block, part) = (tasks / parts - 1 - task / parts, task % parts);
            for p in 0..2 * PAIRS * BITS {
                _mm512_store_si512(acc.as_mut_ptr().add(p), zero);
            }
            let range = cuts[part]..cuts[part + 1];
            for gi in range.clone() {
                let group = &groups[gi];
                #[cfg(test)]
                let start = profile.then(std::time::Instant::now);
                for j in 0..group.columns {
                    let src = words.as_ptr().add((group.first + j) * column_words + block * LANES);
                    // What the next call slices: this group's next column, else the next
                    // group's first, else this block's start (harmless).
                    let next_src = if j + 1 < group.columns {
                        src.add(column_words)
                    } else if gi + 1 < range.end {
                        words.as_ptr().add(groups[gi + 1].first * column_words + block * LANES)
                    } else {
                        src
                    };
                    slice::<true>(src, planes.as_mut_ptr().add(GUARD + j * STRIDE), next_src);
                }
                #[cfg(test)]
                if let Some(start) = start { times[0] += start.elapsed(); }
                #[cfg(test)]
                let start = profile.then(std::time::Instant::now);
                for q in 0..PAIRS {
                    let off0 = group.offsets[q] as usize;
                    let mid0 = group.mid[q] as usize;
                    let off1 = group.offsets[q + 1] as usize;
                    accumulate_pair::<false>(
                        planes.as_ptr(),
                        &group.terms[off0..mid0],
                        &group.terms[mid0..off1],
                        acc.as_mut_ptr().add(2 * q * BITS),
                        &mut Stream::none(),
                    );
                }
                #[cfg(test)]
                if let Some(start) = start { times[1] += start.elapsed(); }
            }
            #[cfg(test)]
            let start = profile.then(std::time::Instant::now);
            if FUSED {
                let element = block * (LANES / 4);
                let output = if WIRE {
                    out_addr + element * crate::params::N * core::mem::size_of::<i32>()
                } else {
                    out_addr + element * core::mem::size_of::<RingElement>()
                };
                write_acc::<WIRE>(acc.as_ptr(), bias, output, 0..OUT_SLOTS);
                #[cfg(test)]
                if let Some(start) = start { times[2] += start.elapsed(); }
                continue;
            }
            for s in 0..SLOTS {
                unslice(acc.as_ptr().add(s * BITS), counts.as_mut_ptr().add(s).cast());
            }
            counts.set_len(SLOTS);
            let output = (out_addr as *mut RingElement).add(block * (LANES / 4));
            if parts == 1 {
                write_counts(&counts, None, bias, output);
                #[cfg(test)]
                if let Some(start) = start { times[2] += start.elapsed(); }
                continue;
            }
            let first = {
                let mut slot = pending[block].lock().unwrap();
                match slot.take() {
                    None => {
                        let next_buf = free.lock().unwrap().pop().unwrap_or_else(uninit_counts);
                        *slot = Some(core::mem::replace(&mut counts, next_buf));
                        #[cfg(test)]
                        if let Some(start) = start { times[2] += start.elapsed(); }
                        continue;
                    }
                    Some(first) => first,
                }
            };
            write_counts(&counts, Some(&first), bias, output);
            free.lock().unwrap().push(first);
            #[cfg(test)]
            if let Some(start) = start { times[2] += start.elapsed(); }
        }
        #[cfg(test)]
        if profile {
            eprintln!("bitfold worker={} slice_us={} add_us={} output_us={}",
                worker, times[0].as_micros(), times[1].as_micros(), times[2].as_micros());
        }
        ran
    }

    /// The two hyperthreads of one physical core folding one block together: a team.
    ///
    /// A block's work is, per column group, slicing (8 KB per column of the table into bit
    /// planes) and accumulating (about a hundred reads of the L2-resident planes per table
    /// byte), and at the end the block's output write. With independent workers the two
    /// hyperthreads of a core each hold their own planes and counters; a team shares the plane
    /// buffers and one counter set, and every phase of its task has two halves (half the
    /// columns, every other slot pair, the output slots on either side of row 80), one per
    /// member, so the core's L2 holds one working set instead of two.
    ///
    /// The table comes from DRAM, and a core takes it in at its peak streaming rate only while
    /// it slices: a phase that only slices waits for memory (5.3 of the fold's 18 ms on the
    /// scored CPU, at the 50 GB/s the four cores read at best), and a phase that only
    /// accumulates leaves the memory idle for twice as long. So a team has two plane buffers,
    /// used in turn, and a member slices its half of the *next* group's columns between the
    /// slot pairs of the group it accumulates, a column's lines requested through the
    /// accumulation before ([`Stream`]) so that they are in L2 when it is sliced. A member
    /// requests at most [`STREAM_AHEAD`] columns beyond the ones it has sliced: a block's
    /// slices of the columns are 256 KB apart, the same 128 sets of the L2 (its ways are 128 KB)
    /// under the 2 MB pages the table is mapped with, and a whole group's slices evict each
    /// other there (requested a group ahead, the table's lines entered the L2 twice, 4.3 M more
    /// fills per fold, and the slicing still waited for most of them).
    ///
    /// What the accumulation waits for is its plane lines coming from L2 into the L1 the two
    /// members share, and how the halves are cut and when the slices run follows from that:
    /// - A slot pair reads, two lines on, what the pair before it read, so the members take the
    ///   pairs alternately: what one member reads the other reads next, still in L1, and so
    ///   does the first again for its own next pair (6 M fewer L1 fills per fold than with the
    ///   pairs cut in two ranges, and equal halves, a third of the waiting for the sibling).
    /// - A slice passes 16 KB through L1, a third of it, and evicts the lines the next pairs
    ///   would have found: a member slices the columns it has requested together, two at a
    ///   time, half as many such passes.
    /// - The slicing wants the shuffle port for nearly all it does ([`tile_planes`]) and the
    ///   counters take either port: the second member's first column goes alone, so that its
    ///   slices fall between the first member's instead of on them (at the same time they
    ///   took a third longer, 0.5 ms per fold).
    ///
    /// The phases of a task (a block) of `n` column groups: phase 0 slices group 0, for a
    /// team's first task only; phase `p` in `1 ..= n` accumulates group `p - 1` and slices
    /// group `p`, or, in phase `n`, group 0 of the team's next task, which is fetched when
    /// that phase opens; phase `n + 1` writes the block. Group `i` of a task is in plane
    /// buffer `(base + i) % 2`, [`Team::base`] being where the task's group 0 went.
    ///
    /// The team's progress is one word, [`Team::state`]: the task in progress, its phase, which
    /// halves of the phase are claimed and which are done. A member claims a free half of the
    /// open phase only; the member whose half completes the phase opens the next one and claims
    /// its own half of it in the same update, or, at the end of a task, starts the next task.
    /// A member therefore waits only for a half its sibling is running, and holds nothing while
    /// it waits. If the sibling does not finish within [`TEAM_WAIT`] (it has lost its CPU: under
    /// `SCHED_IDLE` any other runnable task takes it at once), the waiting member leaves the team
    /// and runs the remaining tasks as a team of its own with its own buffers; the sibling, once
    /// it runs again, finds no one holding a half and completes its task, and every later one,
    /// alone. A member that never arrives is the same case: the other runs every half in turn.
    #[repr(C, align(128))]
    struct Team {
        state: std::sync::atomic::AtomicU64,
        _pad: [u8; 120],
        planes: [std::sync::atomic::AtomicUsize; 2],
        /// The counters of the team's current task.
        acc: std::sync::atomic::AtomicUsize,
        /// The plane buffer holding group 0 of the current task.
        base: std::sync::atomic::AtomicUsize,
        /// The team's next task (a value `>= tasks`: there is none), set when phase `n` opens.
        reserved: std::sync::atomic::AtomicUsize,
    }

    impl Team {
        fn new(planes: [usize; 2], acc: usize) -> Team {
            Team {
                state: std::sync::atomic::AtomicU64::new(team_pack(TEAM_IDLE, 0, 0, 0)),
                _pad: [0; 120],
                planes: [
                    std::sync::atomic::AtomicUsize::new(planes[0]),
                    std::sync::atomic::AtomicUsize::new(planes[1]),
                ],
                acc: std::sync::atomic::AtomicUsize::new(acc),
                base: std::sync::atomic::AtomicUsize::new(0),
                reserved: std::sync::atomic::AtomicUsize::new(usize::MAX),
            }
        }
    }

    /// Columns a member's [`Stream`] may run ahead of its slicing (see [`Team`]): with 2, the
    /// two members hold at most four columns' slices in the L2 sets they share; 3 measured the
    /// same and 4 measured 0.3 ms slower.
    const STREAM_AHEAD: usize = 2;

    /// What the teams of one fold share.
    struct Shared<'a> {
        words: &'a [B128],
        column_words: usize,
        groups_ptr: *const Group,
        groups_len: usize,
        groups_ready: &'a [std::sync::atomic::AtomicBool],
        total_cols: usize,
        bias_ptr: *const [i32; SLOTS],
        plan_state: &'a std::sync::atomic::AtomicU8,
        /// Tasks of the fold, one per block: task `t` is block `blocks - 1 - t`.
        blocks: usize,
        /// Task counter.
        next: &'a std::sync::atomic::AtomicUsize,
        out_addr: usize,
    }

    #[cold]
    #[inline(never)]
    fn wait_group_ready(
        ready: &std::sync::atomic::AtomicBool,
        plan_state: &std::sync::atomic::AtomicU8,
    ) -> bool {
        use std::sync::atomic::Ordering::Acquire;
        while !ready.load(Acquire) {
            if plan_state.load(Acquire) == PLAN_FAILED {
                return false;
            }
            core::hint::spin_loop();
        }
        true
    }

    #[cold]
    #[inline(never)]
    fn wait_plan_ready(plan_state: &std::sync::atomic::AtomicU8) -> bool {
        use std::sync::atomic::Ordering::Acquire;
        loop {
            let st = plan_state.load(Acquire);
            if st == PLAN_READY {
                return true;
            }
            if st == PLAN_FAILED {
                return false;
            }
            core::hint::spin_loop();
        }
    }

    /// How long a team member waits for its sibling's half before leaving the team: a half
    /// takes tens of microseconds at the scored host's clock, so this is a lost CPU, not a
    /// slow half.
    const TEAM_WAIT: std::time::Duration = std::time::Duration::from_micros(10000);

    // `Team::state`: claimed halves (bits 0-1), done halves (bits 2-3), phase (bits 8-31),
    // task (bits 32-63) or one of the markers below.
    /// No task fetched yet.
    const TEAM_IDLE: u32 = u32::MAX;
    /// A member is fetching the team's first task.
    const TEAM_FETCH: u32 = u32::MAX - 1;
    /// No task is left.
    const TEAM_END: u32 = u32::MAX - 2;

    #[inline(always)]
    fn team_pack(task: u32, phase: usize, claimed: u64, done: u64) -> u64 {
        ((task as u64) << 32) | ((phase as u64) << 8) | (done << 2) | claimed
    }

    #[inline(always)]
    fn team_unpack(s: u64) -> (u32, usize, u64, u64) {
        ((s >> 32) as u32, ((s >> 8) & 0xFF_FFFF) as usize, s & 3, (s >> 2) & 3)
    }

    /// Fallback for partial column groups where `columns` differs from `GROUP / 2` and `0`.
    #[cold]
    #[inline(never)]
    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
    #[allow(clippy::too_many_arguments)]
    unsafe fn run_team_phase_dynamic(
        words: &[B128],
        column_words: usize,
        group: &Group,
        cur: *const __m512i,
        next: *mut __m512i,
        acc: *mut __m512i,
        first_phase: bool,
        h: usize,
        next_block: usize,
        first: usize,
        c0: usize,
        columns: usize,
    ) -> usize {
        let pairs = (h..PAIRS).step_by(2);
        let column = |c: usize| words.as_ptr().add((first + c) * column_words + next_block * LANES);
        let (mut sliced, mut requested) = (0usize, 0usize);
        let mut stream = Stream::none();
        let chunks_of = |q: usize| {
            (group.mid[q] - group.offsets[q]) as usize / 32 + (group.offsets[q + 1] - group.mid[q]) as usize / 32
        };
        let chunks: usize = pairs.clone().map(chunks_of).sum();
        let lines = (LANES / 4) * columns;
        let (mut chunks_done, mut lines_done) = (0usize, 0usize);
        for q in pairs {
            let ahead = if h == 1 && sliced == 0 { 1 } else { STREAM_AHEAD };
            if sliced < columns && stream.at >= stream.end && (requested == columns || requested >= sliced + ahead) {
                while sliced < requested {
                    let src = column(c0 + sliced);
                    slice::<false>(src, next.add(GUARD + (c0 + sliced) * STRIDE), src);
                    sliced += 1;
                }
            }
            if stream.at >= stream.end && requested < columns && requested < sliced + STREAM_AHEAD {
                let at = column(c0 + requested) as *const i8;
                stream.at = at;
                stream.end = at.add(LANES * core::mem::size_of::<B128>());
                requested += 1;
            }
            let here = chunks_of(q);
            if here != 0 {
                let target = (lines * (chunks_done + here) * 9).div_ceil(chunks * 8).min(lines);
                stream.per = target.saturating_sub(lines_done).div_ceil(here).min(STREAM_MAX);
                chunks_done += here;
            }
            let before = stream.at as usize;
            let off0 = group.offsets[q] as usize;
            let mid0 = group.mid[q] as usize;
            let off1 = group.offsets[q + 1] as usize;
            let pos = &group.terms[off0..mid0];
            let neg = &group.terms[mid0..off1];
            if first_phase {
                accumulate_pair::<true>(cur, pos, neg, acc.add(2 * q * BITS), &mut stream);
            } else {
                accumulate_pair::<false>(cur, pos, neg, acc.add(2 * q * BITS), &mut stream);
            }
            lines_done += (stream.at as usize - before) / 64;
        }
        sliced
    }

    /// Fixed full-group phase used by the paired team path. One out-of-line invocation owns all
    /// 61 slot pairs for this member, with [`accumulate_pair_inner`] in its loop. This keeps the
    /// large carry-save body single-copy while removing 60 repeated call boundaries per phase.
    #[inline(never)]
    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
    #[allow(clippy::too_many_arguments)]
    unsafe fn run_team_phase_fixed<const FIRST: bool>(
        words: &[B128],
        column_words: usize,
        group: &Group,
        cur: *const __m512i,
        next: *mut __m512i,
        acc: *mut __m512i,
        h: usize,
        next_block: usize,
        first: usize,
        c0: usize,
        columns: usize,
    ) -> usize {
        let column = |c: usize| words.as_ptr().add((first + c) * column_words + next_block * LANES);
        let (mut sliced, mut requested) = (0usize, 0usize);
        let mut stream = Stream::none();
        let terms_ptr = group.terms.as_ptr();
        for q in (h..PAIRS).step_by(2) {
            // Request and slice the next group's columns at the same points as the original
            // online loop; only the pair-kernel call boundary moves inside this function.
            let ahead = if h == 1 && sliced == 0 { 1 } else { STREAM_AHEAD };
            if sliced < columns && stream.at >= stream.end && (requested == columns || requested >= sliced + ahead) {
                while sliced < requested {
                    let src = column(c0 + sliced);
                    slice::<false>(src, next.add(GUARD + (c0 + sliced) * STRIDE), src);
                    sliced += 1;
                }
            }
            if stream.at >= stream.end && requested < columns && requested < sliced + STREAM_AHEAD {
                let at = column(c0 + requested) as *const i8;
                stream.at = at;
                stream.end = at.add(LANES * core::mem::size_of::<B128>());
                requested += 1;
            }
            stream.per = *group.stream_per.get_unchecked(q) as usize;
            let off0 = *group.offsets.get_unchecked(q) as usize;
            let mid0 = *group.mid.get_unchecked(q) as usize;
            let off1 = *group.offsets.get_unchecked(q + 1) as usize;
            debug_assert!(off0 <= mid0 && mid0 <= off1 && off1 <= group.terms.len());
            let pos = core::slice::from_raw_parts(terms_ptr.add(off0), mid0 - off0);
            let neg = core::slice::from_raw_parts(terms_ptr.add(mid0), off1 - mid0);
            accumulate_pair_inner::<FIRST>(
                cur,
                pos,
                neg,
                acc.add(2 * q * BITS),
                &mut stream,
            );
        }
        sliced
    }

    /// A team member's loop (see [`Team`]): the tasks it took part in, and whether it left the
    /// team for a stalled sibling (the caller then runs the remaining tasks on its own).
    #[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
    unsafe fn run_team<const GROUP: usize, const WIRE: bool>(
        team: &Team,
        sh: &Shared,
        #[cfg(test)] worker: usize,
    ) -> (u32, bool) {
        use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed, Release};
        let (words, column_words) = (sh.words, sh.column_words);
        let (tasks, n) = (sh.blocks, sh.groups_len);
        debug_assert!(n >= 1);
        let acc = team.acc.load(Relaxed) as *mut __m512i;
        // The write's two halves: whole 8-slot rows, balanced 80 / 82 instead of 88 / 74.
        let slot_split = (OUT_SLOTS / 2) & !7;
        let state = &team.state;
        let mut ran = 0u32;
        let mut last_task = TEAM_IDLE;
        let mut s = state.load(Acquire);
        // A half this member already holds: the one it claimed when it completed a phase.
        let mut job: Option<(u32, usize, usize)> = None;
        loop {
            let (task, p, h) = match job.take() {
                Some(j) => j,
                None => loop {
                    let (task, p, claimed, _) = team_unpack(s);
                    if task == TEAM_END {
                        return (ran, false);
                    }
                    if task == TEAM_IDLE {
                        match state.compare_exchange(s, team_pack(TEAM_FETCH, 0, 0, 0), AcqRel, Acquire) {
                            Ok(_) => {
                                let t = sh.next.fetch_add(1, Relaxed);
                                if t >= tasks {
                                    state.store(team_pack(TEAM_END, 0, 0, 0), Release);
                                    return (ran, false);
                                }
                                team.base.store(0, Relaxed);
                                s = team_pack(t as u32, 0, 1, 0);
                                state.store(s, Release);
                                break (t as u32, 0, 0);
                            }
                            Err(x) => {
                                s = x;
                                continue;
                            }
                        }
                    }
                    if task != TEAM_FETCH && claimed != 3 {
                        let h = (claimed & 1) as usize;
                        match state.compare_exchange(s, s | 1 << h, AcqRel, Acquire) {
                            Ok(_) => break (task, p, h),
                            Err(x) => {
                                s = x;
                                continue;
                            }
                        }
                    }
                    // The sibling runs the open phase's other half (or fetches the first task):
                    // wait for the state to change, or leave a sibling that has lost its CPU.
                    let mut spins = 0u32;
                    let mut since: Option<std::time::Instant> = None;
                    loop {
                        core::hint::spin_loop();
                        let x = state.load(Acquire);
                        if x != s {
                            s = x;
                            break;
                        }
                        spins += 1;
                        if spins % 2048 == 0 {
                            let start = *since.get_or_insert_with(std::time::Instant::now);
                            if start.elapsed() > TEAM_WAIT {
                                return (ran, true);
                            }
                        }
                    }
                },
            };
            if task != last_task {
                last_task = task;
                ran += 1;
            }
            #[cfg(test)]
            if p == 3 && TEST_STALL_WORKER.load(Relaxed) == worker + 1 {
                TEST_STALL_WORKER.store(0, Relaxed);
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            let block = sh.blocks - 1 - task as usize;
            // Written by the member that opened this task, before it published the task.
            let base = team.base.load(Relaxed);
            if p == 0 {
                // A team's first task: nothing was sliced ahead, its first group is a phase.
                // Needs zero planned groups, so it overlaps directly with the tail of sampling+plan.
                let g0_cols = GROUP.min(sh.total_cols);
                let planes = team.planes[base].load(Relaxed) as *mut __m512i;
                let half = g0_cols / 2;
                let cols = if h == 0 { 0..half } else { half..g0_cols };
                if cols.start < cols.end {
                    let first_src = words.as_ptr().add(cols.start * column_words + block * LANES) as *const i8;
                    for k in 0..16 {
                        _mm_prefetch::<_MM_HINT_T1>(first_src.add(k * 64));
                    }
                }
                for j in cols.clone() {
                    let src = words.as_ptr().add(j * column_words + block * LANES);
                    if j + 1 < cols.end {
                        slice::<true>(src, planes.add(GUARD + j * STRIDE), src.add(column_words));
                    } else {
                        slice::<false>(src, planes.add(GUARD + j * STRIDE), src);
                    }
                }
            } else if p <= n {
                let gi = p - 1;
                if !sh.groups_ready.get_unchecked(gi).load(Acquire)
                    && !wait_group_ready(sh.groups_ready.get_unchecked(gi), sh.plan_state)
                {
                    state.store(team_pack(TEAM_END, 0, 0, 0), Release);
                    return (ran, false);
                }
                let group = &*sh.groups_ptr.add(gi);
                let cur = team.planes[(base + gi) & 1].load(Relaxed) as *const __m512i;
                let next = team.planes[(base + gi + 1) & 1].load(Relaxed) as *mut __m512i;
                // What this member slices meanwhile: its half of the next group's columns, in
                // the last phase those of group 0 of the team's next task (written when this
                // phase was opened). Computed without reading `groups[gi + 1]`.
                let (next_block, next_first, next_cols) = if p < n {
                    let nf = (gi + 1) * GROUP;
                    (block, nf, (sh.total_cols - nf).min(GROUP))
                } else {
                    let r = team.reserved.load(Relaxed);
                    if r < tasks {
                        (sh.blocks - 1 - r, 0, GROUP.min(sh.total_cols))
                    } else {
                        (0, 0, 0)
                    }
                };
                let (c0, c1, first) = if next_cols != 0 {
                    let half = next_cols / 2;
                    if h == 0 { (0, half, next_first) } else { (half, next_cols, next_first) }
                } else {
                    (0, 0, 0)
                };
                let columns = c1 - c0;
                let column = |c: usize| words.as_ptr().add((first + c) * column_words + next_block * LANES);
                let mut sliced = if columns == GROUP / 2 || columns == 0 {
                    if p == 1 {
                        run_team_phase_fixed::<true>(words, column_words, group, cur, next, acc, h, next_block, first, c0, columns)
                    } else {
                        run_team_phase_fixed::<false>(words, column_words, group, cur, next, acc, h, next_block, first, c0, columns)
                    }
                } else {
                    run_team_phase_dynamic(
                        words, column_words, group, cur, next, acc, p == 1, h, next_block, first, c0, columns,
                    )
                };
                // The columns the pairs did not reach.
                while sliced < columns {
                    let src = column(c0 + sliced);
                    let next_src = if sliced + 1 < columns { src.add(column_words) } else { src };
                    slice::<true>(src, next.add(GUARD + (c0 + sliced) * STRIDE), next_src);
                    sliced += 1;
                }
            } else {
                if sh.plan_state.load(Acquire) != PLAN_READY && !wait_plan_ready(sh.plan_state) {
                    state.store(team_pack(TEAM_END, 0, 0, 0), Release);
                    return (ran, false);
                }
                let element = block * (LANES / 4);
                let output = if WIRE {
                    sh.out_addr + element * crate::params::N * core::mem::size_of::<i32>()
                } else {
                    sh.out_addr + element * core::mem::size_of::<RingElement>()
                };
                let slots = if h == 0 { 0..slot_split } else { slot_split..OUT_SLOTS };
                write_acc::<WIRE>(acc, &*sh.bias_ptr, output, slots);
            }
            // Mark the half done. The member that completes the phase opens the next one and
            // claims its own half of it; a member whose sibling has not claimed the phase's
            // other half claims it as well. Opening phase `n` fetches the team's next task,
            // whose group 0 that phase slices; a finished task is followed by that task at
            // phase 1, its group 0 in the buffer after the finished task's last. (Once both
            // halves are done nobody else writes the state, so what `opened` did is published
            // by the exchange that follows it.)
            let mut opened: Option<(u64, Option<(u32, usize, usize)>)> = None;
            s = state.load(Acquire);
            loop {
                let (t2, p2, claimed, done) = team_unpack(s);
                debug_assert!(t2 == task && p2 == p && claimed >> h & 1 == 1 && done >> h & 1 == 0);
                let _ = (t2, p2);
                let done = done | 1 << h;
                let (new, then) = if done == 3 {
                    *opened.get_or_insert_with(|| {
                        let q = p + 1;
                        if q == n + 2 {
                            let r = team.reserved.load(Relaxed);
                            if r >= tasks {
                                return (team_pack(TEAM_END, 0, 0, 0), None);
                            }
                            team.base.store((base + n) & 1, Relaxed);
                            if n == 1 {
                                team.reserved.store(sh.next.fetch_add(1, Relaxed), Relaxed);
                            }
                            (team_pack(r as u32, 1, 1 << h, 0), Some((r as u32, 1, h)))
                        } else {
                            if q == n {
                                team.reserved.store(sh.next.fetch_add(1, Relaxed), Relaxed);
                            }
                            (team_pack(task, q, 1 << h, 0), Some((task, q, h)))
                        }
                    })
                } else if claimed == 3 {
                    (team_pack(task, p, 3, done), None)
                } else {
                    (team_pack(task, p, 3, done), Some((task, p, h ^ 1)))
                };
                match state.compare_exchange(s, new, AcqRel, Acquire) {
                    Ok(_) => {
                        s = new;
                        job = then;
                        break;
                    }
                    Err(x) => s = x,
                }
            }
        }
    }

    /// A team member (by its slot) that sleeps once inside a claimed half, for the tests of
    /// the stalled-sibling path; 0: none.
    #[cfg(test)]
    static TEST_STALL_WORKER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    pub(super) fn fold_words(
        words: &[B128],
        challenges: &[ShortChallenge],
        column_words: usize,
        workers: usize,
    ) -> Vec<RingElement> {
        fold_config::<COL_GROUP, true, false>(words, challenges, column_words, workers, None)
    }

    pub(super) fn fold_words_into(
        words: &[B128], challenges: &[ShortChallenge], column_words: usize,
        workers: usize, dst: &mut [i32],
    ) {
        let empty = fold_config::<COL_GROUP, true, true>(words, challenges, column_words, workers, Some(dst));
        debug_assert!(empty.is_empty());
    }

    pub(super) fn fold_words_from_transcript_into(
        words: &[B128],
        columns: usize,
        transcript: &crate::challenge::Transcript,
        weight: usize,
        bound: f64,
        column_words: usize,
        workers: usize,
        dst: &mut [i32],
    ) {
        let empty = fold_config_source::<COL_GROUP, true, true>(
            words,
            ChallengeSource::Transcript { transcript, columns, weight, bound },
            column_words,
            workers,
            Some(dst),
        );
        debug_assert!(empty.is_empty());
    }

    const PLAN_PENDING: u8 = 0;
    const PLAN_READY: u8 = 1;
    const PLAN_FAILED: u8 = 2;

    struct PlanGuard<'a> {
        state: &'a std::sync::atomic::AtomicU8,
        armed: bool,
    }

    impl Drop for PlanGuard<'_> {
        fn drop(&mut self) {
            if self.armed {
                self.state.store(PLAN_FAILED, std::sync::atomic::Ordering::Release);
            }
        }
    }

    #[inline]
    unsafe fn ensure_team_buf(
        ptr_atomic: &std::sync::atomic::AtomicUsize,
        slot: &SyncSlot<Vec<__m512i>>,
        plan_state: &std::sync::atomic::AtomicU8,
        make: impl FnOnce() -> Vec<__m512i>,
    ) -> bool {
        use std::sync::atomic::Ordering::{AcqRel, Acquire, Release};
        let cur = ptr_atomic.load(Acquire);
        if cur > 1 {
            return true;
        }
        if cur == 0 && ptr_atomic.compare_exchange(0, 1, AcqRel, Acquire).is_ok() {
            let mut v = make();
            let addr = v.as_mut_ptr() as usize;
            debug_assert!(addr > 1);
            *slot.0.get() = v;
            ptr_atomic.store(addr, Release);
            return true;
        }
        while ptr_atomic.load(Acquire) <= 1 {
            if plan_state.load(Acquire) == PLAN_FAILED {
                return false;
            }
            core::hint::spin_loop();
        }
        true
    }

    fn fold_config<const GROUP: usize, const FUSED: bool, const WIRE: bool>(
        words: &[B128],
        challenges: &[ShortChallenge],
        column_words: usize,
        workers: usize,
        wire: Option<&mut [i32]>,
    ) -> Vec<RingElement> {
        fold_config_source::<GROUP, FUSED, WIRE>(words, ChallengeSource::Slice(challenges), column_words, workers, wire)
    }

    fn fold_config_source<const GROUP: usize, const FUSED: bool, const WIRE: bool>(
        words: &[B128],
        source: ChallengeSource<'_>,
        column_words: usize,
        workers: usize,
        wire: Option<&mut [i32]>,
    ) -> Vec<RingElement> {
        assert_eq!(WIRE, wire.is_some());
        assert!(!WIRE || FUSED);
        assert!(GROUP > 0 && (GUARD + GROUP * STRIDE) * 8 <= u16::MAX as usize);
        let total_cols = source.len();
        let jobs = total_cols.div_ceil(GROUP);
        let blocks = column_words / LANES;
        let len = column_words / 4;
        let parts = if FUSED { 1 } else { PARTS.min(jobs.max(1)) };
        let tasks = blocks * parts;
        let mut out: Vec<RingElement> = Vec::with_capacity(if WIRE { 0 } else { len });
        let out_addr = if let Some(dst) = wire {
            assert_eq!(dst.len(), len * crate::params::N);
            dst.as_mut_ptr() as usize
        } else {
            out.as_mut_ptr() as usize
        };
        let next = std::sync::atomic::AtomicUsize::new(0);
        let t0 = std::time::Instant::now();
        // Teams of hyperthread siblings ([`Team`]) when the workers can be placed as pairs on
        // the cores' two hyperthreads (the placement the commitment uses).
        let paired = if FUSED && workers >= 4 && workers % 2 == 0 && tasks >= workers / 2 && jobs > 0 {
            crate::par::CorePlacement::for_sibling_pairs(workers)
        } else {
            None
        };
        super::FOLD_TEAMS.store(paired.as_ref().map_or(0, |_| (workers / 2) as u32), std::sync::atomic::Ordering::Relaxed);
        super::FOLD_DETACHED.store(0, std::sync::atomic::Ordering::Relaxed);
        if let Some(placement) = paired {
            use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering::{AcqRel, Relaxed, Release}};
            #[repr(C, align(128))]
            struct NegSlot(core::cell::UnsafeCell<[i32; PAIRS]>);
            unsafe impl Sync for NegSlot {}
            let teams = workers / 2;
            // Planes and counters at the capacities [`run_worker`] allocates (the size classes
            // [`prewarm`] stocks), the planes with the same zero guards: two plane buffers and
            // one counter set per team, allocated in parallel inside the single fused dispatch.
            let team_planes = || -> Vec<__m512i> {
                unsafe {
                    let zero = _mm512_setzero_si512();
                    let mut planes: Vec<__m512i> = Vec::with_capacity(GUARD + GROUP * STRIDE);
                    planes.as_mut_ptr().write(zero);
                    planes.as_mut_ptr().add(1).write(zero);
                    for j in 0..GROUP {
                        planes.as_mut_ptr().add(GUARD + j * STRIDE + 128).write(zero);
                    }
                    planes
                }
            };
            let team_acc = || -> Vec<__m512i> { Vec::with_capacity(2 * PAIRS * BITS) };
            let groups_buf = InitGroups::new(jobs);
            // Disjoint per-worker negative accumulators replace 976 contended `LOCK XADD`s on
            // `global_neg[0..122]` with a single uncontended reduction by the last finisher.
            let worker_neg: Vec<NegSlot> =
                (0..workers).map(|_| NegSlot(core::cell::UnsafeCell::new([0i32; PAIRS]))).collect();
            let plan_next = AtomicUsize::new(0);
            let groups_done = AtomicUsize::new(0);
            let plan_state = AtomicU8::new(PLAN_PENDING);
            let bias_slot = SyncSlot(core::cell::UnsafeCell::new([0i32; SLOTS]));
            let planes_slots: Vec<SyncSlot<Vec<__m512i>>> =
                (0..2 * teams).map(|_| SyncSlot(core::cell::UnsafeCell::new(Vec::new()))).collect();
            let accs_slots: Vec<SyncSlot<Vec<__m512i>>> =
                (0..teams).map(|_| SyncSlot(core::cell::UnsafeCell::new(Vec::new()))).collect();
            let team: Vec<Team> = (0..teams).map(|_| Team::new([0, 0], 0)).collect();
            let taken: Vec<AtomicBool> = (0..workers).map(|_| AtomicBool::new(false)).collect();
            let (groups_buf_ref, worker_neg_ref, plan_next_ref, groups_done_ref, plan_state_ref, bias_slot_ref) =
                (&groups_buf, &worker_neg, &plan_next, &groups_done, &plan_state, &bias_slot);
            let (planes_slots_ref, accs_slots_ref, team_ref, placement_ref, taken_ref, next_ref, team_planes_ref, team_acc_ref) =
                (&planes_slots, &accs_slots, &team, &placement, &taken, &next, &team_planes, &team_acc);
            crate::par::pool().run(workers, |_| unsafe {
                let mut guard = PlanGuard { state: plan_state_ref, armed: true };
                // The slot of the CPU this runner is on, so that pinning it moves nothing.
                let worker = placement_ref.claim(taken_ref);
                let _pin = placement_ref.pin(worker);
                let t = worker / 2;
                let h = worker & 1;
                if !ensure_team_buf(&team_ref[t].planes[h], &planes_slots_ref[2 * t + h], plan_state_ref, team_planes_ref) {
                    guard.armed = false;
                    return;
                }
                if h == 0 && !ensure_team_buf(&team_ref[t].acc, &accs_slots_ref[t], plan_state_ref, team_acc_ref) {
                    guard.armed = false;
                    return;
                }
                let mut scratch = core::mem::MaybeUninit::<PlanScratch>::uninit();
                let mut local_neg = [0i32; PAIRS];
                let mut ran_groups = 0usize;
                loop {
                    let g = plan_next_ref.fetch_add(1, Relaxed);
                    if g >= jobs {
                        break;
                    }
                    source.plan_group::<GROUP>(g, groups_buf_ref.slot_ptr(g), &mut local_neg, &mut scratch);
                    groups_buf_ref.mark_init(g);
                    ran_groups += 1;
                }
                if ran_groups > 0 {
                    *worker_neg_ref[worker].0.get() = local_neg;
                    if groups_done_ref.fetch_add(ran_groups, AcqRel) + ran_groups == jobs {
                        let mut total = [0i32; PAIRS];
                        for slot in worker_neg_ref.iter() {
                            let src = &*slot.0.get();
                            for q in 0..PAIRS {
                                total[q] += src[q];
                            }
                        }
                        let bias_ptr = bias_slot_ref.0.get();
                        for q in 0..PAIRS {
                            let v = total[q];
                            assert!((0..=i16::MAX as i32).contains(&v));
                            (*bias_ptr)[2 * q] = v;
                            if 2 * q + 1 < SLOTS {
                                (*bias_ptr)[2 * q + 1] = v;
                            }
                        }
                        plan_state_ref.store(PLAN_READY, Release);
                    }
                }
                if !ensure_team_buf(&team_ref[t].planes[h ^ 1], &planes_slots_ref[2 * t + (h ^ 1)], plan_state_ref, team_planes_ref) {
                    guard.armed = false;
                    return;
                }
                if h == 1 && !ensure_team_buf(&team_ref[t].acc, &accs_slots_ref[t], plan_state_ref, team_acc_ref) {
                    guard.armed = false;
                    return;
                }
                guard.armed = false;
                // Enter `run_team` immediately without waiting for `PLAN_READY`: phase 0 slices
                // group 0 directly in parallel with the tail of sampling+plan, phase `gi + 1`
                // checks per-group `groups_ready[gi]`, and `bias` is only read at `write_acc`.
                let sh = Shared {
                    words,
                    column_words,
                    groups_ptr: groups_buf_ref.slot_ptr(0),
                    groups_len: jobs,
                    groups_ready: &groups_buf_ref.init,
                    total_cols,
                    bias_ptr: bias_slot_ref.0.get(),
                    plan_state: plan_state_ref,
                    blocks: tasks,
                    next: next_ref,
                    out_addr,
                };
                let (mut ran, detached) = run_team::<GROUP, WIRE>(
                    &team_ref[t],
                    &sh,
                    #[cfg(test)]
                    worker,
                );
                if detached {
                    // Left a stalled sibling: the remaining tasks as a team of its own.
                    super::FOLD_DETACHED.fetch_add(1, Relaxed);
                    let (mut own0, mut own1, mut own_acc) = (team_planes_ref(), team_planes_ref(), team_acc_ref());
                    let solo = Team::new([own0.as_mut_ptr() as usize, own1.as_mut_ptr() as usize], own_acc.as_mut_ptr() as usize);
                    ran += run_team::<GROUP, WIRE>(
                        &solo,
                        &sh,
                        #[cfg(test)]
                        worker,
                    )
                    .0;
                    drop((own0, own1, own_acc));
                }
                if worker < 16 {
                    super::FOLD_END_US[worker].store(t0.elapsed().as_micros() as u32, Relaxed);
                    super::FOLD_TASKS[worker].store(ran, Relaxed);
                }
            });
            drop((planes_slots, accs_slots, groups_buf));
            // Every block was written by the team (or the member that left one) that ran it.
            if !WIRE { unsafe { out.set_len(len) }; }
            return out;
        }
        #[cfg(test)]
        let profile = std::env::var_os("LABINIUS_BITFOLD_PROFILE").is_some();
        #[cfg(test)]
        let plan_start = std::time::Instant::now();
        let (groups_buf, bias) = plan_source::<GROUP>(source, workers);
        let groups = unsafe { groups_buf.as_slice() };
        #[cfg(test)]
        if profile {
            eprintln!("bitfold plan_us={}", plan_start.elapsed().as_micros());
        }
        // Counters and bias are at most the total weight (checked by the caller), which is
        // what lets the output stage subtract them in i16 lanes.
        assert!(bias.iter().all(|&b| (0..=i16::MAX as i32).contains(&b)));
        // Tasks are (block, part of the column groups), handed out dynamically so a busy or
        // shared core does fewer of them; the second part of a block to finish adds its counts
        // to the first's in `write_counts` (counts are additive and stay within the total weight)
        // and writes.
        let cuts: Vec<usize> = (0..=parts).map(|i| groups.len() * i / parts).collect();
        let pending: Vec<std::sync::Mutex<Option<Vec<[i16; LANES]>>>> =
            if FUSED { Vec::new() } else { (0..blocks).map(|_| std::sync::Mutex::new(None)).collect() };
        let free: std::sync::Mutex<Vec<Vec<[i16; LANES]>>> =
            std::sync::Mutex::new(Vec::new());
        let (bias, cuts, pending, free, next) = (&bias, &cuts, &pending, &free, &next);
        crate::par::pool().run(workers.clamp(1, tasks), |worker| unsafe {
            let ran = run_worker::<GROUP, FUSED, WIRE>(
                worker,
                words,
                column_words,
                groups,
                bias,
                cuts,
                parts,
                tasks,
                pending,
                free,
                next,
                out_addr,
                #[cfg(test)]
                profile,
            );
            if worker < 16 {
                use std::sync::atomic::Ordering::Relaxed;
                super::FOLD_END_US[worker].store(t0.elapsed().as_micros() as u32, Relaxed);
                super::FOLD_TASKS[worker].store(ran, Relaxed);
            }
        });
        // Every task wrote its whole range.
        if !WIRE { unsafe { out.set_len(len) }; }
        out
    }

    #[cfg(test)]mod wire_guards{use super::*;
    #[test]fn wire_writer_matches_i16_extremes_and_tail(){unsafe{
      use crate::params::N;
      let mut acc=vec![_mm512_setzero_si512();2*PAIRS*BITS];let bias=[16384i32;SLOTS];let mut state=0x31235af743u64;
      for fixture in 0..12{
       for slot in 0..SLOTS {let counts:[u16;LANES]=core::array::from_fn(|lane|{state^=state<<13;state^=state>>7;state^=state<<17;match fixture{0=>0,1=>32767,2=>16384,3=>if (lane+slot)&1==0{0}else{32767},_=>(state&32767)as u16}});
        for bit in 0..BITS {let bits:[u64;8]=core::array::from_fn(|word|{let mut v=0;for b in 0..64{v|=(((counts[64*word+b]>>bit)&1)as u64)<<b;}v});acc[slot*BITS+bit]=core::mem::transmute(bits);}}
       let mut old:Vec<RingElement>=Vec::with_capacity(LANES/4);write_acc::<false>(acc.as_ptr(),&bias,old.as_mut_ptr() as usize,0..OUT_SLOTS);old.set_len(LANES/4);
       let mut got=vec![0x1a2b3c4di32;(LANES/4)*N+64];write_acc::<true>(acc.as_ptr(),&bias,got.as_mut_ptr().add(32) as usize,0..OUT_SLOTS);
       assert!(got[..32].iter().chain(got[32+LANES/4*N..].iter()).all(|&x|x==0x1a2b3c4d));
       for (i,e)in old.iter().enumerate(){for j in 0..N{assert_eq!(got[32+i*N+j],e.v[j]as i32,"fixture={fixture} e={i} j={j}");}}
      }
    }}
    }
    #[cfg(test)]
    mod tests {
        use super::*;
        use crate::challenge::{sample_short_challenge, Transcript, DEFAULT_BOUND, DEFAULT_WEIGHT};

        fn table(n: usize) -> Vec<B128> {
            let mut h = blake3::Hasher::new_keyed(&[81; 32]);
            h.update(b"labinius-fast/binary-table/v1");
            let mut out = vec![B128(0); n];
            let bytes = unsafe { core::slice::from_raw_parts_mut(out.as_mut_ptr() as *mut u8, 16 * n) };
            h.finalize_xof().fill(bytes);
            out
        }

        fn challenges(n: usize) -> Vec<ShortChallenge> {
            let mut t = Transcript::new(b"labinius/test/bitfold");
            (0..n).map(|_| sample_short_challenge(&mut t, DEFAULT_WEIGHT, DEFAULT_BOUND).0).collect()
        }

        #[test]
        fn bitfold_transpose_and_counter() {
            let words = table(LANES);
            unsafe {
                let zero = _mm512_setzero_si512();
                let mut planes = vec![zero; STRIDE];
                slice::<true>(words.as_ptr(), planes.as_mut_ptr(), words.as_ptr());
                for p in 0..128 {
                    let bits: [u64; 8] = core::mem::transmute(planes[p]);
                    for lane in 0..LANES {
                        let expected = (words[word_of(lane)].0 >> p) as u64 & 1;
                        assert_eq!(bits[lane / 64] >> (lane % 64) & 1, expected, "plane {p}, lane {lane}");
                    }
                }
                assert!((128..STRIDE).all(|p| core::mem::transmute::<_, [u64; 8]>(planes[p]) == [0u64; 8]));
                let mut acc = vec![zero; BITS];
                let terms: Vec<u16> = (0..128u16).cycle().take(32704).collect();
                let offsets: Vec<u16> = terms.iter().map(|p| 8 * p).collect();
                accumulate(planes.as_ptr(), &offsets, acc.as_mut_ptr());
                let mut counts = [0i16; LANES];
                unslice(acc.as_ptr(), counts.as_mut_ptr());
                for lane in 0..LANES {
                    let expected: usize = terms.iter().map(|&p| (words[word_of(lane)].0 >> p & 1) as usize).sum();
                    assert_eq!(counts[lane] as usize, expected, "lane {lane}");
                }
                // Exercise the very top of the declared counter range, including zero padding.
                acc.fill(zero);
                planes[0] = zero;
                planes[1] = _mm512_set1_epi32(-1);
                let mut terms = vec![8; 32768];
                terms[32767] = 0;
                accumulate(planes.as_ptr(), &terms, acc.as_mut_ptr());
                unslice(acc.as_ptr(), counts.as_mut_ptr());
                assert_eq!(counts, [32767; LANES]);
            }
        }

        /// The slot-pair kernel on schedules of every length class the plan pads to (whole
        /// chunks plus a 16-, 32- or 48-input tail), in pieces as a block's groups call it, and
        /// up to the top of the counter range.
        #[test]
        fn bitfold_pair_kernel_partial_chunks() {
            let mut x = 0x0123_4567_89AB_CDEFu64;
            let mut next = || {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x
            };
            unsafe {
                let zero = _mm512_setzero_si512();
                let mut planes = vec![zero; 66];
                for p in planes.iter_mut().skip(2) {
                    let w: [u64; 8] = core::array::from_fn(|_| next() & next());
                    *p = core::mem::transmute(w);
                }
                let bits: Vec<[u64; 8]> = planes.iter().map(|p| core::mem::transmute(*p)).collect();
                let bit = |p: usize, l: usize| (bits[p][l / 64] >> (l % 64) & 1) as usize;
                // Each call takes `n` positive entries and the next length's worth of negative
                // ones (`lens` cycled), so both signs meet every length class, alone and mixed.
                for lens in [
                    vec![16usize],
                    vec![32],
                    vec![48],
                    vec![2, 6, 10, 14, 18, 22, 26, 30, 34, 38, 42, 46, 50, 54, 58, 62],
                    vec![80, 112, 144],
                    vec![64 * 7 + 48; 9],
                    vec![16; 40],
                    vec![16000, 752, 15232],
                    vec![0, 64],
                ] {
                    let mut acc = vec![zero; 2 * BITS];
                    let mut want = [[0usize; LANES]; 2];
                    for (i, &n) in lens.iter().enumerate() {
                        let m = lens[(i + 1) % lens.len()];
                        let mut terms = |n: usize| -> Vec<u16> {
                            (0..n).map(|i| {
                                // a sprinkling of padding entries (offset 0: two zero planes)
                                if i % 13 == 5 { 0 } else { (8 * (2 + next() % 63)) as u16 }
                            }).collect()
                        };
                        let (pos, neg) = (terms(n), terms(m));
                        for (list, complement) in [(&pos, 0), (&neg, 1)] {
                            for &o in list {
                                let p = o as usize / 8;
                                for l in 0..LANES {
                                    want[0][l] += bit(p, l) ^ complement;
                                    want[1][l] += bit(p + 1, l) ^ complement;
                                }
                            }
                        }
                        accumulate_pair::<false>(planes.as_ptr(), &pos, &neg, acc.as_mut_ptr(), &mut Stream::none());
                    }
                    for slot in 0..2 {
                        let mut got = [0i16; LANES];
                        unslice(acc.as_ptr().add(slot * BITS), got.as_mut_ptr());
                        for l in 0..LANES {
                            assert_eq!(got[l] as usize, want[slot][l] & 0x7fff, "lens {lens:?} slot {slot} lane {l}");
                        }
                    }
                }
            }
        }

        #[test]
        fn accumulate_pair_fast_boundary_and_general_exact() {
            unsafe {
                let mut x = 0x3b7a_9125_c8f4_1107u64;
                let mut next = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
                let zero = _mm512_setzero_si512();
                let mut planes = vec![zero; 66];
                // Plane 2..4 = all-ones so `pos` hits maximum 7 weight-64 carries (`h = 7`) simultaneously!
                planes[2] = _mm512_set1_epi64(-1);
                planes[3] = _mm512_set1_epi64(-1);
                for p in 4..66 {
                    let words: [u64; 8] = core::array::from_fn(|_| next());
                    planes[p] = core::mem::transmute(words);
                }
                let bit = |p: usize, l: usize| -> usize {
                    let words: [u64; 8] = core::mem::transmute(planes[p]);
                    ((words[l / 64] >> (l % 64)) & 1) as usize
                };
                let buf = vec![0u8; 4096];
                for &first in &[true, false] {
                    // Covers: empty (0,0), exact h=7 saturation (256+192, 448+0, 200+136),
                    // normal PAD_TO=8 remainders (8,16,24,40,48,56), oversized (>7 -> general),
                    // and unaligned (len%8!=0 -> general).
                    for &(n_pos, n_neg, per, all_ones) in &[
                        (0usize, 0usize, 3usize, false),
                        (448, 0, 4, true),
                        (192, 256, 3, true),
                        (200, 136, 5, false),
                        (8, 24, 2, false),
                        (40, 56, 7, false),
                        (120, 112, 3, false),
                        (520, 520, 3, false),
                        (14, 22, 16, false),
                    ] {
                        let mut acc = vec![zero; 2 * BITS];
                        let mut want = [[0usize; LANES]; 2];
                        if !first {
                            let init: Vec<u16> = (0..24).map(|_| if all_ones { 16 } else { (8 * (2 + next() % 63)) as u16 }).collect();
                            for &o in &init {
                                let p = o as usize / 8;
                                for l in 0..LANES {
                                    want[0][l] += bit(p, l);
                                    want[1][l] += bit(p + 1, l);
                                }
                            }
                            accumulate_pair::<true>(planes.as_ptr(), &init, &[], acc.as_mut_ptr(), &mut Stream::none());
                        }
                        let mut mk = |n: usize, neg: bool| -> Vec<u16> {
                            (0..n).map(|_| {
                                if all_ones {
                                    if neg { 0 } else { 16 }
                                } else {
                                    (8 * (2 + next() % 63)) as u16
                                }
                            }).collect()
                        };
                        let (pos, neg) = (mk(n_pos, false), mk(n_neg, true));
                        for (list, comp) in [(&pos, 0usize), (&neg, 1usize)] {
                            for &o in list {
                                let p = o as usize / 8;
                                for l in 0..LANES {
                                    want[0][l] += bit(p, l) ^ comp;
                                    want[1][l] += bit(p + 1, l) ^ comp;
                                }
                            }
                        }
                        let mut stream = Stream {
                            at: buf.as_ptr() as *const i8,
                            end: buf.as_ptr().add(buf.len()) as *const i8,
                            per,
                        };
                        let expect_lines = ((n_pos / 32 + n_neg / 32) * per).min(buf.len() / 64);
                        if first {
                            accumulate_pair::<true>(planes.as_ptr(), &pos, &neg, acc.as_mut_ptr(), &mut stream);
                        } else {
                            accumulate_pair::<false>(planes.as_ptr(), &pos, &neg, acc.as_mut_ptr(), &mut stream);
                        }
                        assert_eq!(
                            (stream.at as usize - buf.as_ptr() as usize) / 64,
                            expect_lines,
                            "stream first={first} pos={n_pos} neg={n_neg} per={per}"
                        );
                        for slot in 0..2 {
                            let mut got = [0i16; LANES];
                            unslice(acc.as_ptr().add(slot * BITS), got.as_mut_ptr());
                            for l in 0..LANES {
                                assert_eq!(
                                    got[l] as usize,
                                    want[slot][l] & 0x7fff,
                                    "first={first} pos={n_pos} neg={n_neg} ones={all_ones} slot={slot} lane={l}"
                                );
                            }
                        }
                    }
                }
            }
        }

        /// The vector output stage against the scalar reduction it replaced, on random
        /// counters (the full 15-bit range) and biases chosen so that every value fits, and its
        /// overflow report.
        #[test]
        fn bitfold_write_block_matches_scalar() {
            for l in 0..LANES {
                let (g, k, r) = (l / 64, l % 64 / 16, l % 16);
                assert_eq!(word_of(l), 64 * g + 4 * (r ^ 7) + k, "lane {l}");
            }
            let mut x = 0x9E37_79B9_7F4A_7C15u64;
            let mut next = || {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x
            };
            unsafe {
                let zero = _mm512_setzero_si512();
                for round in 0..3 {
                    let mut acc = vec![zero; SLOTS * BITS + BITS];
                    for v in acc.iter_mut() {
                        let w: [u64; 8] = core::array::from_fn(|_| next());
                        *v = core::mem::transmute(w);
                    }
                    let mut counts = vec![[0i16; LANES]; SLOTS];
                    for s in 0..SLOTS {
                        unslice(acc.as_ptr().add(s * BITS), counts[s].as_mut_ptr());
                    }
                    // Slots s and their partner t: bias such that the reference fits i16.
                    let mut bias = [0i32; SLOTS];
                    for s in 0..SLOTS {
                        bias[s] = (next() % 32768) as i32;
                    }
                    if round > 0 {
                        for s in 0..81 {
                            // x - z = (a - b_s) - (c - b_t): keep it in range by matching biases
                            // to the counters' means.
                            bias[s] = 16384;
                            bias[162 + s] = 16384;
                            bias[81 + s] = 16384 + (next() % 8) as i32;
                        }
                    }
                    let fits = (0..81).all(|i| {
                        (0..LANES).all(|l| {
                            let (a, b, c) = (counts[i][l] as i32, counts[81 + i][l] as i32, counts[162 + i][l] as i32);
                            let lo = (a - bias[i]) - (c - bias[162 + i]);
                            let hi = (b - bias[81 + i]) + (c - bias[162 + i]);
                            i16::try_from(lo).is_ok() && i16::try_from(hi).is_ok()
                        })
                    });
                    let mut want = vec![RingElement::zero(Representation::Coefficients); LANES / 4];
                    if fits {
                        for i in 0..81 {
                            for l in 0..LANES {
                                let w = word_of(l);
                                let (a, b, c) = (counts[i][l] as i32, counts[81 + i][l] as i32, counts[162 + i][l] as i32);
                                want[w / 4].v[4 * i + w % 4] = ((a - bias[i]) - (c - bias[162 + i])) as i16;
                                want[w / 4].v[4 * (81 + i) + w % 4] = ((b - bias[81 + i]) + (c - bias[162 + i])) as i16;
                            }
                        }
                    }
                    let mut got: Vec<RingElement> = Vec::with_capacity(LANES / 4);
                    let mut scratch = vec![[0i16; LANES]; SLOTS];
                    let result = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| {
                        write_block(acc.as_ptr(), &mut scratch, &bias, got.as_mut_ptr());
                    }));
                    assert_eq!(result.is_ok(), fits, "round {round}: overflow report");
                    if fits {
                        got.set_len(LANES / 4);
                        assert_eq!(got, want, "round {round}");
                    }
                }
            }
        }

        // Independent schoolbook reduction, including the high terms requiring two reductions.
        fn scalar(words: &[B128], cs: &[ShortChallenge], column_words: usize) -> Vec<RingElement> {
            (0..column_words / 4).map(|r| {
                let mut raw = [0i32; 4 * (128 + 162)];
                for (j, c) in cs.iter().enumerate() {
                    for t in 0..c.weight {
                        let m = c.positions[t] as usize;
                        let sign = if ((c.signs >> t) & 1 != 0) ^ (m % 2 != 0) { -1 } else { 1 };
                        for k in 0..4 {
                            let w = words[j * column_words + 4 * r + k].0;
                            for p in 0..128 {
                                raw[4 * (p + m) + k] += sign * ((w >> p) & 1) as i32;
                            }
                        }
                    }
                }
                for d in (648..raw.len()).rev() {
                    let value = raw[d];
                    raw[d - 324] += value;
                    raw[d - 648] -= value;
                }
                let mut out = RingElement::zero(Representation::Coefficients);
                for (v, x) in out.v.iter_mut().zip(raw) { *v = i16::try_from(x).unwrap(); }
                out
            }).collect()
        }

        #[test]
        fn bitfold_matches_schoolbook_and_ntt() {
            let columns = (COL_GROUP + 2).next_multiple_of(2);
            let words = table(columns * LANES);
            let cs = challenges(columns);
            let exact = fold_words(&words, &cs, LANES, 2);
            assert_eq!(exact, scalar(&words, &cs, LANES));
            let multi = table(columns * 3 * LANES);
            assert_eq!(fold_words(&multi, &cs, 3 * LANES, 2), scalar(&multi, &cs, 3 * LANES));
            for q in [3889, 2917, 4861, 9721, 12637, 17497, 19441] {
                assert_eq!(exact, super::super::fold_witness_streaming(&words, columns, &cs, 4, q, 2), "q {q}");
            }
            // All degrees, both signs, all four X components, and zero/all-one input patterns.
            for sign in [0, 1] {
                let cs: Vec<_> = (0..162).map(|m| {
                    let mut c = ShortChallenge::zero();
                    c.positions[0] = m;
                    c.weight = 1;
                    c.signs = sign;
                    c
                }).collect();
                let words: Vec<_> = (0..cs.len() * LANES).map(|i| B128(if i % 7 == 0 { 0 } else { u128::MAX })).collect();
                assert_eq!(fold_words(&words, &cs, LANES, 2), scalar(&words, &cs, LANES));
            }
        }

        /// Teams of hyperthread siblings (eight workers on a 4-core, 2-thread CPU set) against two
        /// independent workers: shapes with split last blocks (equal and unequal parts, a short
        /// last group with odd column halves) and one without (a single group); then with one
        /// member stalled inside a half, which its sibling must leave rather than wait for.
        #[test]
        fn teams_match_independent_workers() {
            use std::sync::atomic::Ordering::Relaxed;
            let paired = crate::par::CorePlacement::for_sibling_pairs(8).is_some();
            for (columns, blocks) in [(4 * COL_GROUP + 7, 12), (2 * COL_GROUP + 7, 9), (20, 8), (3 * COL_GROUP, 32)] {
                let words = table(columns * blocks * LANES);
                let cs = challenges(columns);
                let one = fold_words(&words, &cs, blocks * LANES, 2);
                for workers in [8, 6, 4] {
                    assert!(fold_words(&words, &cs, blocks * LANES, workers) == one, "columns {columns} blocks {blocks} workers {workers}");
                    if workers == 8 && paired {
                        assert_eq!(super::super::FOLD_TEAMS.load(Relaxed), 4);
                    }
                }
                let mut wire = vec![0i32; blocks * 128 * crate::params::N];
                fold_words_into(&words, &cs, blocks * LANES, 8, &mut wire);
                for (i, e) in one.iter().enumerate() {
                    for j in 0..crate::params::N {
                        assert_eq!(wire[i * crate::params::N + j], e.v[j] as i32);
                    }
                }
                if !paired {
                    eprintln!("no 4-core x 2-thread placement here: teams not exercised");
                    continue;
                }
                for stalled in [3, 4] {
                    TEST_STALL_WORKER.store(stalled, Relaxed);
                    assert!(fold_words(&words, &cs, blocks * LANES, 8) == one, "stalled member {stalled}");
                    let detached = super::super::FOLD_DETACHED.load(Relaxed);
                    // The member sleeps only if it reached a fourth phase (a late runner may not).
                    let fired = TEST_STALL_WORKER.swap(0, Relaxed) == 0;
                    eprintln!("columns {} blocks {} stalled member {} fired {} detached {}{}", columns, blocks, stalled, fired, detached, super::super::fold_report(8));
                    if fired {
                        assert!(detached >= 1, "the stalled member's sibling did not leave the team");
                    }
                }
            }
        }

        /// A full-group team run takes the fixed fused phase helper for every ordinary phase.
        /// Compare it with the independent-worker path, including the final zero-column drain.
        #[test]
        fn fixed_team_phase_fusion_matches_independent_workers() {
            use std::sync::atomic::Ordering::Relaxed;
            if crate::par::CorePlacement::for_sibling_pairs(8).is_none() {
                eprintln!("no 4-core x 2-thread placement here: fixed team phase not exercised");
                return;
            }
            let (columns, blocks) = (3 * COL_GROUP, 8);
            let words = table(columns * blocks * LANES);
            let cs = challenges(columns);
            let independent = fold_words(&words, &cs, blocks * LANES, 2);
            let fused = fold_words(&words, &cs, blocks * LANES, 8);
            assert_eq!(fused, independent);
            assert_eq!(super::super::FOLD_TEAMS.load(Relaxed), 4);
        }

        #[test]
        #[ignore = "full 2^24-word timing; run explicitly on the box"]
        fn bitfold_bench_full() {
            let words = table(1 << 24);
            let cs = challenges(1024);
            let workers = crate::par::threads();
            let mut first: Option<Vec<RingElement>> = None;
            let mut times = Vec::new();
            for _ in 0..7 {
                let start = std::time::Instant::now();
                let v = fold_words(&words, &cs, 1 << 14, workers);
                times.push(start.elapsed().as_micros());
                if let Some(f) = &first { assert_eq!(&v, f); } else { first = Some(v); }
            }
            eprintln!("bitfold bench workers={} us={:?}", workers, times);
        }

        #[test]
        #[ignore = "full 2^24-word challenge instance; run explicitly on the box"]
        fn bitfold_full_instance_matches_streaming() {
            let words = table(1 << 24);
            let cs = challenges(1024);
            let mut exact = None;
            for (group, workers) in [(16, 4), (31, 4), (31, 2), (16, 2)] {
                let start = std::time::Instant::now();
                let v = match group {
                    16 => fold_config::<16, false, false>(&words, &cs, 1 << 14, workers, None),
                    31 => fold_config::<31, false, false>(&words, &cs, 1 << 14, workers, None),
                    _ => unreachable!(),
                };
                eprintln!("bitfold group={} workers={} exact_us={}", group, workers, start.elapsed().as_micros());
                if let Some(previous) = &exact {
                    assert_eq!(&v, previous);
                } else {
                    exact = Some(v);
                }
            }
            let start = std::time::Instant::now();
            let old = super::super::fold_witness_streaming(&words, 1024, &cs, 128, 3889, 4);
            eprintln!("bitfold ntt_us={}", start.elapsed().as_micros());
            assert_eq!(exact.unwrap(), old);
        }

        #[test]
        fn fill_pair_major_stack_and_heap_match_reference() {
            let mut t = Transcript::new(b"fill-pair-major-stack-heap");
            // Cover empty, stack path (GROUP = 16, 32 -> n = 448, 896 <= 1056), and heap fallback (48 -> n = 1344 > 1088).
            for ncols in [0usize, 1, 16, 32, 48] {
                let cs: Vec<_> = (0..ncols)
                    .map(|_| sample_short_challenge(&mut t, DEFAULT_WEIGHT, DEFAULT_BOUND).0)
                    .collect();
                let mut paired = Vec::with_capacity(ncols);
                let mut count_diff = [[0i32; PAIRS + 1]; 2];
                for c in &cs {
                    let (moved, removed) = lag81_pairs(c);
                    paired.push((moved, removed));
                    for idx in 0..c.weight {
                        if (removed >> idx) & 1 != 0 { continue; }
                        let is_moved = (moved >> idx) & 1 != 0;
                        let m = c.positions[idx] as usize + if is_moved { 162 } else { 0 };
                        let negative = ((c.signs >> idx) & 1 != 0) ^ (m % 2 != 0) ^ is_moved;
                        let end = (m + 128).min(SLOTS);
                        count_diff[negative as usize][m / 2] += 1;
                        count_diff[negative as usize][(end + 1) / 2] -= 1;
                        let wrap = (m + 128).saturating_sub(SLOTS);
                        if wrap != 0 {
                            count_diff[(!negative) as usize][0] += 1;
                            count_diff[(!negative) as usize][(wrap + 1) / 2] -= 1;
                        }
                    }
                }
                let mut offsets = [0usize; PAIRS + 1];
                let mut mid = [0usize; PAIRS];
                let mut count = [0i32; 2];
                for q in 0..PAIRS {
                    for (c, diff) in count.iter_mut().zip(&count_diff) { *c += diff[q]; }
                    let pos = (count[0] as usize).next_multiple_of(PAD_TO);
                    let neg = (count[1] as usize).next_multiple_of(PAD_TO);
                    mid[q] = offsets[q] + pos;
                    offsets[q + 1] = mid[q] + neg;
                }
                let total = offsets[PAIRS];
                let canary = 0xCAFEu16;
                let mut got = vec![canary; total + FILL_SLACK + 16];
                unsafe { fill_pair_major(&cs, &paired, &offsets, &mid, got.as_mut_ptr()) };
                // Canary past `total + FILL_SLACK` untouched.
                assert!(got[total + FILL_SLACK..].iter().all(|&x| x == canary));
                // Build exact term-by-term reference for every (q, sign).
                let mut want = [vec![Vec::<u16>::new(); PAIRS], vec![Vec::<u16>::new(); PAIRS]];
                for (j, c) in cs.iter().enumerate() {
                    let column = GUARD + j * STRIDE;
                    let (moved, removed) = paired[j];
                    for idx in 0..c.weight {
                        if (removed >> idx) & 1 != 0 { continue; }
                        let is_moved = (moved >> idx) & 1 != 0;
                        let m = c.positions[idx] as usize + if is_moved { 162 } else { 0 };
                        let negative = ((c.signs >> idx) & 1 != 0) ^ (m % 2 != 0) ^ is_moved;
                        let end = (m + 128).min(SLOTS);
                        let base = (8 * column).wrapping_sub(8 * m) as u16;
                        for q in m / 2..(end + 1) / 2 {
                            want[negative as usize][q].push(base.wrapping_add((16 * q) as u16));
                        }
                        let wrap = (m + 128).saturating_sub(SLOTS);
                        if wrap != 0 {
                            let wbase = (8 * (column + (end - m))) as u16;
                            for q in 0..(wrap + 1) / 2 {
                                want[(!negative) as usize][q].push(wbase.wrapping_add((16 * q) as u16));
                            }
                        }
                    }
                }
                for q in 0..PAIRS {
                    for s in 0..2 {
                        let (a, b) = if s == 0 { (offsets[q], mid[q]) } else { (mid[q], offsets[q + 1]) };
                        let mut g = got[a..b].to_vec();
                        let mut w = want[s][q].clone();
                        w.resize(b - a, 0);
                        g.sort_unstable();
                        w.sort_unstable();
                        assert_eq!(g, w, "ncols={ncols} q={q} s={s}");
                    }
                }
            }
        }

        #[test]
        fn precomputed_stream_per_matches_online_recurrence() {
            // Verify across 64 full groups (1024 challenges) plus sparse groups with zero-chunk
            // slot pairs that `group.stream_per` matches `run_team`'s exact online recurrence.
            let cs = challenges(64 * COL_GROUP);
            let (groups, _) = plan::<COL_GROUP>(&cs, 1);
            let mut extra = vec![ShortChallenge::zero(); COL_GROUP];
            extra[0].weight = 1;
            extra[0].positions[0] = 0;
            let (sparse_group, _) = plan_group::<COL_GROUP>(0, &extra);

            for (gi, group) in unsafe { groups.as_slice() }.iter().chain(core::iter::once(&sparse_group)).enumerate() {
                let columns = COL_GROUP / 2;
                let lines = (LANES / 4) * columns;
                let chunks_of = |q: usize| {
                    (group.mid[q] - group.offsets[q]) as usize / 32 + (group.offsets[q + 1] - group.mid[q]) as usize / 32
                };
                // Simulate the exact pointer-based `Stream` advance that `accumulate_pair` performs.
                let dummy = vec![0u8; LANES * core::mem::size_of::<B128>()];
                for h in 0..2 {
                    let pairs = (h..PAIRS).step_by(2);
                    let chunks: usize = pairs.clone().map(chunks_of).sum();
                    let (mut sliced, mut requested) = (0usize, 0usize);
                    let mut stream = Stream::none();
                    let (mut chunks_done, mut lines_done) = (0usize, 0usize);
                    for q in pairs {
                        let ahead = if h == 1 && sliced == 0 { 1 } else { STREAM_AHEAD };
                        if sliced < columns && stream.at >= stream.end && (requested == columns || requested >= sliced + ahead) {
                            sliced = requested;
                        }
                        if stream.at >= stream.end && requested < columns && requested < sliced + STREAM_AHEAD {
                            stream.at = dummy.as_ptr() as *const i8;
                            stream.end = unsafe { stream.at.add(LANES * core::mem::size_of::<B128>()) };
                            requested += 1;
                        }
                        let here = chunks_of(q);
                        if here != 0 {
                            let target = (lines * (chunks_done + here) * 9).div_ceil(chunks * 8).min(lines);
                            stream.per = target.saturating_sub(lines_done).div_ceil(here).min(STREAM_MAX);
                            chunks_done += here;
                        }
                        assert_eq!(
                            group.stream_per[q] as usize, stream.per,
                            "group={gi} h={h} q={q} here={here}"
                        );
                        let before = stream.at as usize;
                        for _ in 0..here {
                            if stream.at < stream.end {
                                let n = stream.per.min((stream.end as usize - stream.at as usize) / 64);
                                stream.at = unsafe { stream.at.add(64 * n) };
                            }
                        }
                        lines_done += (stream.at as usize - before) / 64;
                    }
                }
            }
        }

        #[test]
        fn accumulate_pair_branchless_tail_and_flush_exact() {
            unsafe {
                let mut state = 0x517c_c1b7_2722_0a95u64;
                let mut next = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                let zero = _mm512_setzero_si512();
                let nplanes = 66usize;
                let mut planes = vec![zero; nplanes];
                for p in 1..nplanes {
                    let words: [u64; 8] = core::array::from_fn(|_| next());
                    planes[p] = _mm512_loadu_si512(words.as_ptr() as *const __m512i);
                }
                let mut term_pool = Vec::with_capacity(256);
                for _ in 0..256 {
                    term_pool.push((8 * (1 + (next() as usize % (nplanes - 2)))) as u16);
                }
                let lens: [usize; 17] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 128];
                let mut acc_fast = vec![zero; 2 * BITS];
                let mut acc_ref = vec![zero; 2 * BITS];
                let mut out_fast = [[0i16; LANES]; 2];
                let mut out_ref = [[0i16; LANES]; 2];
                for &plen in &lens {
                    for &nlen in &lens {
                        let pos = &term_pool[..plen];
                        let neg = &term_pool[128..128 + nlen];
                        // Test FIRST = true from poisoned memory (including bits 6..BITS).
                        let poison = _mm512_set1_epi64(0x5555_aaaa_3333_ccccu64 as i64);
                        acc_fast.fill(poison);
                        acc_ref.fill(poison);
                        accumulate_pair::<true>(planes.as_ptr(), pos, neg, acc_fast.as_mut_ptr(), &mut Stream::none());
                        accumulate_pair_general::<true>(planes.as_ptr(), pos, neg, acc_ref.as_mut_ptr(), &mut Stream::none());
                        for slot in 0..2 {
                            unslice(acc_fast.as_ptr().add(slot * BITS), out_fast[slot].as_mut_ptr());
                            unslice(acc_ref.as_ptr().add(slot * BITS), out_ref[slot].as_mut_ptr());
                            assert_eq!(out_fast[slot], out_ref[slot], "FIRST=true plen={plen} nlen={nlen} slot={slot}");
                        }
                        // Test FIRST = false with high-bit carry ripple across bits 6..=14 (asymmetric even/odd).
                        for b in 0..BITS {
                            let w0: [u64; 8] = core::array::from_fn(|i| {
                                if b == BITS - 1 { 0 } else if i == 0 { u64::MAX } else if b >= 6 && b <= 13 { next() | 0x0f0f_0f0f_0f0f_0f0f } else { next() }
                            });
                            let w1: [u64; 8] = core::array::from_fn(|i| {
                                if b == BITS - 1 { 0 } else if i == 7 { u64::MAX } else if b >= 6 && b <= 10 { next() } else { 0 }
                            });
                            let v0 = _mm512_loadu_si512(w0.as_ptr() as *const __m512i);
                            let v1 = _mm512_loadu_si512(w1.as_ptr() as *const __m512i);
                            acc_fast[b] = v0;
                            acc_ref[b] = v0;
                            acc_fast[BITS + b] = v1;
                            acc_ref[BITS + b] = v1;
                        }
                        accumulate_pair::<false>(planes.as_ptr(), pos, neg, acc_fast.as_mut_ptr(), &mut Stream::none());
                        accumulate_pair_general::<false>(planes.as_ptr(), pos, neg, acc_ref.as_mut_ptr(), &mut Stream::none());
                        for slot in 0..2 {
                            unslice(acc_fast.as_ptr().add(slot * BITS), out_fast[slot].as_mut_ptr());
                            unslice(acc_ref.as_ptr().add(slot * BITS), out_ref[slot].as_mut_ptr());
                            assert_eq!(out_fast[slot], out_ref[slot], "FIRST=false plen={plen} nlen={nlen} slot={slot}");
                        }
                    }
                }
            }
        }

        #[test]
        fn write_acc_nomemset_matches_write_block_full_and_split() {
            unsafe {
                let mut state = 0x6a09_e667_bb67_ae85u64;
                let mut next = || {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state
                };
                let zero = _mm512_setzero_si512();
                let mut acc = vec![zero; SLOTS * BITS];
                let mut bias = [0i32; SLOTS];
                for case in 0..4 {
                    for s in 0..SLOTS {
                        let mut lanes = [0u16; LANES];
                        bias[s] = match case {
                            0 => 0,
                            1 => 16384,
                            2 => if s < 162 { 16383 } else { 16384 },
                            _ => (next() % 12000) as i32,
                        };
                        for lane in 0..LANES {
                            lanes[lane] = match case {
                                0 => 0,
                                1 => if s < 81 { 32767 } else if s < 162 { 0 } else { 0 },
                                2 => if s < 81 { 0 } else if s < 162 { 32767 } else { 32767 },
                                _ => (next() % 16000) as u16,
                            };
                        }
                        for b in 0..BITS {
                            let mut w = [0u64; 8];
                            for lane in 0..LANES {
                                if ((lanes[lane] >> b) & 1) != 0 {
                                    w[lane / 64] |= 1u64 << (lane % 64);
                                }
                            }
                            acc[s * BITS + b] = _mm512_loadu_si512(w.as_ptr() as *const __m512i);
                        }
                    }
                    let mut counts = vec![[0i16; LANES]; SLOTS];
                    let mut want = vec![RingElement::zero(Representation::Coefficients); LANES / 4];
                    write_block(acc.as_ptr(), &mut counts, &bias, want.as_mut_ptr());

                    // RingElement output: full and split (0..80, 80..OUT_SLOTS crossing s=80/81).
                    for split in [false, true] {
                        let mut got = vec![RingElement::zero(Representation::Ntt); LANES / 4];
                        for e in &mut got {
                            e.v.fill(0x5a5a);
                        }
                        if split {
                            write_acc::<false>(acc.as_ptr(), &bias, got.as_mut_ptr() as usize, 0..80);
                            write_acc::<false>(acc.as_ptr(), &bias, got.as_mut_ptr() as usize, 80..OUT_SLOTS);
                        } else {
                            write_acc::<false>(acc.as_ptr(), &bias, got.as_mut_ptr() as usize, 0..OUT_SLOTS);
                        }
                        for e in 0..LANES / 4 {
                            assert_eq!(got[e].representation, Representation::Coefficients);
                            assert_eq!(got[e].v, want[e].v, "case={case} split={split} e={e}");
                        }
                    }

                    // Wire i32 output: full and split with poisoned guard sentinels.
                    let n_elems = LANES / 4;
                    let total = n_elems * crate::params::N;
                    for split in [false, true] {
                        let sentinel = 0x1357_2468i32;
                        let mut guarded = vec![sentinel; total + 32];
                        let base = guarded.as_mut_ptr().add(16) as usize;
                        if split {
                            write_acc::<true>(acc.as_ptr(), &bias, base, 0..80);
                            write_acc::<true>(acc.as_ptr(), &bias, base, 80..OUT_SLOTS);
                        } else {
                            write_acc::<true>(acc.as_ptr(), &bias, base, 0..OUT_SLOTS);
                        }
                        assert!(guarded[..16].iter().all(|&x| x == sentinel));
                        assert!(guarded[16 + total..].iter().all(|&x| x == sentinel));
                        for e in 0..n_elems {
                            for k in 0..crate::params::N {
                                assert_eq!(
                                    guarded[16 + e * crate::params::N + k],
                                    want[e].v[k] as i32,
                                    "wire case={case} split={split} e={e} k={k}"
                                );
                            }
                        }
                    }
                }
            }
        }

        #[test]
        fn fused_plan_dispatch_matches_independent_and_heap_fallback() {
            // Cover: (a) jobs < workers (1 group across 8 workers so 7 workers run 0 plan groups),
            // (b) multi-group full + partial shapes, (c) GROUP = 31 triggering `plan_group_into_heap`
            // (`cap = 31 * 28 + 32 > PLAN_STACK_CAP`), in both RingElement and wire i32 modes.
            for (columns, blocks) in [(12usize, 8usize), (COL_GROUP, 8), (3 * COL_GROUP + 5, 8)] {
                let words = table(columns * blocks * LANES);
                let cs = challenges(columns);
                let want = fold_config::<COL_GROUP, false, false>(&words, &cs, blocks * LANES, 1, None);
                for workers in [1usize, 4, 8] {
                    let got = fold_words(&words, &cs, blocks * LANES, workers);
                    assert!(got == want, "columns={columns} blocks={blocks} workers={workers}");
                    let mut wire = vec![0i32; blocks * (LANES / 4) * crate::params::N];
                    fold_words_into(&words, &cs, blocks * LANES, workers, &mut wire);
                    for (i, e) in want.iter().enumerate() {
                        for j in 0..crate::params::N {
                            assert_eq!(wire[i * crate::params::N + j], e.v[j] as i32);
                        }
                    }
                }
            }
            // Heap fallback (`cap > PLAN_STACK_CAP`) via GROUP = 31 on both fused-paired and serial paths.
            let columns = 31 * 2 + 5;
            let blocks = 8;
            let words = table(columns * blocks * LANES);
            let cs = challenges(columns);
            let want = fold_config::<31, false, false>(&words, &cs, blocks * LANES, 1, None);
            let got = fold_config::<31, true, false>(&words, &cs, blocks * LANES, 8, None);
            assert!(got == want, "GROUP=31 heap-fallback fused dispatch mismatch");
            let mut wire = vec![0i32; blocks * (LANES / 4) * crate::params::N];
            fold_config::<31, true, true>(&words, &cs, blocks * LANES, 8, Some(&mut wire));
            for (i, e) in want.iter().enumerate() {
                for j in 0..crate::params::N {
                    assert_eq!(wire[i * crate::params::N + j], e.v[j] as i32);
                }
            }
        }
    }

}

#[cfg(test)]mod wire_api_tests {
    use super::*;
    use crate::challenge::{sample_short_challenge, Transcript, DEFAULT_WEIGHT, DEFAULT_BOUND};
    #[test]fn supplied_wire_matches_integer_fold_and_preserves_fallback() {
        let mut state=0x234598734u64;
        let mut next=||{state^=state<<13;state^=state>>7;state^=state<<17;state};
        for columns in [1usize,2,31,32,33,34,65] { for blocks in [1usize,3] {
            let mut t=Transcript::new(b"fold-wire-shape");
            let cs:Vec<_>=(0..columns).map(|_|sample_short_challenge(&mut t,DEFAULT_WEIGHT,DEFAULT_BOUND).0).collect();
            let words:Vec<B128>=(0..columns*512*blocks).map(|_|B128(next()as u128|((next()as u128)<<64))).collect();
            let old=fold_witness_bitsliced(&words,columns,&cs,4*blocks,9721,8);
            for workers in [1usize,8] {
                let mut guarded=vec![0x12345678;old.len()*N+10];
                assert!(fold_witness_bitsliced_into(&words,columns,&cs,4*blocks,workers,&mut guarded[5..5+old.len()*N]));
                assert!(guarded[..5].iter().chain(guarded[5+old.len()*N..].iter()).all(|&x|x==0x12345678));
                for(i,e)in old.iter().enumerate(){for j in 0..N{assert_eq!(guarded[5+i*N+j],e.v[j]as i32);}}
            }
        }}
        let mut c=ShortChallenge::zero();c.weight=1;
        let words=vec![B128(0);128];let mut dst=vec![0x12345678;32*N];
        assert!(!fold_witness_bitsliced_into(&words,1,&[c],1,1,&mut dst));
        assert!(dst.iter().all(|&x|x==0x12345678));
    }

    #[test]
    fn fused_transcript_fold_matches_separate_challenges_and_advances_transcript() {
        let mut state = 0x71c3_95a1_4e2b_d807u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for &(columns, blocks) in &[(7usize, 4usize), (16, 4), (50, 6), (64, 4)] {
            let words: Vec<B128> = (0..columns * 512 * blocks)
                .map(|_| B128(next() as u128 | ((next() as u128) << 64)))
                .collect();
            let mut base_t = Transcript::new(b"fused-transcript-fold");
            base_t.absorb_u64(columns as u64);
            base_t.absorb_u64(blocks as u64);

            let mut ref_t = base_t.clone();
            let cs = crate::challenge::sample_short_challenges_parallel(
                &mut ref_t,
                columns,
                DEFAULT_WEIGHT,
                DEFAULT_BOUND,
                4,
            );
            let mut want = vec![0i32; blocks * 128 * N];
            assert!(fold_witness_bitsliced_into(&words, columns, &cs, 4 * blocks, 4, &mut want));
            let want_after = ref_t.sample_b128(b"after-fold", 4);

            for workers in [1usize, 3, 4, 8] {
                let mut fused_t = base_t.clone();
                let mut got = vec![0x5a5a_5a5ai32; blocks * 128 * N + 8];
                assert!(fold_witness_bitsliced_from_transcript_into(
                    &words,
                    columns,
                    &mut fused_t,
                    DEFAULT_WEIGHT,
                    DEFAULT_BOUND,
                    4 * blocks,
                    workers,
                    &mut got[4..4 + blocks * 128 * N],
                ));
                assert!(got[..4].iter().chain(got[4 + blocks * 128 * N..].iter()).all(|&x| x == 0x5a5a_5a5a));
                assert_eq!(&got[4..4 + blocks * 128 * N], want.as_slice(), "cols={columns} blocks={blocks} workers={workers}");
                assert_eq!(fused_t.sample_b128(b"after-fold", 4), want_after, "transcript state mismatch");
            }
        }
        // Fallback path leaves transcript and dst untouched.
        let mut t = Transcript::new(b"fused-fallback");
        let before = t.clone().sample_b128(b"check", 2);
        let words = vec![B128(0); 128];
        let mut dst = vec![0x1234_5678i32; 32 * N];
        assert!(!fold_witness_bitsliced_from_transcript_into(&words, 1, &mut t, DEFAULT_WEIGHT, DEFAULT_BOUND, 1, 4, &mut dst));
        assert!(dst.iter().all(|&x| x == 0x1234_5678));
        assert_eq!(t.sample_b128(b"check", 2), before);
    }
}
