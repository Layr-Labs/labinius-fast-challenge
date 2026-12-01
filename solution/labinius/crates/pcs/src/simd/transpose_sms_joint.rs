// Packed-binary SMS index only: 32 ring lanes, each with512 Boolean coefficients.
// Rows0..27 encode x bits0..3, byte selector bit4 and y bits5..7; both
// byte selectors share one word. Rows27..81 contain six-bit pair indices.
// All81 rows are written before a producer reads them. The general F162 and
// full648-bit constructors retain their original representation and paths.
#[repr(C,align(64))]pub(crate)struct SmsBinaryIndex32{pub(crate)rows:[[u16;32];81]}
const fn sms_joint_dup(high:usize)->[u8;64]{let mut a=[0;64];let mut i=0;while i<64{a[i]=(high+i/2)as u8;i+=1;}a}
static SMS_JOINT_DUP0:A64<[u8;64]>=A64(sms_joint_dup(0));static SMS_JOINT_DUP1:A64<[u8;64]>=A64(sms_joint_dup(32));
const fn sms_joint_perm512(odd:usize)->[u8;64]{let mut p=[0;64];let mut half=0;while half<2{let mut g=0;while g<4{let mut j=0;while j<8{p[half*32+g*8+j]=(half*32+4*((7-j)^odd)+g)as u8;j+=1;}g+=1;}half+=1;}p}
static SMS_JOINT_PERM_EVEN:A64<[u8;64]>=A64(sms_joint_perm512(0));
static SMS_JOINT_PERM_ODD:A64<[u8;64]>=A64(sms_joint_perm512(1));
const fn sms_joint_perm_s(odd: usize, c_odd_q: usize) -> [u8; 64] {
    let mut p = [0u8; 64];
    let mut half = 0;
    while half < 2 {
        let mut g = 0;
        while g < 4 {
            let mut j = 0;
            while j < 8 {
                let k = (7 - j) ^ odd;
                let which = k >> 1;
                let q_src = if which < 2 {
                    2 * half + which
                } else if which == 2 {
                    4 + 2 * half + c_odd_q
                } else {
                    4 + 2 * half + 1
                };
                p[half * 32 + g * 8 + j] = (8 * q_src + 4 * (k & 1) + g) as u8;
                j += 1;
            }
            g += 1;
        }
        half += 1;
    }
    p
}
static SMS_JOINT_PERM_S_EVEN: A64<[u8; 64]> = A64(sms_joint_perm_s(0, 0));
static SMS_JOINT_PERM_S_ODD: A64<[u8; 64]> = A64(sms_joint_perm_s(1, 0));
static SMS_JOINT_PERM_S1_EVEN: A64<[u8; 64]> = A64(sms_joint_perm_s(0, 1));
static SMS_JOINT_PERM_S1_ODD: A64<[u8; 64]> = A64(sms_joint_perm_s(1, 1));

const fn raw_n_slot(r_lo: usize) -> usize {
    if r_lo == 19 {
        0
    } else if r_lo >= 20 && r_lo <= 23 {
        1 + (r_lo - 20)
    } else if r_lo >= 32 && r_lo <= 39 {
        5 + (r_lo - 32)
    } else if r_lo >= 48 && r_lo <= 55 {
        13 + (r_lo - 48)
    } else if r_lo >= 64 && r_lo <= 71 {
        21 + (r_lo - 64)
    } else if r_lo == 80 {
        29
    } else {
        panic!("invalid raw_n r_lo")
    }
}

const fn raw_n_half_idx(row: usize) -> u8 {
    if row == 27 {
        1
    } else if row >= 28 && row <= 31 {
        (2 * (1 + (row - 28)) + 1) as u8
    } else if row >= 32 && row <= 39 {
        (2 * (5 + (row - 32))) as u8
    } else if row >= 40 && row <= 47 {
        (2 * (5 + (row - 40)) + 1) as u8
    } else if row >= 48 && row <= 55 {
        (2 * (13 + (row - 48))) as u8
    } else if row >= 56 && row <= 63 {
        (2 * (13 + (row - 56)) + 1) as u8
    } else if row >= 64 && row <= 71 {
        (2 * (21 + (row - 64))) as u8
    } else if row >= 72 && row <= 79 {
        (2 * (21 + (row - 72)) + 1) as u8
    } else if row == 80 {
        58
    } else {
        panic!("invalid raw_n row")
    }
}

static PAIR_RAW_OFF: [[u16; 2]; 27] = {
    let mut t = [[0u16; 2]; 27];
    let mut s = 0;
    while s < 27 {
        t[s] = [
            raw_n_half_idx(27 + s) as u16 * 32,
            raw_n_half_idx(54 + s) as u16 * 32,
        ];
        s += 1;
    }
    t
};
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

/// Compact variant emitting paired rows `27..81` directly into `out.r12` (`[[u8; 32]; 54]`)
/// using 256-bit YMM pairing, halving store/reload traffic for the 6-bit pair indices.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_compact_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
) {
    slice_b128_cols16_sms_body_compact(cols, out);
}

#[repr(C, align(64))]
struct QInterleave([i64; 8]);
static PAIR512_INTERLEAVE_Q: QInterleave = QInterleave([0, 4, 1, 5, 2, 6, 3, 7]);

/// Helper producing `out.r0[0..27]` and the 30 raw 6-bit vectors `raw_p[0..30]` while keeping
/// the second half `g[1]` in registers (eliminating 32 ZMM stack accesses per slice).
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
unsafe fn slice_to_raw_n_fast(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
    raw_p: *mut __m512i,
) {
    let mut work: MaybeUninit<SmsWork> = MaybeUninit::uninit();
    let wk = work.as_mut_ptr();
    let u = core::ptr::addr_of_mut!((*wk).u).cast::<u64>();
    let v = core::ptr::addr_of_mut!((*wk).v).cast::<u64>();
    macro_rules! unpack_half {
        ($h:literal) => {{
            let mut r: [__m512i; 16] = core::array::from_fn(|row| {
                let lane = 16 * $h + ROW_LANE[row];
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
            r
        }};
    }
    let g0 = unpack_half!(0);
    let g1 = unpack_half!(1);
    let ident = _mm512_set1_epi64(GF_IDENT);
    let qt = _mm512_load_si512(BYTE_TR.0.as_ptr() as *const __m512i);
    let iu = _mm512_load_si512(LANE_IU.0.as_ptr() as *const __m512i);
    let iv = _mm512_load_si512(LANE_IV.0.as_ptr() as *const __m512i);
    for b in 0..16 {
        let tu = _mm512_permutex2var_epi64(g0[b], iu, g1[b]);
        let tv = _mm512_permutex2var_epi64(g0[b], iv, g1[b]);
        let mu = _mm512_permutexvar_epi8(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tu));
        let mv = _mm512_permutexvar_epi8(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tv));
        _mm512_store_si512(u.add(8 * b) as *mut __m512i, mu);
        _mm512_store_si512(v.add(8 * b) as *mut __m512i, mv);
    }
    let zero = _mm512_setzero_si512();
    let perm_s_even = _mm512_load_si512(SMS_JOINT_PERM_S_EVEN.0.as_ptr().cast());
    let perm_s_odd = _mm512_load_si512(SMS_JOINT_PERM_S_ODD.0.as_ptr().cast());
    let dup0 = _mm512_load_si512(SMS_JOINT_DUP0.0.as_ptr().cast());
    let dup1 = _mm512_load_si512(SMS_JOINT_DUP1.0.as_ptr().cast());
    let tag_or = _mm512_set1_epi16(0x8000u16 as i16);
    let matrix = _mm512_set1_epi64(0x0104104080020820u64 as i64);
    uv_sms_step_compact_base0::<0>(u, v, out, raw_p, zero, ident, perm_s_even, dup0, dup1, tag_or, matrix);
    uv_sms_step_compact_base0::<1>(u, v, out, raw_p, zero, ident, perm_s_odd, dup0, dup1, tag_or, matrix);
    uv_sms_step_compact_base0::<2>(u, v, out, raw_p, zero, ident, perm_s_even, dup0, dup1, tag_or, matrix);
    uv_sms_step_compact_base0::<3>(u, v, out, raw_p, zero, ident, perm_s_odd, dup0, dup1, tag_or, matrix);

    let perm_s1_even = _mm512_load_si512(SMS_JOINT_PERM_S1_EVEN.0.as_ptr().cast());
    let perm_s1_odd = _mm512_load_si512(SMS_JOINT_PERM_S1_ODD.0.as_ptr().cast());
    let mut k_nod: __mmask64 = 0xFCFC_FCFC_FCFC_FCFCu64;
    core::arch::asm!("/* {0} */", inout(kreg) k_nod, options(pure, nomem, nostack, preserves_flags));
    uv_sms_step_compact_hi::<0, 8>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<1, 8>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
    uv_sms_step_compact_hi::<2, 8>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<3, 8>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
    uv_sms_step_compact_hi::<0, 16>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<1, 16>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
    uv_sms_step_compact_hi::<2, 16>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<3, 16>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
}

/// Fused 512-bit batch-pair slicer: slices two consecutive batches `(cols_a, cols_b)` into
/// `(out_a, out_b)` and pairs their 6-bit indices at full 512-bit ZMM width directly into the
/// qword-interleaved layout `pack_r12_pair` produces (single-source `vpermq`, zero `pack_r12_pair`
/// reload/rewrite, zero 32B->64B store-forwarding stalls).
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_pair512_into(
    cols_a: &[*const crate::fields::scalar::B128; 16],
    cols_b: &[*const crate::fields::scalar::B128; 16],
    out_a: &mut SmsR3PairIndex32,
    out_b: &mut SmsR3PairIndex32,
) {
    let mut raw_a: MaybeUninit<[__m512i; 30]> = MaybeUninit::uninit();
    let mut raw_b: MaybeUninit<[__m512i; 30]> = MaybeUninit::uninit();
    slice_to_raw_n_fast(cols_a, out_a, raw_a.as_mut_ptr() as *mut __m512i);
    slice_to_raw_n_fast(cols_b, out_b, raw_b.as_mut_ptr() as *mut __m512i);
    let ra = raw_a.as_ptr() as *const u8;
    let rb = raw_b.as_ptr() as *const u8;
    let mask = _mm512_set1_epi8(0x15);
    let swap = _mm512_set1_epi64(0x0201080420108040u64 as i64);
    let iq = _mm512_load_si512(PAIR512_INTERLEAVE_Q.0.as_ptr().cast());
    let pa = out_a.r12.as_mut_ptr().cast::<__m512i>();
    let pb = out_b.r12.as_mut_ptr().cast::<__m512i>();
    for g in 0..core::hint::black_box(9usize) {
        let base = 3 * g;
        for d in 0..3 {
            let slot = base + d;
            let pair = *PAIR_RAW_OFF.get_unchecked(slot);
            let o0 = pair[0] as usize;
            let o1 = pair[1] as usize;
            let va = _mm512_inserti64x4::<1>(
                _mm512_castsi256_si512(_mm256_load_si256(ra.add(o0).cast())),
                _mm256_load_si256(rb.add(o0).cast()),
            );
            let vb = _mm512_inserti64x4::<1>(
                _mm512_castsi256_si512(_mm256_load_si256(ra.add(o1).cast())),
                _mm256_load_si256(rb.add(o1).cast()),
            );
            let vq = _mm512_ternarylogic_epi64::<0xe4>(va, vb, mask);
            let vw = _mm512_ternarylogic_epi64::<0xe4>(vb, va, mask);
            let vp = _mm512_gf2p8affine_epi64_epi8::<0>(vw, swap);
            _mm512_store_si512(pa.add(slot), _mm512_permutexvar_epi64(iq, vp));
            _mm512_store_si512(pb.add(slot), _mm512_permutexvar_epi64(iq, vq));
        }
    }
}

/// Wave 7b Case 5: explicit-spill `g0` version of `slice_to_raw_n_fast` — avoids holding 32 live
/// ZMMs (`g0[0..16]` + `g1[0..16]`) simultaneously across `unpack_half!(1)`, cutting ZMM stack
/// traffic from 85 spills to 32 deterministic aligned accesses.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
unsafe fn slice_to_raw_n_spill_g0(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
    raw_p: *mut __m512i,
) {
    let mut work: MaybeUninit<SmsWork> = MaybeUninit::uninit();
    let wk = work.as_mut_ptr();
    let u = core::ptr::addr_of_mut!((*wk).u).cast::<u64>();
    let v = core::ptr::addr_of_mut!((*wk).v).cast::<u64>();
    macro_rules! unpack_half {
        ($h:literal) => {{
            let mut r: [__m512i; 16] = core::array::from_fn(|row| {
                let lane = 16 * $h + ROW_LANE[row];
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
            r
        }};
    }
    let mut g0_buf: MaybeUninit<[__m512i; 16]> = MaybeUninit::uninit();
    let g0_p = g0_buf.as_mut_ptr() as *mut __m512i;
    {
        let g0 = unpack_half!(0);
        for b in 0..16 {
            _mm512_store_si512(g0_p.add(b), g0[b]);
        }
    }
    core::arch::asm!("/* {0} */", in(reg) g0_p, options(nostack, preserves_flags));
    let g1 = unpack_half!(1);
    let ident = _mm512_set1_epi64(GF_IDENT);
    let qt = _mm512_load_si512(BYTE_TR.0.as_ptr() as *const __m512i);
    let iu = _mm512_load_si512(LANE_IU.0.as_ptr() as *const __m512i);
    let iv = _mm512_load_si512(LANE_IV.0.as_ptr() as *const __m512i);
    for b in 0..16 {
        let g0b = _mm512_load_si512(g0_p.add(b));
        let tu = _mm512_permutex2var_epi64(g0b, iu, g1[b]);
        let tv = _mm512_permutex2var_epi64(g0b, iv, g1[b]);
        let mu = _mm512_permutexvar_epi8(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tu));
        let mv = _mm512_permutexvar_epi8(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tv));
        _mm512_store_si512(u.add(8 * b) as *mut __m512i, mu);
        _mm512_store_si512(v.add(8 * b) as *mut __m512i, mv);
    }
    let zero = _mm512_setzero_si512();
    let perm_s_even = _mm512_load_si512(SMS_JOINT_PERM_S_EVEN.0.as_ptr().cast());
    let perm_s_odd = _mm512_load_si512(SMS_JOINT_PERM_S_ODD.0.as_ptr().cast());
    let dup0 = _mm512_load_si512(SMS_JOINT_DUP0.0.as_ptr().cast());
    let dup1 = _mm512_load_si512(SMS_JOINT_DUP1.0.as_ptr().cast());
    let tag_or = _mm512_set1_epi16(0x8000u16 as i16);
    let matrix = _mm512_set1_epi64(0x0104104080020820u64 as i64);
    uv_sms_step_compact_base0::<0>(u, v, out, raw_p, zero, ident, perm_s_even, dup0, dup1, tag_or, matrix);
    uv_sms_step_compact_base0::<1>(u, v, out, raw_p, zero, ident, perm_s_odd, dup0, dup1, tag_or, matrix);
    uv_sms_step_compact_base0::<2>(u, v, out, raw_p, zero, ident, perm_s_even, dup0, dup1, tag_or, matrix);
    uv_sms_step_compact_base0::<3>(u, v, out, raw_p, zero, ident, perm_s_odd, dup0, dup1, tag_or, matrix);

    let perm_s1_even = _mm512_load_si512(SMS_JOINT_PERM_S1_EVEN.0.as_ptr().cast());
    let perm_s1_odd = _mm512_load_si512(SMS_JOINT_PERM_S1_ODD.0.as_ptr().cast());
    let mut k_nod: __mmask64 = 0xFCFC_FCFC_FCFC_FCFCu64;
    core::arch::asm!("/* {0} */", inout(kreg) k_nod, options(pure, nomem, nostack, preserves_flags));
    uv_sms_step_compact_hi::<0, 8>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<1, 8>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
    uv_sms_step_compact_hi::<2, 8>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<3, 8>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
    uv_sms_step_compact_hi::<0, 16>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<1, 16>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
    uv_sms_step_compact_hi::<2, 16>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<3, 16>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
}

#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_pair512_spill_g0_into(
    cols_a: &[*const crate::fields::scalar::B128; 16],
    cols_b: &[*const crate::fields::scalar::B128; 16],
    out_a: &mut SmsR3PairIndex32,
    out_b: &mut SmsR3PairIndex32,
) {
    let mut raw_a: MaybeUninit<[__m512i; 30]> = MaybeUninit::uninit();
    let mut raw_b: MaybeUninit<[__m512i; 30]> = MaybeUninit::uninit();
    slice_to_raw_n_spill_g0(cols_a, out_a, raw_a.as_mut_ptr() as *mut __m512i);
    slice_to_raw_n_spill_g0(cols_b, out_b, raw_b.as_mut_ptr() as *mut __m512i);
    let ra = raw_a.as_ptr() as *const u8;
    let rb = raw_b.as_ptr() as *const u8;
    let mask = _mm512_set1_epi8(0x15);
    let swap = _mm512_set1_epi64(0x0201080420108040u64 as i64);
    let iq = _mm512_load_si512(PAIR512_INTERLEAVE_Q.0.as_ptr().cast());
    let pa = out_a.r12.as_mut_ptr().cast::<__m512i>();
    let pb = out_b.r12.as_mut_ptr().cast::<__m512i>();
    for g in 0..core::hint::black_box(9usize) {
        let base = 3 * g;
        for d in 0..3 {
            let slot = base + d;
            let pair = *PAIR_RAW_OFF.get_unchecked(slot);
            let o0 = pair[0] as usize;
            let o1 = pair[1] as usize;
            let va = _mm512_inserti64x4::<1>(
                _mm512_castsi256_si512(_mm256_load_si256(ra.add(o0).cast())),
                _mm256_load_si256(rb.add(o0).cast()),
            );
            let vb = _mm512_inserti64x4::<1>(
                _mm512_castsi256_si512(_mm256_load_si256(ra.add(o1).cast())),
                _mm256_load_si256(rb.add(o1).cast()),
            );
            let vq = _mm512_ternarylogic_epi64::<0xe4>(va, vb, mask);
            let vw = _mm512_ternarylogic_epi64::<0xe4>(vb, va, mask);
            let vp = _mm512_gf2p8affine_epi64_epi8::<0>(vw, swap);
            _mm512_store_si512(pa.add(slot), _mm512_permutexvar_epi64(iq, vp));
            _mm512_store_si512(pb.add(slot), _mm512_permutexvar_epi64(iq, vq));
        }
    }
}

#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_sms_r3pair_pair512_unroll_into(
    cols_a: &[*const crate::fields::scalar::B128; 16],
    cols_b: &[*const crate::fields::scalar::B128; 16],
    out_a: &mut SmsR3PairIndex32,
    out_b: &mut SmsR3PairIndex32,
) {
    let mut raw_a: MaybeUninit<[__m512i; 30]> = MaybeUninit::uninit();
    let mut raw_b: MaybeUninit<[__m512i; 30]> = MaybeUninit::uninit();
    slice_to_raw_n_spill_g0(cols_a, out_a, raw_a.as_mut_ptr() as *mut __m512i);
    slice_to_raw_n_spill_g0(cols_b, out_b, raw_b.as_mut_ptr() as *mut __m512i);
    let ra = raw_a.as_ptr() as *const u8;
    let rb = raw_b.as_ptr() as *const u8;
    let mask = _mm512_set1_epi8(0x15);
    let swap = _mm512_set1_epi64(0x0201080420108040u64 as i64);
    let iq = _mm512_load_si512(PAIR512_INTERLEAVE_Q.0.as_ptr().cast());
    let pa = out_a.r12.as_mut_ptr().cast::<__m512i>();
    let pb = out_b.r12.as_mut_ptr().cast::<__m512i>();
    macro_rules! pair_slot {
        ($($slot:literal),*) => { $( {
            const O0: usize = raw_n_half_idx(27 + $slot) as usize * 32;
            const O1: usize = raw_n_half_idx(54 + $slot) as usize * 32;
            let va = _mm512_inserti64x4::<1>(
                _mm512_castsi256_si512(_mm256_load_si256(ra.add(O0).cast())),
                _mm256_load_si256(rb.add(O0).cast()),
            );
            let vb = _mm512_inserti64x4::<1>(
                _mm512_castsi256_si512(_mm256_load_si256(ra.add(O1).cast())),
                _mm256_load_si256(rb.add(O1).cast()),
            );
            let vq = _mm512_ternarylogic_epi64::<0xe4>(va, vb, mask);
            let vw = _mm512_ternarylogic_epi64::<0xe4>(vb, va, mask);
            let vp = _mm512_gf2p8affine_epi64_epi8::<0>(vw, swap);
            _mm512_store_si512(pa.add($slot), _mm512_permutexvar_epi64(iq, vp));
            _mm512_store_si512(pb.add($slot), _mm512_permutexvar_epi64(iq, vq));
        } )* };
    }
    pair_slot!(
        0, 1, 2, 3, 4, 5, 6, 7, 8,
        9, 10, 11, 12, 13, 14, 15, 16, 17,
        18, 19, 20, 21, 22, 23, 24, 25, 26
    );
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
unsafe fn slice_b128_cols16_sms_body_compact(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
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
    let qt = _mm512_load_si512(BYTE_TR.0.as_ptr() as *const __m512i);
    let iu = _mm512_load_si512(LANE_IU.0.as_ptr() as *const __m512i);
    let iv = _mm512_load_si512(LANE_IV.0.as_ptr() as *const __m512i);
    for b in 0..core::hint::black_box(16usize) {
        let tu = _mm512_permutex2var_epi64(g[0][b], iu, g[1][b]);
        let tv = _mm512_permutex2var_epi64(g[0][b], iv, g[1][b]);
        let mu = _mm512_permutexvar_epi8(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tu));
        let mv = _mm512_permutexvar_epi8(qt, _mm512_gf2p8affine_epi64_epi8::<0>(ident, tv));
        _mm512_store_si512(u.add(8 * b) as *mut __m512i, mu);
        _mm512_store_si512(v.add(8 * b) as *mut __m512i, mv);
    }
    let mut raw_n: MaybeUninit<[__m512i; 30]> = MaybeUninit::uninit();
    let raw_p = raw_n.as_mut_ptr() as *mut __m512i;
    let zero = _mm512_setzero_si512();
    let perm_s_even = _mm512_load_si512(SMS_JOINT_PERM_S_EVEN.0.as_ptr().cast());
    let perm_s_odd = _mm512_load_si512(SMS_JOINT_PERM_S_ODD.0.as_ptr().cast());
    let dup0 = _mm512_load_si512(SMS_JOINT_DUP0.0.as_ptr().cast());
    let dup1 = _mm512_load_si512(SMS_JOINT_DUP1.0.as_ptr().cast());
    let tag_or = _mm512_set1_epi16(0x8000u16 as i16);
    let matrix = _mm512_set1_epi64(0x0104104080020820u64 as i64);
    uv_sms_step_compact_base0::<0>(u, v, out, raw_p, zero, ident, perm_s_even, dup0, dup1, tag_or, matrix);
    uv_sms_step_compact_base0::<1>(u, v, out, raw_p, zero, ident, perm_s_odd, dup0, dup1, tag_or, matrix);
    uv_sms_step_compact_base0::<2>(u, v, out, raw_p, zero, ident, perm_s_even, dup0, dup1, tag_or, matrix);
    uv_sms_step_compact_base0::<3>(u, v, out, raw_p, zero, ident, perm_s_odd, dup0, dup1, tag_or, matrix);

    let perm_s1_even = _mm512_load_si512(SMS_JOINT_PERM_S1_EVEN.0.as_ptr().cast());
    let perm_s1_odd = _mm512_load_si512(SMS_JOINT_PERM_S1_ODD.0.as_ptr().cast());
    let mut k_nod: __mmask64 = 0xFCFC_FCFC_FCFC_FCFCu64;
    core::arch::asm!("/* {0} */", inout(kreg) k_nod, options(pure, nomem, nostack, preserves_flags));
    uv_sms_step_compact_hi::<0, 8>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<1, 8>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
    uv_sms_step_compact_hi::<2, 8>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<3, 8>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
    uv_sms_step_compact_hi::<0, 16>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<1, 16>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);
    uv_sms_step_compact_hi::<2, 16>(u, v, raw_p, ident, perm_s_even, perm_s1_even, k_nod);
    uv_sms_step_compact_hi::<3, 16>(u, v, raw_p, ident, perm_s_odd, perm_s1_odd, k_nod);

    let raw_b = raw_p as *const u8;
    let mask = _mm256_set1_epi8(0x15);
    let swap = _mm256_set1_epi64x(0x0201080420108040u64 as i64);
    for g in 0..core::hint::black_box(9usize) {
        let base = 3 * g;
        for d in 0..3 {
            let slot = base + d;
            let pair = *PAIR_RAW_OFF.get_unchecked(slot);
            let a = _mm256_load_si256(raw_b.add(pair[0] as usize).cast());
            let b = _mm256_load_si256(raw_b.add(pair[1] as usize).cast());
            let q = _mm256_ternarylogic_epi64::<0xe4>(a, b, mask);
            let w = _mm256_ternarylogic_epi64::<0xe4>(b, a, mask);
            let p = _mm256_gf2p8affine_epi64_epi8::<0>(w, swap);
            _mm256_store_si256(out.r12[slot][0].as_mut_ptr().cast(), p);
            _mm256_store_si256(out.r12[slot][1].as_mut_ptr().cast(), q);
        }
    }
}

#[inline(always)]
unsafe fn uv_sms_step_compact_base0<const T: usize>(
    u: *const u64,
    v: *const u64,
    out: &mut SmsR3PairIndex32,
    raw_p: *mut __m512i,
    zero: __m512i,
    ident: __m512i,
    perm_s: __m512i,
    dup0: __m512i,
    dup1: __m512i,
    tag_or: __m512i,
    matrix: __m512i,
) {
    macro_rules! load {
        ($j:literal) => {{
            let k = (T + $j) % 4;
            let p = (if k < 2 { u } else { v }).add(20 * $j + (T + $j) / 4).cast::<i64>();
            if $j == 6 {
                let mask: __mmask8 = if T < 2 { 0x7f } else { 0x3f };
                _mm512_maskz_loadu_epi64(mask, p)
            } else {
                _mm512_loadu_si512(p.cast())
            }
        }};
    }
    let (a0, a1, a2, a3, a4, a5, a6) = (load!(0), load!(1), load!(2), load!(3), load!(4), load!(5), load!(6));
    let (a, b, c, d) = if T % 2 == 0 {
        (_mm512_mask_blend_epi32(0xaaaa, a0, a1), _mm512_mask_blend_epi32(0xaaaa, a2, a3), _mm512_mask_blend_epi32(0xaaaa, a4, a5), _mm512_mask_blend_epi32(0xaaaa, a6, zero))
    } else {
        (_mm512_mask_blend_epi32(0xaaaa, a1, a0), _mm512_mask_blend_epi32(0xaaaa, a3, a2), _mm512_mask_blend_epi32(0xaaaa, a5, a4), _mm512_mask_blend_epi32(0xaaaa, zero, a6))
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
            let n = _mm512_gf2p8affine_epi64_epi8::<0>(ident, _mm512_permutexvar_epi8(perm_s, $s));
            let t0 = _mm512_or_si512(_mm512_permutexvar_epi8(dup0, n), tag_or);
            _mm512_store_si512(out.r0[r_lo].as_mut_ptr().cast(), _mm512_gf2p8affine_epi64_epi8::<0>(t0, matrix));
            if r_hi < 27 {
                let t1 = _mm512_or_si512(_mm512_permutexvar_epi8(dup1, n), tag_or);
                _mm512_store_si512(out.r0[r_hi].as_mut_ptr().cast(), _mm512_gf2p8affine_epi64_epi8::<0>(t1, matrix));
            } else {
                _mm512_store_si512(raw_p.add(raw_n_slot(r_lo)), n);
            }
        }};
    }
    emit_s!(s0, 0);
    emit_s!(s2, 1);
    emit_s!(s1, 4);
    emit_s!(s3, 5);
}

#[inline(always)]
unsafe fn uv_sms_step_compact_hi<const T: usize, const BASE: usize>(
    u: *const u64,
    v: *const u64,
    raw_p: *mut __m512i,
    ident: __m512i,
    perm_s0: __m512i,
    perm_s1: __m512i,
    k_nod: __mmask64,
) {
    macro_rules! load {
        ($j:literal) => {{
            let k = (T + $j) % 4;
            let p = (if k < 2 { u } else { v }).add(BASE + 20 * $j + (T + $j) / 4).cast::<__m512i>();
            _mm512_loadu_si512(p)
        }};
    }
    let (a0, a1, a2, a3, a4, a5) = (load!(0), load!(1), load!(2), load!(3), load!(4), load!(5));
    let (a, b, c) = if T % 2 == 0 {
        (_mm512_mask_blend_epi32(0xaaaa, a0, a1), _mm512_mask_blend_epi32(0xaaaa, a2, a3), _mm512_mask_blend_epi32(0xaaaa, a4, a5))
    } else {
        (_mm512_mask_blend_epi32(0xaaaa, a1, a0), _mm512_mask_blend_epi32(0xaaaa, a3, a2), _mm512_mask_blend_epi32(0xaaaa, a5, a4))
    };
    let l01 = _mm512_unpacklo_epi64(a, b);
    let h01 = _mm512_unpackhi_epi64(a, b);
    macro_rules! emit_hi {
        ($s:expr, $perm:expr, $h_lo:literal) => {{
            let r_lo = 4 * (BASE + $h_lo) + T;
            if r_lo < 81 {
                let n = _mm512_gf2p8affine_epi64_epi8::<0>(
                    ident,
                    _mm512_maskz_permutexvar_epi8(k_nod, $perm, $s),
                );
                _mm512_store_si512(raw_p.add(raw_n_slot(r_lo)), n);
            }
        }};
    }
    emit_hi!(_mm512_shuffle_i64x2::<0x44>(l01, c), perm_s0, 0);
    emit_hi!(_mm512_shuffle_i64x2::<0x44>(h01, c), perm_s1, 1);
    if BASE == 8 || T == 0 {
        emit_hi!(_mm512_shuffle_i64x2::<0xee>(l01, c), perm_s0, 4);
    }
    if BASE == 8 {
        emit_hi!(_mm512_shuffle_i64x2::<0xee>(h01, c), perm_s1, 5);
    }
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
