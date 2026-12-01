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

    /// Prepare a lock-free overlapped parallel absorption for a `total_len`-byte buffer written
    /// in disjoint contiguous ranges `edges` (one per producer worker). Does not mutate `self`;
    /// call [`finish_bytes_parallel`](Self::finish_bytes_parallel) after all workers join.
    /// Returns `None` when the buffer is too small or worker count is unsupported, in which case
    /// the caller falls back to [`absorb_bytes_parallel`](Self::absorb_bytes_parallel).
    pub fn prepare_bytes_parallel(&self, total_len: usize, edges: &[(usize, usize)]) -> Option<ParallelAbsorb> {
        const PIECE: u64 = 64 * CHUNK_LEN;
        let nw = edges.len();
        if self.state.depth != 0 || nw <= 1 || nw > 64 {
            return None;
        }
        if edges.first()?.0 != 0 || edges.last()?.1 != total_len {
            return None;
        }
        let mut plain = self.state.tail.clone();
        plain.update(&(total_len as u64).to_le_bytes());
        let head = plain.count();
        if head >= PIECE || (total_len as u64) < 4 * PIECE {
            return None;
        }
        let end = head + total_len as u64;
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
        let mut piece_owners = Vec::with_capacity(pieces.len());
        for &(start, len) in &pieces {
            let p_lo = start.saturating_sub(head) as usize;
            let p_hi = (start + len - head) as usize;
            let mut mask = 0u64;
            for (w, &(e_lo, e_hi)) in edges.iter().enumerate() {
                if e_lo < p_hi && p_lo < e_hi {
                    mask |= 1u64 << w;
                }
            }
            if mask == 0 {
                return None;
            }
            piece_owners.push(mask);
        }
        let worker_starts: Vec<usize> = edges.iter().map(|&(lo, _)| lo).collect();
        let worker_hints: Vec<usize> = (0..nw)
            .map(|w| piece_owners.iter().position(|&m| (m & (1u64 << w)) != 0).unwrap_or(0))
            .collect();
        let all_mask = if nw == 64 { u64::MAX } else { (1u64 << nw) - 1 };
        let claimed = (0..pieces.len().div_ceil(64))
            .map(|_| core::sync::atomic::AtomicU64::new(0))
            .collect();
        let cvs = (0..pieces.len())
            .map(|_| core::cell::UnsafeCell::new([0u8; 32]))
            .collect();
        // Four adjacent pieces make an independent mini-subtree. Producers merge these in
        // parallel; the coordinator later has only the much smaller tree of mini-subtree roots.
        let mut merge_plan = Vec::new();
        let mut subtree_parts = Vec::with_capacity(subtrees.len());
        for &(first, count) in &subtrees {
            let count = count as usize;
            let width = count.min(4);
            let begin = merge_plan.len();
            for p in 0..count / width {
                merge_plan.push((first + p * width, width));
            }
            subtree_parts.push((begin, count / width));
        }
        let merged = (0..merge_plan.len())
            .map(|_| core::cell::UnsafeCell::new([0u8; 32]))
            .collect();
        let merged_ready = (0..merge_plan.len())
            .map(|_| core::sync::atomic::AtomicBool::new(false))
            .collect();
        Some(ParallelAbsorb {
            plain,
            head,
            x,
            total_len,
            subtrees,
            pieces,
            piece_owners,
            worker_starts,
            worker_hints,
            all_mask,
            done_mask: core::sync::atomic::AtomicU64::new(0),
            claimed,
            claimed_count: core::sync::atomic::AtomicUsize::new(0),
            workers_ready: (0..nw).map(|_| core::sync::atomic::AtomicBool::new(false)).collect(),
            cvs,
            merge_plan,
            subtree_parts,
            merged,
            merged_ready,
        })
    }

    /// Merge the subtree chaining values produced during overlapped hashing and absorb the
    /// final `1 ..= CHUNK_LEN` tail bytes. Any piece not yet claimed by a worker is hashed here.
    /// Produces the exact bit-identical transcript state as [`absorb_bytes_parallel`](Self::absorb_bytes_parallel).
    pub fn finish_bytes_parallel(&mut self, job: ParallelAbsorb, bytes: &[u8]) {
        assert_eq!(bytes.len(), job.total_len);
        for i in 0..job.pieces.len() {
            if job.try_claim(i) {
                unsafe { job.hash_piece(i, bytes.as_ptr(), bytes.len()); }
            }
        }
        let mut left = [[0u8; 32]; MAX_DEPTH];
        for (d, &(first, count)) in job.subtrees.iter().enumerate() {
            let (part_first, part_count) = job.subtree_parts[d];
            left[d] = if job.merged_ready[part_first..part_first + part_count]
                .iter().all(|ready| ready.load(core::sync::atomic::Ordering::Acquire)) {
                unsafe { job.merge_precomputed(part_first, part_count) }
            } else {
                unsafe { job.merge_subtree(first, count as usize) }
            };
        }
        let mut tail = Hasher::new();
        tail.set_input_offset(job.x);
        tail.update(&bytes[(job.x - job.head) as usize..]);
        self.state = Stream {
            left,
            depth: job.subtrees.len(),
            offset: job.x,
            tail,
        };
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
        let r = derive(&self.state, self.counter, label);
        self.counter += 1;
        r
    }
}

fn derive(state: &Stream, counter: u64, label: &[u8]) -> blake3::OutputReader {
    let suffix_len = 16 + label.len();
    let mut stack = [0u8; 64];
    let packed = if suffix_len <= stack.len() {
        stack[..8].copy_from_slice(&counter.to_le_bytes());
        stack[8..16].copy_from_slice(&(label.len() as u64).to_le_bytes());
        stack[16..suffix_len].copy_from_slice(label);
        Some(&stack[..suffix_len])
    } else {
        None
    };
    if state.depth == 0 {
        let mut tail = state.tail.clone();
        if let Some(buf) = packed {
            tail.update(buf);
        } else {
            tail.update(&counter.to_le_bytes());
            tail.update(&(label.len() as u64).to_le_bytes());
            tail.update(label);
        }
        return tail.finalize_xof();
    }
    if (suffix_len as u64) <= state.lowest() - state.tail.count() {
        let mut tail = state.tail.clone();
        if let Some(buf) = packed {
            tail.update(buf);
        } else {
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
    let mut state = state.clone();
    if let Some(buf) = packed {
        state.update(buf);
    } else {
        state.update(&counter.to_le_bytes());
        state.update(&(label.len() as u64).to_le_bytes());
        state.update(label);
    }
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

static SIGN_KEY: LazyLock<([u32; 8], blake3::platform::Platform)> = LazyLock::new(|| {
    let key = hazmat::hash_derive_key_context("labinius 2026 challenge signs v1");
    (
        blake3::platform::words_from_le_bytes_32(&key),
        blake3::platform::Platform::detect(),
    )
});

const POS_MASK: [[u128; 2]; MAX_WEIGHT + 1] = {
    let mut t = [[0u128; 2]; MAX_WEIGHT + 1];
    let mut w = 0;
    while w <= MAX_WEIGHT {
        t[w][0] = if w >= 16 { u128::MAX } else { (1u128 << (w * 8)) - 1 };
        t[w][1] = if w <= 16 {
            0
        } else if w >= 32 {
            u128::MAX
        } else {
            (1u128 << ((w - 16) * 8)) - 1
        };
        w += 1;
    }
    t
};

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
        self.signed_with_key(&SIGN_KEY)
    }

    #[inline(always)]
    fn signed_with_key(&self, key: &([u32; 8], blake3::platform::Platform)) -> Self {
        let &(mut cv, platform) = key;
        let w = self.weight;
        assert!(w <= MAX_WEIGHT, "weight {w} exceeds MAX_WEIGHT = {MAX_WEIGHT}");
        let mut block = [0u8; 64];
        block[..8].copy_from_slice(&(w as u64).to_le_bytes());
        // Copy all 32 position bytes with a precomputed mask (no dynamic-length memcpy call)
        // while zeroing any trailing bytes >= w so the single-block BLAKE3 input is exact.
        let [m0, m1] = POS_MASK[w];
        let lo = u128::from_le_bytes(self.positions[0..16].try_into().unwrap()) & m0;
        let hi = u128::from_le_bytes(self.positions[16..32].try_into().unwrap()) & m1;
        block[8..24].copy_from_slice(&lo.to_le_bytes());
        block[24..40].copy_from_slice(&hi.to_le_bytes());
        // Single-block derive-key material: CHUNK_START(1) | CHUNK_END(2) | ROOT(8) | DERIVE_KEY_MATERIAL(64) = 75.
        platform.compress_in_place(&mut cv, &block, (8 + w) as u8, 0, 75);
        let mask = ((1u64 << w) - 1) as u32;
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

/// L1D-resident Q1.10 i16 phase table for exact screening on AArch64 NEON:
/// 162 unsigned rows (pos/neg split avoids sign duplication, 4.85x smaller than signed f32):
///   - `b0`: roots 0..32  (32 re + 32 im = 128 B = 2 cache lines/row, 20.25 KiB)
///   - `b1`: roots 32..80 (48 re + 48 im = 192 B = 3 cache lines/row, 30.375 KiB)
///   - `r80`: root 80     (1 re + 1 im   = 4 B/row, 0.63 KiB, scalar)
/// Total = 51.26 KiB, fitting completely inside Neoverse V2's 64 KiB L1D cache.
/// For `weight <= 28`, `|sum| <= 28 * 1024 = 28672 < i16::MAX` and
/// `re^2 + im^2 <= 2 * 28672^2 = 1.644e9 < i32::MAX` (exact i16/i32, zero overflow).
#[cfg(any(target_arch = "aarch64", test))]
const I16_SCALE: i32 = 1024;
#[cfg(any(target_arch = "aarch64", test))]
const I16_SCALE_F64: f64 = 1024.0;
#[cfg(any(target_arch = "aarch64", test))]
const I16_B0: usize = 32;
#[cfg(any(target_arch = "aarch64", test))]
const I16_B1: usize = 48;
#[cfg(any(target_arch = "aarch64", test))]
const _: () = assert!(I16_B0 + I16_B1 + 1 == HALF);

#[cfg(any(target_arch = "aarch64", test))]
#[repr(align(64))]
struct PhaseI16B0([i16; 2 * I16_B0]);

#[cfg(any(target_arch = "aarch64", test))]
#[repr(align(64))]
struct PhaseI16B1([i16; 2 * I16_B1]);

#[cfg(any(target_arch = "aarch64", test))]
struct PhaseI16 {
    b0: Box<[PhaseI16B0; N162]>,
    b1: Box<[PhaseI16B1; N162]>,
    r80: [[i16; 2]; N162],
}

#[cfg(any(target_arch = "aarch64", test))]
static PHASE_I16: LazyLock<PhaseI16> = LazyLock::new(|| {
    let (re, im) = &*PHASE;
    let mut b0 = Vec::with_capacity(N162);
    let mut b1 = Vec::with_capacity(N162);
    let mut r80 = [[0i16; 2]; N162];
    for p in 0..N162 {
        let mut row0 = [0i16; 2 * I16_B0];
        for k in 0..I16_B0 {
            row0[k] = (re[p * LANES + k] * I16_SCALE_F64).round() as i16;
            row0[I16_B0 + k] = (im[p * LANES + k] * I16_SCALE_F64).round() as i16;
        }
        b0.push(PhaseI16B0(row0));

        let mut row1 = [0i16; 2 * I16_B1];
        for k in 0..I16_B1 {
            row1[k] = (re[p * LANES + I16_B0 + k] * I16_SCALE_F64).round() as i16;
            row1[I16_B1 + k] = (im[p * LANES + I16_B0 + k] * I16_SCALE_F64).round() as i16;
        }
        b1.push(PhaseI16B1(row1));

        r80[p] = [
            (re[p * LANES + (HALF - 1)] * I16_SCALE_F64).round() as i16,
            (im[p * LANES + (HALF - 1)] * I16_SCALE_F64).round() as i16,
        ];
    }
    PhaseI16 {
        b0: b0.into_boxed_slice().try_into().ok().unwrap(),
        b1: b1.into_boxed_slice().try_into().ok().unwrap(),
        r80,
    }
});

#[cfg(any(target_arch = "aarch64", test))]
#[derive(Clone, Copy)]
struct ScreenBounds {
    hi: i32,
    lo: i32,
    use_i16: bool,
}

#[cfg(any(target_arch = "aarch64", test))]
impl ScreenBounds {
    #[inline]
    fn new(weight: usize, bound_sq: f64) -> Self {
        if weight > 28 || !(bound_sq > 0.125 && bound_sq < 1600.0) {
            return Self { hi: 0, lo: 0, use_i16: false };
        }
        let r = bound_sq.sqrt();
        // Per-term Q1.10 coordinate error <= 0.5 / 1024 -> Euclidean error <= sqrt(2) * w / 2048
        // (+ 1e-6 margin absorbing f64 sum/sqrt rounding << 1e-10).
        let eps = (weight as f64) * (core::f64::consts::SQRT_2 / (2.0 * I16_SCALE_F64)) + 1e-6;
        let hi_f = (r + eps) * I16_SCALE_F64;
        let lo_f = (r - eps).max(0.0) * I16_SCALE_F64;
        Self {
            hi: (hi_f * hi_f).ceil() as i32,
            lo: (lo_f * lo_f).floor() as i32,
            use_i16: true,
        }
    }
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
    LazyLock::force(&PHASE_I16);
    LazyLock::force(&SIGN_KEY);
}

/// `canonical_inf_norm_sq(c) <= bound_sq`, one block of roots at a time so that a rejection stops
/// as soon as some root exceeds the bound. This is what the rejection loop calls: at the default
/// bound the great majority of attempts die in the first block.
fn within(c: &ShortChallenge, bound_sq: f64) -> bool {
    #[cfg(target_arch = "aarch64")]
    return unsafe { within_neon(c, bound_sq) };
    #[cfg(not(target_arch = "aarch64"))]
    unsafe { within_blocks(c, bound_sq) }
}

/// [`within_blocks`] on NEON: the same per-root sums (each root adds the signed phase rows in
/// term order from zero, then `re * re + im * im` without fusing, compared with `> bound_sq`),
/// eight roots at a time so that the accumulators stay in registers, returning at the first
/// eight with a root over the bound. Each root's value is bit-identical to the AVX-512 kernel's,
/// so the decision is too (eight at a time measured faster than sixteen or twenty-four).
#[cfg(target_arch = "aarch64")]
#[cold]
#[inline(never)]
unsafe fn within_neon_f64(c: &ShortChallenge, bound_sq: f64) -> bool {
    use core::arch::aarch64::*;
    const STEP: usize = 8;
    const _: () = assert!(LANES % STEP == 0);
    let (re, im) = &*PHASE;
    let b = vdupq_n_f64(bound_sq);
    let mut off = 0;
    while off < LANES {
        let mut vr = [vdupq_n_f64(0.0); STEP / 2];
        let mut vi = [vdupq_n_f64(0.0); STEP / 2];
        for i in 0..c.weight {
            let row = c.positions[i] as usize * LANES + off;
            let s = vdupq_n_u64((((c.signs >> i) & 1) as u64) << 63);
            for k in 0..STEP / 2 {
                let pr = vreinterpretq_u64_f64(vld1q_f64(re.as_ptr().add(row + 2 * k)));
                let pi = vreinterpretq_u64_f64(vld1q_f64(im.as_ptr().add(row + 2 * k)));
                vr[k] = vaddq_f64(vr[k], vreinterpretq_f64_u64(veorq_u64(s, pr)));
                vi[k] = vaddq_f64(vi[k], vreinterpretq_f64_u64(veorq_u64(s, pi)));
            }
        }
        let mut over = vdupq_n_u64(0);
        for k in 0..STEP / 2 {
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

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn eval_block_i16<const V: usize>(
    base: *const i16,
    positions: *const u8,
    mut pos_bits: u32,
    mut neg_bits: u32,
) -> i32 {
    use core::arch::aarch64::*;
    let stride = 16 * V;
    let mut vr = [vdupq_n_s16(0); V];
    let mut vi = [vdupq_n_s16(0); V];
    while pos_bits != 0 {
        let i = pos_bits.trailing_zeros() as usize;
        pos_bits &= pos_bits - 1;
        let row = base.add((*positions.add(i) as usize) * stride);
        for k in 0..V {
            vr[k] = vaddq_s16(vr[k], vld1q_s16(row.add(8 * k)));
        }
        for k in 0..V {
            vi[k] = vaddq_s16(vi[k], vld1q_s16(row.add(8 * (V + k))));
        }
    }
    while neg_bits != 0 {
        let i = neg_bits.trailing_zeros() as usize;
        neg_bits &= neg_bits - 1;
        let row = base.add((*positions.add(i) as usize) * stride);
        for k in 0..V {
            vr[k] = vsubq_s16(vr[k], vld1q_s16(row.add(8 * k)));
        }
        for k in 0..V {
            vi[k] = vsubq_s16(vi[k], vld1q_s16(row.add(8 * (V + k))));
        }
    }
    let mut max_sq = vdupq_n_s32(0);
    for k in 0..V {
        let sq_lo = vmlal_s16(
            vmull_s16(vget_low_s16(vr[k]), vget_low_s16(vr[k])),
            vget_low_s16(vi[k]),
            vget_low_s16(vi[k]),
        );
        let sq_hi = vmlal_high_s16(vmull_high_s16(vr[k], vr[k]), vi[k], vi[k]);
        max_sq = vmaxq_s32(max_sq, vmaxq_s32(sq_lo, sq_hi));
    }
    vmaxvq_s32(max_sq)
}

/// Exact Q1.10 i16-screened NEON norm check: for `weight <= 28` and `0.125 < bound_sq < 1600.0`,
/// all sums fit in exact `i16` (`|sum| <= 28672 < 32767`) and squared norms in exact `i32`
/// (`re^2 + im^2 <= 1.644e9 < i32::MAX`). Any root with `qsq > hi` rejects immediately; any root
/// in `[lo, hi]` defers to `within_neon_f64`, guaranteeing 100% bit-identical decisions.
#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn within_neon_with_table(
    c: &ShortChallenge,
    bound_sq: f64,
    table: &PhaseI16,
    bounds: ScreenBounds,
) -> bool {
    if !bounds.use_i16 {
        return within_neon_f64(c, bound_sq);
    }
    let mask = (1u32 << c.weight) - 1;
    let pos_bits = (!c.signs) & mask;
    let neg_bits = c.signs & mask;
    let positions = c.positions.as_ptr();

    let max0 = eval_block_i16::<4>(table.b0.as_ptr().cast::<i16>(), positions, pos_bits, neg_bits);
    if max0 > bounds.hi {
        return false;
    }
    let mut need_exact = max0 >= bounds.lo;

    let max1 = eval_block_i16::<6>(table.b1.as_ptr().cast::<i16>(), positions, pos_bits, neg_bits);
    if max1 > bounds.hi {
        return false;
    }
    need_exact |= max1 >= bounds.lo;

    let mut r80 = 0i32;
    let mut i80 = 0i32;
    let mut pb = pos_bits;
    while pb != 0 {
        let i = pb.trailing_zeros() as usize;
        pb &= pb - 1;
        let [rr, ii] = *table.r80.get_unchecked(*positions.add(i) as usize);
        r80 += rr as i32;
        i80 += ii as i32;
    }
    let mut nb = neg_bits;
    while nb != 0 {
        let i = nb.trailing_zeros() as usize;
        nb &= nb - 1;
        let [rr, ii] = *table.r80.get_unchecked(*positions.add(i) as usize);
        r80 -= rr as i32;
        i80 -= ii as i32;
    }
    let sq80 = r80 * r80 + i80 * i80;
    if sq80 > bounds.hi {
        return false;
    }
    if need_exact || sq80 >= bounds.lo {
        within_neon_f64(c, bound_sq)
    } else {
        true
    }
}

#[cfg(target_arch = "aarch64")]
unsafe fn within_neon(c: &ShortChallenge, bound_sq: f64) -> bool {
    let bounds = ScreenBounds::new(c.weight, bound_sq);
    if !bounds.use_i16 {
        return within_neon_f64(c, bound_sq);
    }
    within_neon_with_table(c, bound_sq, &PHASE_I16, bounds)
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

const IDENT: [u8; N162] = {
    let mut a = [0u8; N162];
    let mut i = 0;
    while i < N162 {
        a[i] = i as u8;
        i += 1;
    }
    a
};

fn attempt(x: &mut Xof, weight: usize, perm: &mut [u8; N162]) -> ShortChallenge {
    assert!(
        weight <= MAX_WEIGHT && weight <= N162,
        "weight {weight} exceeds MAX_WEIGHT = {MAX_WEIGHT}"
    );
    *perm = IDENT;
    let mut out = ShortChallenge::zero();
    out.weight = weight;
    for i in 0..weight {
        let j = i + x.below((N162 - i) as u16) as usize;
        perm.swap(i, j);
    }
    let out_positions = &perm[..weight];
    let mut seen = [0u64; N162.div_ceil(64)];
    for &p in out_positions {
        // SAFETY: `perm` is a permutation of `0..N162` (162 < 192 = 3 * 64), so `p >> 6 < 3`.
        unsafe {
            *seen.get_unchecked_mut(p as usize >> 6) |= 1u64 << (p & 63);
        }
    }
    let mut n = 0usize;
    for (w, mut b) in seen.into_iter().enumerate() {
        let base = (64 * w) as u8;
        while b != 0 {
            // SAFETY: `seen` holds at most `weight <= MAX_WEIGHT` set bits.
            unsafe {
                *out.positions.get_unchecked_mut(n) = base + b.trailing_zeros() as u8;
            }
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
    let threads = crate::par::workers(n, 32);
    let mut out = vec![ShortChallenge::zero(); n];
    if n > 0 {
        warm();
        let sign_key = &*SIGN_KEY;
        #[cfg(target_arch = "aarch64")]
        let phase_i16 = &*PHASE_I16;
        #[cfg(target_arch = "aarch64")]
        let bounds = ScreenBounds::new(weight, bound_sq);
        // Dynamic short runs (4 samples/run for 1024 on 8 threads) eliminate geometric stragglers.
        let runs = (threads * 32).min(n);
        let out_addr = out.as_mut_ptr() as usize;
        crate::par::pool().run(runs, |w| {
            let s = n * w / runs;
            let e = n * (w + 1) / runs;
            let mut perm = [0u8; N162];
            for i in s..e {
                let mut x = Xof::new(derive(state, base + i as u64, LABEL));
                let c = loop {
                    let c = attempt(&mut x, weight, &mut perm).signed_with_key(sign_key);
                    #[cfg(target_arch = "aarch64")]
                    let ok = unsafe { within_neon_with_table(&c, bound_sq, phase_i16, bounds) };
                    #[cfg(not(target_arch = "aarch64"))]
                    let ok = within(&c, bound_sq);
                    if ok {
                        break c;
                    }
                };
                unsafe { (out_addr as *mut ShortChallenge).add(i).write(c) };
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
            for c in &par {
                let mut h = Hasher::new_derive_key("labinius 2026 challenge signs v1");
                h.update(&(c.weight as u64).to_le_bytes());
                h.update(&c.positions[..c.weight]);
                let bits = u32::from_le_bytes(h.finalize().as_bytes()[..4].try_into().unwrap());
                assert_eq!(c.signs, bits & (((1u64 << c.weight) - 1) as u32));
            }
            assert_eq!(a.sample_b128(b"after", 1), b.sample_b128(b"after", 1));
        }
    }

    #[test]
    fn row_absorb_and_element_count_have_distinct_framing() {
        let xs = [F162([1, 0, u64::MAX]), F162([0, 1 << 63, 7])];
        let bytes: Vec<u8> = xs.iter().flat_map(|x| x.0).flat_map(u64::to_le_bytes).collect();
        for byte_count in [false, true] {
            let mut expected = Transcript::new(b"framing");
            if byte_count {
                expected.absorb_bytes(&bytes);
            } else {
                expected.absorb_u64(xs.len() as u64);
                expected.state.update(&bytes);
            }
            let mut actual = Transcript::new(b"framing");
            if byte_count {
                actual.absorb_f162_bytes(&xs);
            } else {
                actual.absorb_f162(&xs);
            }
            let (mut u, mut v) = ([0u8; 32], [0u8; 32]);
            expected.fill(b"out", &mut u);
            actual.fill(b"out", &mut v);
            assert_eq!(u, v);
        }
    }

    #[test]
    fn derive_fast_paths_and_boundary_crossing_match_sequential() {
        let big = vec![0x5au8; 300_000];
        let long_label = [b'L'; 80];
        let labels: [&[u8]; 3] = [b"short-challenge", b"k", &long_label];
        // Test across tail offsets near the 1024-byte subtree carry boundary (exact fit, +1 overflow, far).
        for extra in [0usize, 1024 - 40, 1024 - 31, 1024 - 30, 1024 - 16, 1024 - 1, 1024] {
            let mut seq = Transcript::new(b"derive-boundary");
            let mut par = Transcript::new(b"derive-boundary");
            seq.absorb_bytes(&big);
            par.absorb_bytes_parallel(&big, 8);
            let pad = vec![0xa5u8; extra];
            seq.absorb_bytes(&pad);
            par.absorb_bytes(&pad);
            for label in labels {
                let (mut u, mut v) = ([0u8; 64], [0u8; 64]);
                seq.fill(label, &mut u);
                par.fill(label, &mut v);
                assert_eq!(u, v, "extra={extra} label_len={}", label.len());
            }
        }
    }

    #[test]
    fn i16_table_quantization_and_overflow_bounds() {
        let (re, im) = &*PHASE;
        let tbl = &*PHASE_I16;
        let half_lsb = 0.5 / I16_SCALE_F64 + 1e-15;
        let mut max_err_2d = 0.0f64;
        for p in 0..N162 {
            for k in 0..HALF {
                let (rq, iq) = if k < I16_B0 {
                    (tbl.b0[p].0[k], tbl.b0[p].0[I16_B0 + k])
                } else if k < I16_B0 + I16_B1 {
                    let j = k - I16_B0;
                    (tbl.b1[p].0[j], tbl.b1[p].0[I16_B1 + j])
                } else {
                    (tbl.r80[p][0], tbl.r80[p][1])
                };
                assert!(rq.abs() as i32 <= I16_SCALE && iq.abs() as i32 <= I16_SCALE);
                let er = (rq as f64 / I16_SCALE_F64 - re[p * LANES + k]).abs();
                let ei = (iq as f64 / I16_SCALE_F64 - im[p * LANES + k]).abs();
                assert!(er <= half_lsb && ei <= half_lsb);
                max_err_2d = max_err_2d.max(er.hypot(ei));
            }
        }
        assert!(max_err_2d <= core::f64::consts::SQRT_2 / (2.0 * I16_SCALE_F64) + 1e-12);
        // Certify zero i16 sum overflow and zero i32 squared-norm overflow for weight <= 28.
        let max_sum = 28i64 * I16_SCALE as i64;
        assert!(max_sum <= i16::MAX as i64);
        assert!(2 * max_sum * max_sum < i32::MAX as i64);
        // Certify ScreenBounds stays strictly inside i32 across the full active domain.
        for &w in &[0usize, 1, 14, 28] {
            for &bsq in &[0.126f64, 1.0, 144.0 + 1e-12, 1599.0] {
                let b = ScreenBounds::new(w, bsq);
                assert!(b.use_i16 && b.lo >= 0 && b.lo <= b.hi);
            }
        }
        assert!(!ScreenBounds::new(29, 144.0).use_i16);
        assert!(!ScreenBounds::new(28, 0.125).use_i16);
        assert!(!ScreenBounds::new(28, 1600.0).use_i16);
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn i16_screen_matches_exact_f64_across_attempts_and_boundaries() {
        warm();
        let mut t = Transcript::new(b"i16-screen-check");
        let mut perm = [0u8; N162];
        let mut x = Xof::new(t.reader(b"attempts"));
        let default_bound_sq = 144.0 + 1e-12;
        let mut accepted = 0usize;
        for _ in 0..2000 {
            let c = attempt(&mut x, 28, &mut perm).signed();
            let exact = unsafe { within_neon_f64(&c, default_bound_sq) };
            let fast = unsafe { within_neon(&c, default_bound_sq) };
            assert_eq!(fast, exact, "mismatch at default bound");
            if exact {
                accepted += 1;
            }
            // Also test right on the exact true norm boundary and across the fallback band edges.
            let norm_sq = canonical_inf_norm_sq(&c);
            for delta in [-0.6, -0.5, -1e-6, -1e-9, 0.0, 1e-9, 1e-6, 0.5, 0.6] {
                let b = (norm_sq + delta).max(0.0);
                assert_eq!(unsafe { within_neon(&c, b) }, unsafe { within_neon_f64(&c, b) });
            }
        }
        assert!(accepted > 0 && accepted < 2000);
        // Exercise edge weights (0, 1, 16, 29, 32) and signed() with dirty trailing position slots.
        for w in [0usize, 1, 16, 28, 29, 32] {
            let mut c = attempt(&mut x, w, &mut perm);
            let clean = c.signed();
            for j in w..MAX_WEIGHT {
                c.positions[j] = 0xAA;
            }
            let dirty = c.signed();
            assert_eq!(dirty.signs, clean.signs, "signed() tail mask mismatch at weight {w}");
            assert_eq!(
                unsafe { within_neon(&clean, default_bound_sq) },
                unsafe { within_neon_f64(&clean, default_bound_sq) }
            );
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

    #[test]
    fn overlapped_parallel_absorb_matches_sequential() {
        let mut x = 0x517c_c1b7_2722_0a95u64;
        let data: Vec<u8> = (0..3_317_760)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x as u8
            })
            .collect();
        for &(n, nw) in &[(3_317_760usize, 8usize), (3_317_760, 4), (4 * 65536, 8), (500_000, 3)] {
            let mut a = Transcript::new(b"labinius-fast/v1");
            a.absorb_bytes(&[0xAB; 32]);
            a.absorb_u64(24);
            a.absorb_u64(10);
            a.absorb_bytes(&35039150080u128.to_le_bytes());
            let mut b = a.clone();
            a.absorb_bytes(&data[..n]);

            let edges: Vec<(usize, usize)> = (0..nw)
                .map(|w| (n * w / nw, n * (w + 1) / nw))
                .collect();
            let job = b.prepare_bytes_parallel(n, &edges).expect("overlapped job");
            let mut out = vec![0u8; n];
            let out_addr = out.as_ptr() as usize;
            let blocks = crate::par::split_mut(&mut out, &edges);
            crate::par::for_each(blocks.into_iter().zip(edges.iter().copied()), |(blk, (lo, hi))| {
                blk.copy_from_slice(&data[lo..hi]);
                unsafe { job.worker_done_and_help(lo, out_addr as *const u8, n); }
            });
            b.finish_bytes_parallel(job, &out);

            let (mut u, mut v) = ([0u8; 64], [0u8; 64]);
            a.fill(b"after-overlap", &mut u);
            b.fill(b"after-overlap", &mut v);
            assert_eq!(u, v, "n={n} nw={nw}");
        }
    }

    #[test]
    fn overlapped_workers_premerge_every_complete_subtree() {
        use core::sync::atomic::Ordering;

        let n = 500_000usize;
        let workers = 4usize;
        let data: Vec<u8> = (0..n).map(|i| (i.wrapping_mul(137) >> 3) as u8).collect();
        let mut sequential = Transcript::new(b"labinius/premerged-subtrees");
        let mut overlapped = sequential.clone();
        sequential.absorb_bytes(&data);
        let edges: Vec<(usize, usize)> = (0..workers)
            .map(|w| (n * w / workers, n * (w + 1) / workers))
            .collect();
        let job = overlapped.prepare_bytes_parallel(n, &edges).expect("parallel absorb job");
        let out_addr = data.as_ptr() as usize;
        crate::par::for_each(edges.iter().copied(), |(lo, _)| unsafe {
            job.worker_done_and_help(lo, out_addr as *const u8, n);
        });
        assert!(job.merged_ready.iter().all(|ready| ready.load(Ordering::Acquire)));
        overlapped.finish_bytes_parallel(job, &data);
        assert_eq!(sequential.sample_b128(b"after", 1), overlapped.sample_b128(b"after", 1));
    }
}

/// Lock-free state for overlapping BLAKE3 subtree hashing into the producer workers that write
/// disjoint contiguous byte slices of a commitment buffer.
pub struct ParallelAbsorb {
    plain: Hasher,
    head: u64,
    x: u64,
    total_len: usize,
    subtrees: Vec<(usize, u64)>,
    pieces: Vec<(u64, u64)>,
    piece_owners: Vec<u64>,
    worker_starts: Vec<usize>,
    worker_hints: Vec<usize>,
    all_mask: u64,
    done_mask: core::sync::atomic::AtomicU64,
    claimed: Vec<core::sync::atomic::AtomicU64>,
    claimed_count: core::sync::atomic::AtomicUsize,
    /// A producer publishes here only after all pieces it claimed have their final CV.
    workers_ready: Vec<core::sync::atomic::AtomicBool>,
    cvs: Vec<core::cell::UnsafeCell<ChainingValue>>,
    /// Independent groups of at most four piece CVs, then their producer-computed roots.
    merge_plan: Vec<(usize, usize)>,
    subtree_parts: Vec<(usize, usize)>,
    merged: Vec<core::cell::UnsafeCell<ChainingValue>>,
    merged_ready: Vec<core::sync::atomic::AtomicBool>,
}

// SAFETY: `done_mask` Release/Acquire establishes happens-before from every producer worker's
// disjoint writes into the output buffer to any worker reading a piece whose `piece_owners`
// bits are all set. `claimed` `fetch_or` ensures each `cvs[i]` slot is written by at most one
// worker. Each producer publishes `workers_ready` after its final CV; acquiring every producer's
// flag publishes all CVs before workers merge them, and the pool join publishes those merges to
// `finish_bytes_parallel`.
unsafe impl Sync for ParallelAbsorb {}

impl ParallelAbsorb {
    #[inline(always)]
    fn try_claim(&self, i: usize) -> bool {
        use core::sync::atomic::Ordering;
        let slot = &self.claimed[i / 64];
        let bit = 1u64 << (i % 64);
        if slot.load(Ordering::Relaxed) & bit != 0 {
            return false;
        }
        if slot.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
            self.claimed_count.fetch_add(1, Ordering::Relaxed);
            true
        } else {
            false
        }
    }

    #[inline(never)]
    unsafe fn hash_piece(&self, i: usize, out_ptr: *const u8, out_len: usize) {
        let (start, len) = self.pieces[i];
        let cv = if start == 0 {
            let take = (len - self.head) as usize;
            debug_assert!(take <= out_len);
            let slice = core::slice::from_raw_parts(out_ptr, take);
            let mut h = self.plain.clone();
            h.update(slice);
            h.finalize_non_root()
        } else {
            let off = (start - self.head) as usize;
            let take = len as usize;
            debug_assert!(off + take <= out_len);
            let slice = core::slice::from_raw_parts(out_ptr.add(off), take);
            #[cfg(all(target_arch = "aarch64", target_os = "linux"))]
            if len >= 4 * CHUNK_LEN {
                let cv = x4::subtree_cv(slice, start);
                *self.cvs[i].get() = cv;
                return;
            }
            let mut h = Hasher::new();
            h.set_input_offset(start);
            h.update(slice);
            h.finalize_non_root()
        };
        *self.cvs[i].get() = cv;
    }

    /// Merge a power-of-two run of the transcript's already-published piece CVs. This is the same
    /// left-to-right tree that `Hasher::update` constructs for that run.
    unsafe fn merge_subtree(&self, first: usize, count: usize) -> ChainingValue {
        debug_assert!(count.is_power_of_two());
        if count == 1 {
            return *self.cvs[first].get();
        }
        if count == 2 {
            return hazmat::merge_subtrees_non_root(&*self.cvs[first].get(), &*self.cvs[first + 1].get(), Mode::Hash);
        }
        if count == 4 {
            let a = hazmat::merge_subtrees_non_root(&*self.cvs[first].get(), &*self.cvs[first + 1].get(), Mode::Hash);
            let b = hazmat::merge_subtrees_non_root(&*self.cvs[first + 2].get(), &*self.cvs[first + 3].get(), Mode::Hash);
            return hazmat::merge_subtrees_non_root(&a, &b, Mode::Hash);
        }
        let mut level: Vec<ChainingValue> = (first..first + count)
            .map(|i| *self.cvs[i].get())
            .collect();
        while level.len() > 1 {
            for i in 0..level.len() / 2 {
                level[i] = hazmat::merge_subtrees_non_root(&level[2 * i], &level[2 * i + 1], Mode::Hash);
            }
            level.truncate(level.len() / 2);
        }
        level[0]
    }

    /// Merge already-computed mini-subtree roots into their complete subtree.
    unsafe fn merge_precomputed(&self, first: usize, count: usize) -> ChainingValue {
        debug_assert!(count.is_power_of_two());
        if count == 1 {
            return *self.merged[first].get();
        }
        if count == 2 {
            return hazmat::merge_subtrees_non_root(&*self.merged[first].get(), &*self.merged[first + 1].get(), Mode::Hash);
        }
        if count == 4 {
            let a = hazmat::merge_subtrees_non_root(&*self.merged[first].get(), &*self.merged[first + 1].get(), Mode::Hash);
            let b = hazmat::merge_subtrees_non_root(&*self.merged[first + 2].get(), &*self.merged[first + 3].get(), Mode::Hash);
            return hazmat::merge_subtrees_non_root(&a, &b, Mode::Hash);
        }
        let mut level: Vec<ChainingValue> = (first..first + count)
            .map(|i| *self.merged[i].get())
            .collect();
        while level.len() > 1 {
            for i in 0..level.len() / 2 {
                level[i] = hazmat::merge_subtrees_non_root(&level[2 * i], &level[2 * i + 1], Mode::Hash);
            }
            level.truncate(level.len() / 2);
        }
        level[0]
    }

    /// Split independent four-piece mini-subtree merges over the producer workers. Every producer
    /// waits for published CVs rather than claimed pieces, so no worker can read a CV still being
    /// written by another one. The pool join publishes the mini-subtree roots to the coordinator.
    unsafe fn merge_owned_subtrees(&self, worker: usize, workers: usize) {
        use core::sync::atomic::Ordering;
        self.workers_ready[worker].store(true, Ordering::Release);
        while !self.workers_ready.iter().all(|ready| ready.load(Ordering::Acquire)) {
            core::hint::spin_loop();
        }
        for part in (worker..self.merge_plan.len()).step_by(workers) {
            let (first, count) = self.merge_plan[part];
            *self.merged[part].get() = self.merge_subtree(first, count);
            self.merged_ready[part].store(true, Ordering::Release);
        }
    }

    /// Publish that the worker owning the slice starting at `byte_start` has finished all writes
    /// to its slice, then hash its own L2-hot interior pieces first and steal any other ready
    /// pieces while slower producer workers finish.
    ///
    /// # Safety
    /// `out_ptr` must be valid for reads of `out_len == self.total_len` bytes for the duration
    /// of this call, and every worker owning `[edges[w].0, edges[w].1)` must have completed all
    /// writes to its slice and ceased mutating it before calling this method.
    pub unsafe fn worker_done_and_help(&self, byte_start: usize, out_ptr: *const u8, out_len: usize) {
        use core::sync::atomic::Ordering;
        debug_assert_eq!(out_len, self.total_len);
        let Some(w) = self.worker_starts.iter().position(|&s| s == byte_start) else {
            return;
        };
        let own = 1u64 << w;
        let mut done = self.done_mask.fetch_or(own, Ordering::AcqRel) | own;
        let n_pieces = self.pieces.len();
        let hint = self.worker_hints[w];

        // Pass 1: hash this worker's own interior pieces first while they are hot in private L2.
        for k in 0..n_pieces {
            let i = (hint + k) % n_pieces;
            if self.piece_owners[i] == own && self.try_claim(i) {
                self.hash_piece(i, out_ptr, out_len);
            }
        }

        // Pass 2: steal any ready pieces (including boundary pieces once both neighbors finish)
        // while slower producer workers are still running, then drain the final pieces once all
        // producer workers publish `done == all_mask`.
        loop {
            let scan_done = done;
            let mut did_work = false;
            for k in 0..n_pieces {
                let i = (hint + k) % n_pieces;
                let owners = self.piece_owners[i];
                if (scan_done & owners) == owners && self.try_claim(i) {
                    self.hash_piece(i, out_ptr, out_len);
                    did_work = true;
                }
            }
            if self.claimed_count.load(Ordering::Relaxed) >= n_pieces {
                break;
            }
            if !did_work {
                if scan_done == self.all_mask {
                    break;
                }
                core::hint::spin_loop();
            }
            done = self.done_mask.load(Ordering::Acquire);
        }
        self.merge_owned_subtrees(w, self.worker_starts.len());
    }
}
