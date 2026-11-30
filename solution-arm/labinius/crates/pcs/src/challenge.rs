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
use crate::arch::*;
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

    /// [`update`](Self::update) of `bytes`, with the complete subtrees hashed in pieces on up
    /// to `threads` runners of the pool and merged here: the same tree, so the same state.
    fn update_parallel(&mut self, bytes: &[u8], threads: usize) {
        /// Bytes per task: a power-of-two number of chunks.
        const PIECE: u64 = 64 * CHUNK_LEN;
        let head = self.tail.count();
        if self.depth != 0 || threads <= 1 || head >= PIECE || (bytes.len() as u64) < 4 * PIECE {
            return self.update(bytes);
        }
        let end = head + bytes.len() as u64;
        // The prefix the subtrees cover; the tail keeps the last 1 ..= CHUNK_LEN bytes.
        let x = (end - 1) / CHUNK_LEN * CHUNK_LEN;
        // The complete subtrees of `0 .. x`, largest first, each cut into pieces of at most
        // `PIECE` bytes (powers of two, aligned): `(start, len)` in stream offsets.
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
        let plain = &self.tail;
        let cvs: Vec<ChainingValue> = crate::par::map_blocks(pieces.len(), threads.min(pieces.len()), 1, |_t, lo, hi| {
            (lo..hi)
                .map(|i| {
                    let (start, len) = pieces[i];
                    if start == 0 {
                        // The first piece continues the stream absorbed so far.
                        let mut h = plain.clone();
                        h.update(&bytes[..(len - head) as usize]);
                        h.finalize_non_root()
                    } else {
                        let piece = &bytes[(start - head) as usize..(start + len - head) as usize];
                        #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
                        if len == PIECE {
                            return x4::subtree_cv(piece, start);
                        }
                        let mut h = Hasher::new();
                        h.set_input_offset(start);
                        h.update(piece);
                        h.finalize_non_root()
                    }
                })
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect();
        let mut left = [[0u8; 32]; MAX_DEPTH];
        for (d, &(first, count)) in subtrees.iter().enumerate() {
            // Aligned siblings merge pairwise up to the subtree's root; more input follows.
            let mut level: Vec<ChainingValue> = cvs[first..first + count as usize].to_vec();
            while level.len() > 1 {
                level = level
                    .chunks_exact(2)
                    .map(|p| hazmat::merge_subtrees_non_root(&p[0], &p[1], Mode::Hash))
                    .collect();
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

/// blake3's hash mode over whole subtrees, four chunks (or parents) at a time with the four lane
/// states in NEON registers and every `G` rotation one SVE2 `XAR` (`blake3_x4.S`, generated): the
/// same compressions as the crate's `hash_many` (key = IV, chunk counters from the input offset,
/// `CHUNK_START`/`CHUNK_END` on a chunk's first/last block, `PARENT` on parents, no `ROOT`), so the
/// same chaining values; [`Stream::update_parallel`] uses it for its full pieces.
#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
mod x4 {
    use blake3::hazmat::ChainingValue;
    core::arch::global_asm!(include_str!("blake3_x4.S"));
    extern "C" {
        fn labinius_b3x4(inputs: *const *const u8, blocks: usize, counter: u64, increment: u64,
            flags: u32, flags_start: u32, flags_end: u32, out: *mut u8);
    }
    const CHUNK: usize = 1024;
    const CHUNK_START: u32 = 1;
    const CHUNK_END: u32 = 2;
    const PARENT: u32 = 4;

    /// The non-root chaining value of the subtree of `bytes` (a power of two of at least four
    /// chunks) at stream offset `start` (a multiple of its size).
    pub(super) fn subtree_cv(bytes: &[u8], start: u64) -> ChainingValue {
        let chunks = bytes.len() / CHUNK;
        assert!(chunks >= 4 && chunks.is_power_of_two() && bytes.len() == chunks * CHUNK);
        assert_eq!(start % bytes.len() as u64, 0);
        let mut cvs = vec![[0u8; 32]; chunks];
        let counter = start / CHUNK as u64;
        unsafe {
            for c in (0..chunks).step_by(4) {
                let ins: [*const u8; 4] = core::array::from_fn(|k| bytes.as_ptr().add((c + k) * CHUNK));
                labinius_b3x4(ins.as_ptr(), CHUNK / 64, counter + c as u64, 1, 0, CHUNK_START, CHUNK_END, cvs[c..].as_mut_ptr() as *mut u8);
            }
            let mut n = chunks;
            let mut out = [[0u8; 32]; 4];
            while n > 1 {
                let parents = n / 2;
                for p in (0..parents).step_by(4) {
                    // Lanes past the last parent repeat it; their outputs are dropped.
                    let ins: [*const u8; 4] = core::array::from_fn(|k| cvs[2 * (p + k).min(parents - 1)].as_ptr());
                    labinius_b3x4(ins.as_ptr(), 1, 0, 0, PARENT, 0, 0, out.as_mut_ptr() as *mut u8);
                    for k in 0..4.min(parents - p) {
                        cvs[p + k] = out[k];
                    }
                }
                n = parents;
            }
        }
        cvs[0]
    }

    #[cfg(test)]
    mod tests {
        use blake3::hazmat::HasherExt;
        #[test]
        fn subtree_cv_matches_the_crate() {
            let mut x = 0x9e37_79b9_7f4a_7c15u64;
            let data: Vec<u8> = (0..(1 << 18)).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as u8 }).collect();
            for size in [4096usize, 8192, 65536, 131072] {
                for k in 0..4u64 {
                    let start = (k + (1 << 20) / size as u64) * size as u64;
                    let piece = &data[(k as usize * size) % data.len()..][..size];
                    let mut h = blake3::Hasher::new();
                    h.set_input_offset(start);
                    h.update(piece);
                    assert_eq!(super::subtree_cv(piece, start), h.finalize_non_root(), "size {size} start {start}");
                }
            }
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

    /// [`absorb_bytes`](Self::absorb_bytes), with a large input hashed on up to `threads` workers:
    /// the same transcript, bit for bit (blake3 is a tree hash; the complete subtrees are hashed
    /// separately and merged as a sequential hasher merges them).
    pub fn absorb_bytes_parallel(&mut self, bytes: &[u8], threads: usize) {
        self.state.update(&(bytes.len() as u64).to_le_bytes());
        self.state.update_parallel(bytes, threads);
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

    pub fn absorb_f162_bytes(&mut self, xs: &[F162]) {
        self.state.update(&((xs.len() as u64 * 24).to_le_bytes()));
        #[cfg(target_endian = "little")]
        {
            const { assert!(core::mem::size_of::<F162>() == 24) };
            let bytes = unsafe { core::slice::from_raw_parts(xs.as_ptr().cast::<u8>(), core::mem::size_of_val(xs)) };
            self.state.update(bytes);
        }
        #[cfg(target_endian = "big")]
        for x in xs { for limb in x.0 { self.state.update(&limb.to_le_bytes()); } }
    }
    pub fn absorb_f162(&mut self, xs: &[F162]) {
        self.state.update(&(xs.len() as u64).to_le_bytes());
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
        let r = derive(&self.state, self.counter, label);
        self.counter += 1;
        r
    }
}

fn diag_sw_mode_ch() -> u8 {
    static MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *MODE.get_or_init(|| std::env::var("LABINIUS_DIAG_SW").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
}
fn derive(state: &Stream, counter: u64, label: &[u8]) -> blake3::OutputReader {
    if diag_sw_mode_ch() == 1 {
        let suffix_len = 16 + label.len();
        let mut stack = [0u8; 64];
        let packed = if suffix_len <= stack.len() {
            stack[..8].copy_from_slice(&counter.to_le_bytes());
            stack[8..16].copy_from_slice(&(label.len() as u64).to_le_bytes());
            stack[16..suffix_len].copy_from_slice(label);
            Some(&stack[..suffix_len])
        } else { None };
        if state.depth == 0 {
            let mut tail = state.tail.clone();
            if let Some(buf) = packed { tail.update(buf); } else {
                tail.update(&counter.to_le_bytes());
                tail.update(&(label.len() as u64).to_le_bytes());
                tail.update(label);
            }
            return tail.finalize_xof();
        }
        if (suffix_len as u64) <= state.lowest() - state.tail.count() {
            let mut tail = state.tail.clone();
            if let Some(buf) = packed { tail.update(buf); } else {
                tail.update(&counter.to_le_bytes());
                tail.update(&(label.len() as u64).to_le_bytes());
                tail.update(label);
            }
            let mut right = tail.finalize_non_root();
            for i in (1..state.depth).rev() {
                right = hazmat::merge_subtrees_non_root(&state.left[i], &right, Mode::Hash);
            }
            return hazmat::merge_subtrees_root_xof(&state.left[0], &right, Mode::Hash);
        }
    }
    let mut state = state.clone();
    state.update(&counter.to_le_bytes());
    state.update(&(label.len() as u64).to_le_bytes());
    state.update(label);
    state.finalize_xof()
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

static SIGN_KEY: LazyLock<Hasher> =
    LazyLock::new(|| Hasher::new_derive_key("labinius 2026 challenge signs v1"));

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
        let mut h = SIGN_KEY.clone();
        h.update(&(self.weight as u64).to_le_bytes());
        h.update(&self.positions[..self.weight]);
        let bits = u32::from_le_bytes(h.finalize().as_bytes()[..4].try_into().unwrap());
        let mask = ((1u64 << self.weight) - 1) as u32;
        ShortChallenge {
            signs: bits & mask,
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
    let mut re = vec![0.0f64; N162 * LANES];
    let mut im = vec![0.0f64; N162 * LANES];
    for p in 0..N162 {
        for k in 0..HALF {
            let m = (p * units[k] as usize) % CONDUCTOR243;
            let angle = 2.0 * PI * (m as f64) / (CONDUCTOR243 as f64);
            re[p * LANES + k] = angle.cos();
            im[p * LANES + k] = angle.sin();
        }
    }
    (re, im)
});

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

#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx512f"))]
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

#[cfg_attr(target_arch = "x86_64", target_feature(enable = "avx512f"))]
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

/// Build the public phase and signing tables off the prover's critical path.
pub fn warm() {
    LazyLock::force(&PHASE);
    #[cfg(target_arch = "aarch64")]
    LazyLock::force(&PHASE32);
    LazyLock::force(&SIGN_KEY);
}

/// Roots per row of [`PHASE32`]: the [`HALF`] roots padded with zeros to six blocks of sixteen.
#[cfg(target_arch = "aarch64")]
const LANES32: usize = 96;

/// [`PHASE`] rounded to `f32`, both signs: row `(s * N162 + p)` holds `(-1)^s exp(2 pi i p u_k / 243)`
/// as [`LANES32`] real parts then [`LANES32`] imaginary parts (pad lanes zero), so a term's sign
/// picks its row instead of costing a vector op per lane.
#[cfg(target_arch = "aarch64")]
static PHASE32: LazyLock<Vec<f32>> = LazyLock::new(|| {
    let (re, im) = &*PHASE;
    let mut t = vec![0.0f32; 2 * N162 * 2 * LANES32];
    for sign in 0..2 {
        for p in 0..N162 {
            let row = &mut t[(sign * N162 + p) * 2 * LANES32..][..2 * LANES32];
            for k in 0..HALF {
                let (r, i) = (re[p * LANES + k] as f32, im[p * LANES + k] as f32);
                row[k] = if sign == 0 { r } else { -r };
                row[LANES32 + k] = if sign == 0 { i } else { -i };
            }
        }
    }
    t
});

/// Slack of the `f32` screen in [`within_neon`], in units of `|c(zeta^u)|^2`. A root's `f32` sum
/// of 28 or fewer rounded phase terms is within `28 * 2^-24 + 28 * 28 * 2^-24 < 5e-5` of the exact
/// sum in each of the real and imaginary parts (every term and partial sum is at most 28 in
/// modulus), and the `f64` sum `within_blocks` uses is within `1e-12` of it, so the two squared
/// moduli differ by less than `2 * 2 * 28 * 5e-5 + 784 * 2^-23 < 0.006`; outside this band the
/// screen decides as the `f64` comparison does, inside it the `f64` kernel decides.
#[cfg(target_arch = "aarch64")]
const SCREEN_SLACK: f64 = 0.0625;

/// The `f32` screen of [`within_neon`]: `Some(false)` once a root is clearly over the bound,
/// `Some(true)` when every root is clearly within it, `None` when some root lies in the slack band
/// and none is clearly over (then the exact `f64` evaluation decides).
#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn screen_f32(c: &ShortChallenge, bound_sq: f64) -> Option<bool> {
    use core::arch::aarch64::*;
    let t = PHASE32.as_ptr();
    let hi = vdupq_n_f32((bound_sq + SCREEN_SLACK) as f32);
    let lo = vdupq_n_f32((bound_sq - SCREEN_SLACK) as f32);
    let mut unsure = vdupq_n_u32(0);
    let mut rows = [t; MAX_WEIGHT];
    for i in 0..c.weight {
        let sign = ((c.signs >> i) & 1) as usize;
        rows[i] = t.add((sign * N162 + c.positions[i] as usize) * 2 * LANES32);
    }
    let mut off = 0;
    while off < LANES32 {
        let z = vdupq_n_f32(0.0);
        let (mut r0, mut r1, mut r2, mut r3) = (z, z, z, z);
        let (mut i0, mut i1, mut i2, mut i3) = (z, z, z, z);
        for &row in &rows[..c.weight] {
            let r = vld1q_f32_x4(row.add(off));
            let m = vld1q_f32_x4(row.add(LANES32 + off));
            r0 = vaddq_f32(r0, r.0); r1 = vaddq_f32(r1, r.1); r2 = vaddq_f32(r2, r.2); r3 = vaddq_f32(r3, r.3);
            i0 = vaddq_f32(i0, m.0); i1 = vaddq_f32(i1, m.1); i2 = vaddq_f32(i2, m.2); i3 = vaddq_f32(i3, m.3);
        }
        let sq = [
            vaddq_f32(vmulq_f32(r0, r0), vmulq_f32(i0, i0)),
            vaddq_f32(vmulq_f32(r1, r1), vmulq_f32(i1, i1)),
            vaddq_f32(vmulq_f32(r2, r2), vmulq_f32(i2, i2)),
            vaddq_f32(vmulq_f32(r3, r3), vmulq_f32(i3, i3)),
        ];
        let over = vorrq_u32(vorrq_u32(vcgtq_f32(sq[0], hi), vcgtq_f32(sq[1], hi)), vorrq_u32(vcgtq_f32(sq[2], hi), vcgtq_f32(sq[3], hi)));
        if vmaxvq_u32(over) != 0 {
            return Some(false);
        }
        unsure = vorrq_u32(unsure, vorrq_u32(vorrq_u32(vcgtq_f32(sq[0], lo), vcgtq_f32(sq[1], lo)), vorrq_u32(vcgtq_f32(sq[2], lo), vcgtq_f32(sq[3], lo))));
        off += 16;
    }
    if vmaxvq_u32(unsure) != 0 { None } else { Some(true) }
}

/// `canonical_inf_norm_sq(c) <= bound_sq`, one block of roots at a time so that a rejection stops
/// as soon as some root exceeds the bound. This is what the rejection loop calls: at the default
/// bound the great majority of attempts die in the first block.
fn within(c: &ShortChallenge, bound_sq: f64) -> bool {
    #[cfg(target_arch = "aarch64")]
    return unsafe {
        // The f32 screen decides every attempt away from the bound (sixteen roots per block, half
        // the vector work of f64 and no sign ops); the f64 kernel decides the rest exactly.
        if c.weight <= 28 && bound_sq < 4096.0 {
            if let Some(d) = screen_f32(c, bound_sq) {
                return d;
            }
        }
        within_neon(c, bound_sq)
    };
    #[cfg(not(target_arch = "aarch64"))]
    unsafe { within_blocks(c, bound_sq) }
}

/// [`within_blocks`] on NEON: the same per-root sums (each root adds the signed phase rows in
/// term order from zero, then `re * re + im * im` without fusing, compared with `> bound_sq`),
/// eight roots at a time so that the accumulators stay in registers, returning at the first
/// eight with a root over the bound. Each root's value is bit-identical to the AVX-512 kernel's,
/// so the decision is too (eight at a time measured faster than sixteen or twenty-four).
#[cfg(target_arch = "aarch64")]
unsafe fn within_neon(c: &ShortChallenge, bound_sq: f64) -> bool {
    use core::arch::aarch64::*;
    const STEP: usize = 8;
    let (re, im) = &*PHASE;
    let b = vdupq_n_f64(bound_sq);
    let mut off = 0;
    while off < LANES {
        let pairs = (LANES - off).min(STEP) / 2;
        let mut vr = [vdupq_n_f64(0.0); STEP / 2];
        let mut vi = [vdupq_n_f64(0.0); STEP / 2];
        for i in 0..c.weight {
            let row = c.positions[i] as usize * LANES + off;
            let s = vdupq_n_u64((((c.signs >> i) & 1) as u64) << 63);
            for k in 0..STEP / 2 {
                if k < pairs {
                    let pr = vreinterpretq_u64_f64(vld1q_f64(re.as_ptr().add(row + 2 * k)));
                    let pi = vreinterpretq_u64_f64(vld1q_f64(im.as_ptr().add(row + 2 * k)));
                    vr[k] = vaddq_f64(vr[k], vreinterpretq_f64_u64(veorq_u64(s, pr)));
                    vi[k] = vaddq_f64(vi[k], vreinterpretq_f64_u64(veorq_u64(s, pi)));
                }
            }
        }
        let mut over = vdupq_n_u64(0);
        for k in 0..pairs {
            let sq = vaddq_f64(vmulq_f64(vr[k], vr[k]), vmulq_f64(vi[k], vi[k]));
            over = vorrq_u64(over, vcgtq_f64(sq, b));
        }
        if vmaxvq_u32(vreinterpretq_u32_u64(over)) != 0 {
            return false;
        }
        off += STEP;
    }
    true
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
    for i in 0..weight {
        let j = i + x.below((N162 - i) as u16) as usize;
        perm.swap(i, j);
    }
    let out_positions = &perm[..weight];
    let mut seen = [0u64; N162.div_ceil(64)];
    for &p in out_positions {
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
/// [`sample_short_challenge`] `n` times in a row. Each challenge reads only its own transcript
/// derivation, so the derivations are taken here in order (one counter step each, as the loop of
/// single calls takes them) and the rejection sampling runs on the workers: the challenges, and
/// the transcript afterwards, are exactly those of the sequential loop.
pub fn sample_short_challenges(
    t: &mut Transcript,
    n: usize,
    weight: usize,
    bound: f64,
) -> Vec<ShortChallenge> {
    const LABEL: &[u8] = b"short-challenge";
    let base = t.counter;
    let state = &t.state;
    let bound_sq = bound * bound + 1e-12;
    let mut out = vec![ShortChallenge::zero(); n];
    if n > 0 {
        let threads = crate::par::workers(n, 32);
        let tasks = (threads * 32).min(n);
        let out_addr = out.as_mut_ptr() as usize;
        crate::par::pool().run(tasks, |w| {
            let s = w * n / tasks;
            let e = (w + 1) * n / tasks;
            let mut perm = [0u8; N162];
            let ptr = out_addr as *mut ShortChallenge;
            for i in s..e {
                let mut x = Xof::new(derive(state, base + i as u64, LABEL));
                let c = loop {
                    let c = attempt(&mut x, weight, &mut perm).signed();
                    if within(&c, bound_sq) {
                        break c;
                    }
                };
                unsafe { ptr.add(i).write(c); }
            }
        });
    }
    t.counter += n as u64;
    out
}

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

#[cfg(test)]
mod batch_tests {
    use super::*;

    #[test]
    fn batched_challenges_match_the_sequential_ones() {
        for n in [1usize, 5, 100, 1024] {
            let mut a = Transcript::new(b"labinius/test/batch");
            a.absorb_u64(n as u64);
            let mut b = a.clone();
            let seq: Vec<ShortChallenge> = (0..n)
                .map(|_| sample_short_challenge(&mut a, DEFAULT_WEIGHT, DEFAULT_BOUND).0)
                .collect();
            let par = sample_short_challenges(&mut b, n, DEFAULT_WEIGHT, DEFAULT_BOUND);
            assert_eq!(seq, par);
            assert_eq!(a.sample_b128(b"after", 1), b.sample_b128(b"after", 1));
        }
    }
}

#[cfg(test)]
mod parallel_absorb_tests {
    use super::*;

    /// `absorb_bytes_parallel` is `absorb_bytes`: the same transcript for every size and prefix,
    /// including after more input is absorbed.
    #[test]
    fn parallel_absorb_matches_sequential() {
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let data: Vec<u8> = (0..(5 << 20))
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x as u8
            })
            .collect();
        let k = 1024usize;
        let sizes = [
            0, 1, 1000, 4 * 64 * k - 1, 4 * 64 * k, 4 * 64 * k + 1, 300_000, 1 << 20,
            (1 << 21) - 112, (1 << 21) - 111, 3_317_760, 3 << 20, 1 << 22,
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
                for more in [0usize, 16, 2072, 70_000, 1 << 20] {
                    a.absorb_bytes(&data[..more]);
                    b.absorb_bytes(&data[..more]);
                    let (mut u, mut v) = ([0u8; 80], [0u8; 80]);
                    a.fill(b"check", &mut u);
                    b.fill(b"check", &mut v);
                    assert_eq!(u, v, "prefix {prefix} n {n} more {more}");
                }
            }
        }
    }
}
