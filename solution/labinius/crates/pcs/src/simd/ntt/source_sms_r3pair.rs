// Re-pair Y1/X2 and X1/Y2 so lookup tables absorb the first radix-3 roots.
// Each pair is a balanced triple (P0,P1,-P0-P1), with |entry| <=6436.
// The public key is unchanged. Prefix normalization gives a proved tail bound31073.

const fn r3pair_balance(a: i32, b: i32) -> (i16, i16) {
    let a = ((a % 9721) + 14581) % 9721 - 4860;
    let b = ((b % 9721) + 14581) % 9721 - 4860;
    let mut best = (0, 0);
    let mut bm = i32::MAX;
    let mut bn = i64::MAX;
    let mut i = -1;
    while i <= 1 {
        let mut j = -1;
        while j <= 1 {
            let x = a + i * 9721;
            let y = b + j * 9721;
            let z = -x - y;
            let mut m = x.abs();
            if y.abs() > m {
                m = y.abs();
            }
            if z.abs() > m {
                m = z.abs();
            }
            let n = x as i64 * x as i64 + y as i64 * y as i64 + z as i64 * z as i64;
            if m < bm || (m == bm && n < bn) {
                bm = m;
                bn = n;
                best = (x as i16, y as i16);
            }
            j += 1;
        }
        i += 1;
    }
    best
}
const fn sms_r3pair_lut() -> SmsJointPairLut {
    let old = sms_band_lut();
    let mut out = [[[[[0i16; 64]; 2]; 2]; 4]; 3];
    let mut band = 0;
    while band < 3 {
        let mut k = 0;
        while k < 4 {
            let mut rr = 0;
            while rr < 2 {
                let mut n = 0;
                while n < 64 {
                    let x = (n & 1) | ((n >> 1) & 2) | ((n >> 2) & 4);
                    let y = ((n >> 1) & 1) | ((n >> 2) & 2) | ((n >> 3) & 4);
                    let tx = 12 * k + if rr == 0 { 3 } else { 2 };
                    let ty = 12 * k + if rr == 0 { 4 } else { 5 };
                    let vx = (old.0[band][tx][x] as u16 | ((old.0[band][tx][16 + x] as u16) << 8))
                        as i16 as i32;
                    let vy = (old.0[band][ty][y] as u16 | ((old.0[band][ty][16 + y] as u16) << 8))
                        as i16 as i32;
                    let (a, b) = r3pair_balance(vx + vy, 7796 * vx + 1924 * vy);
                    out[band][k][rr][0][n] = a;
                    out[band][k][rr][1][n] = b;
                    n += 1;
                }
                rr += 1;
            }
            k += 1;
        }
        band += 1;
    }
    SmsJointPairLut(out)
}
static SMS_R3PAIR_LUT: SmsJointPairLut = sms_r3pair_lut();

#[repr(C, align(64))]
struct SmsR3PairByteLut([[[[[[u8; 64]; 2]; 2]; 2]; 4]; 3]);

const fn sms_r3pair_byte_lut() -> SmsR3PairByteLut {
    let src = sms_r3pair_lut();
    let mut out = [[[[[[0u8; 64]; 2]; 2]; 2]; 4]; 3];
    let mut band = 0;
    while band < 3 {
        let mut k = 0;
        while k < 4 {
            let mut rr = 0;
            while rr < 2 {
                let mut ab = 0;
                while ab < 2 {
                    let mut n = 0;
                    while n < 64 {
                        let v = src.0[band][k][rr][ab][n] as u16;
                        out[band][k][rr][ab][0][n] = v as u8;
                        out[band][k][rr][ab][1][n] = (v >> 8) as u8;
                        n += 1;
                    }
                    ab += 1;
                }
                rr += 1;
            }
            k += 1;
        }
        band += 1;
    }
    SmsR3PairByteLut(out)
}
static SMS_R3PAIR_BYTE_LUT: SmsR3PairByteLut = sms_r3pair_byte_lut();

#[repr(C, align(64))]
struct DupBytes([u8; 64]);
static DUP_LO_BYTES: DupBytes = DupBytes({
    let mut a = [0u8; 64];
    let mut i = 0;
    while i < 64 {
        a[i] = (i / 2) as u8;
        i += 1;
    }
    a
});
static DUP_HI_BYTES: DupBytes = DupBytes({
    let mut a = [0u8; 64];
    let mut i = 0;
    while i < 64 {
        a[i] = (32 + i / 2) as u8;
        i += 1;
    }
    a
});
/// Per quarter, bitmask of tail blocks `j in 0..6` whose `band = 0, row = 0` output is
/// Barrett-reduced in the prefix so that all 24 all-Barrett `tail27_sms_run` blocks stay within
/// signed `i16` (`worst = 32651 <= 32767`). Quarter 2 reduces `v0` (`j = 4`); quarter 3 reduces
/// `u0, v0, v1` (`j = 0, 4, 5`).
const BAND0_ROW0_BARRETT: [u8; 4] = [0, 0, 1 << 4, (1 << 0) | (1 << 4) | (1 << 5)];
/// Whether the prefix Barrett-reduces tail block `block`'s row `row` of band `band` in quarter
/// `k`. Both the kernel and the interval proofs read this, so the proofs cover the exact
/// reductions the kernel performs.
#[inline(always)]
const fn prefix_reduces(block: usize, band: usize, k: usize, row: usize) -> bool {
    match block {
        0 | 4 if band != 0 => true,
        _ => band == 0 && row == 0 && (BAND0_ROW0_BARRETT[k] >> block) & 1 == 1,
    }
}

/// Software-pipelined, port-0/5-balanced prefix pass for `band == 0` (even `H > 0`).
/// Uses six base output pointers (`o0..o5`) so all 12 stores per row are compact non-SIB `disp8`
/// encodings (`[o_j]` and `[o_j + 0x6c0]`), and overlaps row `i`'s `b1/b2` (8 p5) + row `i+1`'s
/// `r0/a1/a2` (12 p5) shuffles with row `i`'s 24 p015 adds/subs, 12 stores, 4 spread prefetches,
/// and 4 pipelined input loads (0 register copies, 0 SIB/`disp32` stores, 0 spills).
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi")]
unsafe fn r3pair_band0_run(
    idx: *const crate::simd::transpose_f162::SmsR3PairIndex32,
    wbuf: *mut i16,
    lut_r0: *const u8,
    lut_r12: *const u8,
    pairs: usize,
    bs_bytes: usize,
) {
    const _: () = assert!(
        core::mem::size_of::<crate::simd::transpose_f162::SmsR3PairIndex32>() == 3456
    );
    debug_assert!(pairs > 0);
    let inp = core::ptr::addr_of!((*idx).r0).cast::<u8>();
    let pf_last = inp.add(64 * 9);
    let o0 = wbuf as *mut u8;
    let o1 = o0.add(bs_bytes);
    let o2 = o1.add(bs_bytes);
    let o3 = o2.add(bs_bytes);
    let o4 = o3.add(bs_bytes);
    let o5 = o4.add(bs_bytes);

    macro_rules! band0_steady {
        () => {
            concat!(
                "vpaddw zmm22, zmm12, zmm16\n",
                "vpermb zmm26, zmm20, zmm4\n",
                "vpaddw zmm23, zmm13, zmm17\n",
                "vpermb zmm20, zmm20, zmm5\n",
                "vmovdqa64 zmmword ptr [{o0}], zmm22\n",
                "vpaddw zmm24, zmm14, zmm18\n",
                "vpermb zmm27, zmm21, zmm8\n",
                "vmovdqa64 zmmword ptr [{o4}], zmm23\n",
                "vpaddw zmm25, zmm15, zmm19\n",
                "vpermb zmm21, zmm21, zmm9\n",
                "prefetcht0 [{pf}]\n",
                "vmovdqa64 zmmword ptr [{o0} + 1728], zmm24\n",
                "vmovdqa64 zmm22, zmmword ptr [{inp}]\n",
                "vmovdqa64 zmm23, zmmword ptr [{inp} + 3456]\n",
                "vpunpcklbw zmm30, zmm26, zmm20\n",
                "vpsrlw zmm24, zmm22, 4\n",
                "vmovdqa64 zmmword ptr [{o4} + 1728], zmm25\n",
                "vpunpckhbw zmm10, zmm26, zmm20\n",
                "vpsrlw zmm25, zmm23, 4\n",
                "vmovdqa64 zmm20, zmmword ptr [{inp} + 1728]\n",
                "vpunpcklbw zmm26, zmm27, zmm21\n",
                "vpunpckhbw zmm11, zmm27, zmm21\n",
                "vmovdqa64 zmm21, zmmword ptr [{inp} + 5184]\n",
                "add {inp}, 64\n",
                "vpaddw zmm27, zmm30, zmm26\n",
                "vpermb zmm22, zmm22, zmm0\n",
                "vpsubw zmm26, zmm30, zmm26\n",
                "vpermb zmm24, zmm24, zmm1\n",
                "prefetcht0 [{pf} + 1728]\n",
                "vpaddw zmm16, zmm16, zmm27\n",
                "vpermb zmm28, zmm20, zmm2\n",
                "vpaddw zmm27, zmm12, zmm27\n",
                "vpermb zmm29, zmm20, zmm3\n",
                "vmovdqa64 zmmword ptr [{o1}], zmm27\n",
                "vpsubw zmm12, zmm12, zmm16\n",
                "vpermb zmm23, zmm23, zmm0\n",
                "vmovdqa64 zmmword ptr [{o2}], zmm12\n",
                "vpaddw zmm17, zmm17, zmm26\n",
                "vpermb zmm25, zmm25, zmm1\n",
                "vpaddw zmm26, zmm13, zmm26\n",
                "vpermb zmm30, zmm21, zmm6\n",
                "vmovdqa64 zmmword ptr [{o5}], zmm26\n",
                "vpsubw zmm13, zmm13, zmm17\n",
                "vpermb zmm31, zmm21, zmm7\n",
                "vmovdqa64 zmmword ptr [{o3}], zmm13\n",
                "prefetcht0 [{pf} + 3456]\n",
                "vpaddw zmm26, zmm10, zmm11\n",
                "vpsubw zmm27, zmm10, zmm11\n",
                "vpaddw zmm12, zmm22, zmm24\n",
                "vpsubw zmm13, zmm22, zmm24\n",
                "vpaddw zmm18, zmm18, zmm26\n",
                "vpunpcklbw zmm22, zmm28, zmm29\n",
                "vpaddw zmm26, zmm14, zmm26\n",
                "vpunpckhbw zmm24, zmm28, zmm29\n",
                "vmovdqa64 zmmword ptr [{o1} + 1728], zmm26\n",
                "vpsubw zmm14, zmm14, zmm18\n",
                "vpunpcklbw zmm28, zmm30, zmm31\n",
                "vmovdqa64 zmmword ptr [{o2} + 1728], zmm14\n",
                "vpaddw zmm19, zmm19, zmm27\n",
                "vpunpckhbw zmm29, zmm30, zmm31\n",
                "vpaddw zmm27, zmm15, zmm27\n",
                "vmovdqa64 zmmword ptr [{o5} + 1728], zmm27\n",
                "vpsubw zmm15, zmm15, zmm19\n",
                "vmovdqa64 zmmword ptr [{o3} + 1728], zmm15\n",
                "prefetcht0 [{pf} + 5184]\n",
                "vpaddw zmm14, zmm23, zmm25\n",
                "vpsubw zmm15, zmm23, zmm25\n",
                "vpaddw zmm16, zmm22, zmm28\n",
                "vpsubw zmm17, zmm22, zmm28\n",
                "vpaddw zmm18, zmm24, zmm29\n",
                "vpsubw zmm19, zmm24, zmm29\n",
            )
        };
    }

    core::arch::asm!(
        // Load all 10 constant LUTs once across all `pairs` x 9 rows
        "vmovdqa64 zmm0, zmmword ptr [{pf}]",
        "vmovdqa64 zmm1, zmmword ptr [{pf} + 64]",
        "vmovdqa64 zmm2, zmmword ptr [{rcnt}]",
        "vmovdqa64 zmm3, zmmword ptr [{rcnt} + 64]",
        "vmovdqa64 zmm4, zmmword ptr [{rcnt} + 128]",
        "vmovdqa64 zmm5, zmmword ptr [{rcnt} + 192]",
        "vmovdqa64 zmm6, zmmword ptr [{rcnt} + 256]",
        "vmovdqa64 zmm7, zmmword ptr [{rcnt} + 320]",
        "vmovdqa64 zmm8, zmmword ptr [{rcnt} + 384]",
        "vmovdqa64 zmm9, zmmword ptr [{rcnt} + 448]",
        "lea {pf}, [{inp} + 6912]",
        "cmp {pcnt}, 1",
        "cmove {pf}, {pf_last}",
        // Single prologue: (m = 0, row = 0) loads + r0/a1/a2 -> zmm12..zmm21
        "vmovdqa64 zmm22, zmmword ptr [{inp}]",
        "vmovdqa64 zmm23, zmmword ptr [{inp} + 3456]",
        "vmovdqa64 zmm20, zmmword ptr [{inp} + 1728]",
        "vmovdqa64 zmm21, zmmword ptr [{inp} + 5184]",
        "add {inp}, 64",
        "vpsrlw zmm24, zmm22, 4",
        "vpermb zmm22, zmm22, zmm0",
        "vpsrlw zmm25, zmm23, 4",
        "vpermb zmm23, zmm23, zmm0",
        "vpermb zmm24, zmm24, zmm1",
        "vpermb zmm25, zmm25, zmm1",
        "vpermb zmm26, zmm20, zmm2",
        "vpermb zmm27, zmm20, zmm3",
        "vpaddw zmm12, zmm22, zmm24",
        "vpsubw zmm13, zmm22, zmm24",
        "vpunpcklbw zmm22, zmm26, zmm27",
        "vpaddw zmm14, zmm23, zmm25",
        "vpunpckhbw zmm24, zmm26, zmm27",
        "vpsubw zmm15, zmm23, zmm25",
        "vpermb zmm26, zmm21, zmm6",
        "vpermb zmm27, zmm21, zmm7",
        "vpunpcklbw zmm23, zmm26, zmm27",
        "vpunpckhbw zmm25, zmm26, zmm27",
        "vpaddw zmm16, zmm22, zmm23",
        "vpsubw zmm17, zmm22, zmm23",
        "vpaddw zmm18, zmm24, zmm25",
        "vpsubw zmm19, zmm24, zmm25",
        // Continuous cross-pair software pipeline across all `pairs` x 9 rows
        ".p2align 4",
        "3:",
        "mov {rcnt}, 8",
        // Steady state: rows i = 0..7 (interleaves row i finish + row i+1 prologue)
        ".p2align 6",
        "2:",
        band0_steady!(),
        "add {pf}, 64",
        "add {o0}, 64",
        "add {o1}, 64",
        "add {o2}, 64",
        "add {o3}, 64",
        "add {o4}, 64",
        "add {o5}, 64",
        "dec {rcnt}",
        "jnz 2b",
        // Row 8: if last pair -> single epilogue; else overlap row 8 finish with next pair row 0
        "dec {pcnt}",
        "jz 4f",
        "add {inp}, 6336",
        band0_steady!(),
        "add {o0}, 2944",
        "add {o1}, 2944",
        "add {o2}, 2944",
        "add {o3}, 2944",
        "add {o4}, 2944",
        "add {o5}, 2944",
        "lea {pf}, [{inp} + 6848]",
        "cmp {pcnt}, 1",
        "cmove {pf}, {pf_last}",
        "jmp 3b",
        // Single epilogue: (m = pairs - 1, row = 8)
        "4:",
        "vpaddw zmm22, zmm12, zmm16",
        "vpermb zmm26, zmm20, zmm4",
        "vpaddw zmm23, zmm13, zmm17",
        "vpermb zmm20, zmm20, zmm5",
        "vmovdqa64 zmmword ptr [{o0}], zmm22",
        "vpaddw zmm24, zmm14, zmm18",
        "vpermb zmm27, zmm21, zmm8",
        "vmovdqa64 zmmword ptr [{o4}], zmm23",
        "vpaddw zmm25, zmm15, zmm19",
        "vpermb zmm21, zmm21, zmm9",
        "prefetcht0 [{pf}]",
        "vmovdqa64 zmmword ptr [{o0} + 1728], zmm24",
        "vpunpcklbw zmm30, zmm26, zmm20",
        "vmovdqa64 zmmword ptr [{o4} + 1728], zmm25",
        "vpunpckhbw zmm10, zmm26, zmm20",
        "vpunpcklbw zmm26, zmm27, zmm21",
        "vpunpckhbw zmm11, zmm27, zmm21",
        "vpaddw zmm27, zmm30, zmm26",
        "vpsubw zmm26, zmm30, zmm26",
        "prefetcht0 [{pf} + 1728]",
        "vpaddw zmm16, zmm16, zmm27",
        "vpaddw zmm27, zmm12, zmm27",
        "vmovdqa64 zmmword ptr [{o1}], zmm27",
        "vpsubw zmm12, zmm12, zmm16",
        "vmovdqa64 zmmword ptr [{o2}], zmm12",
        "vpaddw zmm17, zmm17, zmm26",
        "vpaddw zmm26, zmm13, zmm26",
        "vmovdqa64 zmmword ptr [{o5}], zmm26",
        "vpsubw zmm13, zmm13, zmm17",
        "vmovdqa64 zmmword ptr [{o3}], zmm13",
        "prefetcht0 [{pf} + 3456]",
        "vpaddw zmm26, zmm10, zmm11",
        "vpsubw zmm27, zmm10, zmm11",
        "vpaddw zmm18, zmm18, zmm26",
        "vpaddw zmm26, zmm14, zmm26",
        "vmovdqa64 zmmword ptr [{o1} + 1728], zmm26",
        "vpsubw zmm14, zmm14, zmm18",
        "vmovdqa64 zmmword ptr [{o2} + 1728], zmm14",
        "vpaddw zmm19, zmm19, zmm27",
        "vpaddw zmm27, zmm15, zmm27",
        "vmovdqa64 zmmword ptr [{o5} + 1728], zmm27",
        "vpsubw zmm15, zmm15, zmm19",
        "vmovdqa64 zmmword ptr [{o3} + 1728], zmm15",
        "prefetcht0 [{pf} + 5184]",
        inp = inout(reg) inp => _,
        pf = inout(reg) lut_r0 => _,
        rcnt = inout(reg) lut_r12 => _,
        pf_last = in(reg) pf_last,
        pcnt = inout(reg) pairs => _,
        o0 = inout(reg) o0 => _,
        o1 = inout(reg) o1 => _,
        o2 = inout(reg) o2 => _,
        o3 = inout(reg) o3 => _,
        o4 = inout(reg) o4 => _,
        o5 = inout(reg) o5 => _,
        out("zmm0") _, out("zmm1") _, out("zmm2") _, out("zmm3") _,
        out("zmm4") _, out("zmm5") _, out("zmm6") _, out("zmm7") _,
        out("zmm8") _, out("zmm9") _, out("zmm10") _, out("zmm11") _,
        out("zmm12") _, out("zmm13") _, out("zmm14") _, out("zmm15") _,
        out("zmm16") _, out("zmm17") _, out("zmm18") _, out("zmm19") _,
        out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _,
        out("zmm24") _, out("zmm25") _, out("zmm26") _, out("zmm27") _,
        out("zmm28") _, out("zmm29") _, out("zmm30") _, out("zmm31") _,
        options(nostack),
    );
}
/// Vectors between consecutive tail blocks of the `H` lockstep batches in the callback buffer:
/// the blocks' `27 H` vectors plus a pad of 5. Unpadded (`27 * 16` vectors = 27,648 B), blocks
/// 0 and 4 and blocks 1 and 5 start at the same 4 KiB offset, so a row's six prefix stores fill
/// only four L1D sets (and alias at 4 KiB); padded, the six start in six sets. Within a block
/// the `H` batches stay contiguous, as the leaves and the sinks read them.
pub(crate) const fn r3pair_blk_vecs(h: usize) -> usize {
    27 * h + 5
}

#[repr(C, align(64))]
struct QPerm([i64; 8]);
static PAIR_Q_LO: QPerm = QPerm([0, 8, 1, 9, 2, 10, 3, 11]);
static PAIR_Q_HI: QPerm = QPerm([4, 12, 5, 13, 6, 14, 7, 15]);

/// Repacks adjacent batches `(a, b)` in-place while both 3.4 KiB index structs are hot in L1D:
/// `a.r12[i]` receives `[pA0,pB0, pA1,pB1, pA2,pB2, pA3,pB3]` and `b.r12[i]` receives
/// `[qA0,qB0, qA1,qB1, qA2,qB2, qA3,qB3]` so each 128-bit lane holds 8 bytes of `a` (low qword)
/// and 8 bytes of `b` (high qword), letting `vpermb` + `vpunpck{l,h}bw` decode two rows with zero
/// byte duplication across all four quarters (`k = 0..4`).
#[inline(always)]
unsafe fn pack_r12_pair(
    a: *mut crate::simd::transpose_f162::SmsR3PairIndex32,
    b: *mut crate::simd::transpose_f162::SmsR3PairIndex32,
) {
    let iq_lo = _mm512_load_si512(PAIR_Q_LO.0.as_ptr().cast());
    let iq_hi = _mm512_load_si512(PAIR_Q_HI.0.as_ptr().cast());
    let mut pa = core::ptr::addr_of_mut!((*a).r12).cast::<__m512i>();
    let mut pb = core::ptr::addr_of_mut!((*b).r12).cast::<__m512i>();
    for _ in 0..core::hint::black_box(9usize) {
        for j in 0..3 {
            let va = _mm512_load_si512(pa.add(j));
            let vb = _mm512_load_si512(pb.add(j));
            _mm512_store_si512(pa.add(j), _mm512_permutex2var_epi64(va, iq_lo, vb));
            _mm512_store_si512(pb.add(j), _mm512_permutex2var_epi64(va, iq_hi, vb));
        }
        pa = pa.add(3);
        pb = pb.add(3);
    }
}

/// Software-pipelined, port-0/5-balanced prefix pass for `band != 0` (`band = 1, 2`, even `H`).
/// Overlaps row `i`'s 40 flexible p05 ALU/Barrett ops + 12 spread non-SIB `disp8` stores with
/// row `i`'s `b1/b2` (8 p5) and row `i+1`'s `r0/a1/a2` (12 p5) shuffles so `p5/p0 -> ~1.02`,
/// eliminating both the 10-miss LFB burst across the back-edge and all 11-byte SIB+`disp32` stores.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi")]
unsafe fn r3pair_band12_run(
    idx: *const crate::simd::transpose_f162::SmsR3PairIndex32,
    wbuf: *mut i16,
    lut_r0: *const u8,
    lut_r12: *const u8,
    cv: *const i16,
    band: usize,
    pairs: usize,
    bs_bytes: usize,
) {
    const _: () = assert!(
        core::mem::size_of::<crate::simd::transpose_f162::SmsR3PairIndex32>() == 3456
    );
    debug_assert!(band == 1 || band == 2);
    debug_assert!(pairs > 0);
    let row0 = 9 * band;
    let inp = core::ptr::addr_of!((*idx).r0).cast::<u8>().add(64 * row0);
    let pf_last_base = if band + 1 < 3 { 9 * (band + 1) } else { 0 };
    let pf_last = core::ptr::addr_of!((*idx).r0).cast::<u8>().add(64 * pf_last_base);
    let o0 = (wbuf as *mut u8).add(64 * row0);
    let o1 = o0.add(bs_bytes);
    let o2 = o1.add(bs_bytes);
    let o3 = o2.add(bs_bytes);
    let o4 = o3.add(bs_bytes);
    let o5 = o4.add(bs_bytes);

    macro_rules! band12_steady {
        () => {
            concat!(
                "vpaddw zmm22, zmm12, zmm16\n",
                "vpermb zmm26, zmm20, zmm4\n",
                "vpaddw zmm23, zmm13, zmm17\n",
                "vpermb zmm20, zmm20, zmm5\n",
                "vpaddw zmm24, zmm14, zmm18\n",
                "prefetcht0 [{pf}]\n",
                "vpaddw zmm25, zmm15, zmm19\n",
                "vpermb zmm27, zmm21, zmm8\n",
                "vpmulhrsw zmm28, zmm22, zmm11\n",
                "vpermb zmm21, zmm21, zmm9\n",
                "vpmulhrsw zmm29, zmm23, zmm11\n",
                "vpunpcklbw zmm30, zmm26, zmm20\n",
                "vpunpckhbw zmm20, zmm26, zmm20\n",
                "vpunpcklbw zmm26, zmm27, zmm21\n",
                "vpunpckhbw zmm21, zmm27, zmm21\n",
                "vpaddw zmm27, zmm30, zmm26\n",
                "vpsubw zmm26, zmm30, zmm26\n",
                "vpmulhrsw zmm30, zmm24, zmm11\n",
                "vpmulhrsw zmm31, zmm25, zmm11\n",
                "vpmullw zmm28, zmm28, zmm10\n",
                "vpaddw zmm16, zmm16, zmm27\n",
                "vpaddw zmm27, zmm12, zmm27\n",
                "vmovdqa64 zmmword ptr [{o1}], zmm27\n",
                "vpmullw zmm29, zmm29, zmm10\n",
                "vpsubw zmm12, zmm12, zmm16\n",
                "vmovdqa64 zmmword ptr [{o2}], zmm12\n",
                "vpaddw zmm17, zmm17, zmm26\n",
                "vpaddw zmm26, zmm13, zmm26\n",
                "vmovdqa64 zmmword ptr [{o5}], zmm26\n",
                "vpsubw zmm13, zmm13, zmm17\n",
                "vmovdqa64 zmmword ptr [{o3}], zmm13\n",
                "prefetcht0 [{pf} + 1728]\n",
                "vpaddw zmm26, zmm20, zmm21\n",
                "vpsubw zmm27, zmm20, zmm21\n",
                "vmovdqa64 zmm20, zmmword ptr [{inp} + 1728]\n",
                "vmovdqa64 zmm21, zmmword ptr [{inp} + 5184]\n",
                "vmovdqa64 zmm16, zmmword ptr [{inp}]\n",
                "vmovdqa64 zmm12, zmmword ptr [{inp} + 3456]\n",
                "add {inp}, 64\n",
                "vpsrlw zmm13, zmm16, 4\n",
                "vpermb zmm16, zmm16, zmm0\n",
                "vpsubw zmm22, zmm22, zmm28\n",
                "vpermb zmm13, zmm13, zmm1\n",
                "vmovdqa64 zmmword ptr [{o0}], zmm22\n",
                "vpmullw zmm30, zmm30, zmm10\n",
                "vpermb zmm22, zmm20, zmm2\n",
                "vpsubw zmm23, zmm23, zmm29\n",
                "vpermb zmm28, zmm20, zmm3\n",
                "vmovdqa64 zmmword ptr [{o4}], zmm23\n",
                "vpmullw zmm31, zmm31, zmm10\n",
                "vpsrlw zmm17, zmm12, 4\n",
                "vpermb zmm23, zmm12, zmm0\n",
                "vpaddw zmm18, zmm18, zmm26\n",
                "vpermb zmm17, zmm17, zmm1\n",
                "prefetcht0 [{pf} + 3456]\n",
                "vpaddw zmm26, zmm14, zmm26\n",
                "vpermb zmm29, zmm21, zmm6\n",
                "vmovdqa64 zmmword ptr [{o1} + 1728], zmm26\n",
                "vpsubw zmm14, zmm14, zmm18\n",
                "vpermb zmm12, zmm21, zmm7\n",
                "vmovdqa64 zmmword ptr [{o2} + 1728], zmm14\n",
                "vpaddw zmm19, zmm19, zmm27\n",
                "vpunpcklbw zmm26, zmm22, zmm28\n",
                "vpaddw zmm27, zmm15, zmm27\n",
                "vpunpckhbw zmm22, zmm22, zmm28\n",
                "vmovdqa64 zmmword ptr [{o5} + 1728], zmm27\n",
                "vpsubw zmm15, zmm15, zmm19\n",
                "vpunpcklbw zmm27, zmm29, zmm12\n",
                "vmovdqa64 zmmword ptr [{o3} + 1728], zmm15\n",
                "vpunpckhbw zmm28, zmm29, zmm12\n",
                "prefetcht0 [{pf} + 5184]\n",
                "vpsubw zmm24, zmm24, zmm30\n",
                "vpaddw zmm12, zmm16, zmm13\n",
                "vpsubw zmm13, zmm16, zmm13\n",
                "vmovdqa64 zmmword ptr [{o0} + 1728], zmm24\n",
                "vpsubw zmm25, zmm25, zmm31\n",
                "vpaddw zmm14, zmm23, zmm17\n",
                "vpsubw zmm15, zmm23, zmm17\n",
                "vmovdqa64 zmmword ptr [{o4} + 1728], zmm25\n",
                "vpaddw zmm16, zmm26, zmm27\n",
                "vpsubw zmm17, zmm26, zmm27\n",
                "vpaddw zmm18, zmm22, zmm28\n",
                "vpsubw zmm19, zmm22, zmm28\n",
            )
        };
    }

    core::arch::asm!(
        // Load all 12 constant LUTs + q/bv once across all `pairs` x 9 rows
        "vmovdqa64 zmm0, zmmword ptr [{pf}]",
        "vmovdqa64 zmm1, zmmword ptr [{pf} + 64]",
        "vmovdqa64 zmm2, zmmword ptr [{rcnt}]",
        "vmovdqa64 zmm3, zmmword ptr [{rcnt} + 64]",
        "vmovdqa64 zmm4, zmmword ptr [{rcnt} + 128]",
        "vmovdqa64 zmm5, zmmword ptr [{rcnt} + 192]",
        "vmovdqa64 zmm6, zmmword ptr [{rcnt} + 256]",
        "vmovdqa64 zmm7, zmmword ptr [{rcnt} + 320]",
        "vmovdqa64 zmm8, zmmword ptr [{rcnt} + 384]",
        "vmovdqa64 zmm9, zmmword ptr [{rcnt} + 448]",
        "vmovdqa64 zmm10, zmmword ptr [{cv}]",
        "vmovdqa64 zmm11, zmmword ptr [{cv} + 192]",
        "lea {pf}, [{inp} + 6912]",
        "cmp {pcnt}, 1",
        "cmove {pf}, {pf_last}",
        // Single prologue: (m = 0, row = 0) loads + r0/a1/a2 -> zmm12..zmm21
        "vmovdqa64 zmm22, zmmword ptr [{inp}]",
        "vmovdqa64 zmm23, zmmword ptr [{inp} + 3456]",
        "vmovdqa64 zmm20, zmmword ptr [{inp} + 1728]",
        "vmovdqa64 zmm21, zmmword ptr [{inp} + 5184]",
        "add {inp}, 64",
        "vpsrlw zmm24, zmm22, 4",
        "vpermb zmm22, zmm22, zmm0",
        "vpsrlw zmm25, zmm23, 4",
        "vpermb zmm23, zmm23, zmm0",
        "vpermb zmm24, zmm24, zmm1",
        "vpermb zmm25, zmm25, zmm1",
        "vpermb zmm26, zmm20, zmm2",
        "vpermb zmm27, zmm20, zmm3",
        "vpaddw zmm12, zmm22, zmm24",
        "vpsubw zmm13, zmm22, zmm24",
        "vpunpcklbw zmm22, zmm26, zmm27",
        "vpaddw zmm14, zmm23, zmm25",
        "vpunpckhbw zmm24, zmm26, zmm27",
        "vpsubw zmm15, zmm23, zmm25",
        "vpermb zmm26, zmm21, zmm6",
        "vpermb zmm27, zmm21, zmm7",
        "vpunpcklbw zmm23, zmm26, zmm27",
        "vpunpckhbw zmm25, zmm26, zmm27",
        "vpaddw zmm16, zmm22, zmm23",
        "vpsubw zmm17, zmm22, zmm23",
        "vpaddw zmm18, zmm24, zmm25",
        "vpsubw zmm19, zmm24, zmm25",
        // Continuous cross-pair software pipeline across all `pairs` x 9 rows
        ".p2align 4",
        "3:",
        "mov {rcnt}, 8",
        // Steady state: rows i = 0..7 (interleaves row i finish + row i+1 prologue)
        ".p2align 6",
        "2:",
        band12_steady!(),
        "add {pf}, 64",
        "add {o0}, 64",
        "add {o1}, 64",
        "add {o2}, 64",
        "add {o3}, 64",
        "add {o4}, 64",
        "add {o5}, 64",
        "dec {rcnt}",
        "jnz 2b",
        // Row 8: if last pair -> single epilogue; else overlap row 8 finish with next pair row 0
        "dec {pcnt}",
        "jz 4f",
        "add {inp}, 6336",
        band12_steady!(),
        "add {o0}, 2944",
        "add {o1}, 2944",
        "add {o2}, 2944",
        "add {o3}, 2944",
        "add {o4}, 2944",
        "add {o5}, 2944",
        "lea {pf}, [{inp} + 6848]",
        "cmp {pcnt}, 1",
        "cmove {pf}, {pf_last}",
        "jmp 3b",
        // Single epilogue: (m = pairs - 1, row = 8)
        "4:",
        "vpaddw zmm22, zmm12, zmm16",
        "vpermb zmm26, zmm20, zmm4",
        "vpaddw zmm23, zmm13, zmm17",
        "vpermb zmm20, zmm20, zmm5",
        "vpaddw zmm24, zmm14, zmm18",
        "prefetcht0 [{pf}]",
        "vpaddw zmm25, zmm15, zmm19",
        "vpermb zmm27, zmm21, zmm8",
        "vpmulhrsw zmm28, zmm22, zmm11",
        "vpermb zmm21, zmm21, zmm9",
        "vpmulhrsw zmm29, zmm23, zmm11",
        "vpunpcklbw zmm30, zmm26, zmm20",
        "vpunpckhbw zmm20, zmm26, zmm20",
        "vpunpcklbw zmm26, zmm27, zmm21",
        "vpunpckhbw zmm21, zmm27, zmm21",
        "vpaddw zmm27, zmm30, zmm26",
        "vpsubw zmm26, zmm30, zmm26",
        "vpmulhrsw zmm30, zmm24, zmm11",
        "vpmulhrsw zmm31, zmm25, zmm11",
        "vpmullw zmm28, zmm28, zmm10",
        "vpaddw zmm16, zmm16, zmm27",
        "vpaddw zmm27, zmm12, zmm27",
        "vmovdqa64 zmmword ptr [{o1}], zmm27",
        "vpmullw zmm29, zmm29, zmm10",
        "vpsubw zmm12, zmm12, zmm16",
        "vmovdqa64 zmmword ptr [{o2}], zmm12",
        "vpaddw zmm17, zmm17, zmm26",
        "vpaddw zmm26, zmm13, zmm26",
        "vmovdqa64 zmmword ptr [{o5}], zmm26",
        "vpsubw zmm13, zmm13, zmm17",
        "vmovdqa64 zmmword ptr [{o3}], zmm13",
        "prefetcht0 [{pf} + 1728]",
        "vpaddw zmm26, zmm20, zmm21",
        "vpsubw zmm27, zmm20, zmm21",
        "vpsubw zmm22, zmm22, zmm28",
        "vmovdqa64 zmmword ptr [{o0}], zmm22",
        "vpmullw zmm30, zmm30, zmm10",
        "vpsubw zmm23, zmm23, zmm29",
        "vmovdqa64 zmmword ptr [{o4}], zmm23",
        "vpmullw zmm31, zmm31, zmm10",
        "vpaddw zmm18, zmm18, zmm26",
        "prefetcht0 [{pf} + 3456]",
        "vpaddw zmm26, zmm14, zmm26",
        "vmovdqa64 zmmword ptr [{o1} + 1728], zmm26",
        "vpsubw zmm14, zmm14, zmm18",
        "vmovdqa64 zmmword ptr [{o2} + 1728], zmm14",
        "vpaddw zmm19, zmm19, zmm27",
        "vpaddw zmm27, zmm15, zmm27",
        "vmovdqa64 zmmword ptr [{o5} + 1728], zmm27",
        "vpsubw zmm15, zmm15, zmm19",
        "vmovdqa64 zmmword ptr [{o3} + 1728], zmm15",
        "prefetcht0 [{pf} + 5184]",
        "vpsubw zmm24, zmm24, zmm30",
        "vmovdqa64 zmmword ptr [{o0} + 1728], zmm24",
        "vpsubw zmm25, zmm25, zmm31",
        "vmovdqa64 zmmword ptr [{o4} + 1728], zmm25",
        inp = inout(reg) inp => _,
        pf = inout(reg) lut_r0 => _,
        rcnt = inout(reg) lut_r12 => _,
        cv = in(reg) cv,
        pf_last = in(reg) pf_last,
        pcnt = inout(reg) pairs => _,
        o0 = inout(reg) o0 => _,
        o1 = inout(reg) o1 => _,
        o2 = inout(reg) o2 => _,
        o3 = inout(reg) o3 => _,
        o4 = inout(reg) o4 => _,
        o5 = inout(reg) o5 => _,
        out("zmm0") _, out("zmm1") _, out("zmm2") _, out("zmm3") _,
        out("zmm4") _, out("zmm5") _, out("zmm6") _, out("zmm7") _,
        out("zmm8") _, out("zmm9") _, out("zmm10") _, out("zmm11") _,
        out("zmm12") _, out("zmm13") _, out("zmm14") _, out("zmm15") _,
        out("zmm16") _, out("zmm17") _, out("zmm18") _, out("zmm19") _,
        out("zmm20") _, out("zmm21") _, out("zmm22") _, out("zmm23") _,
        out("zmm24") _, out("zmm25") _, out("zmm26") _, out("zmm27") _,
        out("zmm28") _, out("zmm29") _, out("zmm30") _, out("zmm31") _,
        options(nostack),
    );
}

/// Odd-`H` prefix quarter fallback (kept cold so even-`H` callers like `H = 16` never spill `bv`
/// or compile `run_rows!` / `asm!(bv)`).
#[cold]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn r3pair_prefix_quarter_odd<const Q: u16, const H: usize>(
    idx: *const crate::simd::transpose_f162::SmsR3PairIndex32,
    wbuf: *mut i16,
    k: usize,
    t: &Tables,
) {
    let c = C {
        q: bc(&t.qd),
        om: bc(&t.om[0]),
        omp: bc(&t.om[1]),
    };
    let mut bv = bc(&t.bv);
    for band in 0..core::hint::black_box(3usize) {
        let lut = SMS_JOINT_R0_LUT
            .0
            .get_unchecked(band)
            .get_unchecked(k)
            .as_ptr() as *const u8;
        let l = |r: usize, ab: usize| {
            _mm512_load_si512(lut.add(64 * (r * 2 + ab)) as *const __m512i)
        };
        let (l000, l001) = (l(0, 0), l(0, 1));
        let pair_band = SMS_R3PAIR_BYTE_LUT.0.get_unchecked(band).get_unchecked(k);
        let pair_b = |r: usize, s: usize, lh: usize| {
            _mm512_load_si512(pair_band[r][s][lh].as_ptr().cast())
        };
        let (a1_lo, a1_hi, b1_lo, b1_hi) = (pair_b(0, 0, 0), pair_b(0, 0, 1), pair_b(0, 1, 0), pair_b(0, 1, 1));
        let (a2_lo, a2_hi, b2_lo, b2_hi) = (pair_b(1, 0, 0), pair_b(1, 0, 1), pair_b(1, 1, 0), pair_b(1, 1, 1));

        core::arch::asm!("/* {0} */", inout(zmm_reg) bv, options(pure, nomem, nostack, preserves_flags));
        const R12_OFF: usize = core::mem::offset_of!(crate::simd::transpose_f162::SmsR3PairIndex32, r12);
        const IDX_SZ: usize = core::mem::size_of::<crate::simd::transpose_f162::SmsR3PairIndex32>();
        const { assert!(R12_OFF == 1728 && IDX_SZ == 3456); }
        macro_rules! run_rows {
            ($red04:expr) => {{
                let bs = r3pair_blk_vecs(H);
                let pairs = H / 2;
                if pairs > 0 {
                    let base_i = 9 * band;
                    for m in 0..core::hint::black_box(pairs) {
                        let h_a = 2 * m;
                        let p_pair = idx.add(h_a).cast::<u8>().add(64 * base_i);
                        let bp_a = wbuf.add(32 * (27 * h_a + base_i));
                        let (nh, nbase) = if m + 1 < pairs {
                            (h_a + 2, base_i)
                        } else if band + 1 < 3 {
                            (0, 9 * (band + 1))
                        } else {
                            (0, 0)
                        };
                        let np_pair = idx.add(nh).cast::<i8>().add(64 * nbase);
                        for off in 0..9usize {
                            let po = 64 * off;
                            let pp = p_pair.add(po);
                            let npp = np_pair.add(po);
                            _mm_prefetch::<_MM_HINT_T0>(npp);
                            _mm_prefetch::<_MM_HINT_T0>(npp.add(R12_OFF));
                            _mm_prefetch::<_MM_HINT_T0>(npp.add(IDX_SZ));
                            _mm_prefetch::<_MM_HINT_T0>(npp.add(IDX_SZ + R12_OFF));
                            let r1 = _mm512_load_si512(pp.add(R12_OFF) as *const __m512i);
                            let r2 = _mm512_load_si512(pp.add(IDX_SZ + R12_OFF) as *const __m512i);

                            let lo = _mm512_permutexvar_epi8(r1, a1_lo);
                            let hi = _mm512_permutexvar_epi8(r1, a1_hi);
                            let a1_a = _mm512_unpacklo_epi8(lo, hi);
                            let a1_b = _mm512_unpackhi_epi8(lo, hi);

                            let lo = _mm512_permutexvar_epi8(r2, a2_lo);
                            let hi = _mm512_permutexvar_epi8(r2, a2_hi);
                            let a2_a = _mm512_unpacklo_epi8(lo, hi);
                            let a2_b = _mm512_unpackhi_epi8(lo, hi);

                            let t0_a = _mm512_add_epi16(a1_a, a2_a);
                            let d0_a = _mm512_sub_epi16(a1_a, a2_a);
                            let t0_b = _mm512_add_epi16(a1_b, a2_b);
                            let d0_b = _mm512_sub_epi16(a1_b, a2_b);

                            let lo = _mm512_permutexvar_epi8(r1, b1_lo);
                            let hi = _mm512_permutexvar_epi8(r1, b1_hi);
                            let b1_a = _mm512_unpacklo_epi8(lo, hi);
                            let b1_b = _mm512_unpackhi_epi8(lo, hi);

                            let lo = _mm512_permutexvar_epi8(r2, b2_lo);
                            let hi = _mm512_permutexvar_epi8(r2, b2_hi);
                            let b2_a = _mm512_unpacklo_epi8(lo, hi);
                            let b2_b = _mm512_unpackhi_epi8(lo, hi);

                            let t1_a = _mm512_add_epi16(b1_a, b2_a);
                            let d1_a = _mm512_sub_epi16(b1_a, b2_a);
                            let t1_b = _mm512_add_epi16(b1_b, b2_b);
                            let d1_b = _mm512_sub_epi16(b1_b, b2_b);

                            macro_rules! emit_half {
                                ($r0_ptr:expr, $bp:expr, $t0:expr, $t1:expr, $d0:expr, $d1:expr) => {{
                                    let nx = _mm512_load_si512($r0_ptr as *const __m512i);
                                    let ny = _mm512_srli_epi16::<4>(nx);
                                    let x = _mm512_permutexvar_epi8(nx, l000);
                                    let y = _mm512_permutexvar_epi8(ny, l001);
                                    let a0 = _mm512_add_epi16(x, y);
                                    let b0 = _mm512_sub_epi16(x, y);
                                    let mut u0 = _mm512_add_epi16(a0, $t0);
                                    if $red04 {
                                        u0 = _mm512_sub_epi16(u0, _mm512_mullo_epi16(_mm512_mulhrs_epi16(u0, bv), c.q));
                                    }
                                    st($bp, off, u0);
                                    st($bp, off + bs, _mm512_add_epi16(a0, $t1));
                                    st($bp, off + 2 * bs, _mm512_sub_epi16(a0, _mm512_add_epi16($t0, $t1)));
                                    let mut v0 = _mm512_add_epi16(b0, $d0);
                                    if $red04 {
                                        v0 = _mm512_sub_epi16(v0, _mm512_mullo_epi16(_mm512_mulhrs_epi16(v0, bv), c.q));
                                    }
                                    st($bp, off + 3 * bs, _mm512_sub_epi16(b0, _mm512_add_epi16($d0, $d1)));
                                    st($bp, off + 4 * bs, v0);
                                    st($bp, off + 5 * bs, _mm512_add_epi16(b0, $d1));
                                }};
                            }
                            emit_half!(pp, bp_a, t0_a, t1_a, d0_a, d1_a);
                            emit_half!(pp.add(IDX_SZ), bp_a.add(32 * 27), t0_b, t1_b, d0_b, d1_b);
                        }
                    }
                }
                if H & 1 != 0 {
                    let dup_lo = _mm512_load_si512(DUP_LO_BYTES.0.as_ptr().cast());
                    let dup_hi = _mm512_load_si512(DUP_HI_BYTES.0.as_ptr().cast());
                    let hi_mask: __mmask64 = 0xAAAA_AAAA_AAAA_AAAAu64;
                    let h = H - 1;
                    let ip0 = core::ptr::addr_of!((*idx.add(h)).r0).cast::<u8>();
                    let ip12 = core::ptr::addr_of!((*idx.add(h)).r12).cast::<u8>();
                    let bp = wbuf.add(32 * 27 * h);
                    for off in 0..9usize {
                        let i = 9 * band + off;
                        let nx = ldb(ip0, i);
                        let ny = _mm512_srli_epi16::<4>(nx);
                        let raw = _mm512_load_si512(ip12.add(64 * i) as *const __m512i);
                        let n1 = _mm512_permutexvar_epi8(dup_lo, raw);
                        let n2 = _mm512_permutexvar_epi8(dup_hi, raw);
                        let x = _mm512_permutexvar_epi8(nx, l000);
                        let y = _mm512_permutexvar_epi8(ny, l001);
                        let a0 = _mm512_add_epi16(x, y);
                        let b0 = _mm512_sub_epi16(x, y);
                        let a1 = _mm512_mask_permutexvar_epi8(_mm512_permutexvar_epi8(n1, a1_lo), hi_mask, n1, a1_hi);
                        let b1 = _mm512_mask_permutexvar_epi8(_mm512_permutexvar_epi8(n1, b1_lo), hi_mask, n1, b1_hi);
                        let a2 = _mm512_mask_permutexvar_epi8(_mm512_permutexvar_epi8(n2, a2_lo), hi_mask, n2, a2_hi);
                        let b2 = _mm512_mask_permutexvar_epi8(_mm512_permutexvar_epi8(n2, b2_lo), hi_mask, n2, b2_hi);

                        let t0 = _mm512_add_epi16(a1, a2);
                        let t1 = _mm512_add_epi16(b1, b2);
                        let d0 = _mm512_sub_epi16(a1, a2);
                        let d1 = _mm512_sub_epi16(b1, b2);
                        let mut u0 = _mm512_add_epi16(a0, t0);
                        let u1 = _mm512_add_epi16(a0, t1);
                        let u2 = _mm512_sub_epi16(a0, _mm512_add_epi16(t0, t1));
                        let mut v0 = _mm512_add_epi16(b0, d0);
                        let v1 = _mm512_add_epi16(b0, d1);
                        let v2 = _mm512_sub_epi16(b0, _mm512_add_epi16(d0, d1));
                        if $red04 {
                            u0 = _mm512_sub_epi16(u0, _mm512_mullo_epi16(_mm512_mulhrs_epi16(u0, bv), c.q));
                            v0 = _mm512_sub_epi16(v0, _mm512_mullo_epi16(_mm512_mulhrs_epi16(v0, bv), c.q));
                        }
                        st(bp, i, u0);
                        st(bp, i + bs, u1);
                        st(bp, i + 2 * bs, u2);
                        st(bp, i + 3 * bs, v2);
                        st(bp, i + 4 * bs, v0);
                        st(bp, i + 5 * bs, v1);
                    }
                }
            }};
        }
        if band != 0 {
            run_rows!(true);
        } else {
            run_rows!(false);
            let r0m = BAND0_ROW0_BARRETT[k];
            if r0m != 0 {
                let bs = r3pair_blk_vecs(H);
                for h in 0..H {
                    let bp = wbuf.add(32 * 27 * h);
                    let v0 = _mm512_load_si512(bp.add(32 * (4 * bs)) as *const __m512i);
                    st(bp, 4 * bs, _mm512_sub_epi16(v0, _mm512_mullo_epi16(_mm512_mulhrs_epi16(v0, bv), c.q)));
                    if r0m & 1 != 0 {
                        let u0 = _mm512_load_si512(bp as *const __m512i);
                        st(bp, 0, _mm512_sub_epi16(u0, _mm512_mullo_epi16(_mm512_mulhrs_epi16(u0, bv), c.q)));
                        let v1 = _mm512_load_si512(bp.add(32 * (5 * bs)) as *const __m512i);
                        st(bp, 5 * bs, _mm512_sub_epi16(v1, _mm512_mullo_epi16(_mm512_mulhrs_epi16(v1, bv), c.q)));
                    }
                }
            }
        }
    }
}

/// Prefix stage for quarter `k` across all three bands (`band = 0, 1, 2`).
/// For even `H > 0`, delegates directly to `r3pair_band0_run` + rolled `BAND0_ROW0_BARRETT` +
/// `r3pair_band12_run`, avoiding any `bv` spills or unrolled 2.4 KiB Barrett codegen.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn r3pair_prefix_quarter<const Q: u16, const H: usize>(
    idx: *const crate::simd::transpose_f162::SmsR3PairIndex32,
    wbuf: *mut i16,
    k: usize,
    t: &Tables,
) {
    if H % 2 == 0 && H > 0 {
        let bs = r3pair_blk_vecs(H);
        let blk_bytes = 64 * bs;
        let lut0_r0 = SMS_JOINT_R0_LUT.0.get_unchecked(0).get_unchecked(k).as_ptr() as *const u8;
        let lut0_r12 = SMS_R3PAIR_BYTE_LUT.0.get_unchecked(0).get_unchecked(k).as_ptr() as *const u8;
        r3pair_band0_run(idx, wbuf, lut0_r0, lut0_r12, H / 2, blk_bytes);
        let r0m = *BAND0_ROW0_BARRETT.get_unchecked(k);
        if r0m != 0 {
            let bv = bc(&t.bv);
            let qv = bc(&t.qd);
            let h_lim = core::hint::black_box(H);
            if r0m & 1 != 0 {
                for h in 0..h_lim {
                    let bp = wbuf.add(32 * 27 * h);
                    let v0 = _mm512_load_si512(bp.add(32 * (4 * bs)) as *const __m512i);
                    st(bp, 4 * bs, _mm512_sub_epi16(v0, _mm512_mullo_epi16(_mm512_mulhrs_epi16(v0, bv), qv)));
                    let u0 = _mm512_load_si512(bp as *const __m512i);
                    st(bp, 0, _mm512_sub_epi16(u0, _mm512_mullo_epi16(_mm512_mulhrs_epi16(u0, bv), qv)));
                    let v1 = _mm512_load_si512(bp.add(32 * (5 * bs)) as *const __m512i);
                    st(bp, 5 * bs, _mm512_sub_epi16(v1, _mm512_mullo_epi16(_mm512_mulhrs_epi16(v1, bv), qv)));
                }
            } else {
                for h in 0..h_lim {
                    let bp = wbuf.add(32 * 27 * h);
                    let v0 = _mm512_load_si512(bp.add(32 * (4 * bs)) as *const __m512i);
                    st(bp, 4 * bs, _mm512_sub_epi16(v0, _mm512_mullo_epi16(_mm512_mulhrs_epi16(v0, bv), qv)));
                }
            }
        }
        let cv = t.cv.as_ptr().cast();
        for band in 1..3usize {
            let lut_r0 = SMS_JOINT_R0_LUT.0.get_unchecked(band).get_unchecked(k).as_ptr() as *const u8;
            let lut_r12 = SMS_R3PAIR_BYTE_LUT.0.get_unchecked(band).get_unchecked(k).as_ptr() as *const u8;
            r3pair_band12_run(idx, wbuf, lut_r0, lut_r12, cv, band, H / 2, blk_bytes);
        }
    } else {
        r3pair_prefix_quarter_odd::<Q, H>(idx, wbuf, k, t);
    }
}

/// Synchronous (`ahead.is_null()`) fallback kept out-of-line so the hot two-buffer `commit_roles`
/// loop has zero `!ahead` branches or inline `tail27_sms_run` / `SMS_TWIDDLES` footprint.
#[cold]
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn ntt_bin_batch32_r3pair_source_sync<
    const Q: u16,
    const H: usize,
    const FUSED: bool,
    S: SliceSink<H>,
    F: FnMut(*mut crate::simd::transpose_f162::SmsR3PairIndex32),
>(
    idx: *mut crate::simd::transpose_f162::SmsR3PairIndex32,
    wbuf: *mut i16,
    sink: &mut S,
    fill_all: &mut F,
    t: &Tables,
) {
    let blk_elems = 32 * r3pair_blk_vecs(H);
    for k in 0..4usize {
        if FUSED && k == 0 {
            fill_all(idx);
        }
        r3pair_prefix_quarter::<Q, H>(idx, wbuf, k, t);
        let tail_blocks = core::hint::black_box(6usize);
        for j in 0..tail_blocks {
            let kk = 6 * k + j;
            let (t4, t56) = (
                SMS_BAND_T4.band_ptr(j),
                SMS_TW56.block_ptr(kk),
            );
            // Block j of the H lockstep batches: H consecutive blocks, transformed in place by
            // one run of the block's leaf (Q == 9721 and SPARSE512 are asserted above).
            let bpj = wbuf.add(32 * r3pair_blk_vecs(H) * j);
            let has_next = j + 1 < 6;
            let next_bp = if has_next {
                wbuf.add(32 * r3pair_blk_vecs(H) * (j + 1))
            } else {
                bpj.add(27 * 32 * (H - 1))
            };
            let kind = if j == 0 { 1usize } else if j == 4 { 2usize } else { 0usize };
            let tw_inc = if has_next && H >= 9 { 384usize } else { 0usize };
            tail27_sms_run(bpj, H, kind | tw_inc, t4, t56, next_bp);
        }
        for j in 0..6usize {
            sink.rows_blk(6 * k + j, wbuf.add(blk_elems * j));
        }
    }
}

/// Batch-fill variant of [`ntt_bin_batch32_r3pair_source`]: invokes `fill_all(idx)` once per
/// step when `FUSED && k == 0` instead of `H` separate per-batch callbacks.
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
pub(crate) unsafe fn ntt_bin_batch32_r3pair_source_batch<
    const Q: u16,
    const H: usize,
    const FUSED: bool,
    const SPARSE512: bool,
    S: SliceSink<H>,
    F: FnMut(*mut crate::simd::transpose_f162::SmsR3PairIndex32),
>(
    idx: *mut crate::simd::transpose_f162::SmsR3PairIndex32,
    wbuf: *mut i16,
    sink: &mut S,
    fill_all: &mut F,
) {
    assert!(
        Q == 9721 && SPARSE512,
        "private joint producer is only the fixed packed-binary path"
    );
    let t = tables::<Q>();
    let ahead = sink.ahead();
    if ahead.is_null() {
        ntt_bin_batch32_r3pair_source_sync::<Q, H, FUSED, S, F>(idx, wbuf, sink, fill_all, t);
        return;
    }
    let wbufs = [wbuf, ahead];
    let blk_elems = 32 * r3pair_blk_vecs(H);
    let mut stage = if sink.primed() { 1usize } else { 0 };
    loop {
        let k = stage & 3;
        let cur_w = wbufs[k & 1];
        if FUSED && k == 0 {
            fill_all(idx);
        }
        r3pair_prefix_quarter::<Q, H>(idx, cur_w, k, t);
        sink.post_tails(k, cur_w);
        if (1..4).contains(&stage) {
            sink.await_tails(stage - 1);
            let prev_w = wbufs[(stage - 1) & 1];
            let base_blk = 6 * (stage - 1);
            for j in 0..6usize {
                sink.rows_blk(base_blk + j, prev_w.add(blk_elems * j));
            }
        }
        if stage == 3 && sink.prime() {
            stage = 4;
            continue;
        }
        if stage >= 3 {
            sink.await_tails(3);
            let last_w = wbufs[1];
            for j in 0..6usize {
                sink.rows_blk(18 + j, last_w.add(blk_elems * j));
            }
            break;
        }
        stage += 1;
    }
}

#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
pub(crate) unsafe fn ntt_bin_batch32_r3pair_source<
    const Q: u16,
    const H: usize,
    const FUSED: bool,
    const SPARSE512: bool,
    S: SliceSink<H>,
    F: FnMut(usize, *mut crate::simd::transpose_f162::SmsR3PairIndex32),
>(
    idx: *mut crate::simd::transpose_f162::SmsR3PairIndex32,
    wbuf: *mut i16,
    sink: &mut S,
    fill: &mut F,
) {
    assert!(
        Q == 9721 && SPARSE512,
        "private joint producer is only the fixed packed-binary path"
    );
    if !FUSED {
        for h in 0..H {
            fill(h, idx.add(h));
            if h & 1 == 1 {
                pack_r12_pair(idx.add(h - 1), idx.add(h));
            }
        }
    }
    let mut fill_all = |dst_idx: *mut crate::simd::transpose_f162::SmsR3PairIndex32| {
        for h in 0..core::hint::black_box(H) {
            fill(h, dst_idx.add(h));
        }
    };
    ntt_bin_batch32_r3pair_source_batch::<Q, H, FUSED, SPARSE512, S, _>(idx, wbuf, sink, &mut fill_all);
}

/// Tail block `j` (of six) of quarter `k` for the `H` lockstep batches staged at `wbuf`, with
/// `has_next` indicating whether this thread immediately executes block `j + 1` next (enabling
/// exact pad-skipping `bp_{j+1}[0]` and paced `SMS_TW56[kk + 1]` cross-block prefetches, while
/// clamping to already-hot lines on the last block of a claim to prevent pad/OOB/cross-HT RFOs).
#[inline(never)]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
pub(crate) unsafe fn r3pair_tail_block_next<const H: usize>(
    wbuf: *mut i16,
    k: usize,
    j: usize,
    has_next: bool,
) {
    let kk = 6 * k + j;
    let (t4, t56) = (
        SMS_BAND_T4.band_ptr(j),
        SMS_TW56.block_ptr(kk),
    );
    let bpj = wbuf.add(32 * r3pair_blk_vecs(H) * j);
    let prefetch_next = has_next && j + 1 < 6;
    let next_bp = if prefetch_next {
        wbuf.add(32 * r3pair_blk_vecs(H) * (j + 1))
    } else {
        bpj.add(27 * 32 * (H - 1))
    };
    let kind = if j == 0 { 1usize } else if j == 4 { 2usize } else { 0usize };
    let tw_inc = if prefetch_next && H >= 9 { 384usize } else { 0usize };
    tail27_sms_run(bpj, H, kind | tw_inc, t4, t56, next_bp);
}

/// Tail block `j` (of six) of quarter `k` for the `H` lockstep batches staged at `wbuf`: what
/// [`ntt_bin_batch32_r3pair_source`] runs for that block between its prefix and its sink, for a
/// sink that has the blocks transformed itself ([`SliceSink::post_tails`]).
#[inline(always)]
pub(crate) unsafe fn r3pair_tail_block<const H: usize>(wbuf: *mut i16, k: usize, j: usize) {
    r3pair_tail_block_next::<H>(wbuf, k, j, false);
}

#[cfg(test)]
mod sms_r3pair_source_guards {
    use super::*;
    use crate::fields::scalar::B128;
    use crate::simd::transpose_f162::{
        slice_b128_cols16_into, slice_b128_cols16_r3pair_into, SmsR3PairIndex32,
    };
    #[repr(C, align(64))]
    struct Out([i16; 648 * 32]);
    struct Collect<const H: usize> {
        output: Vec<Out>,
        next: usize,
    }
    impl<const H: usize> SliceSink<H> for Collect<H> {
        unsafe fn rows(&mut self, blk: usize, w: [*const i16; H], r0: usize, r1: usize) {
            assert_eq!(blk, self.next);
            self.next += 1;
            assert_eq!((r0, r1), (0, 27));
            for h in 0..H {
                for i in r0..r1 {
                    core::ptr::copy_nonoverlapping(
                        w[h].add(32 * i),
                        self.output[h].0.as_mut_ptr().add((27 * blk + i) * 32),
                        32,
                    );
                }
            }
        }
    }
    unsafe fn check<const H: usize, const FUSED: bool>() {
        let poison = _mm512_set1_epi32(0x1759acf3);
        let mut state = 0x531789fdd8712ac3u128;
        for fixture in 0..20 {
            let mut old: Vec<BinaryIndex32> = (0..H)
                .map(|_| BinaryIndex32 {
                    rows: [[0; 64]; 162],
                })
                .collect();
            let mut joint: Vec<SmsR3PairIndex32> = (0..H)
                .map(|_| SmsR3PairIndex32 {
                    r0: [[0; 32]; 27],
                    r12: [[[0; 32]; 2]; 27],
                })
                .collect();
            for h in 0..H {
                let mut columns = [[B128(0); 8]; 16];
                for lane in 0..32 {
                    let col = lane / 2;
                    let e = lane % 2;
                    if fixture < 16 {
                        let bit = fixture * 32 + lane;
                        columns[col][4 * e + bit % 4].0 = 1u128 << (bit / 4);
                    } else {
                        for word in 0..4 {
                            state ^= state << 13;
                            state ^= state >> 7;
                            state ^= state << 17;
                            columns[col][4 * e + word].0 = match fixture {
                                16 => 0,
                                17 => u128::MAX,
                                18 => {
                                    if (h + lane + word) & 1 == 0 {
                                        u128::MAX
                                    } else {
                                        0
                                    }
                                }
                                _ => state,
                            };
                        }
                    }
                }
                let ptrs = core::array::from_fn(|i| columns[i].as_ptr());
                slice_b128_cols16_into(&ptrs, &mut old[h]);
                slice_b128_cols16_r3pair_into(&ptrs, &mut joint[h]);
            }
            let mut ib: Vec<BinaryIndex32> = (0..H)
                .map(|_| BinaryIndex32 {
                    rows: [[0x75; 64]; 162],
                })
                .collect();
            let mut ij: Vec<SmsR3PairIndex32> = (0..H)
                .map(|_| SmsR3PairIndex32 {
                    r0: [[0x7531; 32]; 27],
                    r12: [[[0x31; 32]; 2]; 27],
                })
                .collect();
            let mut wb = vec![poison; 6 * r3pair_blk_vecs(H) + 2];
            let mut wj = vec![poison; 6 * r3pair_blk_vecs(H) + 2];
            let mut expected = Collect::<H> {
                output: (0..H).map(|_| Out([0; 648 * 32])).collect(),
                next: 0,
            };
            let mut got = Collect::<H> {
                output: (0..H).map(|_| Out([0; 648 * 32])).collect(),
                next: 0,
            };
            let mut bnext = 0;
            let mut jnext = 0;
            ntt_bin_batch32_batched_source::<9721, H, FUSED, true, _, _>(
                ib.as_mut_ptr(),
                wb.as_mut_ptr().add(1).cast(),
                &mut expected,
                &mut |h, out| {
                    assert_eq!(h, bnext);
                    bnext += 1;
                    core::ptr::copy_nonoverlapping(&old[h], out, 1);
                },
            );
            ntt_bin_batch32_r3pair_source::<9721, H, FUSED, true, _, _>(
                ij.as_mut_ptr(),
                wj.as_mut_ptr().add(1).cast(),
                &mut got,
                &mut |h, out| {
                    assert_eq!(h, jnext);
                    jnext += 1;
                    core::ptr::copy_nonoverlapping(&joint[h], out, 1); if FUSED && h & 1 == 1 { pack_r12_pair(out.sub(1), out); }
                },
            );
            assert_eq!((bnext, jnext, expected.next, got.next), (H, H, 24, 24));
            for h in 0..H {
                for (i, (&a, &b)) in got.output[h]
                    .0
                    .iter()
                    .zip(&expected.output[h].0)
                    .enumerate()
                {
                    assert!((a as i64).abs() <= SMS_SOURCE_BOUND, "bound {a}");
                    assert_eq!(
                        (a as i32 - b as i32).rem_euclid(9721),
                        0,
                        "fixture={fixture} H={H} fused={FUSED} h={h} i={i}"
                    );
                }
            }
            for w in [&wb, &wj] {
                assert_eq!(_mm512_cmpeq_epi32_mask(w[0], poison), u16::MAX);
                assert_eq!(_mm512_cmpeq_epi32_mask(w[w.len() - 1], poison), u16::MAX);
            }
        }
    }
    #[test]
    fn sms_r3pair_source_all512basis_residues_bound() {
        unsafe {
            check::<1, true>();
            check::<2, true>();
            check::<3, true>();
            check::<4, true>();
            check::<8, true>();
            check::<16, true>();
            check::<1, false>();
            check::<2, false>();
            check::<3, false>();
            check::<4, false>();
            check::<8, false>();
            check::<16, false>();
        }
    }

    #[test]
    fn r3pair_band12_swp_bit_exact_against_reference() {
        unsafe {
            let t = tables::<9721>();
            let bv = barrett_v(9721) as i32;
            let barrett = |x: i16| -> i16 {
                let q = ((x as i32 * bv + (1 << 14)) >> 15) as i16;
                x.wrapping_sub(q.wrapping_mul(9721))
            };
            let mut st = 0x51a9_c3f7_84d2_10e3u64;
            let mut next = || {
                st ^= st << 13;
                st ^= st >> 7;
                st ^= st << 17;
                st
            };
            for &h_cnt in &[2usize, 4, 8, 16] {
                let bs = r3pair_blk_vecs(h_cnt);
                let mut idx: Vec<crate::simd::transpose_f162::SmsR3PairIndex32> =
                    (0..h_cnt).map(|_| core::mem::zeroed()).collect();
                for m in 0..h_cnt / 2 {
                    for row in 0..27 {
                        for lane in 0..32 {
                            let b0 = ((next() & 15) | ((next() & 15) << 4)) as u16;
                            idx[2 * m].r0[row][lane] = b0 | ((b0 | 16) << 8);
                            let b1 = ((next() & 15) | ((next() & 15) << 4)) as u16;
                            idx[2 * m + 1].r0[row][lane] = b1 | ((b1 | 16) << 8);
                        }
                        for b in 0..64 {
                            idx[2 * m].r12[row][b / 32][b % 32] = (next() & 63) as u8;
                            idx[2 * m + 1].r12[row][b / 32][b % 32] = (next() & 63) as u8;
                        }
                    }
                }
                let sentinel = _mm512_set1_epi32(0x5a3c_1f2e_u32 as i32);
                for k in 0..4usize {
                    for band in 1..=2usize {
                        let mut got = vec![sentinel; 6 * bs + 2];
                        r3pair_band12_run(
                            idx.as_ptr(),
                            got.as_mut_ptr().add(1).cast::<i16>(),
                            SMS_JOINT_R0_LUT.0[band][k].as_ptr() as *const u8,
                            SMS_R3PAIR_BYTE_LUT.0[band][k].as_ptr() as *const u8,
                            t.cv.as_ptr().cast(),
                            band,
                            h_cnt / 2,
                            64 * bs,
                        );
                        assert_eq!(_mm512_cmpeq_epi32_mask(got[0], sentinel), u16::MAX);
                        assert_eq!(_mm512_cmpeq_epi32_mask(got[got.len() - 1], sentinel), u16::MAX);
                        let got_i16 = core::slice::from_raw_parts(
                            got.as_ptr().add(1).cast::<i16>(),
                            6 * bs * 32,
                        );
                        let r0_lut = &SMS_JOINT_R0_LUT.0[band][k];
                        let pair_lut = &SMS_R3PAIR_LUT.0[band][k];
                        for m in 0..h_cnt / 2 {
                            for off in 0..9usize {
                                let row = 9 * band + off;
                                let r1_bytes = core::slice::from_raw_parts(
                                    idx[2 * m].r12[row].as_ptr().cast::<u8>(),
                                    64,
                                );
                                let r2_bytes = core::slice::from_raw_parts(
                                    idx[2 * m + 1].r12[row].as_ptr().cast::<u8>(),
                                    64,
                                );
                                for half in 0..2usize {
                                    let h = 2 * m + half;
                                    let r0_words = &idx[h].r0[row];
                                    for lane in 0..32usize {
                                        let blk4 = lane / 8;
                                        let in8 = lane % 8;
                                        let byte_idx = 16 * blk4 + 8 * half + in8;
                                        let idx1 = r1_bytes[byte_idx] as usize;
                                        let idx2 = r2_bytes[byte_idx] as usize;
                                        let a1 = pair_lut[0][0][idx1];
                                        let b1 = pair_lut[0][1][idx1];
                                        let a2 = pair_lut[1][0][idx2];
                                        let b2 = pair_lut[1][1][idx2];
                                        let t0 = a1.wrapping_add(a2);
                                        let d0 = a1.wrapping_sub(a2);
                                        let t1 = b1.wrapping_add(b2);
                                        let d1 = b1.wrapping_sub(b2);
                                        let r0_w = r0_words[lane] as usize;
                                        let nx0 = r0_w & 63;
                                        let nx1 = (r0_w >> 8) & 63;
                                        let ny0 = (r0_w >> 4) & 63;
                                        let ny1 = (r0_w >> 12) & 63;
                                        let x = i16::from_le_bytes([
                                            r0_lut[0][nx0],
                                            r0_lut[0][nx1],
                                        ]);
                                        let y = i16::from_le_bytes([
                                            r0_lut[1][ny0],
                                            r0_lut[1][ny1],
                                        ]);
                                        let a0 = x.wrapping_add(y);
                                        let b0 = x.wrapping_sub(y);
                                        let want = [
                                            barrett(a0.wrapping_add(t0)),
                                            a0.wrapping_add(t1),
                                            a0.wrapping_sub(t0.wrapping_add(t1)),
                                            b0.wrapping_sub(d0.wrapping_add(d1)),
                                            barrett(b0.wrapping_add(d0)),
                                            b0.wrapping_add(d1),
                                        ];
                                        for j in 0..6usize {
                                            let pos = 32 * (j * bs + 27 * h + row) + lane;
                                            assert_eq!(
                                                got_i16[pos], want[j],
                                                "H={h_cnt} k={k} band={band} h={h} row={row} j={j} lane={lane}"
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod sms_r3pair_lut_guards {
    use super::*;
    #[test]
    fn all_public_pair_entries_match_field_identities_and_bounds() {
        let old = sms_band_lut();
        assert_eq!((7796i64 * 7796 + 7796 + 1) % 9721, 0);
        for band in 0..3 {
            for k in 0..4 {
                for rr in 0..2 {
                    for n in 0..64 {
                        let x = (n & 1) | ((n >> 1) & 2) | ((n >> 2) & 4);
                        let y = ((n >> 1) & 1) | ((n >> 2) & 2) | ((n >> 3) & 4);
                        let tx = 12 * k + if rr == 0 { 3 } else { 2 };
                        let ty = 12 * k + if rr == 0 { 4 } else { 5 };
                        let read = |t: usize, i: usize| {
                            (old.0[band][t][i] as u16 | ((old.0[band][t][16 + i] as u16) << 8))
                                as i16 as i32
                        };
                        let vx = read(tx, x);
                        let vy = read(ty, y);
                        let a = SMS_R3PAIR_LUT.0[band][k][rr][0][n] as i32;
                        let b = SMS_R3PAIR_LUT.0[band][k][rr][1][n] as i32;
                        assert_eq!((a - vx - vy).rem_euclid(9721), 0);
                        assert_eq!((b - 7796 * vx - 1924 * vy).rem_euclid(9721), 0);
                        assert!(a.abs() <= 6436 && b.abs() <= 6436 && (-a - b).abs() <= 6436);
                    }
                }
            }
        }
    }
}

/// Interval proof of the prefix's reductions: the exact range of every prefix output per block,
/// band and quarter (from every index word the slicer writes) is pushed through the tail leaf's
/// own asm text with per-lane interval semantics. All 24 leaves keep every word in i16 and every
/// output within SMS_SOURCE_BOUND with the reductions the kernel performs (u0/v0 on bands 1-2,
/// v2 on the [`V2_BARRETT`] rows) as well as with the old prefix's.
#[cfg(test)]
mod r3pair_tail_interval_proof {
    use super::*;
    use crate::fields::scalar::B128;
    use crate::simd::transpose_f162::{slice_b128_cols16_r3pair_into, SmsR3PairIndex32};
    use std::collections::{BTreeSet, HashMap};

    const TAIL: &str = tail27_scaled_held!();
    type V = [(i64, i64); 32];

    fn words_seen() -> [BTreeSet<u16>; 3] {
        let mut sets: [BTreeSet<u16>; 3] = Default::default();
        let mut s = 0x9e3779b97f4a7c15u64;
        let mut rnd = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        for _ in 0..4000 {
            let mut columns = [[B128(0); 8]; 16];
            for c in columns.iter_mut() {
                for w in c.iter_mut() {
                    *w = B128(((rnd() as u128) << 64) | rnd() as u128);
                }
            }
            let ptrs = core::array::from_fn(|i| columns[i].as_ptr());
            let mut out = SmsR3PairIndex32 { r0: [[0; 32]; 27], r12: [[[0; 32]; 2]; 27] };
            unsafe { slice_b128_cols16_r3pair_into(&ptrs, &mut out) };
            for r in 0..27 {
                for &w in &out.r0[r] {
                    sets[0].insert(w);
                }
                for &w in &out.r12[r][0] {
                    sets[1].insert(w as u16);
                }
                for &w in &out.r12[r][1] {
                    sets[2].insert(w as u16);
                }
            }
        }
        sets
    }

    fn barrett(v: i64, bv: i64, q: i64) -> i64 {
        let m = ((v * bv + 0x4000) >> 15) as i16 as i64;
        let p = (m * q) as i16 as i64;
        v - p
    }

    fn prefix_raw_red(band: usize, k: usize, sets: &[BTreeSet<u16>; 3]) -> ([(i64, i64); 6], [(i64, i64); 6]) {
        let t = tables::<9721>();
        let bv = t.bv as u16 as i16 as i64;
        let r0 = &SMS_JOINT_R0_LUT.0[band][k];
        // vpermt2w reads the low 6 bits of each index word.
        let pl = &SMS_R3PAIR_LUT.0[band][k];
        let word = |lo: &[u8; 64], hi: &[u8; 64], w: u16| -> i64 {
            (lo[(w & 63) as usize] as u16 | ((hi[((w >> 8) & 63) as usize] as u16) << 8)) as i16 as i64
        };
        let g0: Vec<(i64, i64)> = sets[0].iter().map(|&w| { let x = word(&r0[0], &r0[0], w); let y = word(&r0[1], &r0[1], w >> 4); (x + y, x - y) }).collect();
        let pair = |r: usize, w: u16| (pl[r][0][(w & 63) as usize] as i64, pl[r][1][(w & 63) as usize] as i64);
        let g1: Vec<(i64, i64)> = sets[1].iter().map(|&w| pair(0, w)).collect();
        let g2: Vec<(i64, i64)> = sets[2].iter().map(|&w| pair(1, w)).collect();
        let (mut lo, mut hi, mut rlo, mut rhi) = ([i64::MAX; 6], [i64::MIN; 6], [i64::MAX; 6], [i64::MIN; 6]);
        for &(a0, b0) in &g0 { for &(a1, b1) in &g1 { for &(a2, b2) in &g2 {
            let (t0, t1, d0, d1) = (a1 + a2, b1 + b2, a1 - a2, b1 - b2);
            let out = [a0 + t0, a0 + t1, a0 - (t0 + t1), b0 - (d0 + d1), b0 + d0, b0 + d1];
            for v in [a0, b0, t0, t1, d0, d1, t0 + t1, d0 + d1].into_iter().chain(out) {
                assert!(v.abs() < 32768, "prefix word overflow");
            }
            for j in 0..6 {
                let r = barrett(out[j], bv, 9721);
                lo[j] = lo[j].min(out[j]); hi[j] = hi[j].max(out[j]);
                rlo[j] = rlo[j].min(r); rhi[j] = rhi[j].max(r);
            }
        }}}
        (core::array::from_fn(|j| (lo[j], hi[j])), core::array::from_fn(|j| (rlo[j], rhi[j])))
    }

    fn eval(expr: &str) -> usize {
        expr.split('+').filter(|s| !s.is_empty()).map(|t| t.split('*').map(|f| f.trim().parse::<usize>().unwrap()).product::<usize>()).sum()
    }

    /// The leaf on interval inputs: returns (largest |intermediate|, largest |output|).
    fn run_leaf(text: &str, rows: &[(i64, i64); 27], ptrs: &HashMap<&str, *const u8>) -> (i64, i64) {
        let mut regs: HashMap<String, V> = HashMap::new();
        let mut worst = 0i64;
        let mut out_worst = 0i64;
        let lines: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
        let mem = |op: &str| -> Option<V> {
            let op = op.trim_start_matches("zmmword ptr ").trim();
            let inner = op.strip_prefix('[')?.strip_suffix(']')?;
            let (base, rest) = inner.split_once('}').unwrap();
            let base = base.trim_start_matches('{');
            let off = eval(rest);
            if base == "i" {
                assert_eq!(off % 64, 0);
                return Some([rows[off / 64]; 32]);
            }
            let p = unsafe { ptrs[base].add(off) as *const i16 };
            Some(core::array::from_fn(|l| { let v = unsafe { *p.add(l) } as i64; (v, v) }))
        };
        regs.insert("zmm27".to_string(), mem("[{c}+0]").unwrap());
        regs.insert("zmm29".to_string(), mem("[{c}+64]").unwrap());
        regs.insert("zmm31".to_string(), mem("[{c}+128]").unwrap());
        let mut i = 0;
        while i < lines.len() {
            let l = lines[i];
            let (mn, ops) = l.split_once(' ').unwrap();
            let ops: Vec<&str> = ops.split(", ").map(str::trim).collect();
            let src = |regs: &HashMap<String, V>, o: &str| -> V { if o.starts_with("zmm") && !o.starts_with("zmmword") { regs[o] } else { mem(o).unwrap() } };
            match mn {
                "vmovdqa64" => {
                    if ops[0].starts_with('[') {
                        let v = regs[ops[1]];
                        for &(a, b) in &v { out_worst = out_worst.max(a.abs()).max(b.abs()); }
                    } else {
                        let v = mem(ops[1]).unwrap();
                        regs.insert(ops[0].to_string(), v);
                    }
                }
                "vpaddw" | "vpsubw" => {
                    let (a, b) = (src(&regs, ops[1]), src(&regs, ops[2]));
                    let r: V = core::array::from_fn(|l| if mn == "vpaddw" { (a[l].0 + b[l].0, a[l].1 + b[l].1) } else { (a[l].0 - b[l].1, a[l].1 - b[l].0) });
                    for &(x, y) in &r { worst = worst.max(x.abs()).max(y.abs()); }
                    regs.insert(ops[0].to_string(), r);
                }
                "vpmullw" => {
                    let (a, b) = (src(&regs, ops[1]), src(&regs, ops[2]));
                    let r: V = core::array::from_fn(|l| if a[l].0 == a[l].1 && b[l].0 == b[l].1 { let v = (a[l].0 * b[l].0) as i16 as i64; (v, v) } else { (-32768, 32767) });
                    regs.insert(ops[0].to_string(), r);
                }
                "vpmulhw" => {
                    let (a, b) = (src(&regs, ops[1]), src(&regs, ops[2]));
                    let r: V = core::array::from_fn(|l| {
                        let c = [a[l].0 * b[l].0, a[l].0 * b[l].1, a[l].1 * b[l].0, a[l].1 * b[l].1];
                        (c.iter().min().unwrap() >> 16, c.iter().max().unwrap() >> 16)
                    });
                    regs.insert(ops[0].to_string(), r);
                }
                "vpxord" => {
                    assert!(ops[1] == ops[2]);
                    regs.insert(ops[0].to_string(), [(0, 0); 32]);
                }
                "vpmulhrsw" => {
                    // Fused two-multiply Barrett: vpmulhrsw t, a, [c+192]; vpmullw t, t, zmm27;
                    // vpsubw a, a, t. Exact over the lane's whole interval.
                    if ops[2] == "[{c}+192]" && i + 2 < lines.len() && lines[i + 1] == format!("vpmullw {0}, {0}, zmm27", ops[0]) && lines[i + 2] == format!("vpsubw {0}, {0}, {1}", ops[1], ops[0]) {
                        let bv = mem(ops[2]).unwrap();
                        let av = regs[ops[1]];
                        let r: V = core::array::from_fn(|l| {
                            let (mut lo, mut hi) = (i64::MAX, i64::MIN);
                            for v in av[l].0..=av[l].1 {
                                assert!((-32768..32768).contains(&v));
                                let r = barrett(v, bv[l].0, 9721);
                                lo = lo.min(r);
                                hi = hi.max(r);
                            }
                            (lo, hi)
                        });
                        for &(x, y) in &r { worst = worst.max(x.abs()).max(y.abs()); }
                        regs.insert(ops[1].to_string(), r);
                        i += 3;
                        continue;
                    }
                    let (a, b) = (src(&regs, ops[1]), src(&regs, ops[2]));
                    let r: V = core::array::from_fn(|l| {
                        let c = [a[l].0 * b[l].0, a[l].0 * b[l].1, a[l].1 * b[l].0, a[l].1 * b[l].1];
                        ((c.iter().min().unwrap() + 0x4000) >> 15, (c.iter().max().unwrap() + 0x4000) >> 15)
                    });
                    regs.insert(ops[0].to_string(), r);
                }
                "vpsrlw" => {
                    // Fused lookup reduction: vpsrlw t, a, 11; vpermw t, t, [c+512]; vpaddw a, a, t.
                    let (t, a) = (ops[0], ops[1]);
                    assert_eq!(ops[2], "11");
                    let perm = lines[i + 1];
                    let add = lines[i + 2];
                    assert!(perm.starts_with(&format!("vpermw {t}, {t}, ")), "{perm}");
                    assert_eq!(add, format!("vpaddw {a}, {a}, {t}"));
                    let table = mem(perm.rsplit(", ").next().unwrap()).unwrap();
                    let av = regs[a];
                    let r: V = core::array::from_fn(|l| {
                        let (mut lo, mut hi) = (i64::MAX, i64::MIN);
                        for v in av[l].0..=av[l].1 {
                            assert!((-32768..32768).contains(&v));
                            let w = ((v as i16 as u16) >> 11) as usize & 31;
                            let r = v + table[w].0;
                            lo = lo.min(r);
                            hi = hi.max(r);
                        }
                        (lo, hi)
                    });
                    for &(x, y) in &r { worst = worst.max(x.abs()).max(y.abs()); }
                    regs.insert(a.to_string(), r);
                    i += 3;
                    continue;
                }
                "prefetchw" | "prefetcht0" => {}
                other => panic!("unsupported {other}: {l}"),
            }
            i += 1;
        }
        (worst, out_worst)
    }

    const TAIL_RUN_SCALED: &str = concat!(tail27_l4_scaled!(), tail27_l56_shared!());
    const TAIL_RUN_BAND0: &str = concat!(tail27_l4_band0!(), tail27_l56_shared!());
    const TAIL_RUN_BAND4: &str = concat!(tail27_l4_band4_renamed!(), tail27_l56_shared!());

    #[test]
    fn prefix_reductions_keep_every_tail_word_bounded() {
        let sets = words_seen();
        // Complete by construction: R0 tables of 16 and 8 entries (16 x 8 nx encodings), 6-bit n1/n2.
        assert_eq!((sets[0].len(), sets[1].len(), sets[2].len()), (128, 64, 64), "index encodings");
        let t = tables::<9721>();
        let mut worst = (0, 0);
        for k in 0..4 {
            let rr: Vec<_> = (0..3).map(|b| prefix_raw_red(b, k, &sets)).collect();
            for j in 0..6 {
                let kk = 6 * k + j;
                let mut ptrs: HashMap<&str, *const u8> = HashMap::new();
                ptrs.insert("t4", SMS_BAND_T4.band_ptr(j).cast());
                ptrs.insert("t5", SMS_TWIDDLES.t5.as_ptr().wrapping_add(12 * kk).cast());
                ptrs.insert("t6", SMS_TWIDDLES.t6.as_ptr().wrapping_add(36 * kk).cast());
                ptrs.insert("t56", SMS_TW56.block_ptr(kk).cast());
                ptrs.insert("c", t.cv.as_ptr().cast());
                let rows: [(i64, i64); 27] = core::array::from_fn(|r| {
                    let b = r / 9;
                    if prefix_reduces(j, b, k, r % 9) { rr[b].1[j] } else { rr[b].0[j] }
                });
                let text_held = match j { 0 => tail27_sms_band0_held!(), 4 => tail27_sms_band4_held!(), _ => TAIL };
                let text_run = match j { 0 => TAIL_RUN_BAND0, 4 => TAIL_RUN_BAND4, _ => TAIL_RUN_SCALED };
                let (w, o) = run_leaf(text_run, &rows, &ptrs);
                let (wh, oh) = run_leaf(text_held, &rows, &ptrs);
                assert_eq!((w, o), (wh, oh));
                assert!(w <= 32767 && o <= SMS_SOURCE_BOUND, "kernel k={k} j={j}: ({w}, {o})");
                worst = (worst.0.max(w), worst.1.max(o));
            }
        }
        eprintln!("kernel: worst word {} worst output {}", worst.0, worst.1);
    }
}

#[cfg(test)]
mod r3pair_band0_swp_guards {
    use super::*;
    #[test]
    fn r3pair_band0_swp_bit_exact_against_reference() {
        unsafe {
            let mut st = 0x71e3_49a5_b02c_86f1u64;
            let mut next = || {
                st ^= st << 13;
                st ^= st >> 7;
                st ^= st << 17;
                st
            };
            for &h_cnt in &[2usize, 4, 8, 16] {
                let bs = r3pair_blk_vecs(h_cnt);
                let mut idx: Vec<crate::simd::transpose_f162::SmsR3PairIndex32> =
                    (0..h_cnt).map(|_| core::mem::zeroed()).collect();
                for m in 0..h_cnt / 2 {
                    for row in 0..27 {
                        for lane in 0..32 {
                            let b0 = ((next() & 15) | ((next() & 15) << 4)) as u16;
                            idx[2 * m].r0[row][lane] = b0 | ((b0 | 16) << 8);
                            let b1 = ((next() & 15) | ((next() & 15) << 4)) as u16;
                            idx[2 * m + 1].r0[row][lane] = b1 | ((b1 | 16) << 8);
                        }
                        for b in 0..64 {
                            idx[2 * m].r12[row][b / 32][b % 32] = (next() & 63) as u8;
                            idx[2 * m + 1].r12[row][b / 32][b % 32] = (next() & 63) as u8;
                        }
                    }
                }
                let sentinel = _mm512_set1_epi32(0x5a3c_1f2e_u32 as i32);
                for k in 0..4usize {
                    let mut got = vec![sentinel; 6 * bs + 2];
                    r3pair_band0_run(
                        idx.as_ptr(),
                        got.as_mut_ptr().add(1).cast::<i16>(),
                        SMS_JOINT_R0_LUT.0[0][k].as_ptr() as *const u8,
                        SMS_R3PAIR_BYTE_LUT.0[0][k].as_ptr() as *const u8,
                        h_cnt / 2,
                        64 * bs,
                    );
                    assert_eq!(_mm512_cmpeq_epi32_mask(got[0], sentinel), u16::MAX);
                    assert_eq!(_mm512_cmpeq_epi32_mask(got[got.len() - 1], sentinel), u16::MAX);
                    let got_i16 = core::slice::from_raw_parts(
                        got.as_ptr().add(1).cast::<i16>(),
                        6 * bs * 32,
                    );
                    let r0_lut = &SMS_JOINT_R0_LUT.0[0][k];
                    let pair_lut = &SMS_R3PAIR_LUT.0[0][k];
                    for m in 0..h_cnt / 2 {
                        for row in 0..9usize {
                            let r1_bytes = core::slice::from_raw_parts(
                                idx[2 * m].r12[row].as_ptr().cast::<u8>(),
                                64,
                            );
                            let r2_bytes = core::slice::from_raw_parts(
                                idx[2 * m + 1].r12[row].as_ptr().cast::<u8>(),
                                64,
                            );
                            for half in 0..2usize {
                                let h = 2 * m + half;
                                let r0_words = &idx[h].r0[row];
                                for lane in 0..32usize {
                                    let blk4 = lane / 8;
                                    let in8 = lane % 8;
                                    let byte_idx = 16 * blk4 + 8 * half + in8;
                                    let idx1 = r1_bytes[byte_idx] as usize;
                                    let idx2 = r2_bytes[byte_idx] as usize;
                                    let a1 = pair_lut[0][0][idx1];
                                    let b1 = pair_lut[0][1][idx1];
                                    let a2 = pair_lut[1][0][idx2];
                                    let b2 = pair_lut[1][1][idx2];
                                    let t0 = a1.wrapping_add(a2);
                                    let d0 = a1.wrapping_sub(a2);
                                    let t1 = b1.wrapping_add(b2);
                                    let d1 = b1.wrapping_sub(b2);
                                    let r0_w = r0_words[lane] as usize;
                                    let x = i16::from_le_bytes([
                                        r0_lut[0][r0_w & 63],
                                        r0_lut[0][(r0_w >> 8) & 63],
                                    ]);
                                    let y = i16::from_le_bytes([
                                        r0_lut[1][(r0_w >> 4) & 63],
                                        r0_lut[1][(r0_w >> 12) & 63],
                                    ]);
                                    let a0 = x.wrapping_add(y);
                                    let b0 = x.wrapping_sub(y);
                                    let want = [
                                        a0.wrapping_add(t0),
                                        a0.wrapping_add(t1),
                                        a0.wrapping_sub(t0.wrapping_add(t1)),
                                        b0.wrapping_sub(d0.wrapping_add(d1)),
                                        b0.wrapping_add(d0),
                                        b0.wrapping_add(d1),
                                    ];
                                    for j in 0..6usize {
                                        let pos = 32 * (j * bs + 27 * h + row) + lane;
                                        assert_eq!(
                                            got_i16[pos], want[j],
                                            "H={h_cnt} k={k} h={h} row={row} j={j} lane={lane}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
