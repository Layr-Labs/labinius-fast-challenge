// Packed-binary SMS index only: 32 ring lanes, each with512 Boolean coefficients.
// Rows0..27 encode x bits0..3, byte selector bit4 and y bits5..7; both
// byte selectors share one word. Rows27..81 contain six-bit pair indices.
// All81 rows are written before a producer reads them. The general F162 and
// full648-bit constructors retain their original representation and paths.
#[repr(C,align(64))]pub(crate)struct SmsBinaryIndex32{pub(crate)rows:[[u16;32];81]}
#[allow(dead_code)]
const fn sms_joint_dup(high:usize)->[u8;64]{let mut a=[0;64];let mut i=0;while i<64{a[i]=(high+i/2)as u8;i+=1;}a}
#[allow(dead_code)]
static SMS_JOINT_DUP0:A64<[u8;64]>=A64(sms_joint_dup(0));static SMS_JOINT_DUP1:A64<[u8;64]>=A64(sms_joint_dup(32));
const fn sms_joint_perm512(odd:usize)->[u8;64]{let mut p=[0;64];let mut half=0;while half<2{let mut g=0;while g<4{let mut j=0;while j<8{p[half*32+g*8+j]=(half*32+4*((7-j)^odd)+g)as u8;j+=1;}g+=1;}half+=1;}p}
static SMS_JOINT_PERM_EVEN:A64<[u8;64]>=A64(sms_joint_perm512(0));
static SMS_JOINT_PERM_ODD:A64<[u8;64]>=A64(sms_joint_perm512(1));
/// Direct `p`/`q` bit-row permutation for `vpermb {k_nod}{z}` + `vgf2p8affineqb(ident, ...)`:
/// places `half = 0` (`s_lo`) into even qwords `{0, 2, 4, 6}` and `half = 1` (`s_hi`) into odd
/// qwords `{1, 3, 5, 7}` so `PAIR_SECOND` interleaves `(prev, out)` with one `vpunpcklqdq` and
/// one `vpunpckhqdq` per pair (zero `raw_n`, zero `vinserti64x4`, zero `vpermt2q`).
const fn sms_joint_perm_pq(c_q0: usize, c_q1: usize) -> [u8; 64] {
    let mut p = [0u8; 64];
    let mut half = 0;
    while half < 2 {
        let mut g = 0;
        while g < 4 {
            let out_q = 2 * g + half;
            let mut j = 0;
            while j < 8 {
                let k = 7 - j;
                let which = k >> 1;
                let q_src = if which < 2 {
                    2 * half + which
                } else if which == 2 {
                    if half == 0 { c_q0 } else { c_q1 }
                } else {
                    0
                };
                p[out_q * 8 + j] = (8 * q_src + 4 * (k & 1) + g) as u8;
                j += 1;
            }
            g += 1;
        }
        half += 1;
    }
    p
}
static SMS_PQ_PERM_EVEN: A64<[u8; 64]> = A64(sms_joint_perm_pq(4, 6));
static SMS_PQ_PERM_ODD: A64<[u8; 64]> = A64(sms_joint_perm_pq(5, 7));
static SMS_PQ_PERM_C45: A64<[u8; 64]> = A64(sms_joint_perm_pq(4, 5));

/// Bit-row permutation folding the `r0` GFNI matrix (`0x0104_1040_8002_0820`) directly into the
/// pre-affine `vpermb`: output bit order `(y2, y1, y0, 0, x3, x2, x1, x0)` reads planes
/// `[5, 3, 1, 7, 6, 4, 2, 0]` (`7` is the zero half of `d`). Places `r_lo` into even qwords
/// `{0, 2, 4, 6}` and `r_hi` into odd qwords `{1, 3, 5, 7}` so one `vporq(lo, 0x10)` +
/// `vpunpck{l,h}bw` emits both 64B `r0` rows (or `vpunpcklbw` alone when `r_hi >= 27`).
const fn sms_joint_perm_r0(odd: usize) -> [u8; 64] {
    const R0_BITS: [usize; 8] = [5, 3, 1, 7, 6, 4, 2, 0];
    let mut p = [0u8; 64];
    let mut half = 0;
    while half < 2 {
        let mut g = 0;
        while g < 4 {
            let out_q = 2 * g + half;
            let mut j = 0;
            while j < 8 {
                let k = R0_BITS[j] ^ odd;
                let which = k >> 1;
                let q_src = if which < 2 {
                    2 * half + which
                } else {
                    4 + 2 * half + (which - 2)
                };
                p[out_q * 8 + j] = (8 * q_src + 4 * (k & 1) + g) as u8;
                j += 1;
            }
            g += 1;
        }
        half += 1;
    }
    p
}
static SMS_JOINT_PERM_R0_PAIR_EVEN: A64<[u8; 64]> = A64(sms_joint_perm_r0(0));
static SMS_JOINT_PERM_R0_PAIR_ODD: A64<[u8; 64]> = A64(sms_joint_perm_r0(1));
#[repr(C, align(64))]
struct SmsWork {
    u: [u64; 128],
    v: [u64; 128],
}

#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsBinaryIndex32,
) {
    slice_b128_cols16_sms_body::<false>(cols, out);
}

/// [`slice_b128_cols16_sms_into`] with the r3pair row pairing applied at emission: for each
/// pair of rows `27 + i` and `54 + i` (`i < 27`) the row emitted first is stored as usual, and the
/// emitter of the second loads it back once and stores both paired rows (the same expressions
/// as the former separate pass in `slice_b128_cols16_r3pair_into`). Rows 0..27 are unchanged.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_rows_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsBinaryIndex32,
) {
    slice_b128_cols16_sms_body::<true>(cols, out);
}

/// [`BYTE_TR`] with 128-bit lanes 1 and 2 swapped so `vshufi64x2` (`0x44` / `0xee`) replaces
/// `LANE_IU`/`LANE_IV` `vpermt2q` before the qword-local `vgf2p8affineqb` + `vpermb`.
static BYTE_TR_SHUF: A64<[u8; 64]> = A64({
    let src = byte_tr();
    let mut out = [0u8; 64];
    let mut i = 0;
    while i < 64 {
        let v = src[i];
        let lane = (v >> 4) & 3;
        let mapped = match lane {
            1 => 2,
            2 => 1,
            _ => lane,
        };
        out[i] = (mapped << 4) | (v & 15);
        i += 1;
    }
    out
});

/// Standalone compact variant emitting paired rows `27..81` directly into `out.r12`
/// (`out.r12[s][0] = p[s]`, `out.r12[s][1] = q[s]`). Used by standalone unit tests.
#[allow(dead_code)]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_compact_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
) {
    slice_b128_cols16_sms_body_compact::<0, false>(cols, core::ptr::null_mut(), out, 0);
}

/// First-of-pair compact emitter: writes `out.r12` as 27 aligned 64-byte ZMM pairs in
/// even/odd qword layout so the paired second call interleaves `(prev.r12, out.r12)` in-place
/// via `vpunpck{l,h}qdq` with zero `raw_n`, zero `vinserti64x4`, and zero `vpermt2q`.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_compact_pair_first_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
) {
    slice_b128_cols16_sms_body_compact::<1, false>(cols, core::ptr::null_mut(), out, 0);
}

/// Paced-prefetch variant of [`slice_b128_cols16_sms_r3pair_compact_pair_first_into`].
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_compact_pair_first_pf_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
    pf_b128: usize,
) {
    slice_b128_cols16_sms_body_compact::<1, true>(cols, core::ptr::null_mut(), out, pf_b128);
}

/// Fused second-of-pair compact emitter: reads the 27 packed ZMM pairs from `prev.r12` and
/// interleaves `(prev.r12, out.r12)` in-place using `vpunpck{l,h}qdq` directly on the 512-bit
/// `p`/`q` vectors.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_compact_pair_second_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    prev: &mut SmsR3PairIndex32,
    out: &mut SmsR3PairIndex32,
) {
    slice_b128_cols16_sms_body_compact::<2, false>(cols, prev as *mut SmsR3PairIndex32, out, 0);
}

/// Paced-prefetch variant of [`slice_b128_cols16_sms_r3pair_compact_pair_second_into`].
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_compact_pair_second_pf_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    prev: &mut SmsR3PairIndex32,
    out: &mut SmsR3PairIndex32,
    pf_b128: usize,
) {
    slice_b128_cols16_sms_body_compact::<2, true>(cols, prev as *mut SmsR3PairIndex32, out, pf_b128);
}

#[inline(always)]
unsafe fn slice_b128_cols16_sms_body<const R3: bool>(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsBinaryIndex32,
) {
    let mut work: MaybeUninit<SmsWork> = MaybeUninit::uninit();
    let wk = work.as_mut_ptr();
    let u = core::ptr::addr_of_mut!((*wk).u).cast::<u64>();
    let v = core::ptr::addr_of_mut!((*wk).v).cast::<u64>();
    let mut g: MaybeUninit<[[__m512i; 16]; 2]> = MaybeUninit::uninit();
    let gp = g.as_mut_ptr() as *mut [__m512i; 16];
    for h in 0..2 {
        let mut r: [__m512i; 16] = core::array::from_fn(|row| {
            let lane = 16 * h + ROW_LANE[row];
            _mm512_loadu_si512(cols[lane >> 1].add(4 * (lane & 1)) as *const __m512i)
        });
        macro_rules! stage {
            ($lo:ident, $hi:ident) => {{
                let n: [__m512i; 16] = core::array::from_fn(|j| {
                    let (x, y) = (r[j / 2], r[j / 2 + 8]);
                    if j % 2 == 0 { $lo(x, y) } else { $hi(x, y) }
                });
                r = n;
            }};
        }
        stage!(_mm512_unpacklo_epi8, _mm512_unpackhi_epi8);
        stage!(_mm512_unpacklo_epi16, _mm512_unpackhi_epi16);
        stage!(_mm512_unpacklo_epi32, _mm512_unpackhi_epi32);
        stage!(_mm512_unpacklo_epi64, _mm512_unpackhi_epi64);
        gp.add(h).write(r);
    }
    let g = g.assume_init_ref();
    let ident = _mm512_set1_epi64(GF_IDENT);
    let qt = _mm512_load_si512(BYTE_TR.0.as_ptr() as *const __m512i);
    let iu = _mm512_load_si512(LANE_IU.0.as_ptr() as *const __m512i);
    let iv = _mm512_load_si512(LANE_IV.0.as_ptr() as *const __m512i);
    for b in 0..16 {
        let tu = _mm512_permutex2var_epi64(g[0][b], iu, g[1][b]);
        let tv = _mm512_permutex2var_epi64(g[0][b], iv, g[1][b]);
        let mu = _mm512_permutexvar_epi8(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tu));
        let mv = _mm512_permutexvar_epi8(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tv));
        _mm512_store_si512(u.add(8 * b) as *mut __m512i, mu);
        _mm512_store_si512(v.add(8 * b) as *mut __m512i, mv);
    }
    uv_b128_to_sms_rows::<R3>(u, v, out);
}

#[inline(always)]
unsafe fn uv_sms_step<const T: usize, const BASE: usize, const R3: bool>(
    u: *const u64,
    v: *const u64,
    out: &mut SmsBinaryIndex32,
    zero: __m512i,
    ident: __m512i,
    perm: __m512i,
    dup0: __m512i,
    dup1: __m512i,
    tag_or: __m512i,
    matrix: __m512i,
) {
    macro_rules! load {
        ($j:literal) => {{
            if $j == 6 && BASE != 0 {
                zero
            } else {
                let k = (T + $j) % 4;
                let p = (if k < 2 { u } else { v }).add(BASE + 20 * $j + (T + $j) / 4).cast::<i64>();
                if $j == 6 {
                    let mask: __mmask8 = if T < 2 { 0x7f } else { 0x3f };
                    _mm512_maskz_loadu_epi64(mask, p)
                } else {
                    _mm512_loadu_si512(p.cast())
                }
            }
        }};
    }
    let a0 = load!(0);
    let a1 = load!(1);
    let a2 = load!(2);
    let a3 = load!(3);
    let a4 = load!(4);
    let a5 = load!(5);
    let a6 = load!(6);
    let (a, b, c, d) = if T % 2 == 0 {
        (
            _mm512_mask_blend_epi32(0xaaaa, a0, a1),
            _mm512_mask_blend_epi32(0xaaaa, a2, a3),
            _mm512_mask_blend_epi32(0xaaaa, a4, a5),
            _mm512_mask_blend_epi32(0xaaaa, a6, zero),
        )
    } else {
        (
            _mm512_mask_blend_epi32(0xaaaa, a1, a0),
            _mm512_mask_blend_epi32(0xaaaa, a3, a2),
            _mm512_mask_blend_epi32(0xaaaa, a5, a4),
            _mm512_mask_blend_epi32(0xaaaa, zero, a6),
        )
    };
    let l01 = _mm512_unpacklo_epi64(a, b);
    let h01 = _mm512_unpackhi_epi64(a, b);
    let l23 = _mm512_unpacklo_epi64(c, d);
    let h23 = _mm512_unpackhi_epi64(c, d);
    let s0 = _mm512_shuffle_i64x2::<0x44>(l01, l23);
    let s1 = _mm512_shuffle_i64x2::<0xee>(l01, l23);
    let s2 = _mm512_shuffle_i64x2::<0x44>(h01, h23);
    let s3 = _mm512_shuffle_i64x2::<0xee>(h01, h23);
    let r0 = _mm512_shuffle_i64x2::<0x88>(s0, s2);
    let r1 = _mm512_shuffle_i64x2::<0xdd>(s0, s2);
    let r2 = _mm512_shuffle_i64x2::<0x88>(s1, s3);
    let r3 = _mm512_shuffle_i64x2::<0xdd>(s1, s3);
    macro_rules! emit {
        ($r:expr, $h:literal) => {{
            let i = 4 * (BASE + $h) + T;
            if i < 81 {
                let n = _mm512_gf2p8affine_epi64_epi8::<0>(ident, _mm512_permutexvar_epi8(perm, $r));
                macro_rules! store_one {
                    ($row:expr, $high:literal) => {{
                        let row = $row;
                        if row < 81 {
                            if row < 27 {
                                let dup = if $high { dup1 } else { dup0 };
                                let tagged = _mm512_or_si512(_mm512_permutexvar_epi8(dup, n), tag_or);
                                _mm512_store_si512(
                                    out.rows[row].as_mut_ptr().cast(),
                                    _mm512_gf2p8affine_epi64_epi8::<0>(tagged, matrix),
                                );
                            } else {
                                let bytes = if $high {
                                    _mm512_extracti64x4_epi64::<1>(n)
                                } else {
                                    _mm512_castsi512_si256(n)
                                };
                                let cur = _mm512_cvtepu8_epi16(bytes);
                                let partner = if row < 54 { row + 27 } else { row - 27 };
                                if R3 && EMIT_ORDER[partner] < EMIT_ORDER[row] {
                                    // The partner was stored earlier by its own emitter: pair the
                                    // two rows now. `a` is row 27 + i, `b` is row 54 + i.
                                    let other = _mm512_load_si512(out.rows[partner].as_ptr().cast());
                                    let (lo, a, b) = if row < 54 { (row, cur, other) } else { (partner, other, cur) };
                                    let mask = _mm512_set1_epi16(0x15);
                                    let swap = _mm512_set1_epi64(0x0201080420108040);
                                    let q = _mm512_ternarylogic_epi64::<0xe4>(a, b, mask);
                                    let w = _mm512_ternarylogic_epi64::<0xe4>(b, a, mask);
                                    let p = _mm512_gf2p8affine_epi64_epi8::<0>(w, swap);
                                    _mm512_store_si512(out.rows[lo].as_mut_ptr().cast(), p);
                                    _mm512_store_si512(out.rows[lo + 27].as_mut_ptr().cast(), q);
                                } else {
                                    _mm512_store_si512(out.rows[row].as_mut_ptr().cast(), cur);
                                }
                            }
                        }
                    }};
                }
                store_one!(i, false);
                store_one!(i + 4, true);
            }
        }};
    }
    emit!(r0, 0);
    emit!(r1, 2);
    emit!(r2, 4);
    emit!(r3, 6);
}

#[inline(always)]
/// Position of row `row` in [`uv_b128_to_sms_rows`]'s emission sequence: steps `(T, BASE)` in
/// call order, then `h = 0, 2, 4, 6`, then the rows `i` and `i + 4` of each `h`.
const fn emit_order(row: usize) -> usize {
    let mut n = 0;
    let mut t = 0;
    while t < 4 {
        let mut base = 0;
        while base < 24 {
            let mut h = 0;
            while h < 8 {
                let i = 4 * (base + h) + t;
                if i < 81 {
                    if i == row {
                        return n;
                    }
                    n += 1;
                    if i + 4 < 81 {
                        if i + 4 == row {
                            return n;
                        }
                        n += 1;
                    }
                }
                h += 2;
            }
            base += 8;
        }
        t += 1;
    }
    panic!("row is not emitted")
}

/// [`emit_order`] of every row; constant indices fold the pairing decision at compile time.
const EMIT_ORDER: [usize; 81] = {
    let mut t = [0usize; 81];
    let mut r = 0;
    while r < 81 {
        t[r] = emit_order(r);
        r += 1;
    }
    t
};

unsafe fn uv_b128_to_sms_rows<const R3: bool>(u: *const u64, v: *const u64, out: &mut SmsBinaryIndex32) {
    let zero = _mm512_setzero_si512();
    let ident = _mm512_set1_epi64(GF_IDENT);
    let perm_even = _mm512_load_si512(SMS_JOINT_PERM_EVEN.0.as_ptr().cast());
    let perm_odd = _mm512_load_si512(SMS_JOINT_PERM_ODD.0.as_ptr().cast());
    let dup0 = _mm512_load_si512(SMS_JOINT_DUP0.0.as_ptr().cast());
    let dup1 = _mm512_load_si512(SMS_JOINT_DUP1.0.as_ptr().cast());
    let tag_or = _mm512_set1_epi16(0x8000u16 as i16);
    let matrix = _mm512_set1_epi64(0x0104104080020820u64 as i64);
    uv_sms_step::<0, 0, R3>(u, v, out, zero, ident, perm_even, dup0, dup1, tag_or, matrix);
    uv_sms_step::<0, 8, R3>(u, v, out, zero, ident, perm_even, dup0, dup1, tag_or, matrix);
    uv_sms_step::<0, 16, R3>(u, v, out, zero, ident, perm_even, dup0, dup1, tag_or, matrix);
    uv_sms_step::<1, 0, R3>(u, v, out, zero, ident, perm_odd, dup0, dup1, tag_or, matrix);
    uv_sms_step::<1, 8, R3>(u, v, out, zero, ident, perm_odd, dup0, dup1, tag_or, matrix);
    uv_sms_step::<1, 16, R3>(u, v, out, zero, ident, perm_odd, dup0, dup1, tag_or, matrix);
    uv_sms_step::<2, 0, R3>(u, v, out, zero, ident, perm_even, dup0, dup1, tag_or, matrix);
    uv_sms_step::<2, 8, R3>(u, v, out, zero, ident, perm_even, dup0, dup1, tag_or, matrix);
    uv_sms_step::<2, 16, R3>(u, v, out, zero, ident, perm_even, dup0, dup1, tag_or, matrix);
    uv_sms_step::<3, 0, R3>(u, v, out, zero, ident, perm_odd, dup0, dup1, tag_or, matrix);
    uv_sms_step::<3, 8, R3>(u, v, out, zero, ident, perm_odd, dup0, dup1, tag_or, matrix);
    uv_sms_step::<3, 16, R3>(u, v, out, zero, ident, perm_odd, dup0, dup1, tag_or, matrix);
}
#[inline(always)]
unsafe fn slice_b128_cols16_sms_body_compact<const MODE: u8, const PF: bool>(
    cols: &[*const crate::fields::scalar::B128; 16],
    prev: *mut SmsR3PairIndex32,
    out: &mut SmsR3PairIndex32,
    pf_b128: usize,
) {
    let mut work: MaybeUninit<SmsWork> = MaybeUninit::uninit();
    let wk = work.as_mut_ptr();
    let u = core::ptr::addr_of_mut!((*wk).u).cast::<u64>();
    let v = core::ptr::addr_of_mut!((*wk).v).cast::<u64>();
    let mut g: MaybeUninit<[[__m512i; 16]; 2]> = MaybeUninit::uninit();
    let gp = g.as_mut_ptr() as *mut [__m512i; 16];
    for h in 0..core::hint::black_box(2usize) {
        let mut r: [__m512i; 16] = core::array::from_fn(|row| {
            let lane = 16 * h + ROW_LANE[row];
            _mm512_loadu_si512(cols[lane >> 1].add(4 * (lane & 1)) as *const __m512i)
        });
        macro_rules! stage {
            ($lo:ident, $hi:ident) => {{
                let n: [__m512i; 16] = core::array::from_fn(|j| {
                    let (x, y) = (r[j / 2], r[j / 2 + 8]);
                    if j % 2 == 0 { $lo(x, y) } else { $hi(x, y) }
                });
                r = n;
            }};
        }
        stage!(_mm512_unpacklo_epi8, _mm512_unpackhi_epi8);
        stage!(_mm512_unpacklo_epi16, _mm512_unpackhi_epi16);
        stage!(_mm512_unpacklo_epi32, _mm512_unpackhi_epi32);
        stage!(_mm512_unpacklo_epi64, _mm512_unpackhi_epi64);
        gp.add(h).write(r);
    }
    let g = g.assume_init_ref();
    let ident = _mm512_set1_epi64(GF_IDENT);
    let qt = _mm512_load_si512(BYTE_TR_SHUF.0.as_ptr() as *const __m512i);
    for b in 0..core::hint::black_box(16usize) {
        if PF {
            _mm_prefetch::<_MM_HINT_T1>(cols[b].wrapping_add(pf_b128).cast::<i8>());
        }
        let tu = _mm512_shuffle_i64x2::<0x44>(g[0][b], g[1][b]);
        let tv = _mm512_shuffle_i64x2::<0xee>(g[0][b], g[1][b]);
        let mu = vpermb_asm(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tu));
        let mv = vpermb_asm(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tv));
        _mm512_store_si512(u.add(8 * b) as *mut __m512i, mu);
        _mm512_store_si512(v.add(8 * b) as *mut __m512i, mv);
    }

    let or10 = _mm512_set1_epi8(0x10);
    let perm_r0_pe = _mm512_load_si512(SMS_JOINT_PERM_R0_PAIR_EVEN.0.as_ptr().cast());
    uv_sms_step_compact_base0::<0>(u, v, out, ident, perm_r0_pe, or10);
    if PF { _mm_prefetch::<_MM_HINT_T1>(cols[0].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64)); }
    uv_sms_step_compact_base0::<2>(u, v, out, ident, perm_r0_pe, or10);
    if PF { _mm_prefetch::<_MM_HINT_T1>(cols[1].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64)); }
    let perm_r0_po = _mm512_load_si512(SMS_JOINT_PERM_R0_PAIR_ODD.0.as_ptr().cast());
    uv_sms_step_compact_base0::<1>(u, v, out, ident, perm_r0_po, or10);
    if PF { _mm_prefetch::<_MM_HINT_T1>(cols[2].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64)); }
    uv_sms_step_compact_base0::<3>(u, v, out, ident, perm_r0_po, or10);
    if PF { _mm_prefetch::<_MM_HINT_T1>(cols[3].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64)); }

    let perm_even = _mm512_load_si512(SMS_PQ_PERM_EVEN.0.as_ptr().cast());
    let perm_odd = _mm512_load_si512(SMS_PQ_PERM_ODD.0.as_ptr().cast());
    let perm_c45 = _mm512_load_si512(SMS_PQ_PERM_C45.0.as_ptr().cast());
    let mut k_nod: __mmask64 = 0xFCFC_FCFC_FCFC_FCFCu64;
    core::arch::asm!("/* {0} */", inout(kreg) k_nod, options(pure, nomem, nostack, preserves_flags));

    let out_r12 = out.r12.as_mut_ptr().cast::<__m512i>();
    let prev_r12: *mut __m512i = if MODE == 2 {
        (*prev).r12.as_mut_ptr().cast::<__m512i>()
    } else {
        core::ptr::null_mut()
    };
    let perm_deint = if MODE == 0 {
        _mm512_setr_epi64(0, 2, 4, 6, 1, 3, 5, 7)
    } else {
        _mm512_setzero_si512()
    };

    macro_rules! emit_q {
        ($slot_pack:expr, $s_lo:expr, $s_hi:expr, $z:expr) => {{
            let z = $z;
            if MODE == 0 {
                let d = _mm512_permutexvar_epi64(perm_deint, z);
                _mm256_store_si256(out.r12[$s_lo][1].as_mut_ptr().cast(), _mm512_castsi512_si256(d));
                _mm256_store_si256(out.r12[$s_hi][1].as_mut_ptr().cast(), _mm512_extracti64x4_epi64::<1>(d));
            } else if MODE == 1 {
                _mm512_store_si512(out_r12.add($slot_pack), z);
            } else {
                let pa = _mm512_load_si512(prev_r12.add($slot_pack));
                _mm512_store_si512(out_r12.add($s_lo), _mm512_unpacklo_epi64(pa, z));
                _mm512_store_si512(out_r12.add($s_hi), _mm512_unpackhi_epi64(pa, z));
            }
        }};
    }
    macro_rules! load_prev {
        ($slot_pack:expr) => {{
            if MODE == 2 {
                _mm512_load_si512(prev_r12.add($slot_pack))
            } else {
                _mm512_setzero_si512()
            }
        }};
    }
    macro_rules! emit_p {
        ($pa:expr, $slot_pack:expr, $s_lo:expr, $s_hi:expr, $z:expr) => {{
            let z = $z;
            if MODE == 0 {
                let d = _mm512_permutexvar_epi64(perm_deint, z);
                _mm256_store_si256(out.r12[$s_lo][0].as_mut_ptr().cast(), _mm512_castsi512_si256(d));
                _mm256_store_si256(out.r12[$s_hi][0].as_mut_ptr().cast(), _mm512_extracti64x4_epi64::<1>(d));
            } else if MODE == 1 {
                _mm512_store_si512(out_r12.add($slot_pack), z);
            } else {
                let pa = $pa;
                _mm512_store_si512(prev_r12.add($s_lo), _mm512_unpacklo_epi64(pa, z));
                _mm512_store_si512(prev_r12.add($s_hi), _mm512_unpackhi_epi64(pa, z));
            }
        }};
    }

    // Phase A: direct q[0..27] (T_s = 0, 1, 3, 2; reads prev.r12[14..26], writes out.r12).
    let (qz0, qz1, qz2, qh0, qc0) =
        uv_sms_step_pq_raw::<false, 0>(u, v, ident, perm_even, perm_odd, perm_c45, k_nod);
    emit_q!(14, 0, 8, qz0);
    emit_q!(15, 4, 12, qz1);
    emit_q!(16, 16, 24, qz2);
    if PF { _mm_prefetch::<_MM_HINT_T1>(cols[4].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64)); }

    let (qz0, qz1, qz2, qh1, qc1) =
        uv_sms_step_pq_raw::<false, 1>(u, v, ident, perm_even, perm_odd, perm_c45, k_nod);
    emit_q!(17, 1, 9, qz0);
    emit_q!(18, 5, 13, qz1);
    emit_q!(19, 17, 25, qz2);
    let q20_21 = combine_pq_c45(qh0, qc0, qh1, qc1, ident, perm_c45, k_nod);
    emit_q!(26, 20, 21, q20_21);
    if PF {
        _mm_prefetch::<_MM_HINT_T1>(cols[5].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64));
        _mm_prefetch::<_MM_HINT_T1>(cols[6].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64));
    }

    let (qz0, qz1, qz2, _, _) =
        uv_sms_step_pq_raw::<false, 3>(u, v, ident, perm_even, perm_odd, perm_c45, k_nod);
    emit_q!(23, 3, 11, qz0);
    emit_q!(24, 7, 15, qz1);
    emit_q!(25, 19, 23, qz2);
    if PF { _mm_prefetch::<_MM_HINT_T1>(cols[7].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64)); }

    let (qz0, qz1, qz2, qh2, qc2) =
        uv_sms_step_pq_raw::<false, 2>(u, v, ident, perm_even, perm_odd, perm_c45, k_nod);
    emit_q!(20, 2, 10, qz0);
    emit_q!(21, 6, 14, qz1);
    emit_q!(22, 18, 26, qz2);
    if PF {
        _mm_prefetch::<_MM_HINT_T1>(cols[8].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64));
        _mm_prefetch::<_MM_HINT_T1>(cols[9].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64));
    }

    // Phase B: direct p[0..27] in conflict-free in-place order T_s = 3, 2, 1, 0.
    let pa0 = load_prev!(3);
    let pa1 = load_prev!(7);
    let pa2 = load_prev!(11);
    let (pz0, pz1, pz2, _, _) =
        uv_sms_step_pq_raw::<true, 3>(u, v, ident, perm_even, perm_odd, perm_c45, k_nod);
    emit_p!(pa2, 11, 19, 23, pz2);
    emit_p!(pa1, 7, 7, 15, pz1);
    emit_p!(pa0, 3, 3, 11, pz0);
    if PF { _mm_prefetch::<_MM_HINT_T1>(cols[10].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64)); }

    let pa_qp = load_prev!(13);
    let pa0 = load_prev!(2);
    let pa1 = load_prev!(6);
    let pa2 = load_prev!(10);
    let (pz0, pz1, pz2, ph2, pc2) =
        uv_sms_step_pq_raw::<true, 2>(u, v, ident, perm_even, perm_odd, perm_c45, k_nod);
    let z_qp = combine_pq_c45(qh2, qc2, ph2, pc2, ident, perm_c45, k_nod);
    if MODE == 0 {
        let d = _mm512_permutexvar_epi64(perm_deint, z_qp);
        _mm256_store_si256(out.r12[22][1].as_mut_ptr().cast(), _mm512_castsi512_si256(d));
        _mm256_store_si256(out.r12[22][0].as_mut_ptr().cast(), _mm512_extracti64x4_epi64::<1>(d));
    } else if MODE == 1 {
        _mm512_store_si512(out_r12.add(13), z_qp);
    } else {
        _mm512_store_si512(out_r12.add(22), _mm512_unpacklo_epi64(pa_qp, z_qp));
        _mm512_store_si512(prev_r12.add(22), _mm512_unpackhi_epi64(pa_qp, z_qp));
    }
    emit_p!(pa2, 10, 18, 26, pz2);
    emit_p!(pa1, 6, 6, 14, pz1);
    emit_p!(pa0, 2, 2, 10, pz0);
    if PF {
        _mm_prefetch::<_MM_HINT_T1>(cols[11].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64));
        _mm_prefetch::<_MM_HINT_T1>(cols[12].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64));
    }

    let pa0 = load_prev!(1);
    let pa1 = load_prev!(5);
    let pa2 = load_prev!(9);
    let (pz0, pz1, pz2, ph1, pc1) =
        uv_sms_step_pq_raw::<true, 1>(u, v, ident, perm_even, perm_odd, perm_c45, k_nod);
    emit_p!(pa2, 9, 17, 25, pz2);
    emit_p!(pa1, 5, 5, 13, pz1);
    emit_p!(pa0, 1, 1, 9, pz0);
    if PF { _mm_prefetch::<_MM_HINT_T1>(cols[13].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64)); }

    let pa_pp = load_prev!(12);
    let pa0 = load_prev!(0);
    let pa1 = load_prev!(4);
    let pa2 = load_prev!(8);
    let (pz0, pz1, pz2, ph0, pc0) =
        uv_sms_step_pq_raw::<true, 0>(u, v, ident, perm_even, perm_odd, perm_c45, k_nod);
    let p20_21 = combine_pq_c45(ph0, pc0, ph1, pc1, ident, perm_c45, k_nod);
    emit_p!(pa_pp, 12, 20, 21, p20_21);
    emit_p!(pa2, 8, 16, 24, pz2);
    emit_p!(pa1, 4, 4, 12, pz1);
    emit_p!(pa0, 0, 0, 8, pz0);
    if PF {
        _mm_prefetch::<_MM_HINT_T1>(cols[14].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64));
        _mm_prefetch::<_MM_HINT_T1>(cols[15].wrapping_add(pf_b128).cast::<i8>().wrapping_add(64));
    }
}

/// Emit `vpermb` / `vpermb {k}{z}` directly so LLVM cannot fuse a preceding `vshufi64x2` + `vpermb`
/// (`0 p0 + 2 p5`, 2 cyc) into a 3-uop `vpermt2b` (`1 p0 + 2 p5`, 4 cyc) with extra rodata tables.
#[inline(always)]
unsafe fn vpermb_asm(idx: __m512i, src: __m512i) -> __m512i {
    let out: __m512i;
    core::arch::asm!(
        "vpermb {out}, {idx}, {src}",
        out = lateout(zmm_reg) out,
        idx = in(zmm_reg) idx,
        src = in(zmm_reg) src,
        options(pure, nomem, nostack, preserves_flags),
    );
    out
}

#[inline(always)]
unsafe fn vpermb_maskz_asm(k: __mmask64, idx: __m512i, src: __m512i) -> __m512i {
    let out: __m512i;
    core::arch::asm!(
        "vpermb {out} {{{k}}}{{z}}, {idx}, {src}",
        out = lateout(zmm_reg) out,
        k = in(kreg) k,
        idx = in(zmm_reg) idx,
        src = in(zmm_reg) src,
        options(pure, nomem, nostack, preserves_flags),
    );
    out
}

#[inline(always)]
unsafe fn uv_sms_step_compact_base0<const T: usize>(
    u: *const u64,
    v: *const u64,
    out: &mut SmsR3PairIndex32,
    ident: __m512i,
    perm_pair: __m512i,
    or10: __m512i,
) {
    macro_rules! load {
        ($j:literal) => {{
            let k = (T + $j) % 4;
            let p = (if k < 2 { u } else { v }).add(20 * $j + (T + $j) / 4).cast::<__m512i>();
            _mm512_loadu_si512(p)
        }};
    }
    let (a0, a1, a2, a3, a4, a5) = (load!(0), load!(1), load!(2), load!(3), load!(4), load!(5));
    let k6 = (T + 6) % 4;
    let p6 = (if k6 < 2 { u } else { v }).add(120 + (T + 6) / 4).cast::<i32>();
    // Zero-masked dword load replaces both the masked qword load (`vpexpandq`) and the zero blend.
    let mask_d: __mmask16 = match T {
        0 => 0x1555,
        1 => 0x2aaa,
        2 => 0x0555,
        _ => 0x0aaa,
    };
    let d = _mm512_maskz_loadu_epi32(mask_d, p6);
    let (a, b, c) = if T % 2 == 0 {
        (_mm512_mask_blend_epi32(0xaaaa, a0, a1), _mm512_mask_blend_epi32(0xaaaa, a2, a3), _mm512_mask_blend_epi32(0xaaaa, a4, a5))
    } else {
        (_mm512_mask_blend_epi32(0xaaaa, a1, a0), _mm512_mask_blend_epi32(0xaaaa, a3, a2), _mm512_mask_blend_epi32(0xaaaa, a5, a4))
    };
    let l01 = _mm512_unpacklo_epi64(a, b);
    let h01 = _mm512_unpackhi_epi64(a, b);
    let l23 = _mm512_unpacklo_epi64(c, d);
    let h23 = _mm512_unpackhi_epi64(c, d);
    let s0 = _mm512_shuffle_i64x2::<0x44>(l01, l23);
    let s1 = _mm512_shuffle_i64x2::<0xee>(l01, l23);
    let s2 = _mm512_shuffle_i64x2::<0x44>(h01, h23);
    let s3 = _mm512_shuffle_i64x2::<0xee>(h01, h23);
    macro_rules! emit_s {
        ($s:expr, $h_lo:literal) => {{
            let r_lo = 4 * $h_lo + T;
            let r_hi = r_lo + 8;
            let lo = _mm512_gf2p8affine_epi64_epi8::<0>(ident, vpermb_asm(perm_pair, $s));
            let hi = _mm512_or_si512(lo, or10);
            _mm512_store_si512(out.r0[r_lo].as_mut_ptr().cast(), _mm512_unpacklo_epi8(lo, hi));
            if r_hi < 27 {
                _mm512_store_si512(out.r0[r_hi].as_mut_ptr().cast(), _mm512_unpackhi_epi8(lo, hi));
            }
        }};
    }
    emit_s!(s0, 0);
    emit_s!(s2, 1);
    emit_s!(s1, 4);
    emit_s!(s3, 5);
}

#[inline(always)]
unsafe fn uv_sms_step_pq_raw<const IS_P: bool, const T_S: usize>(
    u: *const u64,
    v: *const u64,
    ident: __m512i,
    perm_even: __m512i,
    perm_odd: __m512i,
    perm_c45: __m512i,
    k_nod: __mmask64,
) -> (__m512i, __m512i, __m512i, __m512i, __m512i) {
    const BASES_Q: [usize; 6] = [27, 135, 189, 297, 351, 459];
    const BASES_P: [usize; 6] = [108, 54, 270, 216, 432, 378];
    let bases = if IS_P { BASES_P } else { BASES_Q };
    macro_rules! load_pair {
        ($idx:literal) => {{
            let c0 = bases[2 * $idx] + T_S;
            let c1 = bases[2 * $idx + 1] + T_S;
            let k0 = c0 % 4;
            let k1 = c1 % 4;
            let p0 = (if k0 < 2 { u } else { v }).add(c0 / 4).cast::<u32>();
            let p1 = (if k1 < 2 { u } else { v }).add(c1 / 4).cast::<u32>();
            let (a_lo, a_hi) = if (k0 & 1) == 0 {
                (_mm512_loadu_si512(p0.cast()), _mm512_loadu_si512(p1.sub(1).cast()))
            } else {
                (_mm512_loadu_si512(p0.add(1).cast()), _mm512_loadu_si512(p1.cast()))
            };
            _mm512_mask_blend_epi32(0xaaaa, a_lo, a_hi)
        }};
    }
    let a = load_pair!(0);
    let b = load_pair!(1);
    let c = load_pair!(2);
    let l01 = _mm512_unpacklo_epi64(a, b);
    let h01 = _mm512_unpackhi_epi64(a, b);
    let s0 = _mm512_shuffle_i64x2::<0x44>(l01, c);
    let s1 = _mm512_shuffle_i64x2::<0x44>(h01, c);
    let z0 = _mm512_gf2p8affine_epi64_epi8::<0>(ident, vpermb_maskz_asm(k_nod, perm_even, s0));
    let z1 = _mm512_gf2p8affine_epi64_epi8::<0>(ident, vpermb_maskz_asm(k_nod, perm_odd, s1));
    let z2 = if T_S < 3 {
        let s2 = _mm512_shuffle_i64x2::<0xee>(l01, c);
        _mm512_gf2p8affine_epi64_epi8::<0>(ident, vpermb_maskz_asm(k_nod, perm_even, s2))
    } else {
        let ab45 = _mm512_shuffle_i64x2::<0xaa>(l01, h01);
        let s23 = _mm512_shuffle_i64x2::<0xe8>(ab45, c);
        _mm512_gf2p8affine_epi64_epi8::<0>(ident, vpermb_maskz_asm(k_nod, perm_c45, s23))
    };
    (z0, z1, z2, h01, c)
}

#[inline(always)]
unsafe fn combine_pq_c45(
    h01_0: __m512i,
    c0: __m512i,
    h01_1: __m512i,
    c1: __m512i,
    ident: __m512i,
    perm_c45: __m512i,
    k_nod: __mmask64,
) -> __m512i {
    let ab = _mm512_shuffle_i64x2::<0xaa>(h01_0, h01_1);
    let cc = _mm512_unpackhi_epi64(c0, c1);
    let s = _mm512_shuffle_i64x2::<0xe8>(ab, cc);
    _mm512_gf2p8affine_epi64_epi8::<0>(ident, vpermb_maskz_asm(k_nod, perm_c45, s))
}
#[cfg(test)]mod sms_joint_constructor_guards{use super::*;
 #[repr(C,align(64))]struct Guard{pre:[u64;8],value:SmsBinaryIndex32,post:[u64;8]}
 #[test]fn sms_joint_constructor_matches_every_source_bit_and_tags(){unsafe{
 let mut state=0x875a1793fe12c43du128;
 for fixture in 0..576{
 let mut columns=[[crate::fields::scalar::B128(0);8];16];
 for col in 0..16{for e in 0..2{
  if fixture<512{columns[col][4*e+fixture%4].0=1u128<<(fixture/4);}
  else{for word in 0..4{state^=state<<13;state^=state>>7;state^=state<<17;columns[col][4*e+word].0=match fixture{512=>0,513=>u128::MAX,514=>0xaaaa_aaaa_aaaa_aaaa_aaaa_aaaa_aaaa_aaaau128,515=>0x5555_5555_5555_5555_5555_5555_5555_5555u128,_=>state};}}
 }}
 let ptrs=core::array::from_fn(|i|columns[i].as_ptr());let mut old=BinaryIndex32{rows:[[0;64];162]};let mut got=Guard{pre:[0x75319acf1dfe4321;8],value:SmsBinaryIndex32{rows:[[0x3a55;32];81]},post:[0x75319acf1dfe4321;8]};
 slice_b128_cols16_into(&ptrs,&mut old);slice_b128_cols16_sms_into(&ptrs,&mut got.value);
 for i in 0..81{for lane in 0..32{let x=old.rows[i][2*lane]&15;let y=old.rows[i+81][2*lane]&15;let mut n=(x&8)<<3;for b in 0..3{n|=((x>>b)&1)<<(2*b);n|=((y>>b)&1)<<(2*b+1);}if i<27{let low=(x as u16)|((y as u16)<<5);assert_eq!(got.value.rows[i][lane],low|((low|16)<<8),"fixture={fixture} row={i} lane={lane}");}else{assert_eq!(got.value.rows[i][lane],n as u16,"fixture={fixture} row={i} lane={lane}");}}}

 assert_eq!(got.pre,[0x75319acf1dfe4321;8]);assert_eq!(got.post,[0x75319acf1dfe4321;8]);
 }
 }}
}
