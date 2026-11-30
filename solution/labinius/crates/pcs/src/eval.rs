//! The binary shadow of the scheme: everything the commitment and the fold leave to the field
//! `F = F162 = GF(2)[x]/(x^162 + x^81 + 1)`.
//!
//! # The algebra
//!
//! The witness is the `wdim x r` matrix `W` over `F` held as the flat `&[F162]` the commitment
//! takes: entry `(i, j)` is `witness[i + wdim * j]`, so a column is one chunk of the commitment.
//! `F` is exactly `R_162 mod 2` under the crate's plain lift — the coefficients of an `R_162`
//! element reduced mod 2 are the bits of an `F162`, and a binary challenge is its own reduction —
//! so the whole fold has a shadow over `F`.
//!
//! Both sides of that shadow are multilinear extensions in `nu = log2(wdim) + log2(r)` variables,
//! split as `p0` (the row index `i`, low variables) and `p1` (the column index `j`, high ones),
//! with `eq(p, b) = prod_k (p_k if b_k = 1 else 1 + p_k)`. Writing `B = eq(p0, .)` for the row
//! vector of the left variables, the statement, the prover's message and the two checks are
//!
//! ```text
//!     t   = sum_{i,j} eq(p1, j) eq(p0, i) W[i + wdim j]    the claimed evaluation
//!     u   = B W          (r entries of F)                  the row evaluation, sent by the prover
//!     t   = u^T eq(p1)                                     the verifier's claim check
//!     v   = W c          (over R_648, the fold)            c_j the challenges
//!     B v = u^T c        (over F)                          the binary check
//! ```
//!
//! The last line is the only new identity: `B (W c) = (B W) c` mod 2, linearity of the row
//! evaluation against the challenge vector. Its left side is read off the folded witness `v` the
//! fold already produced (component `k` of packed element `m` is the `F162` at index `4m + k`,
//! and a coefficient's parity is that element's bit), its right side is the `r`-term inner
//! product of `u` against the challenges reduced mod 2
//! ([`ShortChallenge::to_f162`](crate::challenge::ShortChallenge::to_f162)).
//!
//! # How it is computed
//!
//! Every step is one dot product over `F`. The kernels are [`fields::f162`](crate::fields::f162)' word-sliced AVX-512
//! ones — limb `k` of 8 consecutive elements in one `zmm`, `mac_soa8` accumulating the 12
//! unreduced `clmul` products of a block and a single `reduce_soa8` at the end of the whole
//! product, exactly as that crate's sumcheck round does. One operand (the `eq` table, or the
//! challenges) is word-sliced once up front; the other is a raw `&[F162]` run — the witness never
//! leaves its own layout, it is transposed 8 elements at a time by three `vpermi2q`/`vpermq`
//! pairs inside the loop ([`load_soa8`]).
use crate::challenge::ShortChallenge;
use crate::fields::f162 as bf;
use crate::fields::scalar::F162;
use crate::fields::sumcheck::Poly;
use crate::params::N;
use crate::ring::RingElement;
use core::arch::x86_64::*;

/// `eq(ps, b) = prod_k (ps_k if bit k of b is 1 else 1 + ps_k)`, all `2^ps.len()` of them, by
/// doubling: variable `k` is bit `k` of the index.
pub fn eq_table(ps: &[F162]) -> Vec<F162> {
    let mut t = vec![F162::ONE];
    for &p in ps {
        let n = t.len();
        t.resize(2 * n, F162::ZERO);
        for b in 0..n {
            // x (1 + p) = x + x p: one product per entry.
            let x = t[b];
            let y = x * p;
            t[b + n] = y;
            t[b] = x + y;
        }
    }
    t
}

// =============================================================================================
// the dot product over F
// =============================================================================================

/// The `vpermi2q` / `vpermq` index vectors of [`load_soa8`]: 24 consecutive `u64` (8 `F162`) to
/// limb 0, 1, 2 of those 8 elements. Limb `k` of element `p` is `u64` number `3p + k`, which for
/// `k = 0` is `0, 3, 6, 9, 12, 15` inside the first two vectors and `2, 5` inside the third, and
/// so on.
struct Idx {
    a: [__m512i; 3],
    b: [__m512i; 3],
    m: [__mmask8; 3],
}

#[inline(always)]
unsafe fn idx() -> Idx {
    Idx {
        a: [
            _mm512_setr_epi64(0, 3, 6, 9, 12, 15, 0, 0),
            _mm512_setr_epi64(1, 4, 7, 10, 13, 0, 0, 0),
            _mm512_setr_epi64(2, 5, 8, 11, 14, 0, 0, 0),
        ],
        b: [
            _mm512_setr_epi64(0, 0, 0, 0, 0, 0, 2, 5),
            _mm512_setr_epi64(0, 0, 0, 0, 0, 0, 3, 6),
            _mm512_setr_epi64(0, 0, 0, 0, 0, 1, 4, 7),
        ],
        m: [0b1100_0000, 0b1110_0000, 0b1110_0000],
    }
}

/// 8 consecutive `F162` (192 contiguous bytes) read as the word-sliced `[limb0, limb1, limb2]`
/// the [`fields::f162`](crate::fields::f162) kernels take.
///
/// # Safety
/// `p` addresses 24 readable `u64`.
#[inline(always)]
unsafe fn load_soa8(ix: &Idx, p: *const u64) -> [__m512i; 3] {
    let v0 = _mm512_loadu_si512(p as *const __m512i);
    let v1 = _mm512_loadu_si512(p.add(8) as *const __m512i);
    let v2 = _mm512_loadu_si512(p.add(16) as *const __m512i);
    core::array::from_fn(|k| {
        _mm512_mask_permutexvar_epi64(
            _mm512_permutex2var_epi64(v0, ix.a[k], v1),
            ix.m[k],
            ix.b[k],
            v2,
        )
    })
}

/// The 8 lanes of a finished accumulator summed into one element.
#[inline(always)]
unsafe fn horizontal(acc: [__m512i; 12]) -> F162 {
    let r = bf::reduce_soa8(acc);
    let mut w = [[0u64; 8]; 3];
    for k in 0..3 {
        _mm512_storeu_si512(w[k].as_mut_ptr() as *mut __m512i, r[k]);
    }
    let mut out = F162::ZERO;
    for i in 0..8 {
        out += F162([w[0][i], w[1][i], w[2][i]]);
    }
    out
}

/// `sum_k a_k b_k` over `F`, `a` word-sliced and `b` a raw run of `n` `F162`, with the reduction
/// deferred to the end: 12 unreduced `clmul` products per 8 elements, one [`bf::reduce_soa8`].
///
/// # Safety
/// `b` addresses `n` `F162` and `a` holds at least `n` elements.
unsafe fn dot(a: &Poly, b: *const F162, n: usize) -> F162 {
    debug_assert!(a.n >= n);
    let ix = idx();
    let (mut acc, blocks) = ([_mm512_setzero_si512(); 12], n / 8);
    for t in 0..blocks {
        let x = [
            _mm512_loadu_si512(a.w[0].as_ptr().add(8 * t) as *const __m512i),
            _mm512_loadu_si512(a.w[1].as_ptr().add(8 * t) as *const __m512i),
            _mm512_loadu_si512(a.w[2].as_ptr().add(8 * t) as *const __m512i),
        ];
        bf::mac_soa8(&mut acc, x, load_soa8(&ix, (b as *const u64).add(24 * t)));
    }
    let mut out = if blocks > 0 {
        horizontal(acc)
    } else {
        F162::ZERO
    };
    for k in 8 * blocks..n {
        out += a.get(k) * *b.add(k);
    }
    out
}

/// [`dot`] on two plain slices.
fn dot_slices(a: &[F162], b: &[F162]) -> F162 {
    assert_eq!(a.len(), b.len(), "the two operands have different lengths");
    unsafe { dot(&Poly::from_scalars(a), b.as_ptr(), b.len()) }
}

// =============================================================================================
// the four steps
// =============================================================================================

/// `u_j = sum_i eq(p0, i) W[i + wdim j]`, `wdim = 2^p0.len()`: one `wdim`-term dot product per
/// column, each a single deferred-reduction accumulation over a contiguous run of the witness.
pub(crate) fn row_evaluate(witness: &[F162], p0: &[F162]) -> Vec<F162> {
    let wdim = 1usize << p0.len();
    assert_eq!(
        witness.len() % wdim,
        0,
        "the witness is not a whole number of columns of {wdim}"
    );
    let eq = Poly::from_scalars(&eq_table(p0));
    (0..witness.len() / wdim)
        .map(|j| unsafe { dot(&eq, witness.as_ptr().add(j * wdim), wdim) })
        .collect()
}

/// `u^T eq(p1)`, the claim a row evaluation `u` implies.
pub(crate) fn claim(u: &[F162], p1: &[F162]) -> F162 {
    assert_eq!(
        u.len(),
        1 << p1.len(),
        "the row evaluation is not 2^{} elements",
        p1.len()
    );
    dot_slices(&eq_table(p1), u)
}

/// `u^T c`, the binary side of the fold: `sum_j u_j (c_j mod 2)`.
pub(crate) fn fold_binary(u: &[F162], challenges: &[ShortChallenge]) -> F162 {
    assert_eq!(u.len(), challenges.len(), "one challenge per column");
    let c: Vec<F162> = challenges.iter().map(|c| c.to_f162()).collect();
    dot_slices(&c, u)
}

/// The `4 * v.len()` field elements of `v mod 2`, in the witness's own index order: element
/// `4m + k` is component `k` of packed ring element `m`, and its bit `p` is the parity of
/// coefficient `4p + k` of that element.
pub(crate) fn components_mod_2(v: &[RingElement]) -> Vec<F162> {
    let mut out = vec![F162::ZERO; 4 * v.len()];
    for (m, e) in v.iter().enumerate() {
        unsafe { element_mod_2(&e.v, &mut out[4 * m..4 * m + 4]) };
    }
    out
}

#[target_feature(enable = "avx512f,avx512bw,bmi2")]
unsafe fn element_mod_2(e: &[i16; N], out: &mut [F162]) {
    let ones = _mm512_set1_epi16(1);
    let p = e.as_ptr();
    let mut w = [[0u64; 3]; 4];
    for t in 0..N / 64 {
        let lo = _mm512_test_epi16_mask(
            _mm512_loadu_si512(p.add(64 * t) as *const __m512i),
            ones,
        ) as u64;
        let hi = _mm512_test_epi16_mask(
            _mm512_loadu_si512(p.add(64 * t + 32) as *const __m512i),
            ones,
        ) as u64;
        let bits = lo | (hi << 32);
        for (k, wk) in w.iter_mut().enumerate() {
            wk[t >> 2] |= _pext_u64(bits, 0x1111_1111_1111_1111u64 << k) << (16 * (t & 3));
        }
    }
    let rest = N - 64 * (N / 64);
    let bits = _mm512_test_epi16_mask(
        _mm512_maskz_loadu_epi16((1u64 << rest) as u32 - 1, p.add(64 * (N / 64))),
        ones,
    ) as u64;
    for (k, wk) in w.iter_mut().enumerate() {
        let q = N / 64 * 16;
        wk[q >> 6] |= _pext_u64(bits, 0x1111_1111_1111_1111u64 << k) << (q & 63);
    }
    for (k, wk) in w.iter().enumerate() {
        out[k] = F162(*wk);
    }
}

/// The binary check `B v == u^T c` over `F`: `sum_i eq(p0, i) (v_i mod 2) == u_folded`.
pub(crate) fn binary_check(p0: &[F162], v: &[RingElement], u_folded: F162) -> bool {
    4 * v.len() == 1usize << p0.len() && dot_slices(&eq_table(p0), &components_mod_2(v)) == u_folded
}

// =============================================================================================
// the row evaluation straight from the words
// =============================================================================================

/// The eight `B128` at `x` as `[limb0, limb1]` of their lifts.
///
/// # Safety
/// `x` addresses 8 readable `B128`.
#[inline(always)]
unsafe fn load_words2(x: *const F162Word, lo: __m512i, hi: __m512i) -> [__m512i; 2] {
    let a = _mm512_loadu_si512(x as *const __m512i);
    let b = _mm512_loadu_si512(x.add(4) as *const __m512i);
    [
        _mm512_permutex2var_epi64(a, lo, b),
        _mm512_permutex2var_epi64(a, hi, b),
    ]
}

/// Accumulate the 10 nonzero `clmul` products of 8 `F162` (`x = [x0, x1, x2]`, `sa = x0 ^ x1`)
/// against 8 lifted `B128` words (`b = [b0, b1]`). The two `x2 * b2` products are zero and the
/// Karatsuba cross-term adjustment `acc[8..12] ^= acc[0..4]` is deferred to [`horizontal_word10`].
#[inline(always)]
unsafe fn mac_word10(acc: &mut [__m512i; 10], x: [__m512i; 3], sa: __m512i, b: [__m512i; 2]) {
    let sb = _mm512_xor_si512(b[0], b[1]);
    acc[0] = _mm512_xor_si512(acc[0], _mm512_clmulepi64_epi128::<0x00>(x[0], b[0]));
    acc[1] = _mm512_xor_si512(acc[1], _mm512_clmulepi64_epi128::<0x11>(x[0], b[0]));
    acc[2] = _mm512_xor_si512(acc[2], _mm512_clmulepi64_epi128::<0x00>(x[1], b[1]));
    acc[3] = _mm512_xor_si512(acc[3], _mm512_clmulepi64_epi128::<0x11>(x[1], b[1]));
    acc[4] = _mm512_xor_si512(acc[4], _mm512_clmulepi64_epi128::<0x00>(sa, sb));
    acc[5] = _mm512_xor_si512(acc[5], _mm512_clmulepi64_epi128::<0x11>(sa, sb));
    acc[6] = _mm512_xor_si512(acc[6], _mm512_clmulepi64_epi128::<0x00>(x[2], b[0]));
    acc[7] = _mm512_xor_si512(acc[7], _mm512_clmulepi64_epi128::<0x11>(x[2], b[0]));
    acc[8] = _mm512_xor_si512(acc[8], _mm512_clmulepi64_epi128::<0x00>(x[2], b[1]));
    acc[9] = _mm512_xor_si512(acc[9], _mm512_clmulepi64_epi128::<0x11>(x[2], b[1]));
}

#[inline(always)]
unsafe fn horizontal_word10(acc: [__m512i; 10]) -> F162 {
    let z = _mm512_setzero_si512();
    horizontal([
        acc[0],
        acc[1],
        acc[2],
        acc[3],
        z,
        z,
        acc[4],
        acc[5],
        _mm512_xor_si512(acc[6], acc[0]),
        _mm512_xor_si512(acc[7], acc[1]),
        _mm512_xor_si512(acc[8], acc[2]),
        _mm512_xor_si512(acc[9], acc[3]),
    ])
}

type F162Word = crate::fields::scalar::B128;

///
/// # Safety
unsafe fn dot_words(a: &Poly, from: usize, b: *const F162Word, n: usize) -> F162 {
    debug_assert!(a.n >= from + n && from % 8 == 0);
    let lo = _mm512_setr_epi64(0, 2, 4, 6, 8, 10, 12, 14);
    let hi = _mm512_setr_epi64(1, 3, 5, 7, 9, 11, 13, 15);
    let (mut acc, blocks) = ([_mm512_setzero_si512(); 10], n / 8);
    let last = blocks.saturating_sub(1);
    for t in 0..blocks {
        // The words' lines 1 KB ahead, requested explicitly: with eight runners streaming the
        // table the hardware prefetcher alone leaves the clmul work waiting (6.6 -> 5.9 ms for
        let ahead = b.wrapping_add(8 * (t + 4).min(last)) as *const i8;
        core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead);
        core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead.wrapping_add(64));
        let x = [
            _mm512_loadu_si512(a.w[0].as_ptr().add(from + 8 * t) as *const __m512i),
            _mm512_loadu_si512(a.w[1].as_ptr().add(from + 8 * t) as *const __m512i),
            _mm512_loadu_si512(a.w[2].as_ptr().add(from + 8 * t) as *const __m512i),
        ];
        let sa = _mm512_xor_si512(x[0], x[1]);
        mac_word10(&mut acc, x, sa, load_words2(b.add(8 * t), lo, hi));
    }
    let mut out = if blocks > 0 {
        horizontal_word10(acc)
    } else {
        F162::ZERO
    };
    for k in 8 * blocks..n {
        out += a.get(from + k) * F162::from_b128(*b.add(k));
    }
    out
}

/// [`dot_words`] on two columns of `n` `B128` words at once: the word-sliced `eq` table (`a`,
/// 384 KB at `n = 2^14`) is loaded from L2 once per pair of columns while both witness streams
/// are prefetched 1 KB ahead.
///
/// # Safety
unsafe fn dot_words2(a: &Poly, from: usize, b0: *const F162Word, b1: *const F162Word, n: usize) -> [F162; 2] {
    debug_assert!(a.n >= from + n && from % 8 == 0);
    let lo = _mm512_setr_epi64(0, 2, 4, 6, 8, 10, 12, 14);
    let hi = _mm512_setr_epi64(1, 3, 5, 7, 9, 11, 13, 15);
    let mut acc0 = [_mm512_setzero_si512(); 10];
    let mut acc1 = [_mm512_setzero_si512(); 10];
    let blocks = n / 8;
    let last = blocks.saturating_sub(1);
    for t in 0..blocks {
        let at = 8 * (t + 4).min(last);
        let ahead0 = b0.wrapping_add(at) as *const i8;
        core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead0);
        core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead0.wrapping_add(64));
        let ahead1 = b1.wrapping_add(at) as *const i8;
        core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead1);
        core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead1.wrapping_add(64));
        let x = [
            _mm512_loadu_si512(a.w[0].as_ptr().add(from + 8 * t) as *const __m512i),
            _mm512_loadu_si512(a.w[1].as_ptr().add(from + 8 * t) as *const __m512i),
            _mm512_loadu_si512(a.w[2].as_ptr().add(from + 8 * t) as *const __m512i),
        ];
        let sa = _mm512_xor_si512(x[0], x[1]);
        mac_word10(&mut acc0, x, sa, load_words2(b0.add(8 * t), lo, hi));
        mac_word10(&mut acc1, x, sa, load_words2(b1.add(8 * t), lo, hi));
    }
    let mut out = if blocks > 0 {
        [horizontal_word10(acc0), horizontal_word10(acc1)]
    } else {
        [F162::ZERO; 2]
    };
    for k in 8 * blocks..n {
        let ak = a.get(from + k);
        out[0] += ak * F162::from_b128(*b0.add(k));
        out[1] += ak * F162::from_b128(*b1.add(k));
    }
    out
}

/// Split the row coordinates in half. The entry at `(high << low_bits) + low`
/// is the product of two smaller equality weights. Pack the low factors once,
/// then let each worker write complete rows of the three output planes.
fn eq_poly(p0: &[F162], workers: usize) -> Poly {
    let low_bits = p0.len() / 2;
    if low_bits < 3 {
        return Poly::from_scalars(&eq_table(p0));
    }
    let n = 1usize << p0.len();
    let (low_coords, high_coords) = p0.split_at(low_bits);
    let low = eq_table(low_coords);
    let high = eq_table(high_coords);
    let indices = unsafe { idx() };
    let low_blocks: Vec<_> = low.chunks_exact(8).map(|group| unsafe {
        // F162 has three consecutive u64 limbs. A group contains 24 words.
        load_soa8(&indices, group.as_ptr().cast())
    }).collect();

    let mut w: [Vec<u64>; 3] = core::array::from_fn(|_| Vec::with_capacity(n));
    let addrs = w.each_mut().map(|v| v.as_mut_ptr() as usize);
    let runs = crate::par::ranges(high.len(), workers, 1);
    crate::par::pool().run(runs.len(), |r| unsafe {
        for ih in runs[r].clone() {
            let h = high[ih].0.map(|limb| _mm512_set1_epi64(limb as i64));
            let row = ih << low_bits;
            for (block, &l) in low_blocks.iter().enumerate() {
                let product = bf::mul_soa8(l, h);
                for (k, &addr) in addrs.iter().enumerate() {
                    let dst = (addr as *mut u64).add(row + 8 * block);
                    _mm512_storeu_si512(dst.cast::<__m512i>(), product[k]);
                }
            }
        }
    });
    // Every entry was written above.
    for v in &mut w {
        unsafe { v.set_len(n) };
    }
    Poly { w, n }
}

unsafe fn dot_words_factored_1col(
    eq_lo: &Poly,
    eq_hi: &[F162],
    b: *const F162Word,
    wdim: usize,
) -> F162 {
    let lo = _mm512_setr_epi64(0, 2, 4, 6, 8, 10, 12, 14);
    let hi = _mm512_setr_epi64(1, 3, 5, 7, 9, 11, 13, 15);
    let lo_len = eq_lo.n;
    let blocks = lo_len / 8;
    let last_word = wdim.saturating_sub(8);
    let mut out = F162::ZERO;
    for (ih, &eh) in eq_hi.iter().enumerate() {
        let base_off = ih * lo_len;
        let mut acc = [_mm512_setzero_si512(); 10];
        for t in 0..blocks {
            let off = base_off + 8 * t;
            let ahead = b.wrapping_add((off + 32).min(last_word)) as *const i8;
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead);
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead.wrapping_add(64));
            let x = [
                _mm512_loadu_si512(eq_lo.w[0].as_ptr().add(8 * t) as *const __m512i),
                _mm512_loadu_si512(eq_lo.w[1].as_ptr().add(8 * t) as *const __m512i),
                _mm512_loadu_si512(eq_lo.w[2].as_ptr().add(8 * t) as *const __m512i),
            ];
            let sa = _mm512_xor_si512(x[0], x[1]);
            mac_word10(&mut acc, x, sa, load_words2(b.add(off), lo, hi));
        }
        out += eh * horizontal_word10(acc);
    }
    out
}

unsafe fn dot_words_factored_2col(
    eq_lo: &Poly,
    eq_hi: &[F162],
    b0: *const F162Word,
    b1: *const F162Word,
    wdim: usize,
) -> [F162; 2] {
    let lo = _mm512_setr_epi64(0, 2, 4, 6, 8, 10, 12, 14);
    let hi = _mm512_setr_epi64(1, 3, 5, 7, 9, 11, 13, 15);
    let lo_len = eq_lo.n;
    let blocks = lo_len / 8;
    let last_word = wdim.saturating_sub(8);
    let mut out0 = F162::ZERO;
    let mut out1 = F162::ZERO;
    for (ih, &eh) in eq_hi.iter().enumerate() {
        let base_off = ih * lo_len;
        let mut acc0 = [_mm512_setzero_si512(); 10];
        let mut acc1 = [_mm512_setzero_si512(); 10];
        for t in 0..blocks {
            let off = base_off + 8 * t;
            let at = (off + 32).min(last_word);
            let ahead0 = b0.wrapping_add(at) as *const i8;
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead0);
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead0.wrapping_add(64));
            let ahead1 = b1.wrapping_add(at) as *const i8;
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead1);
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T0 }>(ahead1.wrapping_add(64));
            let x = [
                _mm512_loadu_si512(eq_lo.w[0].as_ptr().add(8 * t) as *const __m512i),
                _mm512_loadu_si512(eq_lo.w[1].as_ptr().add(8 * t) as *const __m512i),
                _mm512_loadu_si512(eq_lo.w[2].as_ptr().add(8 * t) as *const __m512i),
            ];
            let sa = _mm512_xor_si512(x[0], x[1]);
            mac_word10(&mut acc0, x, sa, load_words2(b0.add(off), lo, hi));
            mac_word10(&mut acc1, x, sa, load_words2(b1.add(off), lo, hi));
        }
        out0 += eh * horizontal_word10(acc0);
        out1 += eh * horizontal_word10(acc1);
    }
    [out0, out1]
}

/// Factored row evaluation: keeps `eq_lo` (`2^LO_BITS` elements = 12 KiB at `LO_BITS = 9`)
/// L1D-resident and avoids allocating or streaming the 384 KiB expanded `eq_poly` from L2.
fn row_evaluate_words_factored<const LO_BITS: usize>(
    words: &[F162Word],
    p0: &[F162],
    workers: usize,
) -> Vec<F162> {
    let wdim = 1usize << p0.len();
    let columns = words.len() / wdim;
    let mut out = vec![F162::ZERO; columns];
    if columns == 0 {
        return out;
    }
    let eq_lo = Poly::from_scalars(&eq_table(&p0[..LO_BITS]));
    let eq_hi = eq_table(&p0[LO_BITS..]);
    let chunk = 4usize;
    let chunks = columns.div_ceil(chunk);
    let out_addr = out.as_mut_ptr() as usize;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let put = |j: usize, v: F162| unsafe {
        (out_addr as *mut F162).add(j).write(v);
    };
    crate::par::pool().run(workers.clamp(1, chunks), |_| loop {
        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if k >= chunks {
            break;
        }
        let end = ((k + 1) * chunk).min(columns);
        let mut j = k * chunk;
        while j + 1 < end {
            let [v0, v1] = unsafe {
                dot_words_factored_2col(
                    &eq_lo,
                    &eq_hi,
                    words.as_ptr().add(j * wdim),
                    words.as_ptr().add((j + 1) * wdim),
                    wdim,
                )
            };
            put(j, v0);
            put(j + 1, v1);
            j += 2;
        }
        if j < end {
            put(j, unsafe { dot_words_factored_1col(&eq_lo, &eq_hi, words.as_ptr().add(j * wdim), wdim) });
        }
    });
    out
}

#[inline(always)]
unsafe fn horizontal_sb4(acc: [__m512i; 4]) -> F162 {
    let fold128 = |v: __m512i| -> (u64, u64) {
        let a: [u64; 8] = core::mem::transmute(v);
        (a[0] ^ a[2] ^ a[4] ^ a[6], a[1] ^ a[3] ^ a[5] ^ a[7])
    };
    let (l0, h0) = fold128(acc[0]);
    let (l1, h1) = fold128(acc[1]);
    let (l2, h2) = fold128(acc[2]);
    let (l3, h3) = fold128(acc[3]);
    let p0 = l0;
    let p1 = h0 ^ l1;
    let p2 = h1 ^ l2;
    let p3 = h2 ^ l3;
    let p4 = h3;
    let m17 = (1u64 << 17) - 1;
    let m34 = (1u64 << 34) - 1;
    let h00 = (p2 >> 34) | (p3 << 30);
    let h01 = (p3 >> 34) & m17;
    let h10 = (p3 >> 51) | (p4 << 13);
    let h11 = p4 >> 51;
    let r0 = p0 ^ h00 ^ h10;
    let r1 = p1 ^ h01 ^ h11 ^ (h00 << 17);
    let r2 = (p2 & m34) ^ (h01 << 17) ^ (h00 >> 47);
    F162([r0, r1, r2])
}

#[inline(always)]
unsafe fn mac_sb4(acc: &mut [__m512i; 4], x01: __m512i, x2: __m512i, v: __m512i) {
    acc[0] = _mm512_xor_si512(acc[0], _mm512_clmulepi64_epi128::<0x00>(x01, v));
    acc[1] = _mm512_ternarylogic_epi64::<0x96>(
        acc[1],
        _mm512_clmulepi64_epi128::<0x10>(x01, v),
        _mm512_clmulepi64_epi128::<0x01>(x01, v),
    );
    acc[2] = _mm512_ternarylogic_epi64::<0x96>(
        acc[2],
        _mm512_clmulepi64_epi128::<0x11>(x01, v),
        _mm512_clmulepi64_epi128::<0x00>(x2, v),
    );
    acc[3] = _mm512_xor_si512(acc[3], _mm512_clmulepi64_epi128::<0x10>(x2, v));
}

#[target_feature(enable = "avx512f,avx512bw,avx512vl,vpclmulqdq")]
unsafe fn dot_words_factored_4col_sb<const PF_WORDS: usize>(
    e01: &[__m512i],
    e2: &[__m512i],
    eq_hi: &[F162],
    b: [*const F162Word; 4],
    wdim: usize,
) -> [F162; 4] {
    let lo_len = e01.len() * 4;
    let groups = e01.len();
    let last_word = wdim.saturating_sub(4);
    let mut out = [F162::ZERO; 4];
    for (ih, &eh) in eq_hi.iter().enumerate() {
        let base_off = ih * lo_len;
        let z = _mm512_setzero_si512();
        let mut acc0 = [z; 4];
        let mut acc1 = [z; 4];
        let mut acc2 = [z; 4];
        let mut acc3 = [z; 4];
        for g in 0..groups {
            let off = base_off + 4 * g;
            if PF_WORDS > 0 {
                let at = (off + PF_WORDS).min(last_word);
                core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T1 }>(b[0].wrapping_add(at) as *const i8);
                core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T1 }>(b[1].wrapping_add(at) as *const i8);
                core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T1 }>(b[2].wrapping_add(at) as *const i8);
                core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T1 }>(b[3].wrapping_add(at) as *const i8);
            }
            let x01 = *e01.get_unchecked(g);
            let x2 = *e2.get_unchecked(g);
            mac_sb4(&mut acc0, x01, x2, _mm512_loadu_si512(b[0].add(off) as *const __m512i));
            mac_sb4(&mut acc1, x01, x2, _mm512_loadu_si512(b[1].add(off) as *const __m512i));
            mac_sb4(&mut acc2, x01, x2, _mm512_loadu_si512(b[2].add(off) as *const __m512i));
            mac_sb4(&mut acc3, x01, x2, _mm512_loadu_si512(b[3].add(off) as *const __m512i));
        }
        out[0] += eh * horizontal_sb4(acc0);
        out[1] += eh * horizontal_sb4(acc1);
        out[2] += eh * horizontal_sb4(acc2);
        out[3] += eh * horizontal_sb4(acc3);
    }
    out
}

#[target_feature(enable = "avx512f,avx512bw,avx512vl,vpclmulqdq")]
unsafe fn dot_words_factored_2col_pf96(
    eq_lo: &Poly,
    eq_hi: &[F162],
    b0: *const F162Word,
    b1: *const F162Word,
    wdim: usize,
) -> [F162; 2] {
    let lo = _mm512_setr_epi64(0, 2, 4, 6, 8, 10, 12, 14);
    let hi = _mm512_setr_epi64(1, 3, 5, 7, 9, 11, 13, 15);
    let lo_len = eq_lo.n;
    let blocks = lo_len / 8;
    let last_word = wdim.saturating_sub(8);
    let mut out0 = F162::ZERO;
    let mut out1 = F162::ZERO;
    for (ih, &eh) in eq_hi.iter().enumerate() {
        let base_off = ih * lo_len;
        let mut acc0 = [_mm512_setzero_si512(); 10];
        let mut acc1 = [_mm512_setzero_si512(); 10];
        for t in 0..blocks {
            let off = base_off + 8 * t;
            let at = (off + 96).min(last_word);
            let ahead0 = b0.wrapping_add(at) as *const i8;
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T1 }>(ahead0);
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T1 }>(ahead0.wrapping_add(64));
            let ahead1 = b1.wrapping_add(at) as *const i8;
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T1 }>(ahead1);
            core::arch::x86_64::_mm_prefetch::<{ core::arch::x86_64::_MM_HINT_T1 }>(ahead1.wrapping_add(64));
            let x = [
                _mm512_loadu_si512(eq_lo.w[0].as_ptr().add(8 * t) as *const __m512i),
                _mm512_loadu_si512(eq_lo.w[1].as_ptr().add(8 * t) as *const __m512i),
                _mm512_loadu_si512(eq_lo.w[2].as_ptr().add(8 * t) as *const __m512i),
            ];
            let sa = _mm512_xor_si512(x[0], x[1]);
            mac_word10(&mut acc0, x, sa, load_words2(b0.add(off), lo, hi));
            mac_word10(&mut acc1, x, sa, load_words2(b1.add(off), lo, hi));
        }
        out0 += eh * horizontal_word10(acc0);
        out1 += eh * horizontal_word10(acc1);
    }
    [out0, out1]
}

#[target_feature(enable = "avx512f")]
unsafe fn pack_eq_lo_sb4(eq_lo_raw: &[F162]) -> (Vec<__m512i>, Vec<__m512i>) {
    let mut e01 = Vec::with_capacity(eq_lo_raw.len() / 4);
    let mut e2 = Vec::with_capacity(eq_lo_raw.len() / 4);
    for grp in eq_lo_raw.chunks_exact(4) {
        e01.push(_mm512_setr_epi64(
            grp[0].0[0] as i64, grp[0].0[1] as i64,
            grp[1].0[0] as i64, grp[1].0[1] as i64,
            grp[2].0[0] as i64, grp[2].0[1] as i64,
            grp[3].0[0] as i64, grp[3].0[1] as i64,
        ));
        e2.push(_mm512_setr_epi64(
            grp[0].0[2] as i64, 0,
            grp[1].0[2] as i64, 0,
            grp[2].0[2] as i64, 0,
            grp[3].0[2] as i64, 0,
        ));
    }
    (e01, e2)
}

/// Wave 6 diagnostic entry point for row evaluation (`0` = base 2-col, `1` = 2-col pf96 T1,
/// `2` = 4-col schoolbook pf96 T1, `3` = 4-col schoolbook nopf).
pub fn diag_row_evaluate_words<const VARIANT: u8>(
    words: &[F162Word],
    p0: &[F162],
    workers: usize,
) -> Vec<F162> {
    if VARIANT == 0 || p0.len() <= 9 {
        return row_evaluate_words(words, p0, workers);
    }
    const LO_BITS: usize = 9;
    let wdim = 1usize << p0.len();
    let columns = words.len() / wdim;
    let mut out = vec![F162::ZERO; columns];
    if columns == 0 {
        return out;
    }
    let eq_lo_raw = eq_table(&p0[..LO_BITS]);
    let eq_hi = eq_table(&p0[LO_BITS..]);
    let chunk = 4usize;
    let chunks = columns.div_ceil(chunk);
    let out_addr = out.as_mut_ptr() as usize;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let put = |j: usize, v: F162| unsafe {
        (out_addr as *mut F162).add(j).write(v);
    };
    if VARIANT == 1 {
        let eq_lo = Poly::from_scalars(&eq_lo_raw);
        crate::par::pool().run(workers.clamp(1, chunks), |_| loop {
            let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if k >= chunks { break; }
            let end = ((k + 1) * chunk).min(columns);
            let mut j = k * chunk;
            while j + 1 < end {
                let [v0, v1] = unsafe {
                    dot_words_factored_2col_pf96(&eq_lo, &eq_hi, words.as_ptr().add(j * wdim), words.as_ptr().add((j + 1) * wdim), wdim)
                };
                put(j, v0);
                put(j + 1, v1);
                j += 2;
            }
            if j < end {
                put(j, unsafe { dot_words_factored_1col(&eq_lo, &eq_hi, words.as_ptr().add(j * wdim), wdim) });
            }
        });
        return out;
    }
    let (e01, e2) = unsafe { pack_eq_lo_sb4(&eq_lo_raw) };
    let eq_lo = Poly::from_scalars(&eq_lo_raw);
    crate::par::pool().run(workers.clamp(1, chunks), |_| loop {
        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if k >= chunks { break; }
        let end = ((k + 1) * chunk).min(columns);
        let mut j = k * chunk;
        if j + 4 <= end {
            let ptrs = unsafe {
                [
                    words.as_ptr().add(j * wdim),
                    words.as_ptr().add((j + 1) * wdim),
                    words.as_ptr().add((j + 2) * wdim),
                    words.as_ptr().add((j + 3) * wdim),
                ]
            };
            let v = unsafe {
                if VARIANT == 2 {
                    dot_words_factored_4col_sb::<96>(&e01, &e2, &eq_hi, ptrs, wdim)
                } else {
                    dot_words_factored_4col_sb::<0>(&e01, &e2, &eq_hi, ptrs, wdim)
                }
            };
            for c in 0..4 {
                put(j + c, v[c]);
            }
            j += 4;
        }
        while j < end {
            put(j, unsafe { dot_words_factored_1col(&eq_lo, &eq_hi, words.as_ptr().add(j * wdim), wdim) });
            j += 1;
        }
    });
    out
}

pub fn row_evaluate_words(words: &[F162Word], p0: &[F162], workers: usize) -> Vec<F162> {
    let wdim = 1usize << p0.len();
    assert_eq!(
        words.len() % wdim,
        0,
        "the words are not a whole number of columns of {wdim}"
    );
    if p0.len() > 9 {
        return row_evaluate_words_factored::<9>(words, p0, workers);
    }
    let columns = words.len() / wdim;
    let eq = eq_poly(p0, workers);
    let mut out = vec![F162::ZERO; columns];
    if columns == 0 {
        return out;
    }
    // Columns handed out in even-sized chunks from a shared counter: a runner that starts late
    // or shares its core with another process takes fewer of them instead of holding the phase
    // up, and each pair of columns in a chunk shares one pass over `eq` via `dot_words2`.
    let chunk = 4usize;
    let chunks = columns.div_ceil(chunk);
    let out_addr = out.as_mut_ptr() as usize;
    let next = std::sync::atomic::AtomicUsize::new(0);
    let put = |j: usize, v: F162| unsafe {
        (out_addr as *mut F162).add(j).write(v);
    };
    crate::par::pool().run(workers.clamp(1, chunks), |_| loop {
        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if k >= chunks {
            break;
        }
        let end = ((k + 1) * chunk).min(columns);
        let mut j = k * chunk;
        while j + 1 < end {
            let [v0, v1] = unsafe {
                dot_words2(
                    &eq,
                    0,
                    words.as_ptr().add(j * wdim),
                    words.as_ptr().add((j + 1) * wdim),
                    wdim,
                )
            };
            put(j, v0);
            put(j + 1, v1);
            j += 2;
        }
        if j < end {
            put(j, unsafe { dot_words(&eq, 0, words.as_ptr().add(j * wdim), wdim) });
        }
    });
    out
}

const TAIL_PARTS: usize = 4;

#[cfg(test)]
mod word_tests {
    use super::*;

    #[test]
    fn equality_table_preserves_boolean_index_across_split() {
        for log in [5usize, 6, 7, 9, 13, 14] {
            let size = 1usize << log;
            let half_row = 1usize << (log / 2);
            for index in [0, 1, 7, half_row - 1, half_row, half_row + 1, size - 1] {
                let coords: Vec<_> = (0..log).map(|k| {
                    if index & (1 << k) == 0 { F162::ZERO } else { F162::ONE }
                }).collect();
                let poly = eq_poly(&coords, 3);
                for i in 0..size {
                    let expected = if i == index { F162::ONE } else { F162::ZERO };
                    assert_eq!(poly.get(i), expected, "log {log}, index {index}, entry {i}");
                }
            }
        }
    }

    #[test]
    fn word_rows_match_scalar_products() {
        let mut state = 0x123456789abcdefu64;
        let mut next = || {
            state ^= state << 13; state ^= state >> 7; state ^= state << 17; state
        };
        for log in [0usize, 1, 3, 6, 7, 10, 14] {
            let p: Vec<_> = (0..log).map(|_| F162([next(), next(), next() & ((1 << 34) - 1)])).collect();
            let words: Vec<_> = (0..(5 << log)).map(|_| crate::fields::scalar::B128((next() as u128) | ((next() as u128) << 64))).collect();
            let eq = eq_table(&p);
            let expected: Vec<_> = words.chunks_exact(1 << log).map(|column|
                eq.iter().zip(column).fold(F162::ZERO, |a, (&e, &w)| a + e * F162::from_b128(w))).collect();
            for workers in [1usize, 3, 8] {
                assert_eq!(row_evaluate_words(&words, &p, workers), expected, "log {log}, workers {workers}");
                let poly = eq_poly(&p, workers);
                assert_eq!((0..eq.len()).map(|i| poly.get(i)).collect::<Vec<_>>(), eq, "log {log}");
            }
        }
    }
}
