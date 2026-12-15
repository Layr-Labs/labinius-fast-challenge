//! The fold `v = sum_j c_j W_j` straight from the binary words, with bit-sliced counters.
//!
//! # The algebra, in the verifier's terms
//!
//! A challenge `c_j` is a weight-28 signed subring element with positions `p_t` and signs; it
//! sits in `R_648` as `c_j(-X^4)`, whose coefficient of `X^{4p}` is the sign of position `p`
//! times `(-1)^p`. Ring element `m` of column `j` is binary: coefficient `4q + k` is bit `q` of
//! word `4m + k` of the column, and a word has 128 bits, so `q < 128`. The verifier's reference
//! fold computes, per element `m`,
//!
//! ```text
//!     raw[c] = sum_j sum_t sign_{j,t} * bits_{j,m}[c - 4 p_{j,t}]     (0 <= c < 2 * 648 - 1)
//!     for c = 1295 down to 648: raw[c - 324] += raw[c]; raw[c - 648] -= raw[c]
//! ```
//!
//! Index `c = 4 e + k` keeps the component `k`: contributions to `(e, k)` come from bit
//! `e - p_t` of word `4m + k`, for every `(j, t)` with `0 <= e - p_t < 128`, and `e` ranges
//! over `0 .. 289`. So for a fixed *row* `e` and a fixed lane `(m, k)`, the raw value is a signed
//! count of bits, and the reduction is the same shift-and-add on rows `e`.
//!
//! # The computation
//!
//! Lanes are `(m, k)` pairs, 512 of them per block (128 ring elements, the 512 consecutive words
//! `4 m + k` of a column slice). Each column's 512 words are transposed into 128 bit planes of
//! 512 lanes ([`Transposer`]); then, row by row, every contributing plane is pushed into a
//! carry-save accumulator ([`Pending`]: a binary counter of vectors, one full adder per three
//! vectors of equal weight) and the accumulator is flushed into the row's 16-plane bit-sliced
//! counter once per batch of columns. A negative term `-b` enters as `!b`, since `-b = !b - 1`,
//! and the number of negative terms of the row is subtracted at the end. Counts stay below
//! `28 * 1024 < 2^15`.
//!
//! Everything is XOR, AND and majority on 512-bit vectors: about four operations per term
//! against the hundreds of cycles per ring element a transform costs. [`Lanes`] is the vector
//! type — `__m512i` on x86-64, `[u64; 8]` elsewhere, the same algorithm over both — so the whole
//! fold runs and is tested on any machine.
//!
//! The lane order inside a 64-word tile follows [`word_at`], the byte scramble of the library's
//! GFNI tile transpose, so that transpose can feed this directly; the portable transposer uses
//! the same order.

/// Degree of the ring.
pub const N: usize = 648;
/// Rows of the raw fold: `e = q + p`, `q < 128`, `p < 162`.
pub const ROWS: usize = 289;
/// Bits of a word, the nonzero coefficients of a component.
pub const WORD_BITS: usize = 128;
/// Coefficients of a component after reduction.
pub const Q162: usize = 162;
/// Lanes per block: 512 words, 128 ring elements.
pub const LANES: usize = 512;
/// Ring elements per block.
pub const BLOCK_ELEMENTS: usize = LANES / 4;
/// Planes of the counter: counts are below `2^15`.
pub const COUNTER_PLANES: usize = 16;
/// Columns whose planes are resident together: 16 x 128 planes x 64 bytes = 128 KB.
pub const BATCH: usize = 16;

/// A challenge in the sparse form the library samples: `weight` sorted positions below 162, a
/// sign bit per position (`1` = negative).
#[derive(Clone, Copy, Debug)]
pub struct Challenge {
    pub positions: [u8; 32],
    pub signs: u32,
    pub weight: usize,
}

/// The word at byte position `p` of a transposed 64-word tile (the library's `bitmat::word_at`).
#[inline]
pub fn word_at(p: usize) -> usize {
    (((p >> 5) & 1) << 1) | ((p >> 4) & 1) | ((p & 0xf) << 2)
}

/// The word, within a 512-word block, that lane `l` carries.
#[inline]
pub fn lane_word(l: usize) -> usize {
    64 * (l / 64) + word_at(l % 64)
}

// =============================================================================================
// the vector type
// =============================================================================================

/// 512 lanes of one bit.
pub trait Lanes: Copy {
    fn zero() -> Self;
    fn ones() -> Self;
    /// # Safety
    /// `p` addresses 8 readable `u64`.
    unsafe fn load(p: *const u64) -> Self;
    /// # Safety
    /// `p` addresses 8 writable `u64`.
    unsafe fn store(self, p: *mut u64);
    fn xor(self, o: Self) -> Self;
    fn and(self, o: Self) -> Self;
    /// `(a ^ b ^ c, majority(a, b, c))`: a full adder on every lane.
    fn csa(a: Self, b: Self, c: Self) -> (Self, Self);
    /// The lanes as eight `u64`.
    fn words(self) -> [u64; 8];
    fn from_words(w: [u64; 8]) -> Self;
    /// The 16-plane bit-sliced counter at `planes` (plane `w` at `planes + 8 w`) as 512 `i32`
    /// counts.
    ///
    /// # Safety
    /// `planes` addresses `8 * COUNTER_PLANES` readable `u64`, `out` 512 writable `i32`.
    unsafe fn read_counter(planes: *const u64, out: *mut i32);
}

/// [`Lanes::read_counter`] one lane at a time, for the portable type and the tests.
///
/// # Safety
/// As [`Lanes::read_counter`].
pub unsafe fn read_counter_scalar(planes: *const u64, out: *mut i32) {
    for l in 0..LANES {
        let (word, bit) = (l / 64, l % 64);
        let mut v = 0i32;
        for w in 0..COUNTER_PLANES {
            v |= (((*planes.add(8 * w + word) >> bit) & 1) as i32) << w;
        }
        *out.add(l) = v;
    }
}

#[cfg(target_arch = "x86_64")]
mod vec512 {
    use super::Lanes;
    use core::arch::x86_64::*;

    #[derive(Clone, Copy)]
    pub struct V(pub __m512i);

    impl Lanes for V {
        #[inline(always)]
        fn zero() -> Self {
            V(unsafe { _mm512_setzero_si512() })
        }
        #[inline(always)]
        fn ones() -> Self {
            V(unsafe { _mm512_set1_epi64(-1) })
        }
        #[inline(always)]
        unsafe fn load(p: *const u64) -> Self {
            V(_mm512_loadu_si512(p as *const __m512i))
        }
        #[inline(always)]
        unsafe fn store(self, p: *mut u64) {
            _mm512_storeu_si512(p as *mut __m512i, self.0)
        }
        #[inline(always)]
        fn xor(self, o: Self) -> Self {
            V(unsafe { _mm512_xor_si512(self.0, o.0) })
        }
        #[inline(always)]
        fn and(self, o: Self) -> Self {
            V(unsafe { _mm512_and_si512(self.0, o.0) })
        }
        #[inline(always)]
        fn csa(a: Self, b: Self, c: Self) -> (Self, Self) {
            unsafe {
                (
                    V(_mm512_ternarylogic_epi64::<0x96>(a.0, b.0, c.0)),
                    V(_mm512_ternarylogic_epi64::<0xE8>(a.0, b.0, c.0)),
                )
            }
        }
        #[inline(always)]
        fn words(self) -> [u64; 8] {
            unsafe { core::mem::transmute(self.0) }
        }
        #[inline(always)]
        fn from_words(w: [u64; 8]) -> Self {
            V(unsafe { core::mem::transmute(w) })
        }
        unsafe fn read_counter(planes: *const u64, out: *mut i32) {
            // Sixteen lanes at a time: plane `w`'s bits for those lanes are a 16-bit mask, and
            // a masked broadcast of `1 << w` ORed over the planes rebuilds the counts.
            for g in 0..super::LANES / 16 {
                let (word, shift) = (g / 4, 16 * (g % 4));
                let mut acc = _mm512_setzero_si512();
                for w in 0..super::COUNTER_PLANES {
                    let bits = (*planes.add(8 * w + word) >> shift) as u16;
                    acc = _mm512_mask_or_epi32(acc, bits, acc, _mm512_set1_epi32(1 << w));
                }
                _mm512_storeu_si512(out.add(16 * g) as *mut __m512i, acc);
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
pub use vec512::V;

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
mod vec512 {
    use super::Lanes;

    #[derive(Clone, Copy)]
    pub struct V(pub [u64; 8]);

    impl Lanes for V {
        #[inline(always)]
        fn zero() -> Self {
            V([0; 8])
        }
        #[inline(always)]
        fn ones() -> Self {
            V([!0; 8])
        }
        #[inline(always)]
        unsafe fn load(p: *const u64) -> Self {
            V(core::ptr::read_unaligned(p as *const [u64; 8]))
        }
        #[inline(always)]
        unsafe fn store(self, p: *mut u64) {
            core::ptr::write_unaligned(p as *mut [u64; 8], self.0)
        }
        #[inline(always)]
        fn xor(self, o: Self) -> Self {
            V(core::array::from_fn(|i| self.0[i] ^ o.0[i]))
        }
        #[inline(always)]
        fn and(self, o: Self) -> Self {
            V(core::array::from_fn(|i| self.0[i] & o.0[i]))
        }
        #[inline(always)]
        fn csa(a: Self, b: Self, c: Self) -> (Self, Self) {
            (
                V(core::array::from_fn(|i| a.0[i] ^ b.0[i] ^ c.0[i])),
                V(core::array::from_fn(|i| {
                    (a.0[i] & b.0[i]) | (a.0[i] & c.0[i]) | (b.0[i] & c.0[i])
                })),
            )
        }
        #[inline(always)]
        fn words(self) -> [u64; 8] {
            self.0
        }
        #[inline(always)]
        fn from_words(w: [u64; 8]) -> Self {
            V(w)
        }
        unsafe fn read_counter(planes: *const u64, out: *mut i32) {
            super::read_counter_scalar(planes, out)
        }
    }
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
pub use vec512::V;

/// NEON: four 128-bit registers per 512-lane vector; the full adder's sum is one EOR3 (SHA3)
/// or two EORs, its majority one BSL on `a ^ b` (where `a` and `b` differ, `c` decides).
#[cfg(target_arch = "aarch64")]
mod neon512 {
    use super::Lanes;
    use core::arch::aarch64::*;

    #[derive(Clone, Copy)]
    pub struct V(pub [uint64x2_t; 4]);

    #[inline(always)]
    fn map2(a: V, b: V, f: impl Fn(uint64x2_t, uint64x2_t) -> uint64x2_t) -> V {
        V([f(a.0[0], b.0[0]), f(a.0[1], b.0[1]), f(a.0[2], b.0[2]), f(a.0[3], b.0[3])])
    }

    #[inline(always)]
    fn xor3(a: uint64x2_t, b: uint64x2_t, c: uint64x2_t) -> uint64x2_t {
        #[cfg(target_feature = "sha3")]
        unsafe {
            veor3q_u64(a, b, c)
        }
        #[cfg(not(target_feature = "sha3"))]
        unsafe {
            veorq_u64(veorq_u64(a, b), c)
        }
    }

    impl Lanes for V {
        #[inline(always)]
        fn zero() -> Self {
            unsafe { V([vdupq_n_u64(0); 4]) }
        }
        #[inline(always)]
        fn ones() -> Self {
            unsafe { V([vdupq_n_u64(!0); 4]) }
        }
        #[inline(always)]
        unsafe fn load(p: *const u64) -> Self {
            let x = vld1q_u64_x4(p);
            V([x.0, x.1, x.2, x.3])
        }
        #[inline(always)]
        unsafe fn store(self, p: *mut u64) {
            vst1q_u64_x4(p, uint64x2x4_t(self.0[0], self.0[1], self.0[2], self.0[3]))
        }
        #[inline(always)]
        fn xor(self, o: Self) -> Self {
            map2(self, o, |a, b| unsafe { veorq_u64(a, b) })
        }
        #[inline(always)]
        fn and(self, o: Self) -> Self {
            map2(self, o, |a, b| unsafe { vandq_u64(a, b) })
        }
        #[inline(always)]
        fn csa(a: Self, b: Self, c: Self) -> (Self, Self) {
            let mut s = a;
            let mut m = a;
            for i in 0..4 {
                let (x, y, z) = (a.0[i], b.0[i], c.0[i]);
                s.0[i] = xor3(x, y, z);
                m.0[i] = unsafe { vbslq_u64(veorq_u64(x, y), z, x) };
            }
            (s, m)
        }
        #[inline(always)]
        fn words(self) -> [u64; 8] {
            unsafe { core::mem::transmute(self.0) }
        }
        #[inline(always)]
        fn from_words(w: [u64; 8]) -> Self {
            V(unsafe { core::mem::transmute(w) })
        }
        /// Sixteen lanes at a time: each plane's 16 bits become 0/-1 bytes (a byte broadcast
        /// by TBL, then a bit test), weighted into a low and a high count byte, zipped to
        /// `u16` and widened to `i32`.
        unsafe fn read_counter(planes: *const u64, out: *mut i32) {
            const _: () = assert!(super::COUNTER_PLANES == 16);
            let idx = vcombine_u8(vdup_n_u8(0), vdup_n_u8(1));
            let bits: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
            let bits = vld1q_u8(bits.as_ptr());
            for g in 0..super::LANES / 16 {
                let (word, shift) = (g / 4, 16 * (g % 4));
                let mut lo = vdupq_n_u8(0);
                let mut hi = vdupq_n_u8(0);
                for w in 0..8 {
                    let b = vreinterpretq_u8_u64(vdupq_n_u64(*planes.add(8 * w + word) >> shift));
                    let m = vtstq_u8(vqtbl1q_u8(b, idx), bits);
                    lo = vorrq_u8(lo, vandq_u8(m, vdupq_n_u8(1 << w)));
                    let b = vreinterpretq_u8_u64(vdupq_n_u64(*planes.add(8 * (w + 8) + word) >> shift));
                    let m = vtstq_u8(vqtbl1q_u8(b, idx), bits);
                    hi = vorrq_u8(hi, vandq_u8(m, vdupq_n_u8(1 << w)));
                }
                let a = vreinterpretq_u16_u8(vzip1q_u8(lo, hi));
                let b = vreinterpretq_u16_u8(vzip2q_u8(lo, hi));
                let o = out.add(16 * g);
                vst1q_s32(o, vreinterpretq_s32_u32(vmovl_u16(vget_low_u16(a))));
                vst1q_s32(o.add(4), vreinterpretq_s32_u32(vmovl_high_u16(a)));
                vst1q_s32(o.add(8), vreinterpretq_s32_u32(vmovl_u16(vget_low_u16(b))));
                vst1q_s32(o.add(12), vreinterpretq_s32_u32(vmovl_high_u16(b)));
            }
        }
    }
}

#[cfg(target_arch = "aarch64")]
pub use neon512::V;

// =============================================================================================
// the transpose
// =============================================================================================

/// 512 words into 128 bit planes: `out[q]` holds bit `q` of the words, lane `l` carrying word
/// [`lane_word`]`(l)` of the block, or whatever [`Transposer::lane_word`] says.
pub trait Transposer {
    /// # Safety
    /// `words` addresses 512 readable `u128`.
    unsafe fn planes<L: Lanes>(&self, words: *const u128, out: &mut [L; WORD_BITS]);
    /// The word (within the block) lane `l` carries.
    fn lane_word(&self, l: usize) -> usize {
        lane_word(l)
    }
}

/// The portable transpose: eight 64-word tiles, each a 128 x 64 bit matrix transposed with the
/// classic swap network, lanes in [`word_at`] order.
pub struct Portable;

/// The same with any lane order: lane `l` carries word `map(l)` of the block.
pub struct PortableWith(pub fn(usize) -> usize);

/// # Safety
/// `words` addresses 512 readable `u128`.
pub unsafe fn portable_planes<L: Lanes>(
    words: *const u128,
    out: &mut [L; WORD_BITS],
    map: fn(usize) -> usize,
) {
    let mut planes = [[0u64; 8]; WORD_BITS];
    for tile in 0..8 {
        // Gather the tile's 64 words in lane order, as two 64 x 64 bit matrices.
        let mut lo = [0u64; 64];
        let mut hi = [0u64; 64];
        for p in 0..64 {
            let w = *words.add(map(64 * tile + p));
            lo[p] = w as u64;
            hi[p] = (w >> 64) as u64;
        }
        transpose64(&mut lo);
        transpose64(&mut hi);
        for q in 0..64 {
            planes[q][tile] = lo[q];
            planes[64 + q][tile] = hi[q];
        }
    }
    for (o, p) in out.iter_mut().zip(&planes) {
        *o = L::from_words(*p);
    }
}

impl Transposer for Portable {
    unsafe fn planes<L: Lanes>(&self, words: *const u128, out: &mut [L; WORD_BITS]) {
        portable_planes(words, out, lane_word)
    }
}

impl Transposer for PortableWith {
    unsafe fn planes<L: Lanes>(&self, words: *const u128, out: &mut [L; WORD_BITS]) {
        portable_planes(words, out, self.0)
    }
    fn lane_word(&self, l: usize) -> usize {
        (self.0)(l)
    }
}

/// The lane order the GFNI path produces: the `gf2p8affine` by the identity transposes each
/// qword's 8x8 bits with the byte index reversed, so within every group of eight lanes the
/// order of [`word_at`] runs backwards.
#[inline]
pub fn lane_word_reversed8(l: usize) -> usize {
    64 * (l / 64) + word_at(8 * ((l % 64) / 8) + 7 - (l % 8))
}

/// In-place transpose of a 64 x 64 bit matrix held as 64 rows: afterwards row `b` bit `a` is
/// the old row `a` bit `b`.
pub fn transpose64(m: &mut [u64; 64]) {
    let mut j = 32;
    let mut mask = 0x0000_0000_FFFF_FFFFu64;
    while j != 0 {
        let mut k = 0;
        while k < 64 {
            for i in k..k + j {
                let t = ((m[i] >> j) ^ m[i + j]) & mask;
                m[i] ^= t << j;
                m[i + j] ^= t;
            }
            k += 2 * j;
        }
        j >>= 1;
        mask ^= mask << j;
    }
}

// =============================================================================================
// the accumulator
// =============================================================================================

/// A binary counter of vectors: at most two pending vectors per weight `2^w`; a third of the
/// same weight is combined with them by one full adder, whose carry moves up one weight. Used
/// for the few vectors a row visit leaves over, not for the inputs themselves.
struct Pending<L: Lanes> {
    slots: [[L; 2]; COUNTER_PLANES],
    count: [u8; COUNTER_PLANES],
}

impl<L: Lanes> Pending<L> {
    #[inline(always)]
    fn new() -> Self {
        Pending {
            slots: [[L::zero(); 2]; COUNTER_PLANES],
            count: [0; COUNTER_PLANES],
        }
    }

    /// Add `x` at weight `2^w`.
    #[inline(always)]
    fn push(&mut self, mut x: L, mut w: usize) {
        loop {
            match self.count[w] {
                0 => {
                    self.slots[w][0] = x;
                    self.count[w] = 1;
                    return;
                }
                1 => {
                    self.slots[w][1] = x;
                    self.count[w] = 2;
                    return;
                }
                _ => {
                    let (s, c) = L::csa(self.slots[w][0], self.slots[w][1], x);
                    self.slots[w][0] = s;
                    self.count[w] = 1;
                    x = c;
                    w += 1;
                    debug_assert!(w < COUNTER_PLANES, "the pending sum overflows the counter");
                }
            }
        }
    }

    /// Add everything pending into the 16-plane bit-sliced counter at `planes` (plane `w` at
    /// `planes + 8 w`): the pending vectors are first compressed to one digit per weight (a
    /// full adder per weight over the two slots and the carry from below), and that number is
    /// added to the counter with a ripple of full adders. The two carry chains are independent.
    ///
    /// # Safety
    /// `planes` addresses `8 * COUNTER_PLANES` writable `u64`.
    #[inline(always)]
    unsafe fn flush_into(&self, planes: *mut u64) {
        let mut carry_pending = L::zero();
        let mut carry_add = L::zero();
        for w in 0..COUNTER_PLANES {
            let (a, b) = (self.slots[w][0], self.slots[w][1]);
            let (digit, up) = match self.count[w] {
                0 => (carry_pending, L::zero()),
                1 => (a.xor(carry_pending), a.and(carry_pending)),
                _ => L::csa(a, b, carry_pending),
            };
            carry_pending = up;
            let p = planes.add(8 * w);
            let (sum, out) = L::csa(L::load(p), digit, carry_add);
            sum.store(p);
            carry_add = out;
        }
        // Counts stay below 2^15, so nothing is carried out of the top plane.
    }
}

/// The Harley–Seal state: one vector each of weight 1, 2, 4 and 8.
struct Hs<L: Lanes> {
    ones: L,
    twos: L,
    fours: L,
    eights: L,
}

impl<L: Lanes> Hs<L> {
    #[inline(always)]
    fn new() -> Self {
        Hs {
            ones: L::zero(),
            twos: L::zero(),
            fours: L::zero(),
            eights: L::zero(),
        }
    }

    /// Sixteen inputs through fifteen full adders: the weight-16 carry comes back, the rest
    /// stays in the state.
    #[inline(always)]
    fn add16(&mut self, x: &[L; 16]) -> L {
        let (ones, twos_a) = L::csa(self.ones, x[0], x[1]);
        let (ones, twos_b) = L::csa(ones, x[2], x[3]);
        let (twos, fours_a) = L::csa(self.twos, twos_a, twos_b);
        let (ones, twos_a) = L::csa(ones, x[4], x[5]);
        let (ones, twos_b) = L::csa(ones, x[6], x[7]);
        let (twos, fours_b) = L::csa(twos, twos_a, twos_b);
        let (fours, eights_a) = L::csa(self.fours, fours_a, fours_b);
        let (ones, twos_a) = L::csa(ones, x[8], x[9]);
        let (ones, twos_b) = L::csa(ones, x[10], x[11]);
        let (twos, fours_a) = L::csa(twos, twos_a, twos_b);
        let (ones, twos_a) = L::csa(ones, x[12], x[13]);
        let (ones, twos_b) = L::csa(ones, x[14], x[15]);
        let (twos, fours_b) = L::csa(twos, twos_a, twos_b);
        let (fours, eights_b) = L::csa(fours, fours_a, fours_b);
        let (eights, sixteens) = L::csa(self.eights, eights_a, eights_b);
        self.ones = ones;
        self.twos = twos;
        self.fours = fours;
        self.eights = eights;
        sixteens
    }
}

// =============================================================================================
// one block
// =============================================================================================

/// A column's challenge in the form the row loop reads: per term its position and its sign as a
/// mask (`!0` negative, `0` positive) — the embedding `c(-X^4)`: the sign bit times `(-1)^p`.
#[derive(Clone, Copy)]
struct Terms {
    position: [u8; 32],
    negative: [u8; 32],
}

impl Terms {
    fn of(c: &Challenge) -> Terms {
        let mut t = Terms {
            position: [0; 32],
            negative: [0; 32],
        };
        for i in 0..c.weight {
            let p = c.positions[i];
            assert!((p as usize) < Q162, "a position is below 162");
            if i > 0 {
                assert!(p > t.position[i - 1], "positions are sorted and distinct");
            }
            t.position[i] = p;
            t.negative[i] = (((c.signs >> i) & 1 == 1) ^ (p % 2 == 1)) as u8;
        }
        t
    }
}

/// For every column and row, the terms that reach the row: `t` in `lo .. hi` has
/// `0 <= e - p_t < 128`. Positions are sorted, so the terms form a run.
pub struct Reach {
    columns: usize,
    lo_hi: Vec<[u8; 2]>,
}

impl Reach {
    /// Positions are sorted, so with `e` increasing, `hi(e) = #{t : p_t <= e}` and
    /// `lo(e) = #{t : p_t + 128 <= e}` both advance monotonically: one sweep per column.
    pub fn of(challenges: &[Challenge]) -> Reach {
        let mut lo_hi = vec![[0u8; 2]; challenges.len() * ROWS];
        for (j, c) in challenges.iter().enumerate() {
            let (mut lo, mut hi) = (0usize, 0usize);
            for e in 0..ROWS {
                while hi < c.weight && c.positions[hi] as usize <= e {
                    hi += 1;
                }
                while lo < c.weight && c.positions[lo] as usize + WORD_BITS <= e {
                    lo += 1;
                }
                lo_hi[j * ROWS + e] = [lo.min(hi) as u8, hi as u8];
            }
        }
        Reach {
            columns: challenges.len(),
            lo_hi,
        }
    }

    /// The same table term by term, the oracle of the tests.
    #[cfg(test)]
    fn brute(challenges: &[Challenge]) -> Reach {
        let mut lo_hi = vec![[0u8; 2]; challenges.len() * ROWS];
        for (j, c) in challenges.iter().enumerate() {
            for e in 0..ROWS {
                let mut lo = c.weight;
                let mut hi = 0;
                for t in 0..c.weight {
                    let p = c.positions[t] as usize;
                    if p <= e && e - p < WORD_BITS {
                        lo = lo.min(t);
                        hi = t + 1;
                    }
                }
                lo_hi[j * ROWS + e] = [lo.min(hi) as u8, hi as u8];
            }
        }
        Reach {
            columns: challenges.len(),
            lo_hi,
        }
    }
    #[inline(always)]
    fn of_row(&self, j: usize, e: usize) -> (usize, usize) {
        let r = self.lo_hi[j * ROWS + e];
        (r[0] as usize, r[1] as usize)
    }
}

/// The 16-plane counters of the [`ROWS`] rows of one block, plane-major per row.
struct Counters {
    planes: Vec<u64>,
}

impl Counters {
    fn new() -> Counters {
        Counters {
            planes: vec![0u64; ROWS * COUNTER_PLANES * 8],
        }
    }
    #[inline(always)]
    fn row(&mut self, e: usize) -> *mut u64 {
        unsafe { self.planes.as_mut_ptr().add(e * COUNTER_PLANES * 8) }
    }
    /// The count of row `e`, lane `l`.
    #[allow(dead_code)]
    fn count(&self, e: usize, l: usize) -> u32 {
        let base = e * COUNTER_PLANES * 8;
        let (word, bit) = (l / 64, l % 64);
        let mut v = 0u32;
        for w in 0..COUNTER_PLANES {
            v |= (((self.planes[base + 8 * w + word] >> bit) & 1) as u32) << w;
        }
        v
    }
}

/// The fold of one block: ring elements `block * 128 ..` of the fold, `out[i]` being element
/// `block * 128 + i`. `words` is the whole witness, `columns` columns of `column_words` words;
/// `challenges` one per column, `reach` their [`Reach`].
///
/// # Safety
/// AVX-512 F on x86-64 (the vector type), and `words` holds `columns * column_words` words with
/// `column_words` a multiple of 512 and `block * 512 + 512 <= column_words`.
pub unsafe fn fold_block<L: Lanes, T: Transposer>(
    words: *const u128,
    columns: usize,
    column_words: usize,
    challenges: &[Challenge],
    reach: &Reach,
    block: usize,
    transposer: &T,
    out: &mut [[i16; N]],
) {
    assert_eq!(challenges.len(), columns, "one challenge per column");
    assert_eq!(reach.columns, columns, "the reach is of these challenges");
    assert_eq!(out.len(), BLOCK_ELEMENTS, "one block of elements");
    let terms: Vec<Terms> = challenges.iter().map(Terms::of).collect();
    let mut counters = Counters::new();
    let mut negatives = vec![0u32; ROWS];
    // Each column's planes and their complements, so a negative term reads `!b` straight from
    // memory; `base[i][t]` is the address of term `t`'s plane for row 0, and row `e` reads it
    // `e` planes further on (`e - p_t` is the plane index).
    let mut planes: Vec<[L; 2 * WORD_BITS]> = (0..BATCH).map(|_| [L::zero(); 2 * WORD_BITS]).collect();
    let mut base = [[core::ptr::null::<L>(); 32]; BATCH];
    let mut negs = [0u32; BATCH];
    let mut list = [core::ptr::null::<L>(); 2 * BATCH * 32];
    let zero = L::zero();
    let zeros = [L::zero(); 16];
    for batch_start in (0..columns).step_by(BATCH) {
        let batch = BATCH.min(columns - batch_start);
        for i in 0..batch {
            let column = batch_start + i;
            let plane: &mut [L; 2 * WORD_BITS] = &mut planes[i];
            let (direct, complement) = plane.split_at_mut(WORD_BITS);
            let direct: &mut [L; WORD_BITS] = direct.try_into().unwrap();
            transposer.planes(words.add(column * column_words + block * LANES), direct);
            for q in 0..WORD_BITS {
                complement[q] = direct[q].xor(L::ones());
            }
            let t = &terms[column];
            let first = plane.as_ptr();
            for k in 0..32 {
                // Plane `e - p` of the direct or complemented set: `first + (neg ? 128 : 0) - p`,
                // then `+ e` per row. Positions are below 162 < 2^8; the pointer may point below
                // the array for rows the term does not reach, and is never dereferenced there.
                let offset = t.negative[k] as usize * WORD_BITS;
                base[i][k] = first.wrapping_add(offset).wrapping_sub(t.position[k] as usize);
            }
            negs[i] = (0..32).map(|k| t.negative[k] as u32).sum::<u32>();
            let _ = negs;
        }
        for e in 0..ROWS {
            // The planes reaching row `e`, listed.
            let mut n = 0usize;
            let mut negative = 0u32;
            for i in 0..batch {
                let j = batch_start + i;
                let (lo, hi) = reach.of_row(j, e);
                let t = &terms[j];
                let b = &base[i];
                for k in lo..hi {
                    *list.get_unchecked_mut(n) = b.get_unchecked(k).wrapping_add(e);
                    negative += *t.negative.get_unchecked(k) as u32;
                    n += 1;
                }
            }
            let mut hs = Hs::<L>::new();
            let mut pending = Pending::<L>::new();
            let mut at = 0usize;
            while at + 16 <= n {
                let x: [L; 16] = core::array::from_fn(|i| **list.get_unchecked(at + i));
                pending.push(hs.add16(&x), 4);
                at += 16;
            }
            if at < n {
                let mut x = zeros;
                for i in at..n {
                    x[i - at] = **list.get_unchecked(i);
                }
                pending.push(hs.add16(&x), 4);
            }
            let _ = zero;
            pending.push(hs.ones, 0);
            pending.push(hs.twos, 1);
            pending.push(hs.fours, 2);
            pending.push(hs.eights, 3);
            pending.flush_into(counters.row(e));
            negatives[e] += negative;
        }
    }
    // The raw rows as integers, then the verifier's reduction, then the elements.
    let mut raw = vec![0i32; ROWS * LANES];
    for e in 0..ROWS {
        let n = negatives[e] as i32;
        let row = &mut raw[e * LANES..(e + 1) * LANES];
        L::read_counter(counters.row(e), row.as_mut_ptr());
        for x in row.iter_mut() {
            *x -= n;
        }
    }
    for e in (Q162..ROWS).rev() {
        for l in 0..LANES {
            let x = raw[e * LANES + l];
            raw[(e - 81) * LANES + l] += x;
            raw[(e - Q162) * LANES + l] -= x;
        }
    }
    for l in 0..LANES {
        let word = transposer.lane_word(l);
        let (m, k) = (word / 4, word % 4);
        for q in 0..Q162 {
            out[m][4 * q + k] = i16::try_from(raw[q * LANES + l])
                .expect("a fold coefficient does not fit the wire codec");
        }
    }
}

/// Every block of the fold, serially: `out[m]` for every ring element `m` of the witness's
/// `column_words / 4` elements per column.
///
/// # Safety
/// As [`fold_block`].
pub unsafe fn fold_all<L: Lanes, T: Transposer>(
    words: *const u128,
    columns: usize,
    column_words: usize,
    challenges: &[Challenge],
    transposer: &T,
) -> Vec<[i16; N]> {
    assert!(column_words % LANES == 0, "a column is whole blocks");
    let elements = column_words / 4;
    let reach = Reach::of(challenges);
    let mut out = vec![[0i16; N]; elements];
    for (block, chunk) in out.chunks_mut(BLOCK_ELEMENTS).enumerate() {
        fold_block::<L, T>(words, columns, column_words, challenges, &reach, block, transposer, chunk);
    }
    out
}

// =============================================================================================
// the reference, for the tests and the runtime check
// =============================================================================================

/// The verifier's reference fold of one ring element: `v_m = sum_j c_j W_{j,m}` over the
/// integers, by shifted adds of the words' bits and the ring's reduction.
pub fn reference_element(
    words: &[u128],
    columns: usize,
    column_words: usize,
    challenges: &[Challenge],
    m: usize,
) -> [i16; N] {
    let mut raw = vec![0i32; 2 * N - 1];
    let mut bits = [0i32; N];
    for (j, c) in challenges.iter().enumerate() {
        let packed = &words[j * column_words + 4 * m..][..4];
        for (k, x) in packed.iter().enumerate() {
            for p in 0..N / 4 {
                bits[4 * p + k] = if p < WORD_BITS { ((x >> p) & 1) as i32 } else { 0 };
            }
        }
        for t in 0..c.weight {
            let position = c.positions[t] as usize;
            let negative = ((c.signs >> t) & 1 == 1) ^ (position % 2 == 1);
            let window = &mut raw[4 * position..4 * position + N];
            if negative {
                for (slot, &b) in window.iter_mut().zip(&bits) {
                    *slot -= b;
                }
            } else {
                for (slot, &b) in window.iter_mut().zip(&bits) {
                    *slot += b;
                }
            }
        }
    }
    for k in (N..2 * N - 1).rev() {
        let value = raw[k];
        raw[k] = 0;
        raw[k - N / 2] += value;
        raw[k - N] -= value;
    }
    let mut element = [0i16; N];
    for (slot, &value) in element.iter_mut().zip(&raw[..N]) {
        *slot = i16::try_from(value).expect("a fold coefficient does not fit the wire codec");
    }
    let _ = columns;
    element
}

#[cfg(test)]
pub(crate) mod tests_support {
    use super::*;

    pub fn next(x: &mut u128) -> u128 {
        *x ^= *x << 13;
        *x ^= *x >> 7;
        *x ^= *x << 17;
        x.wrapping_mul(0x2545F4914F6CDD1Du128) ^ (*x >> 64)
    }

    pub fn challenge(x: &mut u128, weight: usize) -> Challenge {
        let mut taken = [false; Q162];
        let mut positions = Vec::new();
        while positions.len() < weight {
            let p = (next(x) % Q162 as u128) as u8;
            if !taken[p as usize] {
                taken[p as usize] = true;
                positions.push(p);
            }
        }
        positions.sort_unstable();
        let mut c = Challenge {
            positions: [0; 32],
            signs: next(x) as u32 & (((1u64 << weight) - 1) as u32),
            weight,
        };
        c.positions[..weight].copy_from_slice(&positions);
        c
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    use super::tests_support::*;

    #[test]
    fn transpose64_is_a_transpose() {
        let mut x = 0x9E3779B97F4A7C15u128;
        let m: [u64; 64] = core::array::from_fn(|_| next(&mut x) as u64);
        let mut t = m;
        transpose64(&mut t);
        for a in 0..64 {
            for b in 0..64 {
                assert_eq!((t[b] >> a) & 1, (m[a] >> b) & 1, "({a}, {b})");
            }
        }
        transpose64(&mut t);
        assert_eq!(t, m);
    }

    #[test]
    fn portable_planes_hold_the_words_bits() {
        let mut x = 0x0123_4567_89AB_CDEFu128;
        let words: Vec<u128> = (0..LANES).map(|_| next(&mut x)).collect();
        let mut planes = [V::zero(); WORD_BITS];
        unsafe { Portable.planes(words.as_ptr(), &mut planes) };
        for q in 0..WORD_BITS {
            let w = planes[q].words();
            for l in 0..LANES {
                let bit = (w[l / 64] >> (l % 64)) & 1;
                assert_eq!(bit, ((words[lane_word(l)] >> q) & 1) as u64, "q {q} l {l}");
            }
        }
    }

    #[test]
    fn pending_counts_exactly() {
        let mut x = 0x2545F4914F6CDD1Du128;
        for n in [0usize, 1, 2, 3, 5, 17, 96, 300, 1000] {
            let inputs: Vec<[u64; 8]> = (0..n).map(|_| core::array::from_fn(|_| next(&mut x) as u64)).collect();
            let mut planes = [0u64; COUNTER_PLANES * 8];
            // Pre-load the counter with something, to exercise the ripple.
            for (i, p) in planes.iter_mut().enumerate() {
                *p = if i < 8 { next(&mut x) as u64 } else { 0 };
            }
            let before: Vec<u32> = (0..512)
                .map(|l| (0..COUNTER_PLANES).map(|w| (((planes[8 * w + l / 64] >> (l % 64)) & 1) as u32) << w).sum())
                .collect();
            let mut pending = Pending::<V>::new();
            for inp in &inputs {
                pending.push(V::from_words(*inp), 0);
            }
            unsafe { pending.flush_into(planes.as_mut_ptr()) };
            for l in 0..512 {
                let want: u32 = before[l]
                    + inputs.iter().map(|inp| ((inp[l / 64] >> (l % 64)) & 1) as u32).sum::<u32>();
                let got: u32 = (0..COUNTER_PLANES)
                    .map(|w| (((planes[8 * w + l / 64] >> (l % 64)) & 1) as u32) << w)
                    .sum();
                assert_eq!(got, want, "n {n} lane {l}");
            }
        }
    }

    #[test]
    fn any_lane_order_gives_the_same_fold() {
        let mut x = 0x5151_2323_7777u128;
        let (columns, column_words) = (9usize, 512usize);
        let words: Vec<u128> = (0..columns * column_words).map(|_| next(&mut x)).collect();
        let challenges: Vec<Challenge> = (0..columns).map(|_| challenge(&mut x, 28)).collect();
        let reach = Reach::of(&challenges);
        let mut a = vec![[0i16; N]; BLOCK_ELEMENTS];
        let mut b = vec![[0i16; N]; BLOCK_ELEMENTS];
        unsafe {
            fold_block::<V, Portable>(words.as_ptr(), columns, column_words, &challenges, &reach, 0, &Portable, &mut a);
            let t = PortableWith(lane_word_reversed8);
            fold_block::<V, PortableWith>(words.as_ptr(), columns, column_words, &challenges, &reach, 0, &t, &mut b);
        }
        assert_eq!(a, b);
        assert_eq!(a[3][..], reference_element(&words, columns, column_words, &challenges, 3)[..]);
    }

    #[test]
    fn reach_sweep_matches_brute_force() {
        let mut x = 0xA5A5_5A5Au128;
        let challenges: Vec<Challenge> = (0..40)
            .map(|j| challenge(&mut x, [0usize, 1, 2, 28, 7][j % 5]))
            .collect();
        // Both spell an empty run as some `lo >= hi`; compare the runs they denote.
        let canon = |r: &Reach| -> Vec<(usize, usize)> {
            r.lo_hi
                .iter()
                .map(|&[lo, hi]| if lo < hi { (lo as usize, hi as usize) } else { (0, 0) })
                .collect()
        };
        assert_eq!(canon(&Reach::of(&challenges)), canon(&Reach::brute(&challenges)));
    }

    #[test]
    fn counter_read_out_matches_the_scalar_one() {
        let mut x = 0xF00D_1234u128;
        let planes: Vec<u64> = (0..COUNTER_PLANES * 8).map(|_| next(&mut x) as u64).collect();
        let mut a = [0i32; LANES];
        let mut b = [0i32; LANES];
        unsafe {
            read_counter_scalar(planes.as_ptr(), a.as_mut_ptr());
            V::read_counter(planes.as_ptr(), b.as_mut_ptr());
        }
        assert_eq!(a[..], b[..]);
    }

    #[test]
    fn bit_sliced_fold_matches_the_reference() {
        let mut x = 0xDEAD_BEEF_CAFE_F00Du128;
        for (columns, column_words) in [(2usize, 512usize), (6, 1024), (17, 512), (40, 1536)] {
            let words: Vec<u128> = (0..columns * column_words).map(|_| next(&mut x)).collect();
            let challenges: Vec<Challenge> = (0..columns)
                .map(|j| challenge(&mut x, if j % 5 == 0 { 28 } else { 1 + (j % 28) }))
                .collect();
            let got = unsafe { fold_all::<V, Portable>(words.as_ptr(), columns, column_words, &challenges, &Portable) };
            let elements = column_words / 4;
            assert_eq!(got.len(), elements);
            for m in 0..elements {
                let want = reference_element(&words, columns, column_words, &challenges, m);
                assert_eq!(got[m][..], want[..], "columns {columns} element {m}");
            }
        }
    }
}

// =============================================================================================
// the NEON kernel: 128-lane planes, negacyclic slots, slot pairs
// =============================================================================================

/// The fold on NEON, tuned for Neoverse V2 (four 128-bit ALU pipes; `EOR3` only on one).
///
/// # The algebra
///
/// Per component, `v = sum_j c_j W_j` lives in `Z[Y] / (Y^162 - Y^81 + 1)`; since
/// `(Y^81 + 1)(Y^162 - Y^81 + 1) = Y^243 + 1`, the convolution is first taken in
/// `Z[Y] / (Y^243 + 1)` (243 *slots*: a term at position `p` adds bit `q` of the word at slot
/// `p + q`, and with the opposite sign at slot `p + q - 243` past the end) and then reduced:
/// output slot `s < 81` is `slot s - slot (s + 162)`, `81 <= s < 162` is `slot s + slot (s + 81)`.
///
/// # The computation
///
/// A *block* is 128 consecutive words of every column (32 ring elements); each column's 128
/// words are transposed into 128 bit planes of 128 lanes, one `q` register each, lane `l`
/// carrying word `l` of the block. Columns go in groups of [`GROUP`]; a group's planes sit in a
/// buffer with a zero guard plane after every column (and two in front), so a slot *pair*
/// `(2i, 2i + 1)` reads two adjacent planes per term — the one an offset names and the next —
/// and a term that reaches only one slot of the pair reads a guard for the other.
///
/// For every pair and every group the terms reaching the pair are a window of the group's
/// terms sorted by position (per sign), so the schedule is one sorted `u16` offset list per
/// sign and group plus per-pair `[lo, hi)` windows; the base pointer advances 32 bytes per pair.
/// The entries are summed by a 32-input carry-save tree per slot (full adders of three plain
/// ops: `t = a ^ b`, `s ^= t`, carry `BSL(t, s, a)`), the five low counter bits staying in
/// registers for the pair's pass and the tree's weight-32 carries counted in a three-bit
/// register counter that is added to the ten upper counter bits in memory every seven trees.
///
/// A negative term adds the complement of its plane, `!b = 1 - b`, and its pair's *bias*
/// takes one. The complement is never formed: a full adder of complemented inputs `!a`, `!b`
/// has the same sum, and the complement of its carry is `BSL(t, s', a)` (with `s' = s ^ t`),
/// three ops again, so a negative tree runs on the stored planes and passes complemented
/// carries up; its top carry is complemented once.
#[cfg(target_arch = "aarch64")]
pub mod neon {
    use super::{Challenge, N, Q162, WORD_BITS};
    use crate::ring::{Representation, RingElement};
    use core::arch::aarch64::*;

    /// Lanes per block: 64 words; each 128-bit NEON register holds two consecutive slots
    /// (`[slot 2p (low 64 bits) | slot 2p+1 (high 64 bits)]`), and `pass` processes a quad
    /// of 4 consecutive slots (`[4q, 4q+1]` in `s0` and `[4q+2, 4q+3]` in `s1`) per schedule
    /// walk — matching 128-lane's exact pass count (1x offset loads & full 2-chain ILP), while
    /// halving plane width to 8 B (`GROUP=44` -> 46.8 KiB L1D-resident, 24 groups instead of 34)
    /// and using 3-stage `t8` in `slice`.
    pub const LANES: usize = 64;
    pub const BLOCK_ELEMENTS: usize = LANES / 4;
    const SLOTS: usize = 243;
    const PAIRS: usize = SLOTS.div_ceil(2);
    const QUADS: usize = SLOTS.div_ceil(4);
    const _: () = assert!(PAIRS == 2 * QUADS);
    /// 44 columns/group -> 24 groups for 1024 columns (down from 34!), 46.8 KiB plane arena.
    pub const GROUP: usize = 44;
    #[cfg(target_os = "linux")]
    core::arch::global_asm!(include_str!("fold_pass_h5.S"));
    #[cfg(target_os = "linux")]
    extern "C" {
        fn labinius_fold_pass_h5_half(
            base: *const u8, pos: *const u16, neg: *const u16,
            win: *const [u16; 4], tail: *const [[u16; SUB]; 2],
            lo: *mut V, hi: *mut V, pairs: usize,
        );
    }
    /// Four leading zero planes before column 0 (planes 1..=3 are column 0's 3 leading guards).
    const GUARD: usize = 4;
    /// Planes per column: 128 bit planes + 3 trailing zero guards (= next column's 3 leading guards).
    const STRIDE: usize = WORD_BITS + 3;
    /// Four zero planes then four all-one planes immediately after this group's columns.
    fn pad_zero(columns: usize) -> usize { GUARD + columns * STRIDE }
    const PLANES: usize = GUARD + GROUP * STRIDE + 8;
    const OFFSET_PERIOD: usize = (u16::MAX as usize + 1) / 8;

    const SUB: usize = 8;
    const LO: usize = 6;
    const HI: usize = 9;
    const BIAS_PLANES: usize = 219;
    const MIRROR_FROM: usize = OFFSET_PERIOD - BIAS_PLANES;
    const _: () = assert!(PLANES <= OFFSET_PERIOD);
    const _: () = assert!(GUARD + (GROUP - 2) * STRIDE + BIAS_PLANES + WORD_BITS < OFFSET_PERIOD);
    const _: () = assert!(BIAS_PLANES + GUARD + (GROUP - 1) * STRIDE + 7 < OFFSET_PERIOD);
    const _: () = assert!(GUARD + BIAS_PLANES >= Q162);

    type V = uint8x16_t;

    pub fn fits(challenges: &[Challenge]) -> bool {
        challenges.iter().map(|c| c.weight).sum::<usize>() <= i16::MAX as usize
    }

    /// Maximum terms per group: at most `GROUP` columns * 32 positions * 2 (with negacyclic wrap).
    const MAX_GROUP_TERMS: usize = GROUP * 32 * 2;

    #[repr(align(64))]
    pub struct Group {
        first: usize,
        columns: usize,
        fasm_ok: bool,
        pos_len: usize,
        #[cfg_attr(not(test), allow(dead_code))]
        neg_len: usize,
        /// Per quad: positive `[lo, hi)`, negative `[lo, hi)`.
        win: [[u16; 4]; QUADS],
        tail: [[[u16; SUB]; 2]; QUADS],
        /// Contiguous positive (`0..pos_len`) then negative (`pos_len..pos_len+neg_len`) offsets.
        list_buf: [core::mem::MaybeUninit<u16>; MAX_GROUP_TERMS],
        /// Per slot: `[active_pos + active_neg, guard_neg]`, read only during planning.
        leaves: [[u16; 2]; SLOTS],
    }

    pub fn groups(columns: usize) -> usize {
        columns.div_ceil(GROUP)
    }
    fn group_first(columns: usize, g: usize) -> usize {
        g * columns / groups(columns)
    }

    const KEY0: i32 = 127;
    const KEYS: usize = KEY0 as usize + SLOTS;

    fn lag81_pairs(c: &Challenge, max_position: usize) -> (u32, u32) {
        let positions = &c.positions[..c.weight];
        let mut upper = [u8::MAX; 81];
        for (i, &p) in positions.iter().enumerate() {
            let p = p as usize;
            assert!(p < Q162, "a position is below 162");
            if p >= 81 {
                upper[p - 81] = i as u8;
            }
        }
        let mut moved = 0;
        let mut removed = 0;
        for (i, &p) in positions.iter().enumerate() {
            let p = p as usize;
            if p < 81 && p + Q162 <= max_position {
                let j = upper[p];
                if j != u8::MAX && ((c.signs >> i) ^ (c.signs >> j)) & 1 == 0 {
                    moved |= 1 << i;
                    removed |= 1 << j;
                    upper[p] = u8::MAX;
                }
            }
        }
        (moved, removed)
    }

    impl Group {
        #[inline(always)]
        fn pos_ptr(&self) -> *const u16 {
            self.list_buf.as_ptr().cast()
        }

        #[inline(always)]
        fn neg_ptr(&self) -> *const u16 {
            unsafe { self.list_buf.as_ptr().add(self.pos_len).cast() }
        }

        #[cfg(test)]
        fn list_slice(&self, sign: usize) -> &[u16] {
            unsafe {
                if sign == 0 {
                    core::slice::from_raw_parts(self.pos_ptr(), self.pos_len)
                } else {
                    core::slice::from_raw_parts(self.neg_ptr(), self.neg_len)
                }
            }
        }

        /// Initialize `dst` in place with zero heap allocations: single pass over `cs` buffering
        /// `(tagged_key, off)` on stack, flat scatter into `list_buf`, and O(1) telescoping `leaves`.
        unsafe fn init(challenges: &[Challenge], g: usize, dst: &mut core::mem::MaybeUninit<Group>) {
            let n = challenges.len();
            let first = group_first(n, g);
            let cs = &challenges[first..group_first(n, g + 1)];
            debug_assert!(cs.len() <= GROUP);
            let mut start = [[0u16; KEYS + 1]; 2];
            let mut raw = [core::mem::MaybeUninit::<(u16, u16)>::uninit(); MAX_GROUP_TERMS];
            let mut n_raw = 0usize;
            for (jl, c) in cs.iter().enumerate() {
                let col_usize = GUARD + jl * STRIDE + BIAS_PLANES;
                let col = col_usize as i32;
                let (moved_mask, removed_mask) = lag81_pairs(c, col_usize);
                for t in 0..c.weight {
                    if (removed_mask >> t) & 1 == 1 {
                        continue;
                    }
                    let moved = (moved_mask >> t) & 1 == 1;
                    let p = c.positions[t] as usize + usize::from(moved) * Q162;
                    let negative = ((c.signs >> t) & 1 == 1) ^ (p % 2 == 1) ^ moved;
                    let m = p as i32;
                    let sign = negative as usize;
                    let key = (m + KEY0) as usize;
                    let off = (8 * (col - m)) as u16;
                    start[sign][key + 1] += 1;
                    raw.get_unchecked_mut(n_raw).write((((sign as u16) << 15) | (key as u16), off));
                    n_raw += 1;
                    if p + WORD_BITS > SLOTS {
                        let m2 = m - SLOTS as i32;
                        let sign2 = (!negative) as usize;
                        let key2 = (m2 + KEY0) as usize;
                        let off2 = (8 * (col - m2)) as u16;
                        start[sign2][key2 + 1] += 1;
                        raw.get_unchecked_mut(n_raw).write((((sign2 as u16) << 15) | (key2 as u16), off2));
                        n_raw += 1;
                    }
                }
            }
            for st in start.iter_mut() {
                for k in 0..KEYS {
                    st[k + 1] += st[k];
                }
            }
            let pos_len = start[0][KEYS] as usize;
            let neg_len = start[1][KEYS] as usize;
            debug_assert_eq!(pos_len + neg_len, n_raw);
            debug_assert!(n_raw <= MAX_GROUP_TERMS);

            let out = dst.as_mut_ptr();
            core::ptr::addr_of_mut!((*out).first).write(first);
            core::ptr::addr_of_mut!((*out).columns).write(cs.len());
            core::ptr::addr_of_mut!((*out).pos_len).write(pos_len);
            core::ptr::addr_of_mut!((*out).neg_len).write(neg_len);

            let list_ptr = core::ptr::addr_of_mut!((*out).list_buf) as *mut u16;
            let mut at = start;
            let pos_off = pos_len as u16;
            for x in at[1].iter_mut() {
                *x += pos_off;
            }
            for i in 0..n_raw {
                let (tk, off) = raw.get_unchecked(i).assume_init();
                let sign = (tk >> 15) as usize;
                let key = (tk & 0x7fff) as usize;
                let idx = *at.get_unchecked(sign).get_unchecked(key) as usize;
                *at.get_unchecked_mut(sign).get_unchecked_mut(key) = (idx + 1) as u16;
                list_ptr.add(idx).write(off);
            }

            // A term at m reaches quad q ([4q ..= 4q+3]) when 4q - 127 <= m <= 4q + 3.
            let win_ptr = core::ptr::addr_of_mut!((*out).win) as *mut [u16; 4];
            let tail_ptr = core::ptr::addr_of_mut!((*out).tail) as *mut [[u16; SUB]; 2];
            let pad0 = pad_zero(cs.len());
            let mut fasm_ok = true;
            for q in 0..QUADS {
                let lo = 4 * q;
                let hi = (4 * q + 3 + KEY0 as usize + 1).min(KEYS);
                let w = [start[0][lo], start[0][hi], start[1][lo], start[1][hi]];
                win_ptr.add(q).write(w);
                fasm_ok &= (w[1] - w[0]) as usize / SUB < 112 && (w[3] - w[2]) as usize / SUB < 104;
                let t = core::array::from_fn(|sign| {
                    let (wlo, whi) = (w[2 * sign] as usize, w[2 * sign + 1] as usize);
                    let full = wlo + (whi - wlo) / SUB * SUB;
                    let pad = (8 * (BIAS_PLANES + pad0 + 4 * sign) - 32 * q) as u16;
                    let base = if sign == 0 { 0 } else { pos_len };
                    core::array::from_fn(|k| {
                        if full + k < whi { *list_ptr.add(base + full + k) } else { pad }
                    })
                });
                tail_ptr.add(q).write(t);
            }
            core::ptr::addr_of_mut!((*out).fasm_ok).write(fasm_ok);

            // Telescoping O(1) active/guard counts per slot:
            // terms active at slot s have m in [s - 127, s], i.e. key in [s, s + 128).
            let leaves_ptr = core::ptr::addr_of_mut!((*out).leaves) as *mut [u16; 2];
            for s in 0..SLOTS {
                let q = s / 4;
                let [_, _, n0, n1] = *win_ptr.add(q);
                let active_pos = start[0][s + WORD_BITS] - start[0][s];
                let active_neg = start[1][s + WORD_BITS] - start[1][s];
                let guard_neg = (n1 - n0) - active_neg;
                leaves_ptr.add(s).write([active_pos + active_neg, guard_neg]);
            }
        }

        pub fn of(challenges: &[Challenge], g: usize) -> Group {
            let mut slot = core::mem::MaybeUninit::<Group>::uninit();
            unsafe {
                Self::init(challenges, g, &mut slot);
                slot.assume_init()
            }
        }
    }

    fn schedule_bounds(groups: &[&Group]) -> ([i32; SLOTS + 1], bool) {
        let mut pos = [0i32; QUADS];
        let mut neg = [0i32; QUADS];
        for group in groups {
            for (q, &[p0, p1, n0, n1]) in group.win.iter().enumerate() {
                pos[q] += i32::from(p1 - p0);
                neg[q] += i32::from(n1 - n0);
            }
        }
        let safe = (0..81).all(|s| {
            let (a, b, c) = (s / 4, (s + 81) / 4, (s + 162) / 4);
            -neg[a] - pos[c] >= i32::from(i16::MIN)
                && -neg[b] - neg[c] >= i32::from(i16::MIN)
                && pos[a] + neg[c] <= i32::from(i16::MAX)
                && pos[b] + pos[c] <= i32::from(i16::MAX)
        });
        (core::array::from_fn(|i| neg[i / 4]), safe)
    }

    #[repr(C, align(64))]
    struct WsBuf {
        planes: [u64; BIAS_PLANES + PLANES + 1],
        lo: [V; PAIRS * LO],
        hi: [V; PAIRS * HI],
        tmp: [V; 64],
    }

    pub struct Workspace {
        buf: Box<WsBuf>,
        counts: Vec<[uint16x8_t; 8]>,
    }

    impl Workspace {
        pub fn new() -> Workspace { Self::width(HI) }

        fn width(_h: usize) -> Workspace {
            let layout = std::alloc::Layout::new::<WsBuf>();
            let ptr = unsafe { std::alloc::alloc(layout) as *mut WsBuf };
            if ptr.is_null() {
                std::alloc::handle_alloc_error(layout);
            }
            unsafe {
                // Only `planes` needs zero-initialization (halo/guard slots); `lo`/`hi` are
                // zeroed per block before `pass` and `tmp` is written before read.
                let p = core::ptr::addr_of_mut!((*ptr).planes) as *mut u8;
                core::ptr::write_bytes(p, 0, core::mem::size_of::<[u64; BIAS_PLANES + PLANES + 1]>());
            }
            Workspace {
                buf: unsafe { Box::from_raw(ptr) },
                counts: Vec::new(),
            }
        }
    }

    impl Default for Workspace {
        fn default() -> Self {
            Self::new()
        }
    }

    #[inline(always)]
    unsafe fn t16(r: [V; 16]) -> [V; 16] {
        let mut a = r;
        let mut b = r;
        for g in (0..16).step_by(2) {
            b[g] = vtrn1q_u8(a[g], a[g + 1]);
            b[g + 1] = vtrn2q_u8(a[g], a[g + 1]);
        }
        for g in [0, 1, 4, 5, 8, 9, 12, 13] {
            let (x, y) = (vreinterpretq_u16_u8(b[g]), vreinterpretq_u16_u8(b[g + 2]));
            a[g] = vreinterpretq_u8_u16(vtrn1q_u16(x, y));
            a[g + 2] = vreinterpretq_u8_u16(vtrn2q_u16(x, y));
        }
        for g in [0, 1, 2, 3, 8, 9, 10, 11] {
            let (x, y) = (vreinterpretq_u32_u8(a[g]), vreinterpretq_u32_u8(a[g + 4]));
            b[g] = vreinterpretq_u8_u32(vtrn1q_u32(x, y));
            b[g + 4] = vreinterpretq_u8_u32(vtrn2q_u32(x, y));
        }
        for g in 0..8 {
            let (x, y) = (vreinterpretq_u64_u8(b[g]), vreinterpretq_u64_u8(b[g + 8]));
            a[g] = vreinterpretq_u8_u64(vtrn1q_u64(x, y));
            a[g + 8] = vreinterpretq_u8_u64(vtrn2q_u64(x, y));
        }
        a
    }

    #[inline(always)]
    unsafe fn t8(r: [V; 8]) -> [V; 8] {
        let mut b = r;
        for g in (0..8).step_by(2) {
            b[g] = vtrn1q_u8(r[g], r[g + 1]);
            b[g + 1] = vtrn2q_u8(r[g], r[g + 1]);
        }
        let mut a = b;
        for g in [0, 1, 4, 5] {
            let (x, y) = (vreinterpretq_u16_u8(b[g]), vreinterpretq_u16_u8(b[g + 2]));
            a[g] = vreinterpretq_u8_u16(vtrn1q_u16(x, y));
            a[g + 2] = vreinterpretq_u8_u16(vtrn2q_u16(x, y));
        }
        let mut c = a;
        for g in 0..4 {
            let (x, y) = (vreinterpretq_u32_u8(a[g]), vreinterpretq_u32_u8(a[g + 4]));
            c[g] = vreinterpretq_u8_u32(vtrn1q_u32(x, y));
            c[g + 4] = vreinterpretq_u8_u32(vtrn2q_u32(x, y));
        }
        c
    }

    #[inline(always)]
    unsafe fn pf_slice_l2strm(p: *const u8) {
        core::arch::asm!(
            "prfm pldl2strm, [{p}, #0]",    "prfm pldl2strm, [{p}, #64]",
            "prfm pldl2strm, [{p}, #128]",  "prfm pldl2strm, [{p}, #192]",
            "prfm pldl2strm, [{p}, #256]",  "prfm pldl2strm, [{p}, #320]",
            "prfm pldl2strm, [{p}, #384]",  "prfm pldl2strm, [{p}, #448]",
            "prfm pldl2strm, [{p}, #512]",  "prfm pldl2strm, [{p}, #576]",
            "prfm pldl2strm, [{p}, #640]",  "prfm pldl2strm, [{p}, #704]",
            "prfm pldl2strm, [{p}, #768]",  "prfm pldl2strm, [{p}, #832]",
            "prfm pldl2strm, [{p}, #896]",  "prfm pldl2strm, [{p}, #960]",
            p = in(reg) p,
            options(nostack, preserves_flags, readonly)
        );
    }

    #[inline(always)]
    unsafe fn store_pair_plane<const LO_OFF: usize, const HI_OFF: usize>(dst: *mut u64, u0: V, u1: V) {
        core::arch::asm!(
            "stp {u0:d}, {u1:d}, [{dst}, #{lo}]",
            "trn2 {t:v}.2d, {u0:v}.2d, {u1:v}.2d",
            "str {t:q}, [{dst}, #{hi}]",
            dst = in(reg) dst,
            u0 = in(vreg) u0,
            u1 = in(vreg) u1,
            t = lateout(vreg) _,
            lo = const LO_OFF,
            hi = const HI_OFF,
            options(nostack, preserves_flags),
        );
    }

    #[inline(always)]
    unsafe fn slice_pass2_paired(dst: *mut u64, tmp: *const V) {
        for p in 0..4 {
            let i = 2 * p;
            let r0: [V; 8] = core::array::from_fn(|g| *tmp.add(8 * i + g));
            let r1: [V; 8] = core::array::from_fn(|g| *tmp.add(8 * (i + 1) + g));
            let c0 = t8(r0);
            let c1 = t8(r1);
            let d = dst.add(i);
            store_pair_plane::<0, 512>(d, c0[0], c1[0]);
            store_pair_plane::<64, 576>(d, c0[1], c1[1]);
            store_pair_plane::<128, 640>(d, c0[2], c1[2]);
            store_pair_plane::<192, 704>(d, c0[3], c1[3]);
            store_pair_plane::<256, 768>(d, c0[4], c1[4]);
            store_pair_plane::<320, 832>(d, c0[5], c1[5]);
            store_pair_plane::<384, 896>(d, c0[6], c1[6]);
            store_pair_plane::<448, 960>(d, c0[7], c1[7]);
        }
    }

    #[inline(always)]
    unsafe fn slice_pf(src: *const u8, pf: *const u8, dst: *mut u64, tmp: *mut V) {
        let m33 = vdupq_n_u8(0x33);
        let m55 = vdupq_n_u8(0x55);
        for g in 0..8 {
            let pp = pf.wrapping_add(128 * g);
            core::arch::asm!(
                "prfm pldl2strm, [{p}]",
                "prfm pldl2strm, [{p}, #64]",
                p = in(reg) pp,
                options(nostack, preserves_flags, readonly)
            );
            let p = src.add(128 * g);
            let mut a: [V; 8] = core::array::from_fn(|i| vld1q_u8(p.add(16 * i)));
            for i in 0..4 {
                let (x, y) = (a[i], a[i + 4]);
                a[i] = vsliq_n_u8::<4>(x, y);
                a[i + 4] = vsriq_n_u8::<4>(y, x);
            }
            for i in [0, 1, 4, 5] {
                let (x, y) = (a[i], a[i + 2]);
                a[i] = vbslq_u8(m33, x, vshlq_n_u8::<2>(y));
                a[i + 2] = vbslq_u8(m33, vshrq_n_u8::<2>(x), y);
            }
            for i in [0, 2, 4, 6] {
                let (x, y) = (a[i], a[i + 1]);
                a[i] = vbslq_u8(m55, x, vaddq_u8(y, y));
                a[i + 1] = vbslq_u8(m55, vshrq_n_u8::<1>(x), y);
            }
            for (i, &x) in a.iter().enumerate() {
                *tmp.add(8 * i + g) = x;
            }
        }
        slice_pass2_paired(dst, tmp);
    }

    #[inline(always)]
    pub unsafe fn slice(src: *const u8, dst: *mut u64, tmp: *mut V) {
        let m33 = vdupq_n_u8(0x33);
        let m55 = vdupq_n_u8(0x55);
        for g in 0..8 {
            let p = src.add(128 * g);
            let mut a: [V; 8] = core::array::from_fn(|i| vld1q_u8(p.add(16 * i)));
            for i in 0..4 {
                let (x, y) = (a[i], a[i + 4]);
                a[i] = vsliq_n_u8::<4>(x, y);
                a[i + 4] = vsriq_n_u8::<4>(y, x);
            }
            for i in [0, 1, 4, 5] {
                let (x, y) = (a[i], a[i + 2]);
                a[i] = vbslq_u8(m33, x, vshlq_n_u8::<2>(y));
                a[i + 2] = vbslq_u8(m33, vshrq_n_u8::<2>(x), y);
            }
            for i in [0, 2, 4, 6] {
                let (x, y) = (a[i], a[i + 1]);
                a[i] = vbslq_u8(m55, x, vaddq_u8(y, y));
                a[i + 1] = vbslq_u8(m55, vshrq_n_u8::<1>(x), y);
            }
            for (i, &x) in a.iter().enumerate() {
                *tmp.add(8 * i + g) = x;
            }
        }
        slice_pass2_paired(dst, tmp);
    }

    #[inline(always)]
    unsafe fn xor3_u64(a: uint64x2_t, b: uint64x2_t, c: uint64x2_t) -> uint64x2_t {
        #[cfg(target_feature = "sha3")]
        { veor3q_u64(a, b, c) }
        #[cfg(not(target_feature = "sha3"))]
        { veorq_u64(veorq_u64(a, b), c) }
    }

    #[inline(always)]
    unsafe fn xor3_u8(a: V, b: V, c: V) -> V {
        #[cfg(target_feature = "sha3")]
        { veor3q_u8(a, b, c) }
        #[cfg(not(target_feature = "sha3"))]
        { veorq_u8(veorq_u8(a, b), c) }
    }

    #[inline(always)]
    unsafe fn bits8x8_m(x: uint64x2_t, m0: uint64x2_t, m1: uint64x2_t, m2: uint64x2_t) -> uint64x2_t {
        let t = vandq_u64(veorq_u64(x, vshrq_n_u64::<7>(x)), m0);
        let x = xor3_u64(x, t, vshlq_n_u64::<7>(t));
        let t = vandq_u64(veorq_u64(x, vshrq_n_u64::<14>(x)), m1);
        let x = xor3_u64(x, t, vshlq_n_u64::<14>(t));
        let t = vandq_u64(veorq_u64(x, vshrq_n_u64::<28>(x)), m2);
        xor3_u64(x, t, vshlq_n_u64::<28>(t))
    }

    #[inline(always)]
    unsafe fn bits8x8(x: uint64x2_t) -> uint64x2_t {
        let m0 = vdupq_n_u64(0x00AA_00AA_00AA_00AA);
        let m1 = vdupq_n_u64(0x0000_CCCC_0000_CCCC);
        let m2 = vdupq_n_u64(0x0000_0000_F0F0_F0F0);
        bits8x8_m(x, m0, m1, m2)
    }

    #[inline(always)]
    pub unsafe fn unslice(p: [V; 16]) -> [uint16x8_t; 16] {
        let r = t16(p);
        core::array::from_fn(|k| {
            let x = vreinterpretq_u8_u64(bits8x8(vreinterpretq_u64_u8(r[k])));
            vreinterpretq_u16_u8(vzip1q_u8(x, vextq_u8::<8>(x, x)))
        })
    }

    #[inline(always)]
    fn opaque(mut t: V) -> V {
        unsafe {
            core::arch::asm!("/* {0:v} */", inout(vreg) t, options(pure, nomem, nostack, preserves_flags));
        }
        t
    }

    #[inline(always)]
    unsafe fn fa(s: &mut V, mut a: V, b: V) -> V {
        core::arch::asm!(
            "eor {b:v}.16b, {a:v}.16b, {b:v}.16b",
            "bit {a:v}.16b, {s:v}.16b, {b:v}.16b",
            "eor {s:v}.16b, {s:v}.16b, {b:v}.16b",
            a = inout(vreg) a, b = inout(vreg) b => _, s = inout(vreg) *s,
            options(pure, nomem, nostack, preserves_flags)
        );
        a
    }

    #[inline(always)]
    unsafe fn fa3(s: &mut V, mut a: V, b: V) -> V {
        let n: V;
        core::arch::asm!(
            "eor3 {n:v}.16b, {s:v}.16b, {a:v}.16b, {b:v}.16b",
            "eor {b:v}.16b, {a:v}.16b, {b:v}.16b",
            "bit {a:v}.16b, {s:v}.16b, {b:v}.16b",
            n = out(vreg) n, s = in(vreg) *s, a = inout(vreg) a, b = inout(vreg) b => _,
            options(pure, nomem, nostack, preserves_flags)
        );
        *s = n;
        a
    }

    const HB: usize = 3;
    const H_MAX: usize = (1 << HB) - 1;

    #[inline(always)]
    unsafe fn flush<const HIGH: usize>(p: *mut V, h: &[V; HB]) {
        let m = *p;
        *p = veorq_u8(m, h[0]);
        let mut c = vandq_u8(m, h[0]);
        for b in 1..HB {
            let m = *p.add(b);
            let t = opaque(veorq_u8(m, h[b]));
            *p.add(b) = veorq_u8(t, c);
            c = vbslq_u8(t, c, m);
        }
        for b in HB..HIGH {
            let m = *p.add(b);
            *p.add(b) = veorq_u8(m, c);
            c = vandq_u8(m, c);
        }
    }

    /// One quad's pass over one group: `s0` holds slots `[4q | 4q+1]` and `s1` holds
    /// slots `[4q+2 | 4q+3]` (loaded at `be + o` and `be + 16 + o`).
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    unsafe fn pass<const HIGH: usize>(
        be: *const u8,
        pos: *const u16,
        pos8: usize,
        neg: *const u16,
        neg8: usize,
        tail: &[[u16; SUB]; 2],
        lo: *mut V,
        hi: *mut V,
    ) {
        let bo = be.add(16);
        let z = vdupq_n_u8(0);
        let ones = vdupq_n_u8(0xFF);
        let mut s0: [V; LO] = core::array::from_fn(|b| *lo.add(b));
        let mut s1: [V; LO] = core::array::from_fn(|b| *lo.add(LO + b));
        let (mut r0, mut r1) = (z, z);
        let mut h0 = [z; HB];
        let mut h1 = [z; HB];
        let mut hn = 0usize;
        let (mut w0, mut w1) = (z, z);
        let mut t: *const u16;
        macro_rules! add_h {
            ($c0:expr, $c1:expr) => {{
                let (mut c0, mut c1) = ($c0, $c1);
                for b in 0..HB - 1 {
                    let u0 = vandq_u8(h0[b], c0);
                    h0[b] = veorq_u8(h0[b], c0);
                    let u1 = vandq_u8(h1[b], c1);
                    h1[b] = veorq_u8(h1[b], c1);
                    (c0, c1) = (u0, u1);
                }
                h0[HB - 1] = veorq_u8(h0[HB - 1], c0);
                h1[HB - 1] = veorq_u8(h1[HB - 1], c1);
            }};
        }
        macro_rules! two {
            ($off:expr, $neg:literal) => {{
                let w = (t.add($off & !3) as *const u64).read_unaligned();
                let o0 = (w >> (16 * ($off % 4))) as u16 as usize;
                let o1 = (w >> (16 * ($off % 4 + 1))) as u16 as usize;
                let a0 = vld1q_u8(be.add(o0));
                let b0 = vld1q_u8(be.add(o1));
                let c0 = if ($off / 2) % 2 == 0 { fa3(&mut s0[0], a0, b0) } else { fa(&mut r0, a0, b0) };
                let a1 = vld1q_u8(bo.add(o0));
                let b1 = vld1q_u8(bo.add(o1));
                let c1 = if ($off / 2) % 2 == 0 { fa3(&mut s1[0], a1, b1) } else { fa(&mut r1, a1, b1) };
                (c0, c1)
            }};
        }
        // Compute one lane's 4-term subtree before the other lane's: cuts peak live V-regs in
        // `tree64` from 34 -> <=31 (eliminating all Q-spills in `pass<5>` with 0 extra ops).
        macro_rules! four_lane {
            ($base:expr, $s:ident, $r:ident, $o0:expr, $o1:expr, $o2:expr, $o3:expr) => {{
                let a0 = vld1q_u8($base.add($o0));
                let b0 = vld1q_u8($base.add($o1));
                let x = fa3(&mut $s[0], a0, b0);
                let a1 = vld1q_u8($base.add($o2));
                let b1 = vld1q_u8($base.add($o3));
                let y = fa(&mut $r, a1, b1);
                fa3(&mut $s[1], x, y)
            }};
        }
        macro_rules! four {
            ($off:expr, $neg:literal) => {{
                let w = (t.add($off) as *const u64).read_unaligned();
                let o0 = (w as u16) as usize;
                let o1 = ((w >> 16) as u16) as usize;
                let o2 = ((w >> 32) as u16) as usize;
                let o3 = ((w >> 48) as u16) as usize;
                let x0 = four_lane!(be, s0, r0, o0, o1, o2, o3);
                let x1 = four_lane!(bo, s1, r1, o0, o1, o2, o3);
                (x0, x1)
            }};
        }
        macro_rules! eight {
            ($off:expr, $neg:literal) => {{
                let w0 = (t.add($off) as *const u64).read_unaligned();
                let w1 = (t.add($off + 4) as *const u64).read_unaligned();
                let x0 = four_lane!(be, s0, r0, (w0 as u16) as usize, ((w0 >> 16) as u16) as usize,
                                    ((w0 >> 32) as u16) as usize, ((w0 >> 48) as u16) as usize);
                let y0 = four_lane!(be, s0, r0, (w1 as u16) as usize, ((w1 >> 16) as u16) as usize,
                                    ((w1 >> 32) as u16) as usize, ((w1 >> 48) as u16) as usize);
                let c0 = fa3(&mut s0[2], x0, y0);
                let x1 = four_lane!(bo, s1, r1, (w0 as u16) as usize, ((w0 >> 16) as u16) as usize,
                                    ((w0 >> 32) as u16) as usize, ((w0 >> 48) as u16) as usize);
                let y1 = four_lane!(bo, s1, r1, (w1 as u16) as usize, ((w1 >> 16) as u16) as usize,
                                    ((w1 >> 32) as u16) as usize, ((w1 >> 48) as u16) as usize);
                let c1 = fa3(&mut s1[2], x1, y1);
                (c0, c1)
            }};
        }
        macro_rules! fix {
            ($c:expr, $neg:literal) => {
                if $neg { vmvnq_u8($c) } else { $c }
            };
        }
        macro_rules! half5 {
            ($e0:expr, $e1:expr, $neg:literal) => {{
                let (e0, e1) = ($e0, $e1);
                let (c0, c1) = if $neg {
                    (vbicq_u8(e0, s0[5]), vbicq_u8(e1, s1[5]))
                } else {
                    (vandq_u8(e0, s0[5]), vandq_u8(e1, s1[5]))
                };
                s0[5] = veorq_u8(s0[5], e0);
                s1[5] = veorq_u8(s1[5], e1);
                add_h!(c0, c1);
            }};
        }
        macro_rules! entries {
            ($list:expr, $n8:expr, $tail:expr, $neg:literal, $merge:literal) => {{
                let none = if $neg { ones } else { z };
                let (mut p30, mut p31, mut p40, mut p41) = (none, none, none, none);
                t = $list;
                macro_rules! tree32 {
                    () => {{
                        let (a0, a1) = eight!(0, $neg);
                        let (b0, b1) = eight!(SUB, $neg);
                        let d0 = fa3(&mut s0[3], a0, b0);
                        let d1 = fa3(&mut s1[3], a1, b1);
                        let (a0, a1) = eight!(2 * SUB, $neg);
                        let (b0, b1) = eight!(3 * SUB, $neg);
                        let f0 = fa3(&mut s0[3], a0, b0);
                        let f1 = fa3(&mut s1[3], a1, b1);
                        let e = (fa3(&mut s0[4], d0, f0), fa3(&mut s1[4], d1, f1));
                        t = t.add(4 * SUB);
                        e
                    }};
                }
                macro_rules! maybe_flush_h {
                    () => {{
                        hn += 1;
                        if hn == H_MAX {
                            flush::<HIGH>(hi, &h0);
                            flush::<HIGH>(hi.add(HIGH), &h1);
                            h0 = [z; HB];
                            h1 = [z; HB];
                            hn = 0;
                        }
                    }};
                }
                for _ in 0..$n8 / 8 {
                    let (x0, x1) = tree32!();
                    let (y0, y1) = tree32!();
                    let c0 = fa3(&mut s0[5], x0, y0);
                    let c1 = fa3(&mut s1[5], x1, y1);
                    add_h!(fix!(c0, $neg), fix!(c1, $neg));
                    maybe_flush_h!();
                }
                if ($n8 / 4) % 2 == 1 {
                    let (e0, e1) = tree32!();
                    half5!(fix!(e0, $neg), fix!(e1, $neg), $neg);
                    maybe_flush_h!();
                }
                let left = $n8 % 4;
                if left != 0 {
                    (p30, p31) = eight!(0, $neg);
                    t = t.add(SUB);
                    if left != 1 {
                        let (c0, c1) = eight!(0, $neg);
                        t = t.add(SUB);
                        p40 = fa3(&mut s0[3], p30, c0);
                        p41 = fa3(&mut s1[3], p31, c1);
                        (p30, p31) = (none, none);
                        if left != 2 {
                            (p30, p31) = eight!(0, $neg);
                        }
                    }
                }
                t = $tail.as_ptr();
                let (c0, c1) = if $merge {
                    let (x0, x1) = four!(0, $neg);
                    let (u0, u1) = two!(4, $neg);
                    let w = (t.add(4) as *const u64).read_unaligned();
                    let o = (w >> 32) as u16 as usize;
                    let a0 = vld1q_u8(be.add(o));
                    let a1 = vld1q_u8(bo.add(o));
                    let (v0, v1) = (fa(&mut s0[0], a0, r0), fa(&mut s1[0], a1, r1));
                    let (y0, y1) = (fa3(&mut s0[1], u0, v0), fa3(&mut s1[1], u1, v1));
                    (fa3(&mut s0[2], x0, y0), fa3(&mut s1[2], x1, y1))
                } else {
                    eight!(0, $neg)
                };
                let d0 = fa3(&mut s0[3], p30, c0);
                let d1 = fa3(&mut s1[3], p31, c1);
                let e0 = fa3(&mut s0[4], p40, d0);
                let e1 = fa3(&mut s1[4], p41, d1);
                if $merge {
                    let (x0, x1) = (vmvnq_u8(w0), vmvnq_u8(w1));
                    let c0 = fa3(&mut s0[5], e0, x0);
                    let c1 = fa3(&mut s1[5], e1, x1);
                    // Invariant: hn <= H_MAX - 1 = 6 before this final add_h!, so after
                    // add_h! h <= 7 fits in HB = 3 bits and is flushed immediately below.
                    add_h!(fix!(c0, $neg), fix!(c1, $neg));
                    hn += 1;
                } else {
                    (w0, w1) = (e0, e1);
                }
            }};
        }
        entries!(pos, pos8, tail[0], false, false);
        for b in 0..LO {
            s0[b] = vmvnq_u8(s0[b]);
            s1[b] = vmvnq_u8(s1[b]);
        }
        (r0, r1) = (vmvnq_u8(r0), vmvnq_u8(r1));
        entries!(neg, neg8, tail[1], true, true);
        for b in 0..LO {
            s0[b] = vmvnq_u8(s0[b]);
            s1[b] = vmvnq_u8(s1[b]);
        }
        debug_assert!(hn <= H_MAX);
        flush::<HIGH>(hi, &h0);
        flush::<HIGH>(hi.add(HIGH), &h1);
        for b in 0..LO {
            *lo.add(b) = s0[b];
            *lo.add(LO + b) = s1[b];
        }
    }

    struct Checkpoint {
        group: usize,
        lower: [u16; SLOTS],
        buckets: Buckets,
    }

    fn plan<const H: usize, const WIDTH: i32, const STEP: usize>(groups: &[&Group]) -> Option<Vec<Checkpoint>> {
        let modulus = 1i32 << H;
        let mut previous_low = [0i32; SLOTS];
        let mut previous_high = [0i32; SLOTS];
        let (mut genuine, mut fixed, mut total) = ([0i32; SLOTS], [0i32; SLOTS], [0i32; SLOTS]);
        let mut checkpoints = Vec::new();
        for (j, g) in groups.iter().enumerate() {
            for (s, &[var, guard]) in g.leaves.iter().enumerate() {
                let (var, guard) = (i32::from(var), i32::from(guard));
                genuine[s] += var;
                fixed[s] += guard;
                total[s] += var + 2 * guard;
            }
            let group = j + 1;
            if group % STEP != 0 && group != groups.len() { continue; }
            let mut lower = [0u16; SLOTS];
            for s in 0..SLOTS {
                let reachable_lo = previous_low[s] + fixed[s] / 64;
                let reachable_hi = previous_high[s] + (genuine[s] + fixed[s] + 63) / 64;
                let first = 0.max(reachable_hi - modulus + 1);
                let last = reachable_lo + modulus - WIDTH;
                if first > last { return None; }
                let center = total[s] / 128 - (WIDTH - 1) / 2;
                let left = center.clamp(first, last);
                lower[s] = left as u16;
                previous_low[s] = left;
                previous_high[s] = left + WIDTH - 1;
            }
            checkpoints.push(Checkpoint { group, lower, buckets: Buckets::new(&lower) });
            genuine.fill(0);
            fixed.fill(0);
        }
        Some(checkpoints)
    }

    #[repr(C, align(16))]
    struct Buckets {
        pairs: [[u64; 2]; PAIRS],
    }

    impl Buckets {
        fn new(lower: &[u16; SLOTS]) -> Self {
            let mut pairs = [[0u64; 2]; PAIRS];
            for p in 0..PAIRS {
                // Shift left by 1 so bit 0 is tested with `cmtst` (avoiding `and+neg+dup`).
                let lo = u64::from(lower[2 * p] & 31) << 1;
                let hi = if 2 * p + 1 < SLOTS { u64::from(lower[2 * p + 1] & 31) << 1 } else { 0 };
                pairs[p] = [lo, hi];
            }
            Self { pairs }
        }
    }

    #[inline(always)]
    unsafe fn check_pair(
        ptr: *const V,
        lim: uint64x2_t,
        b0: uint64x2_t,
        b1: uint64x2_t,
        b2: uint64x2_t,
        b3: uint64x2_t,
        b4: uint64x2_t,
    ) -> V {
        let h0 = *ptr;
        let h1 = *ptr.add(1);
        let h2 = *ptr.add(2);
        let h3 = *ptr.add(3);
        let h4 = *ptr.add(4);
        let l0 = vreinterpretq_u8_u64(vtstq_u64(lim, b0));
        let mut borrow = opaque(vbicq_u8(l0, h0));
        let l1 = vreinterpretq_u8_u64(vtstq_u64(lim, b1));
        borrow = vbslq_u8(veorq_u8(h1, l1), l1, borrow);
        let l2 = vreinterpretq_u8_u64(vtstq_u64(lim, b2));
        borrow = vbslq_u8(veorq_u8(h2, l2), l2, borrow);
        let l3 = vreinterpretq_u8_u64(vtstq_u64(lim, b3));
        borrow = vbslq_u8(veorq_u8(h3, l3), l3, borrow);
        let l4 = vreinterpretq_u8_u64(vtstq_u64(lim, b4));
        let fail: V;
        #[cfg(target_feature = "sha3")]
        {
            fail = veor3q_u8(h4, l4, borrow);
        }
        #[cfg(not(target_feature = "sha3"))]
        {
            fail = veorq_u8(veorq_u8(h4, l4), borrow);
        }
        fail
    }

    #[inline(never)]
    unsafe fn check<const H: usize, const WIDTH: i32>(hi: *const V, cp: &Checkpoint) -> V {
        debug_assert_eq!((H, WIDTH), (5, 16));
        const FULL_PAIRS: usize = SLOTS / 2;
        const UNROLL2: usize = FULL_PAIRS / 2;
        let b0 = vdupq_n_u64(2);
        let b1 = vdupq_n_u64(4);
        let b2 = vdupq_n_u64(8);
        let b3 = vdupq_n_u64(16);
        let b4 = vdupq_n_u64(32);
        let mut lp = cp.buckets.pairs.as_ptr() as *const u64;
        let mut hp = hi;
        let mut bad0 = vdupq_n_u8(0);
        let mut bad1 = vdupq_n_u8(0);
        for _ in 0..UNROLL2 {
            let lim0 = vld1q_u64(lp);
            let lim1 = vld1q_u64(lp.add(2));
            bad0 = vorrq_u8(bad0, check_pair(hp, lim0, b0, b1, b2, b3, b4));
            bad1 = vorrq_u8(bad1, check_pair(hp.add(5), lim1, b0, b1, b2, b3, b4));
            lp = lp.add(4);
            hp = hp.add(10);
        }
        let mut bad = vorrq_u8(bad0, bad1);
        if FULL_PAIRS % 2 != 0 {
            let lim = vld1q_u64(lp);
            bad = vorrq_u8(bad, check_pair(hp, lim, b0, b1, b2, b3, b4));
            lp = lp.add(2);
            hp = hp.add(5);
        }
        if SLOTS % 2 != 0 {
            let lim = vld1q_u64(lp);
            let fail = check_pair(hp, lim, b0, b1, b2, b3, b4);
            let mask_lo = vreinterpretq_u8_u64(vcombine_u64(vdup_n_u64(u64::MAX), vdup_n_u64(0)));
            bad = vorrq_u8(bad, vandq_u8(fail, mask_lo));
        }
        bad
    }

    #[inline(always)]
    unsafe fn fold_diff_planes<const HIGH: usize>(
        lo: *const V, hi: *const V, p: usize,
    ) -> [V; 16] {
        let la = lo.add(LO * p);
        let lc = lo.add(LO * (p + 81));
        let ha = hi.add(HIGH * p);
        let hc = hi.add(HIGH * (p + 81));
        let z = vdupq_n_u8(0);
        let mut diff = [z; 16];
        let a = *la;
        let c = *lc;
        let mut borrow = vbicq_u8(c, a);
        diff[0] = veorq_u8(a, c);
        macro_rules! step {
            ($i:literal) => {{
                let (a, c) = if $i < LO {
                    (*la.add($i), *lc.add($i))
                } else {
                    let k = ($i as usize).wrapping_sub(LO);
                    (*ha.add(k), *hc.add(k))
                };
                let d: V;
                #[cfg(target_feature = "sha3")]
                core::arch::asm!(
                    "eor3 {d:v}.16b, {a:v}.16b, {c:v}.16b, {borrow:v}.16b",
                    "eor {a:v}.16b, {a:v}.16b, {c:v}.16b",
                    "bit {borrow:v}.16b, {c:v}.16b, {a:v}.16b",
                    a = inout(vreg) a => _, c = in(vreg) c,
                    d = out(vreg) d, borrow = inout(vreg) borrow,
                    options(pure, nomem, nostack, preserves_flags)
                );
                #[cfg(not(target_feature = "sha3"))]
                core::arch::asm!(
                    "eor {a:v}.16b, {a:v}.16b, {c:v}.16b",
                    "eor {d:v}.16b, {a:v}.16b, {borrow:v}.16b",
                    "bit {borrow:v}.16b, {c:v}.16b, {a:v}.16b",
                    a = inout(vreg) a => _, c = in(vreg) c,
                    d = out(vreg) d, borrow = inout(vreg) borrow,
                    options(pure, nomem, nostack, preserves_flags)
                );
                diff[$i] = d;
            }};
        }
        step!(1); step!(2); step!(3); step!(4); step!(5);
        step!(6); step!(7); step!(8); step!(9);
        if HIGH == HI {
            step!(10); step!(11); step!(12); step!(13); step!(14);
            diff[15] = borrow;
        } else {
            diff[10] = xor3_u8(*ha.add(4), *hc.add(4), borrow);
        }
        diff
    }

    #[inline(always)]
    unsafe fn fold_sum_planes<const HIGH: usize>(
        lo: *const V, hi: *const V, p: usize,
    ) -> [V; 16] {
        let lb0 = lo.add(LO * (p + 40));
        let lb1 = lo.add(LO * (p + 41));
        let lc = lo.add(LO * (p + 81));
        let hb0 = hi.add(HIGH * (p + 40));
        let hb1 = hi.add(HIGH * (p + 41));
        let hc = hi.add(HIGH * (p + 81));
        let z = vdupq_n_u8(0);
        let mut sum = [z; 16];
        let b = vextq_u8::<8>(*lb0, *lb1);
        let c = *lc;
        let mut carry = vandq_u8(c, b);
        sum[0] = veorq_u8(b, c);
        macro_rules! step {
            ($i:literal) => {{
                let (b, c) = if $i < LO {
                    (vextq_u8::<8>(*lb0.add($i), *lb1.add($i)), *lc.add($i))
                } else {
                    let k = ($i as usize).wrapping_sub(LO);
                    (vextq_u8::<8>(*hb0.add(k), *hb1.add(k)), *hc.add(k))
                };
                let (v, next_carry);
                #[cfg(target_feature = "sha3")]
                core::arch::asm!(
                    "eor3 {v:v}.16b, {carry:v}.16b, {b:v}.16b, {c:v}.16b",
                    "eor {t:v}.16b, {b:v}.16b, {c:v}.16b",
                    "bit {b:v}.16b, {carry:v}.16b, {t:v}.16b",
                    t = out(vreg) _, b = inout(vreg) b => next_carry, c = in(vreg) c,
                    carry = in(vreg) carry, v = out(vreg) v,
                    options(pure, nomem, nostack, preserves_flags)
                );
                #[cfg(not(target_feature = "sha3"))]
                core::arch::asm!(
                    "eor {t:v}.16b, {b:v}.16b, {c:v}.16b",
                    "bit {b:v}.16b, {carry:v}.16b, {t:v}.16b",
                    "eor {carry:v}.16b, {carry:v}.16b, {t:v}.16b",
                    t = out(vreg) _, b = inout(vreg) b => next_carry, c = in(vreg) c,
                    carry = inout(vreg) carry => v,
                    options(pure, nomem, nostack, preserves_flags)
                );
                sum[$i] = v;
                carry = next_carry;
            }};
        }
        step!(1); step!(2); step!(3); step!(4); step!(5);
        step!(6); step!(7); step!(8); step!(9);
        if HIGH == HI {
            step!(10); step!(11); step!(12); step!(13); step!(14);
            sum[15] = carry;
        } else {
            let hb4 = vextq_u8::<8>(*hb0.add(4), *hb1.add(4));
            sum[10] = xor3_u8(hb4, *hc.add(4), carry);
        }
        sum
    }

    /// Transpose 8 bit-planes `[p0..p7]` across 8 bit-lanes inside every byte:
    /// bit `x` of `out[b]` becomes bit `b` of `out[x]` for all 16 bytes simultaneously.
    #[inline(always)]
    unsafe fn bit_trn8(mut a: [V; 8], m33: V, m55: V) -> [V; 8] {
        for i in 0..4 {
            let (x, y) = (a[i], a[i + 4]);
            a[i] = vsliq_n_u8::<4>(x, y);
            a[i + 4] = vsriq_n_u8::<4>(y, x);
        }
        for i in [0, 1, 4, 5] {
            let (x, y) = (a[i], a[i + 2]);
            a[i] = vbslq_u8(m33, x, vshlq_n_u8::<2>(y));
            a[i + 2] = vbslq_u8(m33, vshrq_n_u8::<2>(x), y);
        }
        for i in [0, 2, 4, 6] {
            let (x, y) = (a[i], a[i + 1]);
            a[i] = vbslq_u8(m55, x, vaddq_u8(y, y));
            a[i + 1] = vbslq_u8(m55, vshrq_n_u8::<1>(x), y);
        }
        a
    }

    /// Specialized 3-plane bit-transpose for `HIGH == 5` (`p[8..10]` non-zero, `p[11..15] == 0`).
    #[inline(always)]
    unsafe fn bit_trn3(p8: V, p9: V, p10: V, m0f: V, m33: V, m55: V) -> [V; 8] {
        let a0 = vandq_u8(p8, m0f);
        let a4 = vshrq_n_u8::<4>(p8);
        let a1 = vandq_u8(p9, m0f);
        let a5 = vshrq_n_u8::<4>(p9);
        let a2 = vandq_u8(p10, m0f);
        let a6 = vshrq_n_u8::<4>(p10);
        let mut a = [
            vbslq_u8(m33, a0, vshlq_n_u8::<2>(a2)),
            vandq_u8(a1, m33),
            vbslq_u8(m33, vshrq_n_u8::<2>(a0), a2),
            vshrq_n_u8::<2>(a1),
            vbslq_u8(m33, a4, vshlq_n_u8::<2>(a6)),
            vandq_u8(a5, m33),
            vbslq_u8(m33, vshrq_n_u8::<2>(a4), a6),
            vshrq_n_u8::<2>(a5),
        ];
        for i in [0, 2, 4, 6] {
            let (x, y) = (a[i], a[i + 1]);
            a[i] = vbslq_u8(m55, x, vaddq_u8(y, y));
            a[i + 1] = vbslq_u8(m55, vshrq_n_u8::<1>(x), y);
        }
        a
    }

    /// Transpose 4 vectors of 8 `u16`s (`[lane x][elem_pair y]`) into 4 vectors holding
    /// `[elem_pair 0 | 4]`, `[2 | 6]`, `[1 | 5]`, `[3 | 7]` (4 consecutive lanes per half).
    #[inline(always)]
    unsafe fn trn4x8_u16(vs: [uint16x8_t; 4]) -> [uint16x8_t; 4] {
        let t0 = vreinterpretq_u32_u16(vtrn1q_u16(vs[0], vs[1]));
        let t1 = vreinterpretq_u32_u16(vtrn2q_u16(vs[0], vs[1]));
        let t2 = vreinterpretq_u32_u16(vtrn1q_u16(vs[2], vs[3]));
        let t3 = vreinterpretq_u32_u16(vtrn2q_u16(vs[2], vs[3]));
        [
            vreinterpretq_u16_u32(vtrn1q_u32(t0, t2)), // (y=0, y=4)
            vreinterpretq_u16_u32(vtrn2q_u32(t0, t2)), // (y=2, y=6)
            vreinterpretq_u16_u32(vtrn1q_u32(t1, t3)), // (y=1, y=5)
            vreinterpretq_u16_u32(vtrn2q_u32(t1, t3)), // (y=3, y=7)
        ]
    }

    /// Emit a single 32-byte `stp q, q, [ptr]` store pair (preventing LLVM from splitting strided
    /// 2592-byte `i32` output pairs into two out-of-order `str q` instructions).
    #[inline(always)]
    unsafe fn stp_q2(ptr: *mut u8, a: int32x4_t, b: int32x4_t) {
        core::arch::asm!(
            "stp {a:q}, {b:q}, [{p}]",
            p = in(reg) ptr,
            a = in(vreg) a,
            b = in(vreg) b,
            options(nostack, preserves_flags)
        );
    }

    /// Bit-transpose-first `unslice` + bounded adjustment + paired `stp q, q` / `str q` stores:
    /// replaces `t16` + 16× `bits8x8` + 16× `tbl` (~298 V-ops, 96 shifts) with cross-vector
    /// `bit_trn8` + `bit_trn3` + `zip1`/`zip2` + 4×4 `trn` (~126 V-ops) and emits atomic
    /// 32-byte `stp q, q` pairs across all 16 cold strided `i32` output streams.
    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    unsafe fn unslice_write_pair<const HIGH: usize, const PAIR: bool, const I32: bool>(
        p: [V; 16],
        lower0: i32, adj0: i32,
        lower1: i32, adj1: i32,
        dst_base: *mut u8,
        m0f: V, m33: V, m55: V,
    ) {
        const STEP_RE: usize = core::mem::size_of::<RingElement>();
        const STEP_I32: usize = N * core::mem::size_of::<i32>();
        const _: () = assert!(core::mem::offset_of!(RingElement, v) == 0);
        let step = if I32 { STEP_I32 } else { STEP_RE };
        let mask = vdupq_n_u16((1 << (LO + HIGH)) - 1);
        let base0 = vdupq_n_u16(lower0 as u16);
        let a0 = vdupq_n_u16((lower0 + adj0) as u16);
        let base1 = vdupq_n_u16(lower1 as u16);
        let a1 = vdupq_n_u16((lower1 + adj1) as u16);

        let lo = bit_trn8([p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7]], m33, m55);
        let hi = if HIGH == HI {
            bit_trn8([p[8], p[9], p[10], p[11], p[12], p[13], p[14], p[15]], m33, m55)
        } else {
            bit_trn3(p[8], p[9], p[10], m0f, m33, m55)
        };

        macro_rules! adjust {
            ($raw:expr, $base:expr, $a:expr) => {{
                let off = if HIGH == HI { $raw } else { vandq_u16(vsubq_u16($raw, $base), mask) };
                vaddq_u16(off, $a)
            }};
        }
        macro_rules! emit_half {
            ($parity:literal, $i0:literal, $i1:literal, $i2:literal, $i3:literal) => {{
                let s0 = [
                    adjust!(vreinterpretq_u16_u8(vzip1q_u8(lo[$i0], hi[$i0])), base0, a0),
                    adjust!(vreinterpretq_u16_u8(vzip1q_u8(lo[$i1], hi[$i1])), base0, a0),
                    adjust!(vreinterpretq_u16_u8(vzip1q_u8(lo[$i2], hi[$i2])), base0, a0),
                    adjust!(vreinterpretq_u16_u8(vzip1q_u8(lo[$i3], hi[$i3])), base0, a0),
                ];
                let e0 = trn4x8_u16(s0);
                if PAIR {
                    let s1 = [
                        adjust!(vreinterpretq_u16_u8(vzip2q_u8(lo[$i0], hi[$i0])), base1, a1),
                        adjust!(vreinterpretq_u16_u8(vzip2q_u8(lo[$i1], hi[$i1])), base1, a1),
                        adjust!(vreinterpretq_u16_u8(vzip2q_u8(lo[$i2], hi[$i2])), base1, a1),
                        adjust!(vreinterpretq_u16_u8(vzip2q_u8(lo[$i3], hi[$i3])), base1, a1),
                    ];
                    let e1 = trn4x8_u16(s1);
                    for (idx, elem_lo, elem_hi) in [
                        (0usize, $parity, 8 + $parity),
                        (2, 2 + $parity, 10 + $parity),
                        (1, 4 + $parity, 12 + $parity),
                        (3, 6 + $parity, 14 + $parity),
                    ] {
                        let plo = dst_base.add(elem_lo * step);
                        let phi = dst_base.add(elem_hi * step);
                        if I32 {
                            let x0 = vreinterpretq_s16_u16(e0[idx]);
                            let x1 = vreinterpretq_s16_u16(e1[idx]);
                            stp_q2(plo, vmovl_s16(vget_low_s16(x0)), vmovl_s16(vget_low_s16(x1)));
                            stp_q2(phi, vmovl_high_s16(x0), vmovl_high_s16(x1));
                        } else {
                            let u0 = vreinterpretq_u64_u16(e0[idx]);
                            let u1 = vreinterpretq_u64_u16(e1[idx]);
                            vst1q_u64(plo as *mut u64, vtrn1q_u64(u0, u1));
                            vst1q_u64(phi as *mut u64, vtrn2q_u64(u0, u1));
                        }
                    }
                } else {
                    for (idx, elem_lo, elem_hi) in [
                        (0usize, $parity, 8 + $parity),
                        (2, 2 + $parity, 10 + $parity),
                        (1, 4 + $parity, 12 + $parity),
                        (3, 6 + $parity, 14 + $parity),
                    ] {
                        let plo = dst_base.add(elem_lo * step);
                        let phi = dst_base.add(elem_hi * step);
                        if I32 {
                            let x0 = vreinterpretq_s16_u16(e0[idx]);
                            vst1q_s32(plo as *mut i32, vmovl_s16(vget_low_s16(x0)));
                            vst1q_s32(phi as *mut i32, vmovl_high_s16(x0));
                        } else {
                            let u0 = vreinterpretq_u64_u16(e0[idx]);
                            vst1_u64(plo as *mut u64, vget_low_u64(u0));
                            vst1_u64(phi as *mut u64, vget_high_u64(u0));
                        }
                    }
                }
            }};
        }
        emit_half!(0, 0, 1, 2, 3);
        emit_half!(1, 4, 5, 6, 7);
    }

    #[inline(always)]
    unsafe fn fold_finish_two_impl<const HIGH: usize, const I32: bool>(
        lo: *const V, hi: *const V, bias: &[i32; SLOTS + 1],
        lower: &[u16; SLOTS], out_bytes: *mut u8,
    ) {
        let slot_bytes = if I32 { 16usize } else { 8usize };
        let m0f = vdupq_n_u8(0x0F);
        let m33 = vdupq_n_u8(0x33);
        let m55 = vdupq_n_u8(0x55);
        // Pass 1: slots 0..80 (pairs p = 0..40) — diff = a - c.
        for p in 0..40 {
            let s0 = 2 * p;
            let s1 = s0 + 1;
            let diff = fold_diff_planes::<HIGH>(lo, hi, p);
            let (dlo0, dlo1) = if HIGH == HI {
                (0, 0)
            } else {
                let a0 = i32::from(*lower.get_unchecked(s0)) << LO;
                let c0 = i32::from(*lower.get_unchecked(s0 + 162)) << LO;
                let a1 = i32::from(*lower.get_unchecked(s1)) << LO;
                let c1 = i32::from(*lower.get_unchecked(s1 + 162)) << LO;
                (a0 - c0 - 1024, a1 - c1 - 1024)
            };
            let adj0 = *bias.get_unchecked(s0 + 162) - *bias.get_unchecked(s0);
            let adj1 = *bias.get_unchecked(s1 + 162) - *bias.get_unchecked(s1);
            unslice_write_pair::<HIGH, true, I32>(diff, dlo0, adj0, dlo1, adj1, out_bytes.add(slot_bytes * s0), m0f, m33, m55);
        }
        // Pass 2: slots 81..161 (pairs p = 0..40) — sum = b + c.
        for p in 0..40 {
            let s0 = 2 * p;
            let s1 = s0 + 1;
            let sum = fold_sum_planes::<HIGH>(lo, hi, p);
            let (slo0, slo1) = if HIGH == HI {
                (0, 0)
            } else {
                let b0 = i32::from(*lower.get_unchecked(s0 + 81)) << LO;
                let c0 = i32::from(*lower.get_unchecked(s0 + 162)) << LO;
                let b1 = i32::from(*lower.get_unchecked(s1 + 81)) << LO;
                let c1 = i32::from(*lower.get_unchecked(s1 + 162)) << LO;
                (b0 + c0, b1 + c1)
            };
            let adj0 = -*bias.get_unchecked(s0 + 162) - *bias.get_unchecked(s0 + 81);
            let adj1 = -*bias.get_unchecked(s1 + 162) - *bias.get_unchecked(s1 + 81);
            unslice_write_pair::<HIGH, true, I32>(sum, slo0, adj0, slo1, adj1, out_bytes.add(slot_bytes * (s0 + 81)), m0f, m33, m55);
        }
        // Final odd slot p = 40 (s0 = 80 for diff, s0 + 81 = 161 for sum).
        {
            const P: usize = 40;
            const S0: usize = 80;
            let diff = fold_diff_planes::<HIGH>(lo, hi, P);
            let dlo0 = if HIGH == HI {
                0
            } else {
                ((i32::from(*lower.get_unchecked(S0)) - i32::from(*lower.get_unchecked(S0 + 162))) << LO) - 1024
            };
            let adj0 = *bias.get_unchecked(S0 + 162) - *bias.get_unchecked(S0);
            unslice_write_pair::<HIGH, false, I32>(diff, dlo0, adj0, 0, 0, out_bytes.add(slot_bytes * S0), m0f, m33, m55);

            let sum = fold_sum_planes::<HIGH>(lo, hi, P);
            let slo0 = if HIGH == HI {
                0
            } else {
                (i32::from(*lower.get_unchecked(S0 + 81)) + i32::from(*lower.get_unchecked(S0 + 162))) << LO
            };
            let adj0 = -*bias.get_unchecked(S0 + 162) - *bias.get_unchecked(S0 + 81);
            unslice_write_pair::<HIGH, false, I32>(sum, slo0, adj0, 0, 0, out_bytes.add(slot_bytes * (S0 + 81)), m0f, m33, m55);
        }
    }

    #[inline(never)]
    unsafe fn fold_finish_two<const HIGH: usize>(
        lo: *const V, hi: *const V, bias: &[i32; SLOTS + 1],
        lower: &[u16; SLOTS], out: *mut RingElement,
    ) {
        for e in 0..BLOCK_ELEMENTS {
            core::ptr::addr_of_mut!((*out.add(e)).representation).write(Representation::Coefficients);
        }
        fold_finish_two_impl::<HIGH, false>(lo, hi, bias, lower, out as *mut u8);
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn fold_block_width<const HIGH: usize, const WIDTH: i32>(
        words: *const u128,
        column_words: usize,
        groups: &[&Group],
        bias: &[i32; SLOTS + 1],
        checkpoints: &[Checkpoint],
        bounded: bool,
        block: usize,
        claim: &mut dyn FnMut() -> Option<usize>,
        ws: &mut Workspace,
        out: *mut RingElement,
    ) -> (Option<usize>, bool) {
        let z = vdupq_n_u8(0);
        ws.buf.lo.fill(z);
        ws.buf.hi[..PAIRS * HIGH].fill(z);
        let halo = ws.buf.planes.as_mut_ptr();
        let planes = halo.add(BIAS_PLANES);
        let (lo, hi, tmp) = (ws.buf.lo.as_mut_ptr(), ws.buf.hi.as_mut_ptr(), ws.buf.tmp.as_mut_ptr());
        let src = |column: usize, block: usize| words.add(column * column_words + block * LANES) as *const u8;
        let mut claimed = None;
        let mut failed = z;
        let mut check_at = 0;
        for (gi, g) in groups.iter().enumerate() {
            if g.columns > 0 {
                pf_slice_l2strm(src(g.first, block));
                for jl in 0..g.columns {
                    let dst = planes.add(GUARD + jl * STRIDE);
                    if jl + 1 < g.columns {
                        slice_pf(src(g.first + jl, block), src(g.first + jl + 1, block), dst, tmp);
                    } else {
                        slice(src(g.first + jl, block), dst, tmp);
                    }
                }
            }
            if gi + 1 == groups.len() {
                claimed = claim();
            }
            let padding = planes.add(pad_zero(g.columns));
            for k in 0..4 { padding.add(k).write(0u64); }
            for k in 4..8 { padding.add(k).write(u64::MAX); }
            let mirrored = PLANES.saturating_sub(MIRROR_FROM);
            if g.columns == GROUP && mirrored != 0 {
                core::ptr::copy_nonoverlapping(planes.add(MIRROR_FROM), halo, mirrored);
            }
            let base = halo.cast::<u8>();
            for q in 0..QUADS {
                let w = *g.win.get_unchecked(q);
                let be = base.wrapping_add(32 * q);
                pass::<HIGH>(
                    be,
                    g.pos_ptr().add(w[0] as usize),
                    (w[1] - w[0]) as usize / SUB,
                    g.neg_ptr().add(w[2] as usize),
                    (w[3] - w[2]) as usize / SUB,
                    g.tail.get_unchecked(q),
                    lo.add(2 * LO * q),
                    hi.add(2 * HIGH * q),
                );
            }
            if HIGH != HI && checkpoints[check_at].group == gi + 1 {
                failed = vorrq_u8(failed, check::<HIGH, WIDTH>(hi, &checkpoints[check_at]));
                check_at += 1;
            }
        }
        if HIGH != HI && vmaxvq_u8(failed) != 0 { return (claimed, false); }
        if bounded {
            let lower = if HIGH == HI { &[0; SLOTS] } else { &checkpoints.last().unwrap().lower };
            fold_finish_two::<HIGH>(lo, hi, bias, lower, out);
            return (claimed, true);
        }
        ws.counts.resize(SLOTS, [vdupq_n_u16(0); 8]);
        for i in 0..PAIRS {
            let l = lo.add(LO * i);
            let h = hi.add(HIGH * i);
            let p: [V; 16] = core::array::from_fn(|b| {
                if b < LO { *l.add(b) } else if b < LO + HIGH { *h.add(b - LO) } else { z }
            });
            let values = unslice(p);
            for half in 0..2 {
                let s = 2 * i + half;
                if s >= SLOTS { break; }
                let dst = &mut ws.counts[s];
                dst.copy_from_slice(&values[8 * half..8 * half + 8]);
                if HIGH != HI {
                    let base = vdupq_n_u16(checkpoints.last().unwrap().lower[s] * 64);
                    let mask = vdupq_n_u16((1 << (LO + HIGH)) - 1);
                    for x in dst {
                        *x = vaddq_u16(base, vandq_u16(vsubq_u16(*x, base), mask));
                    }
                }
            }
        }
        for e in 0..BLOCK_ELEMENTS {
            core::ptr::addr_of_mut!((*out.add(e)).representation).write(Representation::Coefficients);
        }
        let mut overflow = vdupq_n_s16(0);
        for s in 0..Q162 {
            let below = s < 81;
            let t = if below { s + 162 } else { s + 81 };
            let bs = vdupq_n_s16(bias[s] as i16);
            let bt = vdupq_n_s16(bias[t] as i16);
            let (cs, ct) = (&ws.counts[s], &ws.counts[t]);
            for r in 0..8 {
                let x = vsubq_s16(vreinterpretq_s16_u16(cs[r]), bs);
                let y = vsubq_s16(vreinterpretq_s16_u16(ct[r]), bt);
                let (v, sat) = if below {
                    (vsubq_s16(x, y), vqsubq_s16(x, y))
                } else {
                    (vaddq_s16(x, y), vqaddq_s16(x, y))
                };
                overflow = vorrq_s16(overflow, veorq_s16(v, sat));
                let d0 = (core::ptr::addr_of_mut!((*out.add(2 * r)).v) as *mut i16).add(4 * s);
                let d1 = (core::ptr::addr_of_mut!((*out.add(2 * r + 1)).v) as *mut i16).add(4 * s);
                vst1_s16(d0, vget_low_s16(v));
                vst1_s16(d1, vget_high_s16(v));
            }
        }
        assert!(
            vmaxvq_u16(vreinterpretq_u16_s16(overflow)) == 0,
            "a fold coefficient does not fit the wire codec"
        );
        let _ = N;
        (claimed, true)
    }

    #[inline(never)]
    pub unsafe fn fold_block(
        words: *const u128, column_words: usize, groups: &[&Group], bias: &[i32; SLOTS + 1],
        block: usize, claim: &mut dyn FnMut() -> Option<usize>, ws: &mut Workspace,
        out: *mut RingElement,
    ) -> Option<usize> {
        let (next, exact) = fold_block_width::<HI, 1>(words, column_words, groups, bias,
            &[], false, block, claim, ws, out);
        debug_assert!(exact);
        next
    }

    fn plan_greedy<const H: usize, const WIDTH: i32>(groups: &[&Group]) -> Option<Vec<Checkpoint>> {
        let modulus = 1i32 << H;
        let mut previous_low = [0i32; SLOTS];
        let mut previous_high = [0i32; SLOTS];
        let (mut genuine, mut fixed, mut total) = ([0i32; SLOTS], [0i32; SLOTS], [0i32; SLOTS]);
        let mut checkpoints = Vec::new();
        let mut span_len = 0usize;
        let emit = |group: usize,
                    previous_low: &mut [i32; SLOTS],
                    previous_high: &mut [i32; SLOTS],
                    genuine: &mut [i32; SLOTS],
                    fixed: &mut [i32; SLOTS],
                    total: &[i32; SLOTS],
                    checkpoints: &mut Vec<Checkpoint>| -> bool {
            let mut lower = [0u16; SLOTS];
            for s in 0..SLOTS {
                let reachable_lo = previous_low[s] + fixed[s] / 64;
                let reachable_hi = previous_high[s] + (genuine[s] + fixed[s] + 63) / 64;
                let first = 0.max(reachable_hi - modulus + 1);
                let last = reachable_lo + modulus - WIDTH;
                if first > last { return false; }
                let center = total[s] / 128 - (WIDTH - 1) / 2;
                let left = center.clamp(first, last);
                lower[s] = left as u16;
                previous_low[s] = left;
                previous_high[s] = left + WIDTH - 1;
            }
            checkpoints.push(Checkpoint { group, lower, buckets: Buckets::new(&lower) });
            genuine.fill(0);
            fixed.fill(0);
            true
        };
        for (j, g) in groups.iter().enumerate() {
            if span_len > 0 {
                let mut fits = true;
                for (s, &[var, guard]) in g.leaves.iter().enumerate() {
                    let (var, guard) = (i32::from(var), i32::from(guard));
                    let r_lo = previous_low[s] + (fixed[s] + guard) / 64;
                    let r_hi = previous_high[s] + (genuine[s] + var + fixed[s] + guard + 63) / 64;
                    let first = 0.max(r_hi - modulus + 1);
                    let last = r_lo + modulus - WIDTH;
                    if first > last { fits = false; break; }
                }
                if !fits {
                    if !emit(j, &mut previous_low, &mut previous_high, &mut genuine, &mut fixed, &total, &mut checkpoints) {
                        return None;
                    }
                    span_len = 0;
                }
            }
            for (s, &[var, guard]) in g.leaves.iter().enumerate() {
                let (var, guard) = (i32::from(var), i32::from(guard));
                genuine[s] += var;
                fixed[s] += guard;
                total[s] += var + 2 * guard;
            }
            span_len += 1;
        }
        if span_len > 0 {
            if !emit(groups.len(), &mut previous_low, &mut previous_high, &mut genuine, &mut fixed, &total, &mut checkpoints) {
                return None;
            }
        }
        Some(checkpoints)
    }

    #[cold]
    #[inline(never)]
    unsafe fn pass_group_fallback<const HIGH: usize>(
        base: *const u8, g: &Group, lo: *mut V, hi: *mut V,
    ) {
        for q in 0..QUADS {
            let w = *g.win.get_unchecked(q);
            let be = base.wrapping_add(32 * q);
            pass::<HIGH>(
                be,
                g.pos_ptr().add(w[0] as usize),
                (w[1] - w[0]) as usize / SUB,
                g.neg_ptr().add(w[2] as usize),
                (w[3] - w[2]) as usize / SUB,
                g.tail.get_unchecked(q),
                lo.add(2 * LO * q),
                hi.add(2 * HIGH * q),
            );
        }
    }

    #[cold]
    #[inline(never)]
    unsafe fn finish_unbounded<const HIGH: usize>(
        lo: *const V, hi: *const V, bias: &[i32; SLOTS + 1],
        checkpoints: &[Checkpoint], ws: &mut Workspace, out: *mut RingElement,
    ) {
        let z = vdupq_n_u8(0);
        ws.counts.resize(SLOTS, [vdupq_n_u16(0); 8]);
        for i in 0..PAIRS {
            let l = lo.add(LO * i);
            let h = hi.add(HIGH * i);
            let p: [V; 16] = core::array::from_fn(|b| {
                if b < LO { *l.add(b) } else if b < LO + HIGH { *h.add(b - LO) } else { z }
            });
            let values = unslice(p);
            for half in 0..2 {
                let s = 2 * i + half;
                if s >= SLOTS { break; }
                let dst = &mut ws.counts[s];
                dst.copy_from_slice(&values[8 * half..8 * half + 8]);
                if HIGH != HI {
                    let base = vdupq_n_u16(checkpoints.last().unwrap().lower[s] * 64);
                    let mask = vdupq_n_u16((1 << (LO + HIGH)) - 1);
                    for x in dst {
                        *x = vaddq_u16(base, vandq_u16(vsubq_u16(*x, base), mask));
                    }
                }
            }
        }
        for e in 0..BLOCK_ELEMENTS {
            core::ptr::addr_of_mut!((*out.add(e)).representation).write(Representation::Coefficients);
        }
        let mut overflow = vdupq_n_s16(0);
        for s in 0..Q162 {
            let below = s < 81;
            let t = if below { s + 162 } else { s + 81 };
            let bs = vdupq_n_s16(bias[s] as i16);
            let bt = vdupq_n_s16(bias[t] as i16);
            let (cs, ct) = (&ws.counts[s], &ws.counts[t]);
            for r in 0..8 {
                let x = vsubq_s16(vreinterpretq_s16_u16(cs[r]), bs);
                let y = vsubq_s16(vreinterpretq_s16_u16(ct[r]), bt);
                let (v, sat) = if below { (vsubq_s16(x, y), vqsubq_s16(x, y)) } else { (vaddq_s16(x, y), vqaddq_s16(x, y)) };
                overflow = vorrq_s16(overflow, veorq_s16(v, sat));
                let d0 = (core::ptr::addr_of_mut!((*out.add(2 * r)).v) as *mut i16).add(4 * s);
                let d1 = (core::ptr::addr_of_mut!((*out.add(2 * r + 1)).v) as *mut i16).add(4 * s);
                vst1_s16(d0, vget_low_s16(v));
                vst1_s16(d1, vget_high_s16(v));
            }
        }
        assert!(vmaxvq_u16(vreinterpretq_u16_s16(overflow)) == 0, "a fold coefficient does not fit the wire codec");
    }

    #[cold]
    #[inline(never)]
    unsafe fn finish_unbounded_i32<const HIGH: usize>(
        lo: *const V, hi: *const V, bias: &[i32; SLOTS + 1],
        checkpoints: &[Checkpoint], ws: &mut Workspace, out_i32: *mut i32,
    ) {
        let z = vdupq_n_u8(0);
        ws.counts.resize(SLOTS, [vdupq_n_u16(0); 8]);
        for i in 0..PAIRS {
            let l = lo.add(LO * i);
            let h = hi.add(HIGH * i);
            let p: [V; 16] = core::array::from_fn(|b| if b < LO { *l.add(b) } else if b < LO + HIGH { *h.add(b - LO) } else { z });
            let values = unslice(p);
            for half in 0..2 {
                let s = 2 * i + half;
                if s >= SLOTS { break; }
                let dst = &mut ws.counts[s];
                dst.copy_from_slice(&values[8 * half..8 * half + 8]);
                if HIGH != HI {
                    let base = vdupq_n_u16(checkpoints.last().unwrap().lower[s] * 64);
                    let mask = vdupq_n_u16((1 << (LO + HIGH)) - 1);
                    for x in dst { *x = vaddq_u16(base, vandq_u16(vsubq_u16(*x, base), mask)); }
                }
            }
        }
        let mut overflow = vdupq_n_s16(0);
        for s in 0..Q162 {
            let below = s < 81;
            let t = if below { s + 162 } else { s + 81 };
            let bs = vdupq_n_s16(bias[s] as i16);
            let bt = vdupq_n_s16(bias[t] as i16);
            let (cs, ct) = (&ws.counts[s], &ws.counts[t]);
            for r in 0..8 {
                let x = vsubq_s16(vreinterpretq_s16_u16(cs[r]), bs);
                let y = vsubq_s16(vreinterpretq_s16_u16(ct[r]), bt);
                let (v, sat) = if below { (vsubq_s16(x, y), vqsubq_s16(x, y)) } else { (vaddq_s16(x, y), vqaddq_s16(x, y)) };
                overflow = vorrq_s16(overflow, veorq_s16(v, sat));
                let d0 = out_i32.add((2 * r) * N + 4 * s);
                let d1 = out_i32.add((2 * r + 1) * N + 4 * s);
                vst1q_s32(d0, vmovl_s16(vget_low_s16(v)));
                vst1q_s32(d1, vmovl_high_s16(v));
            }
        }
        assert!(vmaxvq_u16(vreinterpretq_u16_s16(overflow)) == 0, "a fold coefficient does not fit the wire codec");
    }

    /// Return the column index `offset` columns ahead of `(gi, jl)` across `groups`, or `None`.
    #[inline(always)]
    fn ahead_col(groups: &[&Group], gi: usize, jl: usize, offset: usize) -> Option<usize> {
        let mut rem = jl + offset;
        let mut idx = gi;
        while idx < groups.len() {
            let g = groups[idx];
            if rem < g.columns {
                return Some(g.first + rem);
            }
            rem -= g.columns;
            idx += 1;
        }
        None
    }

    /// Prime the first two columns of a block into L2 ahead of `lo`/`hi` zeroing so group 0's
    /// initial columns have ~400 ns of DDR5 streaming lead before the first `slice_pf` load.
    #[inline(always)]
    unsafe fn prime_block_l2strm(
        words: *const u128,
        column_words: usize,
        groups: &[&Group],
        block: usize,
    ) {
        if let Some(c0) = ahead_col(groups, 0, 0, 0) {
            pf_slice_l2strm(words.add(c0 * column_words + block * LANES) as *const u8);
        }
        if let Some(c1) = ahead_col(groups, 0, 0, 1) {
            pf_slice_l2strm(words.add(c1 * column_words + block * LANES) as *const u8);
        }
    }

    /// Bit-slice all columns of group `gi` with a 2-column `pldl2strm` prefetch lead (`~150 ns`
    /// covering loaded Graviton4 DDR5 latency), priming the next non-empty group's first two
    /// columns during the final two columns so they arrive in L2 during `labinius_fold_pass_h5_half`.
    #[inline(always)]
    unsafe fn slice_group_pf2(
        words: *const u128,
        column_words: usize,
        groups: &[&Group],
        gi: usize,
        block: usize,
        planes: *mut u64,
        tmp: *mut V,
    ) {
        let g = groups[gi];
        if g.columns == 0 {
            return;
        }
        let main = g.columns.saturating_sub(2);
        let pf_tail0 = ahead_col(groups, gi, main, 2);
        let pf_tail1 = if main + 1 < g.columns {
            ahead_col(groups, gi, main + 1, 2)
        } else {
            None
        };
        for jl in 0..g.columns {
            let dst = planes.add(GUARD + jl * STRIDE);
            let s = words.add((g.first + jl) * column_words + block * LANES) as *const u8;
            let pf_col = if jl < main {
                Some(g.first + jl + 2)
            } else if jl == main {
                pf_tail0
            } else {
                pf_tail1
            };
            if let Some(col) = pf_col {
                slice_pf(s, words.add(col * column_words + block * LANES) as *const u8, dst, tmp);
            } else {
                slice(s, dst, tmp);
            }
        }
    }

    #[inline(never)]
    unsafe fn fold_block_static<const HIGH: usize, const WIDTH: i32>(
        words: *const u128,
        column_words: usize,
        groups: &[&Group],
        bias: &[i32; SLOTS + 1],
        checkpoints: &[Checkpoint],
        bounded: bool,
        block: usize,
        ws: &mut Workspace,
        out: *mut RingElement,
    ) -> bool {
        prime_block_l2strm(words, column_words, groups, block);
        let z = vdupq_n_u8(0);
        ws.buf.lo.fill(z);
        ws.buf.hi[..PAIRS * HIGH].fill(z);
        let halo = ws.buf.planes.as_mut_ptr();
        let planes = halo.add(BIAS_PLANES);
        let (lo, hi, tmp) = (ws.buf.lo.as_mut_ptr(), ws.buf.hi.as_mut_ptr(), ws.buf.tmp.as_mut_ptr());
        let mut failed = z;
        let mut check_at = 0;
        for (gi, g) in groups.iter().enumerate() {
            slice_group_pf2(words, column_words, groups, gi, block, planes, tmp);
            let padding = planes.add(pad_zero(g.columns));
            for k in 0..4 { padding.add(k).write(0u64); }
            for k in 4..8 { padding.add(k).write(u64::MAX); }
            let mirrored = PLANES.saturating_sub(MIRROR_FROM);
            if g.columns == GROUP && mirrored != 0 {
                core::ptr::copy_nonoverlapping(planes.add(MIRROR_FROM), halo, mirrored);
            }
            let base = halo.cast::<u8>();
            #[cfg(target_os = "linux")]
            let use_fasm = HIGH == 5 && g.fasm_ok;
            #[cfg(not(target_os = "linux"))]
            let use_fasm = false;
            if use_fasm {
                #[cfg(target_os = "linux")]
                labinius_fold_pass_h5_half(
                    base, g.pos_ptr(), g.neg_ptr(),
                    g.win.as_ptr(), g.tail.as_ptr(), lo, hi, QUADS,
                );
            } else {
                pass_group_fallback::<HIGH>(base, g, lo, hi);
            }
            if HIGH != HI && checkpoints[check_at].group == gi + 1 {
                failed = vorrq_u8(failed, check::<HIGH, WIDTH>(hi, &checkpoints[check_at]));
                check_at += 1;
            }
        }
        if HIGH != HI && vmaxvq_u8(failed) != 0 { return false; }
        if bounded {
            let lower = if HIGH == HI { &[0; SLOTS] } else { &checkpoints.last().unwrap().lower };
            fold_finish_two::<HIGH>(lo, hi, bias, lower, out);
            return true;
        }
        finish_unbounded::<HIGH>(lo, hi, bias, checkpoints, ws, out);
        true
    }

    #[inline(never)]
    unsafe fn fold_finish_two_i32<const HIGH: usize>(
        lo: *const V, hi: *const V, bias: &[i32; SLOTS + 1],
        lower: &[u16; SLOTS], out_i32: *mut i32,
    ) {
        fold_finish_two_impl::<HIGH, true>(lo, hi, bias, lower, out_i32 as *mut u8);
    }

    #[inline(never)]
    unsafe fn fold_block_static_i32<const HIGH: usize, const WIDTH: i32>(
        words: *const u128, column_words: usize, groups: &[&Group], bias: &[i32; SLOTS + 1],
        checkpoints: &[Checkpoint], bounded: bool, block: usize, ws: &mut Workspace, out_i32: *mut i32,
    ) -> bool {
        prime_block_l2strm(words, column_words, groups, block);
        let z = vdupq_n_u8(0);
        ws.buf.lo.fill(z);
        ws.buf.hi[..PAIRS * HIGH].fill(z);
        let halo = ws.buf.planes.as_mut_ptr();
        let planes = halo.add(BIAS_PLANES);
        let (lo, hi, tmp) = (ws.buf.lo.as_mut_ptr(), ws.buf.hi.as_mut_ptr(), ws.buf.tmp.as_mut_ptr());
        let mut failed = z;
        let mut check_at = 0;
        for (gi, g) in groups.iter().enumerate() {
            slice_group_pf2(words, column_words, groups, gi, block, planes, tmp);
            let padding = planes.add(pad_zero(g.columns));
            for k in 0..4 { padding.add(k).write(0u64); }
            for k in 4..8 { padding.add(k).write(u64::MAX); }
            let base = halo.cast::<u8>();
            #[cfg(target_os = "linux")]
            let use_fasm = HIGH == 5 && g.fasm_ok;
            #[cfg(not(target_os = "linux"))]
            let use_fasm = false;
            if use_fasm {
                #[cfg(target_os = "linux")]
                labinius_fold_pass_h5_half(
                    base, g.pos_ptr(), g.neg_ptr(),
                    g.win.as_ptr(), g.tail.as_ptr(), lo, hi, QUADS,
                );
            } else {
                pass_group_fallback::<HIGH>(base, g, lo, hi);
            }
            if HIGH != HI && checkpoints[check_at].group == gi + 1 {
                failed = vorrq_u8(failed, check::<HIGH, WIDTH>(hi, &checkpoints[check_at]));
                check_at += 1;
            }
        }
        if HIGH != HI && vmaxvq_u8(failed) != 0 { return false; }
        if bounded {
            let lower = if HIGH == HI { &[0; SLOTS] } else { &checkpoints.last().unwrap().lower };
            fold_finish_two_i32::<HIGH>(lo, hi, bias, lower, out_i32);
            return true;
        }
        finish_unbounded_i32::<HIGH>(lo, hi, bias, checkpoints, ws, out_i32);
        true
    }

    fn build_groups_par(challenges: &[Challenge], pool: &crate::par::Pool) -> Vec<Group> {
        let ngroups = groups(challenges.len());
        let mut built: Vec<core::mem::MaybeUninit<Group>> = Vec::with_capacity(ngroups);
        let built_addr = built.as_mut_ptr() as usize;
        pool.run(ngroups, |g| unsafe {
            Group::init(challenges, g, &mut *(built_addr as *mut core::mem::MaybeUninit<Group>).add(g));
        });
        // SAFETY: `pool.run(ngroups, ...)` initialized every disjoint slot `0..ngroups`.
        unsafe {
            built.set_len(ngroups);
            let ptr = built.as_mut_ptr().cast::<Group>();
            let cap = built.capacity();
            core::mem::forget(built);
            Vec::from_raw_parts(ptr, ngroups, cap)
        }
    }

    pub unsafe fn fold_into_i32(words: &[u128], column_words: usize, challenges: &[Challenge], threads: usize, out_i32: *mut i32) {
        assert!(column_words % LANES == 0 && words.len() == challenges.len() * column_words && fits(challenges));
        assert!((out_i32 as usize) % 4 == 0);
        let blocks = column_words / LANES;
        let workers = threads.clamp(1, blocks.max(1));
        let pool = crate::par::pool();
        let built = build_groups_par(challenges, pool);
        let groups: Vec<&Group> = built.iter().collect();
        let (bias, bounded) = schedule_bounds(&groups);
        let plan = if threads == 8 && column_words == 16384 && challenges.len() == 1024 {
            plan_greedy::<5, 16>(&groups).or_else(|| plan::<5, 16, 3>(&groups))
        } else { None };
        let checkpoints = plan.as_deref();
        let out_addr = out_i32 as usize;
        let words_addr = words.as_ptr() as usize;
        let (groups, bias) = (&groups, &bias);
        let next_blk = core::sync::atomic::AtomicUsize::new(0);
        let next_blk_ref = &next_blk;
        pool.run(workers, |_| {
            let mut ws = Workspace::width(if checkpoints.is_some() { 5 } else { HI });
            let wp = words_addr as *const u128;
            loop {
                let b = next_blk_ref.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                if b >= blocks { break; }
                let outp = (out_addr as *mut i32).add(b * BLOCK_ELEMENTS * N);
                if let Some(cps) = checkpoints {
                    let ok = fold_block_static_i32::<5, 16>(wp, column_words, groups, bias, cps, bounded, b, &mut ws, outp);
                    if !ok {
                        let ok2 = fold_block_static_i32::<HI, 1>(wp, column_words, groups, bias, &[], bounded, b, &mut ws, outp);
                        debug_assert!(ok2);
                    }
                } else {
                    let ok = fold_block_static_i32::<HI, 1>(wp, column_words, groups, bias, &[], bounded, b, &mut ws, outp);
                    debug_assert!(ok);
                }
            }
        });
    }
    pub fn fold(words: &[u128], column_words: usize, challenges: &[Challenge], threads: usize) -> Vec<RingElement> {
        assert!(column_words % LANES == 0, "a column is whole blocks");
        assert_eq!(words.len(), challenges.len() * column_words, "one challenge per column");
        assert!(fits(challenges), "the counters would overflow");
        let elements = column_words / 4;
        let blocks = column_words / LANES;
        let workers = threads.clamp(1, blocks.max(1));
        let pool = crate::par::pool();
        let built = build_groups_par(challenges, pool);
        let groups: Vec<&Group> = built.iter().collect();
        let (bias, bounded) = schedule_bounds(&groups);
        let plan = if threads == 8 && column_words == 16384 && challenges.len() == 1024 {
            plan_greedy::<5, 16>(&groups).or_else(|| plan::<5, 16, 3>(&groups))
        } else { None };
        let checkpoints = plan.as_deref();

        let mut out: Vec<RingElement> = Vec::with_capacity(elements);
        let out_addr = out.as_mut_ptr() as usize;
        let words_addr = words.as_ptr() as usize;
        let (groups, bias) = (&groups, &bias);
        let next_blk = core::sync::atomic::AtomicUsize::new(0);
        let next_blk_ref = &next_blk;
        pool.run(workers, |_| {
            let mut ws = Workspace::width(if checkpoints.is_some() { 5 } else { HI });
            let wp = words_addr as *const u128;
            loop {
                let b = next_blk_ref.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
                if b >= blocks { break; }
                unsafe {
                    let outp = (out_addr as *mut RingElement).add(b * BLOCK_ELEMENTS);
                    if let Some(cps) = checkpoints {
                        let ok = fold_block_static::<5, 16>(wp, column_words, groups, bias,
                            cps, bounded, b, &mut ws, outp);
                        if !ok {
                            let ok2 = fold_block_static::<HI, 1>(wp, column_words, groups, bias,
                                &[], bounded, b, &mut ws, outp);
                            debug_assert!(ok2);
                        }
                    } else {
                        let ok = fold_block_static::<HI, 1>(wp, column_words, groups, bias,
                            &[], bounded, b, &mut ws, outp);
                        debug_assert!(ok);
                    }
                }
            }
        });
        unsafe { out.set_len(elements) };
        out
    }

    #[cfg(test)]
    mod tests {
        use super::super::{reference_element, tests_support::*, Challenge, WORD_BITS};
        use super::*;

        #[test]
        fn slice_holds_the_words_bits() {
            let mut x = 0x0123_4567_89AB_CDEFu128;
            let words: Vec<u128> = (0..LANES).map(|_| next(&mut x)).collect();
            let mut planes = vec![0u64; WORD_BITS];
            let mut tmp = vec![unsafe { vdupq_n_u8(0) }; 64];
            unsafe { slice(words.as_ptr() as *const u8, planes.as_mut_ptr(), tmp.as_mut_ptr()) };
            for q in 0..WORD_BITS {
                let b = planes[q].to_le_bytes();
                for l in 0..LANES {
                    assert_eq!((b[l / 8] >> (l % 8)) & 1, ((words[l] >> q) & 1) as u8, "q {q} l {l}");
                }
            }
        }

        #[test]
        fn slice_pass2_stpd_matches_reference() {
            let mut x = 0xCAFE_BABE_1357_9BDFu128;
            let mut tmp = vec![unsafe { vdupq_n_u8(0) }; 64];
            let pf_buf = vec![0u128; LANES];
            for &(case_id, offset) in &[(0usize, 0usize), (1, 1), (2, 3), (3, 7), (4, 131)] {
                let words: Vec<u128> = (0..LANES)
                    .map(|l| match case_id {
                        0 => 0u128,
                        1 => u128::MAX,
                        2 => 1u128 << ((l * 3 + 5) & 127),
                        3 => if l % 2 == 0 { 0x5555_AAAA_3333_CCCC_0F0F_F0F0_00FF_FF00 } else { !0x5555_AAAA_3333_CCCC_0F0F_F0F0_00FF_FF00 },
                        _ => next(&mut x),
                    })
                    .collect();
                let sentinel = 0xDEAD_BEEF_CAFE_F00Du64;
                let mut buf_s = vec![sentinel; offset + WORD_BITS + 8];
                let mut buf_p = vec![sentinel; offset + WORD_BITS + 8];
                unsafe {
                    slice(words.as_ptr() as *const u8, buf_s.as_mut_ptr().add(offset), tmp.as_mut_ptr());
                    slice_pf(
                        words.as_ptr() as *const u8,
                        pf_buf.as_ptr() as *const u8,
                        buf_p.as_mut_ptr().add(offset),
                        tmp.as_mut_ptr(),
                    );
                }
                assert_eq!(buf_s, buf_p, "slice vs slice_pf mismatch case {case_id} off {offset}");
                for &g in &buf_s[..offset] { assert_eq!(g, sentinel); }
                for &g in &buf_s[offset + WORD_BITS..] { assert_eq!(g, sentinel); }
                for q in 0..WORD_BITS {
                    let b = buf_s[offset + q].to_le_bytes();
                    for l in 0..LANES {
                        assert_eq!((b[l / 8] >> (l % 8)) & 1, ((words[l] >> q) & 1) as u8, "case {case_id} off {offset} q {q} l {l}");
                    }
                }
            }
        }

        #[test]
        fn unslice_reads_the_counts() {
            let mut x = 0xF00D_1234u128;
            let p: [V; 16] = core::array::from_fn(|_| unsafe { core::mem::transmute(next(&mut x)) });
            let got: [[u16; 8]; 16] = unsafe { core::mem::transmute(unslice(p)) };
            let pb: [[u8; 16]; 16] = unsafe { core::mem::transmute(p) };
            for l in 0..128 {
                let want: u16 = (0..16).map(|w| (((pb[w][l / 8] >> (l % 8)) & 1) as u16) << w).sum();
                assert_eq!(got[l / 8][l % 8], want, "lane {l}");
            }
        }

        #[test]
        fn slice_pf2_schedule_covers_all_columns_without_oob() {
            // Verify that priming (0, 1) + PF=2 per column prefetches every column across all groups
            // exactly once in order, strictly within bounds, for edge widths (1, 2, 3, 45, 1024).
            let mut x = 0xBEEF_1234_5678_9ABCu128;
            for &cols in &[1usize, 2, 3, 44, 45, 89, 1024] {
                let cs: Vec<Challenge> = (0..cols).map(|_| challenge(&mut x, 4)).collect();
                let gs: Vec<Group> = (0..groups(cols)).map(|g| Group::of(&cs, g)).collect();
                let refs: Vec<&Group> = gs.iter().collect();
                let mut prefetched = Vec::new();
                if let Some(c0) = ahead_col(&refs, 0, 0, 0) {
                    prefetched.push(c0);
                }
                if let Some(c1) = ahead_col(&refs, 0, 0, 1) {
                    prefetched.push(c1);
                }
                for (gi, g) in refs.iter().enumerate() {
                    let main = g.columns.saturating_sub(2);
                    let pf_tail0 = if g.columns > 0 { ahead_col(&refs, gi, main, 2) } else { None };
                    let pf_tail1 = if main + 1 < g.columns { ahead_col(&refs, gi, main + 1, 2) } else { None };
                    for jl in 0..g.columns {
                        let pf = if jl < main {
                            Some(g.first + jl + 2)
                        } else if jl == main {
                            pf_tail0
                        } else {
                            pf_tail1
                        };
                        if let Some(c) = pf {
                            assert!(c < cols, "OOB prefetch col {c} >= {cols}");
                            prefetched.push(c);
                        }
                    }
                }
                let want: Vec<usize> = (0..cols).collect();
                assert_eq!(prefetched, want, "prefetch coverage mismatch for cols={cols}");
            }
            // End-to-end bit-exactness check on small (edge 1/2/3 cols) and multi-group inputs.
            check(1, 64, |_| 4, 0, 101);
            check(2, 64, |_| 4, 0, 102);
            check(3, 64, |_| 4, 0, 103);
            check(90, 128, |_| 12, 0, 104);
        }

        fn check(columns: usize, column_words: usize, weights: impl Fn(usize) -> usize, dense: u32, seed: u128) {
            let mut x = seed;
            let words: Vec<u128> = (0..columns * column_words)
                .map(|_| match dense {
                    0 => next(&mut x),
                    1 => u128::MAX,
                    _ => next(&mut x) & next(&mut x) & next(&mut x),
                })
                .collect();
            let challenges: Vec<Challenge> = (0..columns).map(|j| challenge(&mut x, weights(j))).collect();
            let got = fold(&words, column_words, &challenges, 3);
            assert_eq!(got.len(), column_words / 4);
            for m in 0..column_words / 4 {
                let want = reference_element(&words, columns, column_words, &challenges, m);
                assert_eq!(got[m].v[..], want[..], "columns {columns} element {m}");
                assert_eq!(got[m].representation, Representation::Coefficients);
            }
        }

        #[test]
        fn neon_fold_matches_the_reference() {
            check(1, 128, |_| 28, 0, 1);
            check(2, 256, |_| 28, 0, 2);
            check(17, 128, |j| if j % 5 == 0 { 28 } else { 1 + (j % 28) }, 0, 3);
            check(40, 384, |j| [0usize, 1, 2, 28, 7, 32][j % 6], 0, 4);
            check(33, 128, |_| 28, 1, 5);
            check(50, 256, |_| 28, 2, 6);
        }

        #[test]
        fn neon_fold_static_5_16_matches_reference() {
            let (columns, column_words) = (1024usize, 128usize);
            let mut x = 0xCAFE_BABEu128;
            let words: Vec<u128> = (0..columns * column_words).map(|_| next(&mut x)).collect();
            let challenges: Vec<Challenge> = (0..columns).map(|_| challenge(&mut x, 28)).collect();
            let ng = groups(columns);
            let built: Vec<Group> = (0..ng).map(|g| Group::of(&challenges, g)).collect();
            let gs: Vec<&Group> = built.iter().collect();
            let (bias, bounded) = schedule_bounds(&gs);
            let cps = plan_greedy::<5, 16>(&gs).expect("greedy plan must exist for 1024 cols");
            let mut ws = Workspace::width(5);
            let mut out = vec![RingElement::zero(Representation::Coefficients); column_words / 4];
            for b in 0..column_words / LANES {
                let ok = unsafe {
                    fold_block_static::<5, 16>(
                        words.as_ptr(), column_words, &gs, &bias, &cps, bounded, b, &mut ws,
                        out.as_mut_ptr().add(b * BLOCK_ELEMENTS),
                    )
                };
                assert!(ok, "bounded checkpoint path should succeed on random words");
            }
            for m in 0..column_words / 4 {
                let want = reference_element(&words, columns, column_words, &challenges, m);
                assert_eq!(out[m].v[..], want[..], "static_5_16 element {m}");
            }
        }

        #[test]
        fn fold_finish_two_fast_matches_unbounded_i32_and_ring() {
            // Verify bit-transpose-first unslice + paired stp q, q + eor3 diff/sum planes match
            // `finish_unbounded_i32` and `finish_unbounded` across both HIGH=5 (bounded) and
            // HIGH=HI (9) paths, including the odd slot p=40 (slots 80 and 161).
            let mut x = 0xDEAD_BEEF_900D_F00Du128;
            let (columns, column_words) = (1024usize, 128usize);
            let words: Vec<u128> = (0..columns * column_words).map(|_| next(&mut x)).collect();
            let cs: Vec<Challenge> = (0..columns).map(|_| challenge(&mut x, 28)).collect();
            let gs_owned: Vec<Group> = (0..groups(columns)).map(|g| Group::of(&cs, g)).collect();
            let gs: Vec<&Group> = gs_owned.iter().collect();
            let mut bias = [0i32; SLOTS + 1];
            for g in &gs {
                for (s, &[_, guard]) in g.leaves.iter().enumerate() {
                    bias[s] += i32::from(guard);
                }
            }
            let cps = plan_greedy::<5, 16>(&gs).expect("greedy plan for 1024 cols");
            let mut ws5 = Workspace::width(5);
            let mut ws9 = Workspace::width(HI);
            let mut out_fast_i32 = vec![0i32; BLOCK_ELEMENTS * N];
            let mut out_ref_i32 = vec![0i32; BLOCK_ELEMENTS * N];
            let mut out_fast_re = vec![RingElement::zero(Representation::Coefficients); BLOCK_ELEMENTS];
            let mut out_ref_re = vec![RingElement::zero(Representation::Coefficients); BLOCK_ELEMENTS];
            unsafe {
                // Run full fold_block_static_i32<5,16> (uses fold_finish_two_i32<5>) vs finish_unbounded_i32<5>
                let ok5 = fold_block_static_i32::<5, 16>(
                    words.as_ptr(), column_words, &gs, &bias, &cps, true, 0, &mut ws5, out_fast_i32.as_mut_ptr(),
                );
                assert!(ok5);
                finish_unbounded_i32::<5>(
                    ws5.buf.lo.as_ptr(), ws5.buf.hi.as_ptr(), &bias, &cps, &mut ws5, out_ref_i32.as_mut_ptr(),
                );
                assert_eq!(out_fast_i32, out_ref_i32, "HIGH=5 i32 mismatch");

                // Also test fold_finish_two<5> (RingElement i16 path)
                fold_finish_two::<5>(
                    ws5.buf.lo.as_ptr(), ws5.buf.hi.as_ptr(), &bias, &cps.last().unwrap().lower, out_fast_re.as_mut_ptr(),
                );
                finish_unbounded::<5>(
                    ws5.buf.lo.as_ptr(), ws5.buf.hi.as_ptr(), &bias, &cps, &mut ws5, out_ref_re.as_mut_ptr(),
                );
                for e in 0..BLOCK_ELEMENTS {
                    assert_eq!(out_fast_re[e].v, out_ref_re[e].v, "HIGH=5 RingElement mismatch at {e}");
                }

                // Run HIGH=HI (9) paths (both i32 and RingElement)
                let ok9 = fold_block_static_i32::<HI, 1>(
                    words.as_ptr(), column_words, &gs, &bias, &[], true, 0, &mut ws9, out_fast_i32.as_mut_ptr(),
                );
                assert!(ok9);
                finish_unbounded_i32::<HI>(
                    ws9.buf.lo.as_ptr(), ws9.buf.hi.as_ptr(), &bias, &[], &mut ws9, out_ref_i32.as_mut_ptr(),
                );
                assert_eq!(out_fast_i32, out_ref_i32, "HIGH=9 i32 mismatch");

                fold_finish_two::<HI>(
                    ws9.buf.lo.as_ptr(), ws9.buf.hi.as_ptr(), &bias, &[0; SLOTS], out_fast_re.as_mut_ptr(),
                );
                finish_unbounded::<HI>(
                    ws9.buf.lo.as_ptr(), ws9.buf.hi.as_ptr(), &bias, &[], &mut ws9, out_ref_re.as_mut_ptr(),
                );
                for e in 0..BLOCK_ELEMENTS {
                    assert_eq!(out_fast_re[e].v, out_ref_re[e].v, "HIGH=9 RingElement mismatch at {e}");
                }
            }
        }

        #[test]
        fn group_windows_match_brute_force() {
            let mut x = 0xA5A5_5A5Au128;
            let challenges: Vec<Challenge> = (0..2 * GROUP + 5)
                .map(|j| challenge(&mut x, [0usize, 1, 2, 28, 7, 32][j % 6]))
                .collect();
            for g in 0..groups(challenges.len()) {
                let group = Group::of(&challenges, g);
                let (first, end) = (group_first(challenges.len(), g), group_first(challenges.len(), g + 1));
                assert!(end - first <= GROUP && group.first == first && group.columns == end - first);
                for q in 0..QUADS {
                    for sign in 0..2 {
                        let w = group.win[q];
                        let mut got: Vec<u16> = group.list_slice(sign)[w[2 * sign] as usize..w[2 * sign + 1] as usize].to_vec();
                        let mut want = Vec::new();
                        for (jl, c) in challenges[first..end].iter().enumerate() {
                            let col = (GUARD + jl * STRIDE + BIAS_PLANES) as i32;
                            let mut terms = [0i32; SLOTS];
                            for t in 0..c.weight {
                                let p = c.positions[t] as usize;
                                terms[p] = if ((c.signs >> t) ^ p as u32) & 1 == 1 { -1 } else { 1 };
                            }
                            for p in 0..81 {
                                if p + Q162 <= col as usize && terms[p] == -terms[p + 81] {
                                    terms[p + Q162] = terms[p + 81];
                                    terms[p] = 0;
                                    terms[p + 81] = 0;
                                }
                            }
                            for (p, s) in terms.into_iter().enumerate() {
                                if s == 0 { continue; }
                                let p = p as i32;
                                let negative = usize::from(s < 0);
                                for (m, sg) in [(p, negative), (p - SLOTS as i32, 1 - negative)] {
                                    let reaches = (4 * q as i32) <= m + 127 && 4 * q as i32 + 3 >= m;
                                    if sg == sign && reaches && (m >= 0 || p as usize + WORD_BITS > SLOTS) {
                                        want.push((8 * (col - m)) as u16);
                                    }
                                }
                            }
                        }
                        let (lo, hi) = (w[2 * sign] as usize, w[2 * sign + 1] as usize);
                        let full = lo + (hi - lo) / SUB * SUB;
                        let pad = (8 * (BIAS_PLANES + (pad_zero(group.columns) + 4 * sign)) - 32 * q) as u16;
                        for k in 0..SUB {
                            let e = if full + k < hi { group.list_slice(sign)[full + k] } else { pad };
                            assert_eq!(group.tail[q][sign][k], e, "tail of group {g} quad {q} sign {sign}");
                        }
                        got.sort_unstable();
                        want.sort_unstable();
                        assert_eq!(got, want, "group {g} quad {q} sign {sign}");
                    }
                }
            }
        }

        #[test]
        fn lag81_fold_handles_the_offset_limit_and_negacyclic_wrap() {
            let challenges: Vec<Challenge> = (0..4)
                .map(|j| {
                    let mut positions = [0; 32];
                    positions[..4].copy_from_slice(&[59, 80, 140, 161]);
                    Challenge { positions, signs: if j % 2 == 0 { 0 } else { 15 }, weight: 4 }
                })
                .collect();
            assert_eq!(lag81_pairs(&challenges[0], GUARD + BIAS_PLANES), (1, 4));
            assert_eq!(lag81_pairs(&challenges[1], GUARD + STRIDE + BIAS_PLANES), (3, 12));
            let words: Vec<u128> = (0..challenges.len()*128).map(|i| match i % 4 {
                0 => 1,
                1 => u128::MAX,
                2 => 1 << 127,
                _ => 0,
            }).collect();
            let folded = fold(&words, 128, &challenges, 1);
            for (m, actual) in folded.iter().enumerate() {
                assert_eq!(actual.v[..], reference_element(&words, challenges.len(), 128, &challenges, m)[..]);
            }
        }

        #[test]
        fn neon_fold_long_lists() {
            let (columns, column_words) = (1024usize, 128usize);
            let words = vec![u128::MAX; columns * column_words];
            let n = groups(columns);
            let challenges: Vec<Challenge> = (0..columns)
                .map(|j| {
                    let g = (0..n).rev().find(|&g| group_first(columns, g) <= j).unwrap();
                    let start = (j * 37) % 130;
                    let mut positions = [0u8; 32];
                    for (t, p) in positions.iter_mut().take(31).enumerate() {
                        *p = (start + t) as u8;
                    }
                    let signs = (0..31).fold(0u32, |a, t| a | (((positions[t] as u32 & 1) ^ (g % 2) as u32) << t));
                    Challenge { positions, signs, weight: 31 }
                })
                .collect();
            let got = fold(&words, column_words, &challenges, 3);
            for m in 0..column_words / 4 {
                let want = reference_element(&words, columns, column_words, &challenges, m);
                assert_eq!(got[m].v[..], want[..], "element {m}");
            }
        }

        #[test]
        fn group_leaves_and_flat_build_match_reference() {
            let mut x = 0x55AA_1234_9876_FEDC_u128;
            let challenges: Vec<Challenge> = (0..1024)
                .map(|j| challenge(&mut x, if j < 6 { [0, 1, 2, 7, 28, 32][j] } else { 28 }))
                .collect();
            let par_groups = build_groups_par(&challenges, crate::par::pool());
            assert_eq!(par_groups.len(), groups(challenges.len()));
            for (g, group) in par_groups.iter().enumerate() {
                let seq = Group::of(&challenges, g);
                assert_eq!(group.first, seq.first);
                assert_eq!(group.columns, seq.columns);
                assert_eq!(group.fasm_ok, seq.fasm_ok);
                assert_eq!(group.win, seq.win);
                assert_eq!(group.tail, seq.tail);
                assert_eq!(group.leaves, seq.leaves);
                assert_eq!(group.list_slice(0), seq.list_slice(0));
                assert_eq!(group.list_slice(1), seq.list_slice(1));
                // Independent brute-force check of telescoping `leaves` against per-slot active/guard counts.
                let (first, end) = (group_first(challenges.len(), g), group_first(challenges.len(), g + 1));
                let mut counts = [[0u16; KEYS]; 2];
                for (jl, c) in challenges[first..end].iter().enumerate() {
                    let (moved_m, removed_m) = lag81_pairs(c, GUARD + jl * STRIDE + BIAS_PLANES);
                    for t in 0..c.weight {
                        if (removed_m >> t) & 1 == 1 { continue; }
                        let moved = (moved_m >> t) & 1 == 1;
                        let p = c.positions[t] as usize + usize::from(moved) * Q162;
                        let neg = ((c.signs >> t) & 1 == 1) ^ (p % 2 == 1) ^ moved;
                        let m = p as i32;
                        counts[neg as usize][(m + KEY0) as usize] += 1;
                        if p + WORD_BITS > SLOTS {
                            counts[(!neg) as usize][(m - SLOTS as i32 + KEY0) as usize] += 1;
                        }
                    }
                }
                for s in 0..SLOTS {
                    let q = s / 4;
                    let guard = |sign: usize| -> u16 {
                        let mut sum = 0u16;
                        for m in (s as i32 + 1)..=(4 * q as i32 + 3) {
                            let idx = (m + KEY0) as usize;
                            if idx < KEYS { sum += counts[sign][idx]; }
                        }
                        for m in (4 * q as i32 - 127)..=(s as i32 - 128) {
                            let idx = (m + KEY0) as usize;
                            if idx < KEYS { sum += counts[sign][idx]; }
                        }
                        sum
                    };
                    let [p0, p1, n0, n1] = group.win[q];
                    let want = [(p1 - p0 - guard(0)) + (n1 - n0 - guard(1)), guard(1)];
                    assert_eq!(group.leaves[s], want, "group {g} slot {s}");
                }
            }
        }

        #[test]
        fn neon_fold_full_width() {
            check(1024, 128, |_| 28, 0, 7);
            check(1024, 128, |_| 28, 1, 8);
        }

        #[cfg(target_os = "linux")]
        #[test]
        fn fold_pass_h5_asm_matches_fallback_all_rem_paths() {
            let mut x = 0x1357_2468_ACED_BEEF_u128;
            let words: Vec<u128> = (0..1024 * 128).map(|_| next(&mut x)).collect();
            let challenges: Vec<Challenge> = (0..1024)
                .map(|j| challenge(&mut x, [0, 1, 5, 13, 22, 28, 31][j % 7]))
                .collect();
            let ng = groups(challenges.len());
            let mut ws_asm = Workspace::width(5);
            let mut ws_ref = Workspace::width(5);
            let z = unsafe { vdupq_n_u8(0) };
            // Pre-populate lo/hi with non-zero state so every rem8/tail/ntail_flush path is exercised.
            for (a, b) in ws_asm.buf.lo.iter_mut().zip(ws_ref.buf.lo.iter_mut()) {
                let v: V = unsafe { core::mem::transmute(next(&mut x)) };
                *a = v; *b = v;
            }
            for (a, b) in ws_asm.buf.hi[..PAIRS * 5].iter_mut().zip(ws_ref.buf.hi[..PAIRS * 5].iter_mut()) {
                let v: V = unsafe { core::mem::transmute(next(&mut x)) };
                *a = v; *b = v;
            }
            let _ = z;
            for g_idx in 0..ng {
                let g = Group::of(&challenges, g_idx);
                if !g.fasm_ok { continue; }
                unsafe {
                    let halo = ws_asm.buf.planes.as_mut_ptr();
                    let planes = halo.add(BIAS_PLANES);
                    let tmp = ws_asm.buf.tmp.as_mut_ptr();
                    for jl in 0..g.columns {
                        let dst = planes.add(GUARD + jl * STRIDE);
                        slice(words.as_ptr().add((g.first + jl) * 128) as *const u8, dst, tmp);
                    }
                    let padding = planes.add(pad_zero(g.columns));
                    for k in 0..4 { padding.add(k).write(0u64); }
                    for k in 4..8 { padding.add(k).write(u64::MAX); }
                    let base = halo.cast::<u8>();
                    labinius_fold_pass_h5_half(
                        base, g.pos_ptr(), g.neg_ptr(),
                        g.win.as_ptr(), g.tail.as_ptr(),
                        ws_asm.buf.lo.as_mut_ptr(), ws_asm.buf.hi.as_mut_ptr(), QUADS,
                    );
                    pass_group_fallback::<5>(
                        base, &g,
                        ws_ref.buf.lo.as_mut_ptr(), ws_ref.buf.hi.as_mut_ptr(),
                    );
                }
                let lo_a: &[[u8; 16]] = unsafe { core::slice::from_raw_parts(ws_asm.buf.lo.as_ptr().cast(), PAIRS * LO) };
                let lo_r: &[[u8; 16]] = unsafe { core::slice::from_raw_parts(ws_ref.buf.lo.as_ptr().cast(), PAIRS * LO) };
                let hi_a: &[[u8; 16]] = unsafe { core::slice::from_raw_parts(ws_asm.buf.hi.as_ptr().cast(), PAIRS * 5) };
                let hi_r: &[[u8; 16]] = unsafe { core::slice::from_raw_parts(ws_ref.buf.hi.as_ptr().cast(), PAIRS * 5) };
                assert_eq!(lo_a, lo_r, "lo mismatch at group {g_idx}");
                assert_eq!(hi_a, hi_r, "hi mismatch at group {g_idx}");
            }
        }
    }
}
