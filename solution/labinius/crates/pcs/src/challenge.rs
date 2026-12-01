//! Short challenges over the 3^5-th cyclotomic ring `R_162 = Z[Z]/Phi_243(Z)`,
//! `Phi_243(Z) = Z^162 + Z^81 + 1`, and the blake3 transcript that samples them.
//!
//! A challenge is a weight-`w` *signed* element of `R_162`: `w` of the 162 coefficients are `+-1`
//! and the rest are zero, stored sparsely as the sorted positions and a sign per position.
//! Sampling is uniform over the weight-`w` position sets (a partial Fisher-Yates driven by the
//! transcript's XOF), each candidate is signed, and the pair is rejected until the challenge is
//! *short in the canonical embedding*:
//!
//! ```text
//!     max_u |c(zeta^u)|^2 <= bound^2,     zeta = exp(2 pi i / 243), gcd(u, 3) = 1,
//! ```
//!
//! the 162 primitive 243-rd roots of unity. That quantity — [`canonical_inf_norm_sq`] — is the
//! squared operator norm of multiplication by `c` on `R_162 (x) C` *in the canonical embedding*.
//! The power basis of a power-of-three conductor is not orthogonal there, so the expansion factor
//! on coefficient vectors that a security argument uses is `sqrt(3)` times the canonical bound —
//! `sqrt(3) * 12 = 20.78` at the default, not `12`. The default is `weight = 28`, `bound = 12`.
//!
//! The signs are not drawn from the transcript: they are a keyed blake3 hash of the candidate's
//! own position set ([`ShortChallenge::signed`]), a public map that leaves the sampler's
//! randomness, the number of squeezes and the wire untouched. It is applied to the candidate
//! *before* the bound is tested, because `Z^162 = -Z^81 - 1` mixes coefficients sign-dependently
//! and the accepted challenge is the signed one. Signs exist because the sum `C = sum_j c_j` over
//! a round's `r` challenges is the offset the fold carries: with `0/1` coefficients its
//! coefficients grow like `r`, with zero-mean ones like `sqrt(r)`.
//!
//! ```no_run
//! use labinius::challenge::{sample_short_challenge, Transcript, DEFAULT_BOUND, DEFAULT_WEIGHT};
//! # use labinius::ring::PowerOfThreeRingElementWithLimbs;
//! # let commitment = [PowerOfThreeRingElementWithLimbs::zero(2)];
//! let mut t = Transcript::new(b"labinius/example");
//! t.absorb_elements(&commitment);
//! let (c, attempts) = sample_short_challenge(&mut t, DEFAULT_WEIGHT, DEFAULT_BOUND);
//! ```
use crate::fields::scalar::{B128, F162};
use crate::ring::{PowerOfThreeRingElementWithLimbs, N162};
use blake3::hazmat::{self, ChainingValue, HasherExt, Mode};
use blake3::Hasher;
use core::arch::x86_64::*;
use std::f64::consts::PI;
use std::sync::LazyLock;

/// Conductor of the small ring: the challenge is evaluated at primitive 243-rd roots of unity.
pub const CONDUCTOR243: usize = 243;

/// Largest weight a [`ShortChallenge`] can hold.
pub const MAX_WEIGHT: usize = 32;

/// The weight the crate samples at unless told otherwise.
pub const DEFAULT_WEIGHT: usize = 28;

/// The default canonical-embedding bound: `max_u |c(zeta^u)|^2 <= 12^2 = 144`.
pub const DEFAULT_BOUND: f64 = 12.0;

// =============================================================================================
// transcript
// =============================================================================================

/// The blake3 hash of the absorbed byte stream, kept as blake3's own tree: a plain [`Hasher`]
/// while the stream is absorbed in order; after [`Stream::update_parallel`], the chaining values
/// of the complete subtrees a prefix of the stream splits into, largest first, and a hasher for
/// the rest of the stream from that prefix's end. Either form finalizes to the hash of the same
/// bytes absorbed by one `Hasher` (`blake3::hazmat` is the tree's public interface).
#[derive(Clone)]
struct Stream {
    /// `left[..depth]`: the chaining values of the complete subtrees covering `0 .. offset`; their
    /// sizes are the set bits of `offset`, from the top.
    left: [ChainingValue; MAX_DEPTH],
    depth: usize,
    /// Bytes covered by `left`: a multiple of `CHUNK_LEN`, zero exactly when `depth` is.
    offset: u64,
    /// The stream from `offset` on (with that input offset when it is not zero). When `depth > 0`
    /// it holds at least one byte whenever the stream is finalized, and never more than the
    /// smallest left subtree: the lowest set bit of `offset`, the largest subtree blake3's tree
    /// has at that offset.
    tail: Hasher,
}

/// Levels of blake3's tree over a stream of at most `2^64` bytes in `2^10`-byte chunks.
const MAX_DEPTH: usize = 54;
const PIECE: u64 = 64 * CHUNK_LEN;
const CHUNK_LEN: u64 = blake3::CHUNK_LEN as u64;

#[inline]
fn low_bit(x: u64) -> u64 {
    x & x.wrapping_neg()
}

impl Stream {
    fn new() -> Self {
        Stream {
            left: [[0u8; 32]; MAX_DEPTH],
            depth: 0,
            offset: 0,
            tail: Hasher::new(),
        }
    }

    /// Bytes of the smallest left subtree, which bounds the tail (`depth > 0`).
    #[inline]
    fn lowest(&self) -> u64 {
        low_bit(self.offset)
    }

    fn update(&mut self, mut bytes: &[u8]) {
        if self.depth == 0 {
            self.tail.update(bytes);
            return;
        }
        loop {
            let room = (self.lowest() - self.tail.count()) as usize;
            if bytes.len() <= room {
                self.tail.update(bytes);
                return;
            }
            // The tail fills to a complete subtree as large as the smallest left one, and more
            // input follows: it merges into the left subtrees like a carry into the set bits of
            // `offset`, as non-root parents.
            let (now, rest) = bytes.split_at(room);
            self.tail.update(now);
            let x = self.offset;
            let mut size = self.lowest();
            let mut cv = self.tail.finalize_non_root();
            while x & size != 0 {
                self.depth -= 1;
                cv = hazmat::merge_subtrees_non_root(&self.left[self.depth], &cv, Mode::Hash);
                size <<= 1;
            }
            self.left[self.depth] = cv;
            self.depth += 1;
            self.offset = x + low_bit(x);
            self.tail = Hasher::new();
            self.tail.set_input_offset(self.offset);
            bytes = rest;
        }
    }

    /// The root output of the stream: the tail as the rightmost subtree under the left ones.
    fn finalize_xof(&self) -> blake3::OutputReader {
        if self.depth == 0 {
            return self.tail.finalize_xof();
        }
        let mut right = self.tail.finalize_non_root();
        for i in (1..self.depth).rev() {
            right = hazmat::merge_subtrees_non_root(&self.left[i], &right, Mode::Hash);
        }
        hazmat::merge_subtrees_root_xof(&self.left[0], &right, Mode::Hash)
    }

    fn parallel_plan(&self, len: usize, threads: usize) -> Option<(Vec<(u64, u64)>, Vec<(usize, u64)>, u64)> {
        let head = self.tail.count();
        if self.depth != 0 || threads <= 1 || head >= PIECE || (len as u64) < 4 * PIECE {
            return None;
        }
        let end = head + len as u64;
        let x = (end - 1) / CHUNK_LEN * CHUNK_LEN;
        let mut subtrees = Vec::new();
        let mut pieces = Vec::new();
        let mut at = 0u64;
        for bit in (0..64).rev() {
            let size = 1u64 << bit;
            if x & size == 0 {
                continue;
            }
            let piece = size.min(PIECE);
            subtrees.push((pieces.len(), size / piece));
            for k in 0..size / piece {
                pieces.push((at + k * piece, piece));
            }
            at += size;
        }
        debug_assert_eq!(at, x);
        Some((pieces, subtrees, x))
    }

    fn piece_cv(&self, piece: &[u8], start: u64) -> ChainingValue {
        if start == 0 {
            let mut h = self.tail.clone();
            h.update(piece);
            h.finalize_non_root()
        } else {
            let mut h = Hasher::new();
            h.set_input_offset(start);
            h.update(piece);
            h.finalize_non_root()
        }
    }

    fn update_parallel(&mut self, bytes: &[u8], threads: usize) {
        self.update_parallel_with(bytes, threads, &|_| None)
    }

    fn update_parallel_with(&mut self, bytes: &[u8], threads: usize, known: &(dyn Fn(usize) -> Option<ChainingValue> + Sync)) {
        let head = self.tail.count();
        let Some((pieces, subtrees, x)) = self.parallel_plan(bytes.len(), threads) else {
            return self.update(bytes);
        };
        let mut cvs: Vec<Option<ChainingValue>> = (0..pieces.len()).map(|i| known(i)).collect();
        let missing: Vec<usize> = cvs
            .iter()
            .enumerate()
            .filter_map(|(i, cv)| cv.is_none().then_some(i))
            .collect();
        if !missing.is_empty() {
            let this = &*self;
            let computed = crate::par::pool().map(missing.len(), |m| {
                let i = missing[m];
                let (start, len) = pieces[i];
                this.piece_cv(&bytes[(start.max(head) - head) as usize..(start + len - head) as usize], start)
            });
            for (i, cv) in missing.into_iter().zip(computed) {
                cvs[i] = Some(cv);
            }
        }
        let mut left = [[0u8; 32]; MAX_DEPTH];
        let mut level: Vec<ChainingValue> = Vec::new();
        for (d, &(first, count)) in subtrees.iter().enumerate() {
            // Aligned siblings merge pairwise up to the subtree's root; more input follows.
            level.clear();
            level.extend(
                cvs[first..first + count as usize]
                    .iter()
                    .map(|cv| cv.expect("every piece cv computed")),
            );
            let mut n = level.len();
            while n > 1 {
                for j in 0..n / 2 {
                    level[j] = hazmat::merge_subtrees_non_root(&level[2 * j], &level[2 * j + 1], Mode::Hash);
                }
                n /= 2;
            }
            left[d] = level[0];
        }
        let mut tail = Hasher::new();
        tail.set_input_offset(x);
        tail.update(&bytes[(x - head) as usize..]);
        *self = Stream {
            left,
            depth: subtrees.len(),
            offset: x,
            tail,
        };
    }
}

/// Precomputed piece schedule and prefix hasher for hashing a parallel transcript absorb
/// piecemeal (without re-cloning the full transcript stream or re-allocating the plan per piece).
pub struct ParallelPiecePlan {
    head_tail: Hasher,
    head: u64,
    pieces: Vec<(u64, u64)>,
}

impl ParallelPiecePlan {
    pub fn len(&self) -> usize {
        self.pieces.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pieces.is_empty()
    }

    pub fn byte_ranges(&self) -> Vec<core::ops::Range<usize>> {
        let head = self.head;
        self.pieces
            .iter()
            .map(|&(start, n)| (start.max(head) - head) as usize..(start + n - head) as usize)
            .collect()
    }

    pub fn piece_cv(&self, i: usize, piece: &[u8]) -> [u8; 32] {
        let (start, n) = self.pieces[i];
        assert_eq!(
            piece.len() as u64,
            start + n - start.max(self.head),
            "the piece's bytes"
        );
        if start == 0 {
            let mut h = self.head_tail.clone();
            h.update(piece);
            h.finalize_non_root()
        } else {
            let mut h = Hasher::new();
            h.set_input_offset(start);
            h.update(piece);
            h.finalize_non_root()
        }
    }
}

/// A blake3 Fiat-Shamir transcript: absorb, then derive.
///
/// Every derivation clones the absorbing state, appends a per-transcript sample counter and a
/// label, and reads from the resulting extendable output, so two samples from the same transcript
/// are independent, a sample is bound to everything absorbed before it, and the whole thing is a
/// deterministic function of the absorbed bytes.
#[derive(Clone)]
pub struct Transcript {
    state: Stream,
    counter: u64,
}

impl Transcript {
    /// A fresh transcript whose state starts at the domain string `domain`.
    pub fn new(domain: &[u8]) -> Self {
        let mut state = Stream::new();
        state.update(&(domain.len() as u64).to_le_bytes());
        state.update(domain);
        Transcript { state, counter: 0 }
    }

    /// [`absorb_bytes`](Self::absorb_bytes), with a large input hashed on up to `threads`
    /// runners of the pool: the same transcript, bit for bit (blake3 is a tree hash; the
    /// complete subtrees are hashed separately and merged as a sequential hasher merges them).
    pub fn absorb_bytes_parallel(&mut self, bytes: &[u8], threads: usize) {
        self.state.update(&(bytes.len() as u64).to_le_bytes());
        self.state.update_parallel(bytes, threads);
    }

    pub fn parallel_pieces(&self, len: usize, threads: usize) -> Vec<core::ops::Range<usize>> {
        let mut state = self.state.clone();
        state.update(&(len as u64).to_le_bytes());
        let head = state.tail.count();
        match state.parallel_plan(len, threads) {
            Some((pieces, _, _)) => pieces.iter().map(|&(start, n)| (start.max(head) - head) as usize..(start + n - head) as usize).collect(),
            None => Vec::new(),
        }
    }

    pub fn parallel_piece_cv(&self, len: usize, threads: usize, i: usize, piece: &[u8]) -> [u8; 32] {
        let mut state = self.state.clone();
        state.update(&(len as u64).to_le_bytes());
        let head = state.tail.count();
        let (pieces, _, _) = state.parallel_plan(len, threads).expect("a parallel absorb");
        let (start, n) = pieces[i];
        assert_eq!(piece.len() as u64, start + n - start.max(head), "the piece's bytes");
        state.piece_cv(piece, start)
    }

    pub fn parallel_piece_plan(&self, len: usize, threads: usize) -> Option<ParallelPiecePlan> {
        let mut state = self.state.clone();
        state.update(&(len as u64).to_le_bytes());
        let head = state.tail.count();
        let (pieces, _, _) = state.parallel_plan(len, threads)?;
        Some(ParallelPiecePlan {
            head_tail: state.tail,
            head,
            pieces,
        })
    }

    pub fn absorb_bytes_parallel_with(&mut self, bytes: &[u8], threads: usize, known: &(dyn Fn(usize) -> Option<[u8; 32]> + Sync)) {
        self.state.update(&(bytes.len() as u64).to_le_bytes());
        self.state.update_parallel_with(bytes, threads, known);
    }

    /// Absorb raw bytes, length-prefixed so that concatenations cannot collide.
    pub fn absorb_bytes(&mut self, bytes: &[u8]) {
        self.state.update(&(bytes.len() as u64).to_le_bytes());
        self.state.update(bytes);
    }

    /// Absorb an integer (little-endian).
    pub fn absorb_u64(&mut self, x: u64) {
        self.state.update(&x.to_le_bytes());
    }

    /// Absorb ring elements as their raw little-endian `i16` slots, limb after limb: 324 bytes
    /// per limb and element (648 for the default two-limb key).
    pub fn absorb_elements(&mut self, elements: &[PowerOfThreeRingElementWithLimbs]) {
        self.state.update(&(elements.len() as u64).to_le_bytes());
        let mut buf = vec![0u8; 2 * N162 * elements.first().map_or(0, |e| e.len())];
        for e in elements {
            for (k, limb) in e.limbs.iter().enumerate() {
                for (s, &x) in limb.v.iter().enumerate() {
                    buf[2 * (k * N162 + s)..2 * (k * N162 + s) + 2]
                        .copy_from_slice(&x.to_le_bytes());
                }
            }
            self.state.update(&buf);
        }
    }

    /// Fill `out` with the XOF output of the current state under `label`, then advance the sample
    /// counter, so the next derivation is independent.
    pub fn fill(&mut self, label: &[u8], out: &mut [u8]) {
        self.reader(label).fill(out);
    }

    pub fn absorb_f162(&mut self, xs: &[F162]) {
        self.absorb_u64(xs.len() as u64);
        self.update_f162_limbs(xs);
    }

    /// Row evaluations frame the same limbs with a byte count.
    pub(crate) fn absorb_f162_bytes(&mut self, xs: &[F162]) {
        self.absorb_u64(xs.len() as u64 * 24);
        self.update_f162_limbs(xs);
    }

    fn update_f162_limbs(&mut self, xs: &[F162]) {
        #[cfg(target_endian = "little")]
        {
            const { assert!(core::mem::size_of::<F162>() == 24) };
            // F162 is repr(C) with one [u64; 3] field, so every byte belongs to
            // an initialized limb. The shared byte view lasts only for this update.
            let bytes = unsafe {
                core::slice::from_raw_parts(xs.as_ptr().cast::<u8>(), core::mem::size_of_val(xs))
            };
            self.state.update(bytes);
        }
        #[cfg(target_endian = "big")]
        for x in xs {
            for limb in x.0 {
                self.state.update(&limb.to_le_bytes());
            }
        }
    }

    pub fn absorb_b128(&mut self, xs: &[B128]) {
        self.state.update(&(xs.len() as u64).to_le_bytes());
        for x in xs {
            self.state.update(&x.0.to_le_bytes());
        }
    }

    /// `n` uniform `F162`: three little-endian `u64` each, the top one cut to 34 bits.
    pub fn sample_f162(&mut self, label: &[u8], n: usize) -> Vec<F162> {
        let mut bytes = vec![0u8; 24 * n];
        self.fill(label, &mut bytes);
        bytes
            .chunks_exact(24)
            .map(|c| {
                let limb = |i: usize| u64::from_le_bytes(c[8 * i..8 * i + 8].try_into().unwrap());
                F162([limb(0), limb(1), limb(2) & ((1 << 34) - 1)])
            })
            .collect()
    }

    pub fn sample_b128(&mut self, label: &[u8], n: usize) -> Vec<B128> {
        let mut bytes = vec![0u8; 16 * n];
        self.fill(label, &mut bytes);
        bytes
            .chunks_exact(16)
            .map(|c| B128(u128::from_le_bytes(c.try_into().unwrap())))
            .collect()
    }

    /// The same derivation as [`fill`](Self::fill), as a stream — for samplers that consume a
    /// number of bytes they do not know in advance.
    fn reader(&mut self, label: &[u8]) -> blake3::OutputReader {
        let out = self.reader_at(label, 0);
        self.counter += 1;
        out
    }
}

/// A buffered view of one XOF derivation.
struct Xof {
    reader: blake3::OutputReader,
    buf: [[u8; 2]; 128],
    pos: usize,
    first: bool,
}

impl Xof {
    fn new(reader: blake3::OutputReader) -> Self {
        Xof {
            reader,
            buf: [[0u8; 2]; 128],
            pos: 128,
            first: true,
        }
    }
    #[inline]
    fn u16(&mut self) -> u16 {
        if self.pos == self.buf.len() {
            self.pos = if self.first {
                self.first = false;
                self.buf.len() - blake3::BLOCK_LEN / 2
            } else {
                0
            };
            self.reader.fill(self.buf[self.pos..].as_flattened_mut());
        }
        let x = u16::from_le_bytes(self.buf[self.pos]);
        self.pos += 1;
        x
    }
    #[inline]
    fn below(&mut self, n: u16) -> u16 {
        let (limit, magic) = DIVIDE[n as usize];
        loop {
            let r = self.u16() as u32;
            if r < limit {
                let q = ((r as u64 * magic) >> 32) as u32;
                return (r - q * n as u32) as u16;
            }
        }
    }
}

const DIVIDE: [(u32, u64); N162 + 1] = {
    let mut t = [(0u32, 0u64); N162 + 1];
    let mut n = 1;
    while n <= N162 {
        t[n] = (
            ((u16::MAX as u32 + 1) / n as u32) * n as u32,
            (1u64 << 32) / n as u64 + 1,
        );
        n += 1;
    }
    t
};

// =============================================================================================
// the challenge
// =============================================================================================

/// A weight-`w` signed element of `R_162`: coefficient `positions[i]` is `-1` when bit `i` of
/// `signs` is set and `+1` otherwise, every other coefficient zero. Positions are sorted and
/// distinct; bits and entries beyond `weight` are unused and must be zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortChallenge {
    pub positions: [u8; MAX_WEIGHT],
    pub signs: u32,
    pub weight: usize,
}

static SIGN_KEY: LazyLock<([u32; 8], blake3::platform::Platform)> = LazyLock::new(|| {
    let key = hazmat::hash_derive_key_context("labinius 2026 challenge signs v1");
    (
        blake3::platform::words_from_le_bytes_32(&key),
        blake3::platform::Platform::detect(),
    )
});

impl ShortChallenge {
    /// The zero element (weight 0).
    pub fn zero() -> Self {
        ShortChallenge {
            positions: [0u8; MAX_WEIGHT],
            signs: 0,
            weight: 0,
        }
    }

    /// The dense coefficient vector: coefficient of `Z^p` at index `p`.
    pub fn coeffs(&self) -> [i8; N162] {
        let mut c = [0i8; N162];
        for i in 0..self.weight {
            c[self.positions[i] as usize] = 1 - 2 * ((self.signs >> i) & 1) as i8;
        }
        c
    }

    pub fn signed(&self) -> Self {
        let &(mut cv, platform) = &*SIGN_KEY;
        let mut block = [0u8; 64];
        block[..8].copy_from_slice(&(self.weight as u64).to_le_bytes());
        block[8..8 + self.weight].copy_from_slice(&self.positions[..self.weight]);
        // Single-block derive-key material: CHUNK_START(1) | CHUNK_END(2) | ROOT(8) | DERIVE_KEY_MATERIAL(64) = 75.
        platform.compress_in_place(&mut cv, &block, (8 + self.weight) as u8, 0, 75);
        let mask = ((1u64 << self.weight) - 1) as u32;
        ShortChallenge {
            signs: cv[0] & mask,
            ..*self
        }
    }

    /// The challenge modulo 2, as an element of `F162 = GF(2)[x]/(x^162 + x^81 + 1)`: a bit at
    /// each of its positions. `R_162 mod 2` *is* that field under the crate's plain lift, and
    /// `+-1` reduce alike, so the signs do not reach it.
    pub fn to_f162(&self) -> F162 {
        let mut x = F162::ZERO;
        for i in 0..self.weight {
            let p = self.positions[i] as usize;
            x.0[p >> 6] |= 1u64 << (p & 63);
        }
        x
    }

    /// The sparse form of a signed coefficient vector. Panics unless every entry is in
    /// `{-1, 0, 1}` and at most [`MAX_WEIGHT`] of them are nonzero.
    pub fn from_coeffs(c: &[i8; N162]) -> Self {
        let mut out = Self::zero();
        for (p, &x) in c.iter().enumerate() {
            assert!(
                x == 0 || x == 1 || x == -1,
                "coefficient {p} is not signed binary"
            );
            if x != 0 {
                assert!(out.weight < MAX_WEIGHT, "weight exceeds MAX_WEIGHT");
                out.positions[out.weight] = p as u8;
                out.signs |= ((x < 0) as u32) << out.weight;
                out.weight += 1;
            }
        }
        out
    }

    /// `log2` of the number of weight-`w` challenges: `log2 C(162, w)`.
    pub fn log2_cardinality(weight: usize) -> f64 {
        assert!(weight <= N162);
        let mut bits = 0.0f64;
        for i in 0..weight {
            bits += ((N162 - i) as f64 / (i + 1) as f64).log2();
        }
        bits
    }
}

// =============================================================================================
// the canonical embedding
// =============================================================================================

/// Half of the 162 primitive 243-rd roots: `c` has integer coefficients, so `c(zeta^{243-u})` is
/// the conjugate of `c(zeta^u)` and the two have the same modulus.
const HALF: usize = N162 / 2;

/// Lanes of the phase table: [`HALF`] roots padded to a multiple of 8. The pad lanes hold zeros,
/// so they never win a maximum.
const LANES: usize = 88;

const VECS: usize = 6;
const VECS2: usize = LANES / 8 - VECS;
const BLOCK: usize = 8 * VECS;

/// The 162 units `u` mod 243 (`gcd(u, 3) = 1`) in increasing order: the primitive 243-rd roots of
/// unity are `zeta^u`, `zeta = exp(2 pi i / 243)`. The first [`HALF`] of them are the ones the
/// phase table carries.
pub static UNITS: LazyLock<[u16; N162]> = LazyLock::new(|| {
    let mut u = [0u16; N162];
    let mut n = 0;
    for x in 1..CONDUCTOR243 {
        if x % 3 != 0 {
            u[n] = x as u16;
            n += 1;
        }
    }
    assert_eq!(n, N162);
    u
});

/// `PHASE[p * LANES + k] = exp(2 pi i p u_k / 243)`, real and imaginary parts, for `p = 0..162`
/// and the first [`HALF`] units: 162 x 88 f64 each, ~228 KB together.
static PHASE: LazyLock<(Vec<f64>, Vec<f64>)> = LazyLock::new(|| {
    let units = &*UNITS;
    let roots: [(f64, f64); CONDUCTOR243] = core::array::from_fn(|m| {
        let angle = 2.0 * PI * (m as f64) / (CONDUCTOR243 as f64);
        (angle.cos(), angle.sin())
    });
    let mut re = vec![0.0f64; N162 * LANES];
    let mut im = vec![0.0f64; N162 * LANES];
    for p in 0..N162 {
        for k in 0..HALF {
            let (r, i) = roots[(p * units[k] as usize) % CONDUCTOR243];
            re[p * LANES + k] = r;
            im[p * LANES + k] = i;
        }
    }
    (re, im)
});

/// Build the sampler's lazily computed tables (the phase table, the sign key) now, on this
/// thread. Left to the first sample, the 26k-entry phase table is built by one thread of the
/// parallel sampler while the others block on it.
const LANES32: usize = 96;
/// Slack of the `f32` pre-screen in [`screen_f32`], in units of `|c(zeta^u)|^2`.
/// A sum of `<= 28` rounded `f32` phase terms differs from exact `f64` by `< 0.006` in squared
/// modulus; outside `[bound_sq - 0.0625, bound_sq + 0.0625]` the decision matches `f64` exactly.
const SCREEN_SLACK: f64 = 0.0625;

/// Signed `f32` phase table: row `(sign * N162 + p)` holds `(-1)^sign exp(2 pi i p u_k / 243)`
/// as `LANES32` real parts followed by `LANES32` imaginary parts (pad lanes zero).
/// Built directly from the 243 primitive roots so [`warm`] never forces the 228 KiB `f64` [`PHASE`] table.
static PHASE32: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let units = &*UNITS;
    let roots: [(f32, f32); CONDUCTOR243] = core::array::from_fn(|m| {
        let angle = 2.0 * PI * (m as f64) / (CONDUCTOR243 as f64);
        (angle.cos() as f32, angle.sin() as f32)
    });
    let mut t = vec![0.0f32; 2 * N162 * 2 * LANES32];
    for p in 0..N162 {
        let pos_row = p * 2 * LANES32;
        let neg_row = (N162 + p) * 2 * LANES32;
        for k in 0..HALF {
            let (r, i) = roots[(p * units[k] as usize) % CONDUCTOR243];
            t[pos_row + k] = r;
            t[pos_row + LANES32 + k] = i;
            t[neg_row + k] = -r;
            t[neg_row + LANES32 + k] = -i;
        }
    }
    t
});

/// Unsigned `f32` phase table (124 KiB, half the L2 footprint of [`PHASE32`]): sign flipped via XOR.
static PHASE32_UNSIGNED: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let units = &*UNITS;
    let roots: [(f32, f32); CONDUCTOR243] = core::array::from_fn(|m| {
        let angle = 2.0 * PI * (m as f64) / (CONDUCTOR243 as f64);
        (angle.cos() as f32, angle.sin() as f32)
    });
    let mut t = vec![0.0f32; N162 * 2 * LANES32];
    for p in 0..N162 {
        let row = &mut t[p * 2 * LANES32..][..2 * LANES32];
        for k in 0..HALF {
            let (r, i) = roots[(p * units[k] as usize) % CONDUCTOR243];
            row[k] = r;
            row[LANES32 + k] = i;
        }
    }
    t
});

pub fn warm() {
    LazyLock::force(&UNITS);
    LazyLock::force(&PHASE32);
    LazyLock::force(&SIGN_KEY);
}

pub fn warm_diag() {
    warm();
    LazyLock::force(&PHASE32_UNSIGNED);
    LazyLock::force(&PHASE);
}

#[target_feature(enable = "avx512f,fma")]
unsafe fn screen_f32(c: &ShortChallenge, bound_sq: f64) -> Option<bool> {
    let t = PHASE32.as_ptr();
    let hi = _mm512_set1_ps((bound_sq + SCREEN_SLACK) as f32);
    let lo = _mm512_set1_ps((bound_sq - SCREEN_SLACK) as f32);
    let mut rows = [t; MAX_WEIGHT];
    for i in 0..c.weight {
        let sign = ((c.signs >> i) & 1) as usize;
        rows[i] = t.add((sign * N162 + c.positions[i] as usize) * 2 * LANES32);
    }
    let mut unsure = 0u16;
    for blk in 0..2usize {
        let off = blk * 48;
        let z = _mm512_setzero_ps();
        let (mut r0, mut r1, mut r2) = (z, z, z);
        let (mut i0, mut i1, mut i2) = (z, z, z);
        for &row in &rows[..c.weight] {
            let pr = row.add(off);
            let pi = row.add(LANES32 + off);
            r0 = _mm512_add_ps(r0, _mm512_loadu_ps(pr));
            r1 = _mm512_add_ps(r1, _mm512_loadu_ps(pr.add(16)));
            r2 = _mm512_add_ps(r2, _mm512_loadu_ps(pr.add(32)));
            i0 = _mm512_add_ps(i0, _mm512_loadu_ps(pi));
            i1 = _mm512_add_ps(i1, _mm512_loadu_ps(pi.add(16)));
            i2 = _mm512_add_ps(i2, _mm512_loadu_ps(pi.add(32)));
        }
        let s0 = _mm512_fmadd_ps(r0, r0, _mm512_mul_ps(i0, i0));
        let s1 = _mm512_fmadd_ps(r1, r1, _mm512_mul_ps(i1, i1));
        let s2 = _mm512_fmadd_ps(r2, r2, _mm512_mul_ps(i2, i2));
        let over = _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s0, hi)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s1, hi)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s2, hi);
        if over != 0 {
            return Some(false);
        }
        unsure |= _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s0, lo)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s1, lo)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s2, lo);
    }
    if unsure == 0 {
        Some(true)
    } else {
        None
    }
}

#[target_feature(enable = "avx512f,fma")]
unsafe fn screen_f32_unsigned_2x48(c: &ShortChallenge, bound_sq: f64) -> Option<bool> {
    let t = PHASE32_UNSIGNED.as_ptr();
    let hi = _mm512_set1_ps((bound_sq + SCREEN_SLACK) as f32);
    let lo = _mm512_set1_ps((bound_sq - SCREEN_SLACK) as f32);
    let mut unsure = 0u16;
    for blk in 0..2usize {
        let off = blk * 48;
        let z = _mm512_setzero_ps();
        let (mut r0, mut r1, mut r2) = (z, z, z);
        let (mut i0, mut i1, mut i2) = (z, z, z);
        for k in 0..c.weight {
            let row = t.add(c.positions[k] as usize * 2 * LANES32);
            let s = _mm512_castsi512_ps(_mm512_set1_epi32((((c.signs >> k) & 1) as i32) << 31));
            let pr = row.add(off);
            let pi = row.add(LANES32 + off);
            r0 = _mm512_add_ps(r0, _mm512_xor_ps(s, _mm512_loadu_ps(pr)));
            r1 = _mm512_add_ps(r1, _mm512_xor_ps(s, _mm512_loadu_ps(pr.add(16))));
            r2 = _mm512_add_ps(r2, _mm512_xor_ps(s, _mm512_loadu_ps(pr.add(32))));
            i0 = _mm512_add_ps(i0, _mm512_xor_ps(s, _mm512_loadu_ps(pi)));
            i1 = _mm512_add_ps(i1, _mm512_xor_ps(s, _mm512_loadu_ps(pi.add(16))));
            i2 = _mm512_add_ps(i2, _mm512_xor_ps(s, _mm512_loadu_ps(pi.add(32))));
        }
        let s0 = _mm512_fmadd_ps(r0, r0, _mm512_mul_ps(i0, i0));
        let s1 = _mm512_fmadd_ps(r1, r1, _mm512_mul_ps(i1, i1));
        let s2 = _mm512_fmadd_ps(r2, r2, _mm512_mul_ps(i2, i2));
        let over = _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s0, hi)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s1, hi)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s2, hi);
        if over != 0 {
            return Some(false);
        }
        unsure |= _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s0, lo)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s1, lo)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s2, lo);
    }
    if unsure == 0 { Some(true) } else { None }
}

#[target_feature(enable = "avx512f,fma")]
unsafe fn screen_f32_unsigned_3x32(c: &ShortChallenge, bound_sq: f64) -> Option<bool> {
    let t = PHASE32_UNSIGNED.as_ptr();
    let hi = _mm512_set1_ps((bound_sq + SCREEN_SLACK) as f32);
    let lo = _mm512_set1_ps((bound_sq - SCREEN_SLACK) as f32);
    let mut unsure = 0u16;
    for blk in 0..3usize {
        let off = blk * 32;
        let z = _mm512_setzero_ps();
        let (mut r0, mut r1) = (z, z);
        let (mut i0, mut i1) = (z, z);
        for k in 0..c.weight {
            let row = t.add(c.positions[k] as usize * 2 * LANES32);
            let s = _mm512_castsi512_ps(_mm512_set1_epi32((((c.signs >> k) & 1) as i32) << 31));
            let pr = row.add(off);
            let pi = row.add(LANES32 + off);
            r0 = _mm512_add_ps(r0, _mm512_xor_ps(s, _mm512_loadu_ps(pr)));
            r1 = _mm512_add_ps(r1, _mm512_xor_ps(s, _mm512_loadu_ps(pr.add(16))));
            i0 = _mm512_add_ps(i0, _mm512_xor_ps(s, _mm512_loadu_ps(pi)));
            i1 = _mm512_add_ps(i1, _mm512_xor_ps(s, _mm512_loadu_ps(pi.add(16))));
        }
        let s0 = _mm512_fmadd_ps(r0, r0, _mm512_mul_ps(i0, i0));
        let s1 = _mm512_fmadd_ps(r1, r1, _mm512_mul_ps(i1, i1));
        let over = _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s0, hi)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s1, hi);
        if over != 0 {
            return Some(false);
        }
        unsure |= _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s0, lo)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s1, lo);
    }
    if unsure == 0 { Some(true) } else { None }
}

#[target_feature(enable = "avx512f,fma")]
unsafe fn screen_f32_signed_3x32(c: &ShortChallenge, bound_sq: f64) -> Option<bool> {
    let t = PHASE32.as_ptr();
    let hi = _mm512_set1_ps((bound_sq + SCREEN_SLACK) as f32);
    let lo = _mm512_set1_ps((bound_sq - SCREEN_SLACK) as f32);
    let mut rows = [t; MAX_WEIGHT];
    for i in 0..c.weight {
        let sign = ((c.signs >> i) & 1) as usize;
        rows[i] = t.add((sign * N162 + c.positions[i] as usize) * 2 * LANES32);
    }
    let mut unsure = 0u16;
    for blk in 0..3usize {
        let off = blk * 32;
        let z = _mm512_setzero_ps();
        let (mut r0, mut r1) = (z, z);
        let (mut i0, mut i1) = (z, z);
        for &row in &rows[..c.weight] {
            let pr = row.add(off);
            let pi = row.add(LANES32 + off);
            r0 = _mm512_add_ps(r0, _mm512_loadu_ps(pr));
            r1 = _mm512_add_ps(r1, _mm512_loadu_ps(pr.add(16)));
            i0 = _mm512_add_ps(i0, _mm512_loadu_ps(pi));
            i1 = _mm512_add_ps(i1, _mm512_loadu_ps(pi.add(16)));
        }
        let s0 = _mm512_fmadd_ps(r0, r0, _mm512_mul_ps(i0, i0));
        let s1 = _mm512_fmadd_ps(r1, r1, _mm512_mul_ps(i1, i1));
        let over = _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s0, hi)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s1, hi);
        if over != 0 {
            return Some(false);
        }
        unsure |= _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s0, lo)
            | _mm512_cmp_ps_mask::<_CMP_GT_OQ>(s1, lo);
    }
    if unsure == 0 { Some(true) } else { None }
}

#[inline(always)]
unsafe fn accumulate<const V: usize>(
    c: &ShortChallenge,
    off: usize,
) -> ([__m512d; V], [__m512d; V]) {
    let (re, im) = &*PHASE;
    let (mut vr, mut vi) = ([_mm512_setzero_pd(); V], [_mm512_setzero_pd(); V]);
    for i in 0..c.weight {
        let b = c.positions[i] as usize * LANES + off;
        let s = _mm512_castsi512_pd(_mm512_set1_epi64(((c.signs >> i) & 1) as i64 * i64::MIN));
        for k in 0..V {
            let pr = _mm512_loadu_pd(re.as_ptr().add(b + 8 * k));
            let pi = _mm512_loadu_pd(im.as_ptr().add(b + 8 * k));
            vr[k] = _mm512_add_pd(vr[k], _mm512_xor_pd(s, pr));
            vi[k] = _mm512_add_pd(vi[k], _mm512_xor_pd(s, pi));
        }
    }
    (vr, vi)
}

#[inline(always)]
unsafe fn block_sq<const V: usize>(vr: [__m512d; V], vi: [__m512d; V]) -> [__m512d; V] {
    core::array::from_fn(|k| {
        _mm512_add_pd(_mm512_mul_pd(vr[k], vr[k]), _mm512_mul_pd(vi[k], vi[k]))
    })
}

#[target_feature(enable = "avx512f")]
unsafe fn norm_sq_blocks(c: &ShortChallenge) -> f64 {
    let (vr, vi) = accumulate::<VECS>(c, 0);
    let mut m = _mm512_setzero_pd();
    for x in block_sq::<VECS>(vr, vi) {
        m = _mm512_max_pd(m, x);
    }
    let (wr, wi) = accumulate::<VECS2>(c, BLOCK);
    for x in block_sq::<VECS2>(wr, wi) {
        m = _mm512_max_pd(m, x);
    }
    _mm512_reduce_max_pd(m)
}

#[target_feature(enable = "avx512f")]
unsafe fn within_blocks(c: &ShortChallenge, bound_sq: f64) -> bool {
    let b = _mm512_set1_pd(bound_sq);
    let (vr, vi) = accumulate::<VECS>(c, 0);
    let mut over = 0u8;
    for x in block_sq::<VECS>(vr, vi) {
        over |= _mm512_cmp_pd_mask::<_CMP_GT_OQ>(x, b);
    }
    if over != 0 {
        return false;
    }
    let (wr, wi) = accumulate::<VECS2>(c, BLOCK);
    for x in block_sq::<VECS2>(wr, wi) {
        over |= _mm512_cmp_pd_mask::<_CMP_GT_OQ>(x, b);
    }
    over == 0
}

/// `max_u |c(zeta^u)|^2` over the 162 primitive 243-rd roots of unity — the squared sup norm of
/// the canonical embedding of `c`, i.e. the squared operator norm of multiplication by `c` on
/// `R_162 (x) C` *in that embedding*. On coefficient vectors the expansion factor is `sqrt(3)`
/// times its square root, the power basis of a power-of-three conductor not being orthogonal
/// under the canonical embedding.
///
/// Evaluated from the `w` nonzero terms only, at half the roots (conjugates give nothing new): the
/// accumulator is one f64 vector of real and one of imaginary parts, and each term adds one row of
/// the phase table to it — contiguous f64 loops, no gathers.
pub fn canonical_inf_norm_sq(c: &ShortChallenge) -> f64 {
    unsafe { norm_sq_blocks(c) }
}

/// `canonical_inf_norm_sq(c) <= bound_sq`, one block of roots at a time so that a rejection stops
/// as soon as some root exceeds the bound. This is what the rejection loop calls: at the default
/// bound the great majority of attempts die in the first block.
fn within(c: &ShortChallenge, bound_sq: f64) -> bool {
    unsafe { screen_f32(c, bound_sq).unwrap_or_else(|| within_blocks(c, bound_sq)) }
}

/// The same quantity by Horner's rule in complex f64 over all 162 roots and all 162 coefficients —
/// the independent reference [`canonical_inf_norm_sq`] is tested against.
pub fn canonical_inf_norm_sq_naive(c: &ShortChallenge) -> f64 {
    let coeffs = c.coeffs();
    let mut best = 0.0f64;
    for &u in UNITS.iter() {
        let angle = 2.0 * PI * (u as f64) / (CONDUCTOR243 as f64);
        let (zr, zi) = (angle.cos(), angle.sin());
        let (mut ar, mut ai) = (0.0f64, 0.0f64);
        for p in (0..N162).rev() {
            let (nr, ni) = (ar * zr - ai * zi, ar * zi + ai * zr);
            ar = nr + coeffs[p] as f64;
            ai = ni;
        }
        let m = ar * ar + ai * ai;
        if m > best {
            best = m;
        }
    }
    best
}

// =============================================================================================
// sampling
// =============================================================================================

/// One uniform weight-`w` position set, unsigned: a partial Fisher-Yates over the 162 positions
/// driven by the transcript's XOF, then the positions sorted.
pub fn sample_attempt(t: &mut Transcript, weight: usize) -> ShortChallenge {
    let mut perm = [0u8; N162];
    attempt(
        &mut Xof::new(t.reader(b"short-challenge")),
        weight,
        &mut perm,
    )
}

fn attempt(x: &mut Xof, weight: usize, perm: &mut [u8; N162]) -> ShortChallenge {
    assert!(
        weight <= MAX_WEIGHT && weight <= N162,
        "weight {weight} exceeds MAX_WEIGHT = {MAX_WEIGHT}"
    );
    for (i, p) in perm.iter_mut().enumerate() {
        *p = i as u8;
    }
    let mut out = ShortChallenge::zero();
    out.weight = weight;
    let mut seen = [0u64; N162.div_ceil(64)];
    for i in 0..weight {
        let j = i + x.below((N162 - i) as u16) as usize;
        let p = perm[j];
        perm[j] = perm[i];
        seen[p as usize >> 6] |= 1u64 << (p & 63);
    }
    let mut n = 0;
    for (w, mut b) in seen.into_iter().enumerate() {
        while b != 0 {
            out.positions[n] = (64 * w + b.trailing_zeros() as usize) as u8;
            b &= b - 1;
            n += 1;
        }
    }
    out
}

/// Rejection-sample a weight-`w` challenge with `canonical_inf_norm_sq <= bound^2`, returning it
/// together with the number of attempts it took. Each candidate position set is signed by
/// [`ShortChallenge::signed`] before the bound is tested, so the bound holds of the challenge the
/// round actually uses.
///
/// All attempts read one XOF derivation of the transcript, so the whole loop is one deterministic
/// function of what has been absorbed and takes one transcript finalisation however many attempts
/// the bound needs; the per-attempt work is then the Fisher-Yates, the sign hash of the candidate,
/// and the blocked evaluation, with no allocation.
pub fn sample_short_challenge(
    t: &mut Transcript,
    weight: usize,
    bound: f64,
) -> (ShortChallenge, u64) {
    let bound_sq = bound * bound + 1e-12;
    let mut x = Xof::new(t.reader(b"short-challenge"));
    let mut perm = [0u8; N162];
    let mut attempts = 0u64;
    loop {
        attempts += 1;
        let c = attempt(&mut x, weight, &mut perm).signed();
        if within(&c, bound_sq) {
            return (c, attempts);
        }
    }
}

// =============================================================================================
// parallel sampling
// =============================================================================================

impl Transcript {
    /// The derivation [`reader`](Self::reader) would make `offset` samples from now, without
    /// advancing the counter: what lets `n` consecutive samples be taken on several threads.
    fn reader_at(&self, label: &[u8], offset: u64) -> blake3::OutputReader {
        let mut buf = [0u8; 32];
        let n = 16 + label.len();
        if n <= buf.len()
            && (self.state.depth == 0 || self.state.tail.count() + n as u64 <= self.state.lowest())
        {
            buf[..8].copy_from_slice(&(self.counter + offset).to_le_bytes());
            buf[8..16].copy_from_slice(&(label.len() as u64).to_le_bytes());
            buf[16..n].copy_from_slice(label);
            let mut tail = self.state.tail.clone();
            tail.update(&buf[..n]);
            if self.state.depth == 0 {
                return tail.finalize_xof();
            }
            let mut right = tail.finalize_non_root();
            for i in (1..self.state.depth).rev() {
                right = hazmat::merge_subtrees_non_root(&self.state.left[i], &right, Mode::Hash);
            }
            return hazmat::merge_subtrees_root_xof(&self.state.left[0], &right, Mode::Hash);
        }
        let mut state = self.state.clone();
        state.update(&(self.counter + offset).to_le_bytes());
        state.update(&(label.len() as u64).to_le_bytes());
        state.update(label);
        state.finalize_xof()
    }

    /// Advance the sample counter by `n`, as `n` derivations would have.
    fn skip(&mut self, n: u64) {
        self.counter += n;
    }
}

/// The same challenge [`sample_short_challenge`] draws from the derivation `reader`.
fn sample_short_challenge_from(
    reader: blake3::OutputReader,
    weight: usize,
    bound: f64,
) -> ShortChallenge {
    let bound_sq = bound * bound + 1e-12;
    let mut x = Xof::new(reader);
    let mut perm = [0u8; N162];
    loop {
        let c = attempt(&mut x, weight, &mut perm).signed();
        if within(&c, bound_sq) {
            return c;
        }
    }
}

/// Runs per thread that [`sample_short_challenges_parallel`] cuts its samples into (four samples
/// a run for the prover's 1024 columns on eight threads).
const SAMPLE_RUNS_PER_THREAD: usize = 32;

/// `n` consecutive [`sample_short_challenge`]s, bit for bit the same challenges in the same
/// order, drawn on up to `threads` threads. Sample `i` is one derivation of the transcript at
/// counter `base + i` whatever the other samples did, so the samples are independent work; the
/// counter is advanced by `n` at the end exactly as `n` sequential calls would have left it.
pub fn sample_short_challenges_parallel(
    t: &mut Transcript,
    n: usize,
    weight: usize,
    bound: f64,
    threads: usize,
) -> Vec<ShortChallenge> {
    let threads = threads.clamp(1, n.max(1));
    let mut out = vec![ShortChallenge::zero(); n];
    if n > 0 {
        // Short runs claimed one at a time from the pool's counter, not one run per thread: the
        // attempts per sample are geometric (about 1.5 on average at the default bound), so
        // eight fixed runs of 128 end unevenly, and a runner that starts late or shares its core
        // holds a fixed run up. Which runner draws a sample does not change the sample.
        let runs = crate::par::ranges(n, threads * SAMPLE_RUNS_PER_THREAD, 1);
        let t_ref = &*t;
        let out_addr = out.as_mut_ptr() as usize;
        crate::par::pool().run(runs.len(), |w| {
            // Run `w` owns `out[runs[w]]`.
            for i in runs[w].clone() {
                let reader = t_ref.reader_at(b"short-challenge", i as u64);
                let c = sample_short_challenge_from(reader, weight, bound);
                unsafe { (out_addr as *mut ShortChallenge).add(i).write(c) };
            }
        });
    }
    t.skip(n as u64);
    out
}

pub fn sample_short_challenges_parallel_diag<const MODE: u8>(
    t: &mut Transcript,
    n: usize,
    weight: usize,
    bound: f64,
    threads: usize,
) -> Vec<ShortChallenge> {
    let threads = threads.clamp(1, n.max(1));
    let mut out = vec![ShortChallenge::zero(); n];
    if n > 0 {
        let runs = crate::par::ranges(n, threads * SAMPLE_RUNS_PER_THREAD, 1);
        let t_ref = &*t;
        let out_addr = out.as_mut_ptr() as usize;
        let bound_sq = bound * bound + 1e-12;
        crate::par::pool().run(runs.len(), |w| {
            let mut perm = [0u8; N162];
            for i in runs[w].clone() {
                let reader = t_ref.reader_at(b"short-challenge", i as u64);
                let mut x = Xof::new(reader);
                let c = loop {
                    let cand = attempt(&mut x, weight, &mut perm).signed();
                    let ok = unsafe {
                        let screen = match MODE {
                            0 => screen_f32(&cand, bound_sq),
                            1 => screen_f32_unsigned_2x48(&cand, bound_sq),
                            2 => screen_f32_unsigned_3x32(&cand, bound_sq),
                            _ => screen_f32_signed_3x32(&cand, bound_sq),
                        };
                        screen.unwrap_or_else(|| within_blocks(&cand, bound_sq))
                    };
                    if ok {
                        break cand;
                    }
                };
                unsafe { (out_addr as *mut ShortChallenge).add(i).write(c) };
            }
        });
    }
    t.skip(n as u64);
    out
}

#[cfg(test)]
mod parallel_tests {
    use super::*;

    #[test]
    fn row_absorb_and_element_count_have_distinct_framing() {
        let xs = [F162([1, 0, u64::MAX]), F162([0, 1 << 63, 7])];
        let bytes: Vec<u8> = xs.iter().flat_map(|x| x.0).flat_map(u64::to_le_bytes).collect();
        for byte_count in [false, true] {
            let mut expected = Transcript::new(b"framing");
            let mut actual = expected.clone();
            if byte_count {
                expected.absorb_bytes(&bytes);
                actual.absorb_f162_bytes(&xs);
            } else {
                expected.absorb_u64(xs.len() as u64);
                expected.state.update(&bytes);
                actual.absorb_f162(&xs);
            }
            let (mut a, mut b) = ([0; 64], [0; 64]);
            expected.fill(b"next", &mut a);
            actual.fill(b"next", &mut b);
            assert_eq!(a, b);
        }
    }

    /// The tree-parallel absorb leaves the transcript a sequential absorb leaves: every later
    /// absorb and sample agrees, across prefix lengths, input lengths at and around chunk and
    /// power-of-two boundaries, and later absorbs that fill and merge the tail subtrees.
    #[test]
    fn parallel_absorb_matches_sequential() {
        let mut x = 0x2545_F491_4F6C_DD1Du64;
        let mut data = vec![0u8; (1 << 22) + 5000];
        for b in data.iter_mut() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = x as u8;
        }
        let k = 1024usize;
        let sizes = [
            0, 1, 1000, 4 * 64 * k - 1, 4 * 64 * k, 4 * 64 * k + 1, 300_000, 1 << 20,
            (1 << 21) - 112, (1 << 21) - 111, (1 << 21) - 113, (1 << 21) - 112 + 1024,
            3_317_760, 3 << 20, (1 << 22) - 8 - 112, 1 << 22,
        ];
        for prefix in [0usize, 7, 112, 1016, 1024, 5000, 64 * k - 30, 64 * k + 1] {
            for &n in &sizes {
                let make = || {
                    let mut t = Transcript::new(b"labinius/parallel-absorb");
                    t.absorb_bytes(&data[..prefix]);
                    t
                };
                let (mut a, mut b) = (make(), make());
                a.absorb_bytes(&data[1000..1000 + n]);
                b.absorb_bytes_parallel(&data[1000..1000 + n], 8);
                // The tree form is taken (the length prefix is 8 more bytes of the stream).
                let head = 8 + 24 + 8 + prefix;
                assert_eq!(b.state.depth > 0, n >= 4 * 64 * k && head + 8 < 64 * k, "prefix {prefix} n {n}");
                let check = |a: &mut Transcript, b: &mut Transcript, step: &str| {
                    let (mut u, mut v) = ([0u8; 80], [0u8; 80]);
                    a.fill(b"check", &mut u);
                    b.fill(b"check", &mut v);
                    assert_eq!(u, v, "prefix {prefix} n {n}: {step}");
                };
                check(&mut a, &mut b, "after absorb");
                let (u, v) = (a.clone().sample_b128(b"r", 7), b.clone().sample_b128(b"r", 7));
                assert_eq!(u, v, "prefix {prefix} n {n}: clone");
                for (i, more) in [16usize, 2072, 900, 20_736, 70_000, 300_000, 1 << 20].iter().enumerate() {
                    a.absorb_bytes(&data[..*more]);
                    b.absorb_bytes(&data[..*more]);
                    check(&mut a, &mut b, &format!("after more {i}"));
                    let (u, v) = (a.reader_at(b"at", 3), b.reader_at(b"at", 3));
                    let (mut p, mut q) = (u, v);
                    let (mut s, mut t) = ([0u8; 40], [0u8; 40]);
                    p.fill(&mut s);
                    q.fill(&mut t);
                    assert_eq!(s, t, "prefix {prefix} n {n}: reader_at {i}");
                }
            }
        }
    }

    #[test]
    fn parallel_sampling_matches_sequential() {
        let mut a = Transcript::new(b"labinius/parallel-sampling");
        a.absorb_bytes(b"some prefix");
        let mut b = a.clone();
        let sequential: Vec<ShortChallenge> = (0..37)
            .map(|_| sample_short_challenge(&mut a, DEFAULT_WEIGHT, DEFAULT_BOUND).0)
            .collect();
        let parallel = sample_short_challenges_parallel(&mut b, 37, DEFAULT_WEIGHT, DEFAULT_BOUND, 5);
        assert_eq!(sequential, parallel);
        for c in &parallel {
            let mut h = Hasher::new_derive_key("labinius 2026 challenge signs v1");
            h.update(&(c.weight as u64).to_le_bytes());
            h.update(&c.positions[..c.weight]);
            let bits = u32::from_le_bytes(h.finalize().as_bytes()[..4].try_into().unwrap());
            assert_eq!(c.signs, bits & (((1u64 << c.weight) - 1) as u32));
        }
        let mut x = [0u8; 16];
        let mut y = [0u8; 16];
        a.fill(b"after", &mut x);
        b.fill(b"after", &mut y);
        assert_eq!(x, y, "the counter advanced the same way");
    }

    /// The prover's shape (1024 columns, eight threads: 256 runs of four) and the edges where
    /// there are fewer samples than runs or than threads: the same sequence and counter.
    #[test]
    fn parallel_sampling_short_runs_match_sequential() {
        for (n, threads) in [(1024usize, 8usize), (3, 8), (1, 1), (257, 8), (100, 3)] {
            let mut a = Transcript::new(b"labinius/parallel-sampling-runs");
            a.absorb_bytes(&(n as u64).to_le_bytes());
            let mut b = a.clone();
            let sequential: Vec<ShortChallenge> = (0..n)
                .map(|_| sample_short_challenge(&mut a, DEFAULT_WEIGHT, DEFAULT_BOUND).0)
                .collect();
            let parallel = sample_short_challenges_parallel(&mut b, n, DEFAULT_WEIGHT, DEFAULT_BOUND, threads);
            assert_eq!(sequential, parallel, "n {n}, threads {threads}");
            let (mut x, mut y) = ([0u8; 16], [0u8; 16]);
            a.fill(b"after", &mut x);
            b.fill(b"after", &mut y);
            assert_eq!(x, y, "n {n}, threads {threads}: the counter advanced the same way");
        }
    }

    #[test]
    fn absorb_bytes_parallel_with_all_and_partial_known_matches_sequential() {
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let mut data = vec![0u8; 3_320_000];
        for b in data.iter_mut() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = x as u8;
        }
        for prefix in [0usize, 80, 1024] {
            for &n in &[4 * 64 * 1024, 500_000, 3_317_760] {
                let slice = &data[128..128 + n];
                let make = || {
                    let mut t = Transcript::new(b"labinius/parallel-known");
                    t.absorb_bytes(&data[..prefix]);
                    t
                };
                let mut seq = make();
                seq.absorb_bytes(slice);
                let mut expected = [0u8; 64];
                seq.fill(b"out", &mut expected);

                let head = make();
                let plan = head.parallel_piece_plan(n, 8).expect("parallel plan");
                let ranges = plan.byte_ranges();
                assert_eq!(ranges, head.parallel_pieces(n, 8));
                let cvs: Vec<[u8; 32]> = ranges
                    .iter()
                    .enumerate()
                    .map(|(i, r)| {
                        let cv = plan.piece_cv(i, &slice[r.clone()]);
                        assert_eq!(cv, head.parallel_piece_cv(n, 8, i, &slice[r.clone()]));
                        cv
                    })
                    .collect();

                for mode in 0..3 {
                    let mut got_t = head.clone();
                    got_t.absorb_bytes_parallel_with(slice, 8, &|i| match mode {
                        0 => Some(cvs[i]),
                        1 => (i % 2 == 0).then(|| cvs[i]),
                        _ => None,
                    });
                    let mut got = [0u8; 64];
                    got_t.fill(b"out", &mut got);
                    assert_eq!(got, expected, "prefix {prefix} n {n} mode {mode}");
                }
            }
        }
    }
}
