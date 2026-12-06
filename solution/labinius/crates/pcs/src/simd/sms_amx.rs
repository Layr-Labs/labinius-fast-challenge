//! AMX-INT8 replacement for the wide16 sink's multiply-accumulates (Sapphire Rapids TMUL).
//!
//! One slot `j` of one 16-batch step is a 16 x 6 x 32 product: the witness rows of the step
//! (16 batches x 16 columns x 2 elements, i16) against the six streams' keys (16 batches x 2
//! elements). Read as bytes, the 16 witness rows are already an AMX `B` tile in VNNI layout
//! (row = batch, 4 bytes per column = `e0 lo, e0 hi, e1 lo, e1 hi`), so the step is one `TDPBSUD`:
//!
//! * `B' = w ^ 0x8000` (= `w + 32768`, unsigned bytes `vl`, `vh`).
//! * `A` (12 rows of 64 bytes, public, precomputed): row `s` holds the signed low limbs and row
//!   `6 + s` the high limbs of `V0 = K` at the low-byte positions and of `V1 = 256 K mod P` at the
//!   high-byte positions (both centered, `V = l0 + 256 l1`, `l0 in [-128, 127]`, `|l1| <= 19`).
//! * `C[s] + 256 C[6 + s] = sum K vl + (256 K mod P) vh == sum K (w + 32768)  (mod P)`.
//!
//! The `32768 sum K` offset is public: it is added once per chunk through the chunk's first-step
//! bias ([`bias_image`]). So each stream's accumulator moves by a value congruent to the exact
//! `vpdpwssd` sum modulo `P`; the folds, first-step biases and drains are the same as the
//! `vpdpwssd` sink's, so every residue the commitment reads is the same modulo `P`, and the
//! commitment (canonical modulo `MODULUS`) is identical.
//!
//! Bounds (i32, per step): `|C[s] + 256 C[6+s]| <= 64*128*255 + 256*64*19*255 = 81,469,440`.
//! After a fold `|acc| <= acc_after_reduce_c(P) = 82,313,216`, at most five steps run between
//! folds (`FOLD_PAIRS / 16`), a first-step bias adds `< P`: `|acc| < 4.9e8 < 2^31` before every
//! fold; the fold (`vpxord`, `vpmaddwd`) and the drain's packing see the same input contract.
use super::*;

/// Rows of the public `A` tile per slot and step, and its bytes.
pub const A_ROWS: usize = 2 * STREAMS;
pub const A_SLOT: usize = A_ROWS * 64;
const _: () = assert!(STREAMS == 6 && LOCK == 8 && A_ROWS <= 16);

const fn cen(x: i64) -> i64 {
    let p = P as i64;
    let r = x.rem_euclid(p);
    if r > p / 2 { r - p } else { r }
}

/// The key dword (two i16 halves: elements `2b`, `2b + 1`) of pair batch `b`, slot `j`, stream `s`.
#[inline(always)]
fn key_word(pairs: &[u32], b: usize, j: usize, s: usize) -> u32 {
    pairs[((b / LOCK) * N + j) * STREAMS * LOCK + LOCK * s + b % LOCK]
}

/// The `A` tiles of every 16-batch step: `[step][slot][row][64]` (`elements / 32 * N * 768` bytes).
pub fn image(pairs: &[u32], elements: usize) -> Vec<u8> {
    let np = elements / 2;
    assert!(np % 16 == 0 && pairs.len() == (np / LOCK) * LOCK_WORDS);
    let steps = np / 16;
    let mut out = vec![0u8; steps * N * A_SLOT];
    for t in 0..steps {
        for j in 0..N {
            let tile = &mut out[(t * N + j) * A_SLOT..(t * N + j + 1) * A_SLOT];
            for hh in 0..16 {
                for s in 0..STREAMS {
                    let dw = key_word(pairs, 16 * t + hh, j, s);
                    for e in 0..2 {
                        let k = (dw >> (16 * e)) as u16 as i16 as i64;
                        let v = [cen(k), cen(256 * k)];
                        for bb in 0..2 {
                            let l0 = (v[bb] & 255) as u8 as i8 as i64;
                            let l1 = (v[bb] - l0) / 256;
                            assert!((v[bb] - l0) % 256 == 0 && (-19..=19).contains(&l1));
                            tile[s * 64 + 4 * hh + 2 * e + bb] = l0 as i8 as u8;
                            tile[(STREAMS + s) * 64 + 4 * hh + 2 * e + bb] = l1 as i8 as u8;
                        }
                    }
                }
            }
        }
    }
    out
}

/// First-step biases of every chunk: `[chunk][slot][stream]`. Stream 0 (added to its running
/// accumulator) carries `-32768 sum K` over the chunk; digit `d` (which the first step overwrites)
/// carries `mur[d] - 32768 sum K`. Centered residues modulo `P`.
pub fn bias_image(pairs: &[u32], mur: &[i32], elements: usize) -> Vec<i32> {
    let np = elements / 2;
    let chunks = chunk_count(elements);
    assert!(mur.len() == mur_len(elements));
    let mut out = vec![0i32; chunks * N * STREAMS];
    for c in 0..chunks {
        let r = chunk_range(np, c);
        for j in 0..N {
            for s in 0..STREAMS {
                let mut sum = 0i64;
                for b in r.clone() {
                    let dw = key_word(pairs, b, j, s);
                    sum += (dw as u16 as i16 as i64) + ((dw >> 16) as u16 as i16 as i64);
                }
                let base = if s == 0 { 0 } else { mur[(c * N + j) * DIGITS + s - 1] as i64 };
                out[(c * N + j) * STREAMS + s] = cen(base - 32768 * sum) as i32;
            }
        }
    }
    out
}

/// The public AMX data of the commitment.
#[derive(Clone, Copy)]
pub struct AmxKeys<'a> {
    /// [`image`].
    pub a: &'a [u8],
    /// [`bias_image`].
    pub bias: &'a [i32],
}

impl<'a> AmxKeys<'a> {
    pub fn check(&self, elements: usize) -> bool {
        self.a.len() == elements / 32 * N * A_SLOT && self.bias.len() == chunk_count(elements) * N * STREAMS
    }
}

// =============================================================================================
// run-time detection
// =============================================================================================

/// Whether the AMX sink runs: `LABINIUS_AMX=0` disables it; otherwise CPUID must report
/// AMX-TILE and AMX-INT8 with a palette of at least 6 tiles of 16 rows x 64 bytes, XCR0 must
/// enable XTILECFG and XTILEDATA, the kernel must grant the process XTILEDATA
/// (`arch_prctl(ARCH_REQ_XCOMP_PERM, 18)`), and a one-tile self-test must match its scalar
/// reference. Anything else leaves the `vpdpwssd` sink. Evaluated once per process.
pub fn enabled() -> bool {
    static E: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *E.get_or_init(|| {
        if std::env::var_os("LABINIUS_AMX").map_or(false, |v| v == "0") {
            return false;
        }
        #[cfg(all(target_arch = "x86_64", target_os = "linux"))]
        unsafe {
            detect() && self_test()
        }
        #[cfg(not(all(target_arch = "x86_64", target_os = "linux")))]
        false
    })
}

#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
unsafe fn detect() -> bool {
    let l0 = __cpuid_count(0, 0);
    if l0.eax < 0x1d {
        return false;
    }
    let l1 = __cpuid_count(1, 0);
    let l7 = __cpuid_count(7, 0);
    // OSXSAVE; AMX-TILE (edx 24), AMX-INT8 (edx 25).
    if l1.ecx & (1 << 27) == 0 || l7.edx & (1 << 24) == 0 || l7.edx & (1 << 25) == 0 {
        return false;
    }
    let (lo, _hi): (u32, u32);
    core::arch::asm!("xgetbv", in("ecx") 0u32, out("eax") lo, out("edx") _hi, options(nomem, nostack, preserves_flags));
    if lo & (3 << 17) != 3 << 17 {
        return false;
    }
    // Palette 1: ebx = bytes per row | max names << 16, ecx = max rows.
    let t = __cpuid_count(0x1d, 1);
    if (t.ebx & 0xffff) < 64 || (t.ebx >> 16) < 6 || (t.ecx & 0xffff) < 16 {
        return false;
    }
    // arch_prctl(ARCH_REQ_XCOMP_PERM = 0x1023, XFEATURE_XTILEDATA = 18): process-wide.
    let ret: isize;
    core::arch::asm!("syscall", inlateout("rax") 158isize => ret, in("rdi") 0x1023usize, in("rsi") 18usize,
        lateout("rcx") _, lateout("r11") _, options(nostack));
    ret == 0
}

/// Tile configuration (palette 1): tmm0/tmm3 = C (12 x 64 B), tmm1/tmm4 = B (16 x 64 B),
/// tmm2/tmm5 = A (12 x 64 B).
#[repr(C, align(64))]
struct TileCfg([u8; 64]);
static TILECFG: TileCfg = TileCfg({
    let mut c = [0u8; 64];
    c[0] = 1;
    let rows = [A_ROWS as u8, 16, A_ROWS as u8, A_ROWS as u8, 16, A_ROWS as u8];
    let mut t = 0;
    while t < 6 {
        // colsb[t] (u16 LE) at 16 + 2t, rows[t] at 48 + t.
        c[16 + 2 * t] = 64;
        c[48 + t] = rows[t];
        t += 1;
    }
    c
});

thread_local! {
    static CONFIGURED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Load the tile configuration on this thread once (it persists across context switches; no tile
/// data is live between sink calls).
#[inline(always)]
unsafe fn ensure_config() {
    if !CONFIGURED.with(|c| c.get()) {
        core::arch::asm!("ldtilecfg [{}]", in(reg) TILECFG.0.as_ptr(), options(nostack, preserves_flags));
        CONFIGURED.with(|c| c.set(true));
    }
}

#[repr(C, align(64))]
struct Buf<const B: usize>([u8; B]);

/// One slot through the TMUL: `C = A x B` (`TDPBSUD`, zeroed C).
#[inline(always)]
unsafe fn tile_slot0(a: *const u8, b: *const u8, c: *mut u8) {
    core::arch::asm!(
        "tileloadd tmm1, [{b} + {st}]",
        "tileloadd tmm2, [{a} + {st}]",
        "tilezero tmm0",
        "tdpbsud tmm0, tmm2, tmm1",
        "tilestored [{c} + {st}], tmm0",
        a = in(reg) a, b = in(reg) b, c = in(reg) c, st = in(reg) 64usize,
        options(nostack, preserves_flags)
    );
}
#[inline(always)]
unsafe fn tile_slot1(a: *const u8, b: *const u8, c: *mut u8) {
    core::arch::asm!(
        "tileloadd tmm4, [{b} + {st}]",
        "tileloadd tmm5, [{a} + {st}]",
        "tilezero tmm3",
        "tdpbsud tmm3, tmm5, tmm4",
        "tilestored [{c} + {st}], tmm3",
        a = in(reg) a, b = in(reg) b, c = in(reg) c, st = in(reg) 64usize,
        options(nostack, preserves_flags)
    );
}

#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
#[target_feature(enable = "avx512f,avx512bw")]
unsafe fn self_test() -> bool {
    // Pseudo-random witness and key words, checked modulo P against the exact products.
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut next = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x
    };
    let mut w = [[0i16; 32]; 16];
    for row in w.iter_mut() {
        for v in row.iter_mut() {
            *v = ((next() % 62593) as i64 - 31296) as i16;
        }
    }
    let mut pairs = vec![0u32; 2 * LOCK_WORDS];
    for p in pairs.iter_mut() {
        let a = cen(next() as i64) as i16 as u16 as u32;
        let b = cen(next() as i64) as i16 as u16 as u32;
        *p = a | (b << 16);
    }
    let img = image(&pairs, 32);
    let mut bt = Buf::<1024>([0; 1024]);
    for (hh, row) in w.iter().enumerate() {
        for (l, v) in row.iter().enumerate() {
            let u = (*v as u16) ^ 0x8000;
            bt.0[64 * hh + 2 * l] = u as u8;
            bt.0[64 * hh + 2 * l + 1] = (u >> 8) as u8;
        }
    }
    let mut ct = Buf::<{ A_SLOT }>([0; A_SLOT]);
    ensure_config();
    let j = 5;
    tile_slot0(img.as_ptr().add(j * A_SLOT), bt.0.as_ptr(), ct.0.as_mut_ptr());
    let c = ct.0.as_ptr() as *const i32;
    for s in 0..STREAMS {
        let mut ksum = 0i64;
        for hh in 0..16 {
            let dw = key_word(&pairs, hh, j, s);
            ksum += (dw as u16 as i16 as i64) + ((dw >> 16) as u16 as i16 as i64);
        }
        for col in 0..16 {
            let mut exact = 0i64;
            for hh in 0..16 {
                let dw = key_word(&pairs, hh, j, s);
                exact += (dw as u16 as i16 as i64) * w[hh][2 * col] as i64 + ((dw >> 16) as u16 as i16 as i64) * w[hh][2 * col + 1] as i64;
            }
            let got = *c.add(16 * s + col) as i64 + 256 * *c.add(16 * (STREAMS + s) + col) as i64 - 32768 * ksum;
            if (got - exact).rem_euclid(P as i64) != 0 {
                return false;
            }
        }
    }
    true
}

// =============================================================================================
// the sink
// =============================================================================================

/// Stage the 16 witness rows of slot `i` (`row hh` at `wb + 864 hh + 32 i`, i16 units) as `w ^ 0x8000`.
#[inline(always)]
unsafe fn stage(dst: *mut u8, wb: *const i16, i: usize, flip: __m512i) {
    let src = wb.add(32 * i);
    for hh in 0..16 {
        let v = _mm512_load_si512(src.add(27 * 32 * hh) as *const __m512i);
        _mm512_store_si512((dst as *mut __m512i).add(hh), _mm512_xor_si512(v, flip));
    }
}

/// The six streams' per-step sums of one slot from its C tile.
#[inline(always)]
unsafe fn sums(c: *const u8) -> [__m512i; STREAMS] {
    let c = c as *const __m512i;
    core::array::from_fn(|s| _mm512_add_epi32(_mm512_load_si512(c.add(s)), _mm512_slli_epi32::<8>(_mm512_load_si512(c.add(STREAMS + s)))))
}

/// `wide_sink_blk27` / `wide_sink_blk27_drain` with the MACs on the TMUL: rows `0..27` of tail
/// block `blk`. `ap`: this step's `A` tiles (`image` at the step); `aux`: the chunk's
/// [`bias_image`] rows (`FIRST`) or the pending rows (`DRAIN`).
#[inline(always)]
unsafe fn rows<const RED: bool, const FIRST: bool, const DRAIN: bool, const BANK: usize>(ap: *const u8, accp: *mut i32, aux: *const i32, blk: usize, w0: *const i16) {
    ensure_config();
    let flip = _mm512_set1_epi16(0x8000u16 as i16);
    let fold_m = _mm512_load_si512(FOLD.0.as_ptr() as *const __m512i);
    let fold_x = _mm512_load_si512(FOLD.0.as_ptr().add(16) as *const __m512i);
    let recip = _mm512_set1_epi16(FOLDED_RECIP);
    let q16 = _mm512_set1_epi16(P as i16);
    let shift = _mm512_set1_epi32(16 * BANK as i32);
    let bank_mask: u32 = if BANK == 0 { 0x5555_5555 } else { 0xAAAA_AAAA };
    let j0 = 27 * blk;
    // Batch hh of the step is tail block hh: the wide16 asm reads it at `{wl} - 6912 + 1728 hh`, `wl = w0 + 4 blocks`.
    let wb = w0;
    let a0 = ap.add(j0 * A_SLOT);
    // Two slots per pair (tiles 0..2 and 3..5), double-buffered: the pair after this one is
    // staged while this one's tiles run, and a pair's sums are read one pair later.
    // Uninitialized: every byte is written (staged / tile-stored) before it is read.
    let mut bbuf = core::mem::MaybeUninit::<Buf<4096>>::uninit();
    let mut cbuf = core::mem::MaybeUninit::<Buf<{ 4 * A_SLOT }>>::uninit();
    let bb = bbuf.as_mut_ptr() as *mut u8;
    let cb = cbuf.as_mut_ptr() as *mut u8;
    const PAIRS: usize = 14;
    let combine = |i: usize, c: *const u8| {
        let j = j0 + i;
        let a = (accp as *mut __m512i).add(j * STREAMS);
        let d = sums(c);
        if !DRAIN {
            for s in 0..STREAMS {
                let mut x = if FIRST && s > 0 { _mm512_set1_epi32(*aux.add(j * STREAMS + s)) } else { _mm512_load_si512(a.add(s)) };
                if FIRST && s == 0 {
                    x = _mm512_add_epi32(x, _mm512_set1_epi32(*aux.add(j * STREAMS)));
                }
                x = _mm512_add_epi32(x, d[s]);
                if RED {
                    x = _mm512_madd_epi16(_mm512_xor_si512(x, fold_x), fold_m);
                }
                _mm512_store_si512(a.add(s), x);
            }
        } else {
            let x: [__m512i; STREAMS] = core::array::from_fn(|s| _mm512_madd_epi16(_mm512_xor_si512(_mm512_add_epi32(_mm512_load_si512(a.add(s)), d[s]), fold_x), fold_m));
            _mm512_store_si512(a, x[0]);
            let pend = aux as *mut Batch32;
            let row = |k: usize| ((*pend.add(k)).v.as_mut_ptr() as *mut __m512i).add(j);
            // Digits (0, 1) and (2, 3): streams (1, 2) and (3, 4), word-interleaved, as the drain asm.
            for (k, s) in [(0usize, 1usize), (1, 3)] {
                let (x1, x2) = (x[s], x[s + 1]);
                let v = _mm512_mask_mov_epi16(x1, 0xAAAA_AAAA, _mm512_slli_epi32::<16>(x2));
                let q = _mm512_mask_mov_epi16(_mm512_srai_epi32::<12>(x1), 0xAAAA_AAAA, _mm512_slli_epi32::<4>(x2));
                let qh = _mm512_mulhrs_epi16(q, recip);
                _mm512_store_si512(row(k), _mm512_sub_epi16(v, _mm512_mullo_epi16(qh, q16)));
            }
            let qh = _mm512_mulhrs_epi16(_mm512_srai_epi32::<12>(x[5]), recip);
            let u = _mm512_sllv_epi32(_mm512_sub_epi16(x[5], _mm512_mullo_epi16(qh, q16)), shift);
            _mm512_mask_storeu_epi16(row(2) as *mut i16, bank_mask, u);
        }
    };
    let stage_pair = |p: usize| {
        let dst = bb.add((p & 1) * 2048);
        stage(dst, wb, 2 * p, flip);
        if 2 * p + 1 < 27 {
            stage(dst.add(1024), wb, 2 * p + 1, flip);
        }
    };
    stage_pair(0);
    for p in 0..=PAIRS {
        if p < PAIRS {
            let b = bb.add((p & 1) * 2048);
            let c = cb.add((p & 1) * 2 * A_SLOT);
            tile_slot0(a0.add(2 * p * A_SLOT), b, c);
            if 2 * p + 1 < 27 {
                tile_slot1(a0.add((2 * p + 1) * A_SLOT), b.add(1024), c.add(A_SLOT));
            }
            // The next pair's A tiles.
            if p + 2 < PAIRS {
                let n = a0.add((2 * p + 4) * A_SLOT);
                for l in 0..2 * A_SLOT / 64 {
                    _mm_prefetch::<_MM_HINT_T0>(n.add(64 * l) as *const i8);
                }
            }
        }
        if p + 1 < PAIRS {
            stage_pair(p + 1);
        }
        if p >= 1 {
            let q = p - 1;
            let c = cb.add((q & 1) * 2 * A_SLOT);
            combine(2 * q, c);
            if 2 * q + 1 < 27 {
                combine(2 * q + 1, c.add(A_SLOT));
            }
        }
    }
}

/// [`super::wide_sink_blk27`] on the TMUL.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn sink_blk27<const RED: bool, const FIRST: bool>(kp: *const u32, accp: *mut i32, bias: *const i32, blk: usize, w0: *const i16) {
    rows::<RED, FIRST, false, 0>(kp as *const u8, accp, bias, blk, w0)
}

/// [`super::wide_sink_blk27_drain`] on the TMUL.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw")]
pub(super) unsafe fn sink_blk27_drain<const BANK: usize>(kp: *const u32, accp: *mut i32, pendp: *const i32, blk: usize, w0: *const i16) {
    rows::<true, false, true, BANK>(kp as *const u8, accp, pendp, blk, w0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn xs(s: &mut u64) -> u64 {
        *s ^= *s << 13;
        *s ^= *s >> 7;
        *s ^= *s << 17;
        *s
    }

    #[repr(C, align(64))]
    struct W([i16; 16 * 864]);
    #[repr(C, align(64))]
    struct Acc([i32; N * STREAMS * 16]);

    /// Every variant of the TMUL sink against the `vpdpwssd` wide16 asm over a whole step (24
    /// blocks): accumulators and drained residues congruent modulo P to the exact sums once the
    /// public `32768 sum K` offset is accounted for, drained words in (-P, P).
    #[test]
    fn amx_sink_congruent_to_wide16() {
        if !enabled() {
            eprintln!("AMX unavailable: skipped");
            return;
        }
        unsafe { congruent(0x1234_5678_9abc_def1) };
        unsafe { congruent(0x0bad_cafe_f00d_d00d) };
    }

    unsafe fn congruent(seed: u64) {
        let mut st = seed;
        let p = P as i64;
        let extreme = seed & 1 == 1;
        let mut pairs = vec![0u32; 2 * LOCK_WORDS];
        for x in pairs.iter_mut() {
            let k = |s: &mut u64| if extreme { if xs(s) & 1 == 0 { P as i64 / 2 } else { -(P as i64 / 2) } } else { cen(xs(s) as i64) };
            *x = (k(&mut st) as i16 as u16 as u32) | ((k(&mut st) as i16 as u16 as u32) << 16);
        }
        let img = image(&pairs, 32);
        let mut w = Box::new(W([0; 16 * 864]));
        for v in w.0.iter_mut() {
            // The exact vpdpwssd reference must not wrap i32 (production: per-slot source bounds and
            // the public-key certificate): 32 x 4860 x 9000 + 8.2e7 < 2^31. Full-range witnesses
            // (|w| <= 31296) are covered by `self_test` (mod P, no wrap on the AMX side).
            *v = if extreme { if xs(&mut st) & 1 == 0 { 9000 } else { -9000 } } else { ((xs(&mut st) % 18001) as i64 - 9000) as i16 };
        }
        let ksum = |j: usize, s: usize| -> i64 {
            (0..16).map(|b| { let dw = key_word(&pairs, b, j, s); (dw as u16 as i16 as i64) + ((dw >> 16) as u16 as i16 as i64) }).sum()
        };
        let mut acc0 = Box::new(Acc([0; N * STREAMS * 16]));
        for v in acc0.0.iter_mut() {
            *v = (xs(&mut st) % 164_000_000) as i32 - 82_000_000;
        }
        let mur: Vec<i32> = (0..N * DIGITS).map(|_| cen(xs(&mut st) as i64) as i32).collect();
        let abias: Vec<i32> = (0..N * STREAMS).map(|i| {
            let (j, s) = (i / STREAMS, i % STREAMS);
            let base = if s == 0 { 0 } else { mur[j * DIGITS + s - 1] as i64 };
            cen(base - 32768 * ksum(j, s)) as i32
        }).collect();
        let w0 = w.0.as_ptr();
        let check = |name: &str, r: &Acc, a: &Acc, first: bool| {
            for j in 0..N {
                for s in 0..STREAMS {
                    let off = if first { 0 } else { 32768 * ksum(j, s) };
                    for c in 0..16 {
                        let i = (j * STREAMS + s) * 16 + c;
                        assert_eq!((a.0[i] as i64 - r.0[i] as i64 - off).rem_euclid(p), 0, "{name} j={j} s={s} c={c}");
                    }
                }
            }
        };
        macro_rules! variant {
            ($red:expr, $first:expr) => {{
                let mut r = Box::new(Acc(acc0.0));
                let mut a = Box::new(Acc(acc0.0));
                for blk in 0..24 {
                    wide16_rows_for_test::<STREAMS, $red, $first>(pairs.as_ptr(), r.0.as_mut_ptr(), mur.as_ptr(), blk, w0, 0, 27);
                    sink_blk27::<$red, $first>(img.as_ptr() as *const u32, a.0.as_mut_ptr(), abias.as_ptr(), blk, w0);
                }
                check(concat!("red=", stringify!($red), " first=", stringify!($first)), &r, &a, $first);
            }};
        }
        variant!(false, false);
        variant!(true, false);
        variant!(false, true);
        variant!(true, true);
        for bank in 0..2 {
            let mut r = Box::new(Acc(acc0.0));
            let mut a = Box::new(Acc(acc0.0));
            // Drains read folded accumulators: start both from a fold of the random state.
            for x in r.0.iter_mut().chain(a.0.iter_mut()) {
                let lo = ((*x as u32 & 0xffff) ^ 0x8000) as u16 as i16 as i64;
                let hi = (*x >> 16) as i64;
                *x = (lo + hi * r16c(P) as i64) as i32;
            }
            let mut pr: Vec<Batch32> = (0..3).map(|_| Batch32::zero(crate::ring::element::Representation::Coefficients)).collect();
            let mut pa = pr.clone();
            for blk in 0..24 {
                if bank == 0 {
                    wide16_drain_for_test::<STREAMS, 0>(pairs.as_ptr(), r.0.as_mut_ptr(), pr.as_mut_ptr() as *const i32, blk, w0, 0, 27);
                    sink_blk27_drain::<0>(img.as_ptr() as *const u32, a.0.as_mut_ptr(), pa.as_mut_ptr() as *const i32, blk, w0);
                } else {
                    wide16_drain_for_test::<STREAMS, 1>(pairs.as_ptr(), r.0.as_mut_ptr(), pr.as_mut_ptr() as *const i32, blk, w0, 0, 27);
                    sink_blk27_drain::<1>(img.as_ptr() as *const u32, a.0.as_mut_ptr(), pa.as_mut_ptr() as *const i32, blk, w0);
                }
            }
            for j in 0..N {
                for c in 0..16 {
                    let i = (j * STREAMS) * 16 + c;
                    assert_eq!((a.0[i] as i64 - r.0[i] as i64 - 32768 * ksum(j, 0)).rem_euclid(p), 0, "drain stream 0 j={j} c={c}");
                    for (k, word, s) in [(0usize, 2 * c, 1usize), (0, 2 * c + 1, 2), (1, 2 * c, 3), (1, 2 * c + 1, 4), (2, 2 * c + bank, 5)] {
                        let (x, y) = (pa[k].v[j][word] as i64, pr[k].v[j][word] as i64);
                        assert!(x.abs() < p, "drain word out of range j={j} s={s} {x}");
                        assert_eq!((x - y - 32768 * ksum(j, s)).rem_euclid(p), 0, "drain bank={bank} j={j} s={s} c={c}");
                    }
                    // The other bank of pend[2] is kept.
                    assert_eq!(pa[2].v[j][2 * c + 1 - bank], pr[2].v[j][2 * c + 1 - bank]);
                }
            }
        }
    }
}
