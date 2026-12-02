// Private SMS producer tails. The ordinary batched binary NTT is unchanged.
// Fixed512-bit inputs use three public prefix row-band scales per quarter.
// Reciprocal public-key factors preserve every product. Four leaves per quarter
// use the583-op tail; two use511/521-op unit-twiddle tails, with their input
// reductions performed in the prefix. Every signed-word intermediate is bounded,
// and the same31296 output bound is used by the public eight-pair certificate.
// The unscaled full648-bit factory retains the604-op tail (bound30376).
pub(crate) const SMS_SOURCE_BOUND:i64=32767;

macro_rules! tail27_relocated {
    ($m4:ident, $m6:ident) => {
        tail27_relocated!($m4, $m6, bfly)
    };
    ($m4:ident, $m6:ident, $finish:ident) => {
        concat!(
            level4_mem!($m4 0, 9, 18, 0, 576, 1152, 28),
            level4_mem!($m4 3, 12, 21, 192, 768, 1344, 29),
            bfly!(0, 9, 18, 28),
            level4_mem!($m4 6, 15, 24, 384, 960, 1536, 28),
            bfly!(3, 12, 21, 29),
            level4_mem!($m4 1, 10, 19, 64, 640, 1216, 29),
            bfly!(6, 15, 24, 28),
            level4_mem!($m4 4, 13, 22, 256, 832, 1408, 28),
            bfly!(1, 10, 19, 29),
            level4_mem!($m4 7, 16, 25, 448, 1024, 1600, 29),
            bfly!(4, 13, 22, 28),
            level4_mem!($m4 2, 11, 20, 128, 704, 1280, 28),
            bfly!(7, 16, 25, 29),
            level4_mem!($m4 5, 14, 23, 320, 896, 1472, 29),
            bfly!(2, 11, 20, 28),
            level4_mem!($m4 8, 17, 26, 512, 1088, 1664, 28),
            bfly!(5, 14, 23, 29),
            bfly!(8, 17, 26, 28),
            "vpsrlw zmm28, zmm0, 11\n",
            "vpermw zmm28, zmm28, zmmword ptr [{c}+512]\n",
            "vpaddw zmm0, zmm0, zmm28\n",
            mont_mem!("t5", "", 3, 6, 28),
            "vpsrlw zmm29, zmm18, 11\n",
            "vpermw zmm29, zmm29, zmmword ptr [{c}+512]\n",
            "vpaddw zmm18, zmm18, zmm29\n",
            mont_mem!("t5", "+16", 21, 24, 29),
            bfly!(0, 3, 6, 28),
            "vpsrlw zmm28, zmm9, 11\n",
            "vpermw zmm28, zmm28, zmmword ptr [{c}+512]\n",
            "vpaddw zmm9, zmm9, zmm28\n",
            mont_mem!("t5", "+32", 12, 15, 28),
            bfly!(18, 21, 24, 29),
            mont_mem!("t5", "", 4, 7, 29),
            bfly!(9, 12, 15, 28),
            mont_mem!("t5", "+16", 22, 25, 28),
            bfly!(1, 4, 7, 29),
            mont_mem!("t5", "+32", 13, 16, 29),
            bfly!(19, 22, 25, 28),
            mont_mem!("t5", "", 5, 8, 28),
            bfly!(10, 13, 16, 29),
            mont_mem!("t5", "+16", 23, 26, 29),
            bfly!(2, 5, 8, 28),
            mont_mem!("t5", "+32", 14, 17, 28),
            bfly!(20, 23, 26, 29),
            bfly!(11, 14, 17, 28),
            level6_mem!($m6 "", 0, 1, 2, 28),
            level6_mem!($m6 "+16", 6, 7, 8, 29),
            $finish!(0, 1, 2, 28, 0, 64, 128),
            level6_mem!($m6 "+32", 3, 4, 5, 28),
            $finish!(6, 7, 8, 29, 192, 256, 320),
            level6_mem!($m6 "+48", 18, 19, 20, 29),
            $finish!(3, 4, 5, 28, 384, 448, 512),
            level6_mem!($m6 "+64", 24, 25, 26, 28),
            $finish!(18, 19, 20, 29, 576, 640, 704),
            level6_mem!($m6 "+80", 21, 22, 23, 29),
            $finish!(24, 25, 26, 28, 768, 832, 896),
            level6_mem!($m6 "+96", 9, 10, 11, 28),
            $finish!(21, 22, 23, 29, 960, 1024, 1088),
            level6_mem!($m6 "+112", 15, 16, 17, 29),
            $finish!(9, 10, 11, 28, 1152, 1216, 1280),
            level6_mem!($m6 "+128", 12, 13, 14, 28),
            $finish!(15, 16, 17, 29, 1344, 1408, 1472),
            $finish!(12, 13, 14, 28, 1536, 1600, 1664),
        )
    };
}

#[inline(never)]
#[target_feature(enable="avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn tail27_relocated_leaf(
    bp: *const i16,
    op: *mut i16,
    t4: *const u32,
    t5: *const u32,
    t6: *const u32,
    cv: *const i16,
) {
    core::arch::asm!(
        concat!(
            "vmovdqa64 zmm27, [{c}]\n",
            tail27_relocated!(lut, plain),
        ),
        i = in(reg) bp,
        o = in(reg) op,
        t4 = in(reg) t4,
        t5 = in(reg) t5,
        t6 = in(reg) t6,
        c = in(reg) cv,
        out("zmm0") _,
        out("zmm1") _,
        out("zmm2") _,
        out("zmm3") _,
        out("zmm4") _,
        out("zmm5") _,
        out("zmm6") _,
        out("zmm7") _,
        out("zmm8") _,
        out("zmm9") _,
        out("zmm10") _,
        out("zmm11") _,
        out("zmm12") _,
        out("zmm13") _,
        out("zmm14") _,
        out("zmm15") _,
        out("zmm16") _,
        out("zmm17") _,
        out("zmm18") _,
        out("zmm19") _,
        out("zmm20") _,
        out("zmm21") _,
        out("zmm22") _,
        out("zmm23") _,
        out("zmm24") _,
        out("zmm25") _,
        out("zmm26") _,
        out("zmm27") _,
        out("zmm28") _,
        out("zmm29") _,
        out("zmm30") _,
        options(nostack)
    );
}

pub(crate) const SMS_SCALE_ALPHA:[i32;4]=[9626,4010,1282,5655];
pub(crate) const SMS_SCALE_INVERSE:[i32;4]=[4707,6955,8758,9513];
/// Prefetch one triple of cache lines from the next consecutive in-place 27-vector block
/// (`[{i} + 1728 + off]`) with write intent (`prefetchw`), issued during level 5 in exact
/// level-4 consumption order to hide L2->L1 latency across the 16-block `tail27_*_run` loop.
macro_rules! pfw_next {
    ($o0:literal, $o1:literal, $o2:literal) => {
        concat!(
            "prefetcht0 [{i}+", $o0, "]\n",
            "prefetchw [{i}+", $o1, "]\n",
            "prefetchw [{i}+", $o2, "]\n",
        )
    };
}
macro_rules! tail27_scaled {
    ($m4:ident, $m6:ident) => {
        tail27_scaled!($m4, $m6, bfly)
    };
    ($m4:ident, $m6:ident, $finish:ident $(, $rot:literal)?) => {
        concat!(
            level4_mem!(plain 0, 9, 18, 0, 576, 1152, 28 $(, $rot)?),
            level4_mem!(plain 3, 12, 21, 192, 768, 1344, 29 $(, $rot)?),
            bfly!(0, 9, 18, 28),
            level4_mem!(plain 6, 15, 24, 384, 960, 1536, 28 $(, $rot)?),
            bfly!(3, 12, 21, 29),
            level4_mem!(bar 1, 10, 19, 64, 640, 1216, 29 $(, $rot)?),
            bfly!(6, 15, 24, 28),
            level4_mem!(plain 4, 13, 22, 256, 832, 1408, 28 $(, $rot)?),
            bfly!(1, 10, 19, 29),
            level4_mem!(plain 7, 16, 25, 448, 1024, 1600, 29 $(, $rot)?),
            bfly!(4, 13, 22, 28),
            level4_mem!(bar 2, 11, 20, 128, 704, 1280, 28 $(, $rot)?),
            bfly!(7, 16, 25, 29),
            level4_mem!(plain 5, 14, 23, 320, 896, 1472, 29 $(, $rot)?),
            bfly!(2, 11, 20, 28),
            level4_mem!(plain 8, 17, 26, 512, 1088, 1664, 28 $(, $rot)?),
            bfly!(5, 14, 23, 29),
            bfly!(8, 17, 26, 28),
            bar_a0!(0),
            mont_mem!("t5", "", 3, 6, 28 $(, $rot)?),
            bar_a0!(18),
            mont_mem!("t5", "+16", 21, 24, 29 $(, $rot)?),
            bfly!(0, 3, 6, 28),
            pfw_next!(1728, 2304, 2880),
            bar_a0!(9),
            mont_mem!("t5", "+32", 12, 15, 28 $(, $rot)?),
            bfly!(18, 21, 24, 29),
            pfw_next!(1920, 2496, 3072),
            mont_mem!("t5", "", 4, 7, 29 $(, $rot)?),
            bfly!(9, 12, 15, 28),
            pfw_next!(2112, 2688, 3264),
            mont_mem!("t5", "+16", 22, 25, 28 $(, $rot)?),
            bfly!(1, 4, 7, 29),
            pfw_next!(1792, 2368, 2944),
            mont_mem!("t5", "+32", 13, 16, 29 $(, $rot)?),
            bfly!(19, 22, 25, 28),
            pfw_next!(1984, 2560, 3136),
            mont_mem!("t5", "", 5, 8, 28 $(, $rot)?),
            bfly!(10, 13, 16, 29),
            pfw_next!(2176, 2752, 3328),
            mont_mem!("t5", "+16", 23, 26, 29 $(, $rot)?),
            bfly!(2, 5, 8, 28),
            pfw_next!(1856, 2432, 3008),
            mont_mem!("t5", "+32", 14, 17, 28 $(, $rot)?),
            bfly!(20, 23, 26, 29),
            pfw_next!(2048, 2624, 3200),
            bfly!(11, 14, 17, 28),
            pfw_next!(2240, 2816, 3392),
            level6_mem!($m6 "", 0, 1, 2, 28 $(, $rot)?),
            level6_mem!($m6 "+16", 6, 7, 8, 29 $(, $rot)?),
            $finish!(0, 1, 2, 28, 0, 64, 128),
            level6_mem!($m6 "+32", 3, 4, 5, 28 $(, $rot)?),
            $finish!(6, 7, 8, 29, 192, 256, 320),
            level6_mem!($m6 "+48", 18, 19, 20, 29 $(, $rot)?),
            $finish!(3, 4, 5, 28, 384, 448, 512),
            level6_mem!($m6 "+64", 24, 25, 26, 28 $(, $rot)?),
            $finish!(18, 19, 20, 29, 576, 640, 704),
            level6_mem!($m6 "+80", 21, 22, 23, 29 $(, $rot)?),
            $finish!(24, 25, 26, 28, 768, 832, 896),
            level6_mem!($m6 "+96", 9, 10, 11, 28 $(, $rot)?),
            $finish!(21, 22, 23, 29, 960, 1024, 1088),
            level6_mem!($m6 "+112", 15, 16, 17, 29 $(, $rot)?),
            $finish!(9, 10, 11, 28, 1152, 1216, 1280),
            level6_mem!($m6 "+128", 12, 13, 14, 28 $(, $rot)?),
            $finish!(15, 16, 17, 29, 1344, 1408, 1472),
            $finish!(12, 13, 14, 28, 1536, 1600, 1664),
        )
    };
}

#[inline(never)]
#[target_feature(enable="avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn tail27_scaled_leaf(
    bp: *const i16,
    op: *mut i16,
    t4: *const u32,
    t5: *const u32,
    t6: *const u32,
    cv: *const i16,
) {
    core::arch::asm!(
        concat!(
            "vmovdqa64 zmm27, [{c}]\n",
            tail27_scaled!(lut, plain),
        ),
        i = in(reg) bp,
        o = in(reg) op,
        t4 = in(reg) t4,
        t5 = in(reg) t5,
        t6 = in(reg) t6,
        c = in(reg) cv,
        out("zmm0") _,
        out("zmm1") _,
        out("zmm2") _,
        out("zmm3") _,
        out("zmm4") _,
        out("zmm5") _,
        out("zmm6") _,
        out("zmm7") _,
        out("zmm8") _,
        out("zmm9") _,
        out("zmm10") _,
        out("zmm11") _,
        out("zmm12") _,
        out("zmm13") _,
        out("zmm14") _,
        out("zmm15") _,
        out("zmm16") _,
        out("zmm17") _,
        out("zmm18") _,
        out("zmm19") _,
        out("zmm20") _,
        out("zmm21") _,
        out("zmm22") _,
        out("zmm23") _,
        out("zmm24") _,
        out("zmm25") _,
        out("zmm26") _,
        out("zmm27") _,
        out("zmm28") _,
        out("zmm29") _,
        out("zmm30") _,
        options(nostack)
    );
}

// Public diagonal preconditioning makes the four level-4 factors depend only
// on the band within a quarter. Level 5 and level 6 still use the full block index.
#[repr(C, align(64))]
struct SmsBandT4([[[i16; 32]; 4]; 6]);

static SMS_BAND_T4: SmsBandT4 = SmsBandT4([
    [[-2511; 32], [-7; 32], [-2511; 32], [-7; 32]],
    [[-437; 32], [-30877; 32], [1066; 32], [10234; 32]],
    [[1066; 32], [10234; 32], [-4502; 32], [-3014; 32]],
    [[919; 32], [-26097; 32], [-437; 32], [-30877; 32]],
    [[-173; 32], [12971; 32], [2338; 32], [12978; 32]],
    [[4782; 32], [31646; 32], [-919; 32], [26097; 32]],
]);

impl SmsBandT4 {
    /// Base of the four aligned vector operands for band 0..6.
    #[inline(always)]
    fn band_ptr(&self, band: usize) -> *const u32 {
        self.0.as_ptr().wrapping_add(band).cast()
    }
}

#[repr(C,align(64))]struct SmsBandLut([[[u8;64];48];3]);
const fn sms_band_lut()->SmsBandLut{let original=build_tables::<9721>();let scales:[[i32;3];4]=[[9626, 7203, 7344], [4010, 1866, 175], [1282, 7826, 1186], [5655, 6885, 3406]];let mut output=[[[0u8;64];48];3];let mut b=0;while b<3{let mut table=0;while table<48{let mut n=0;while n<16{let old=(original.lut[table][n]as u16|((original.lut[table][16+n]as u16)<<8))as i16 as i32;let mut v=old*scales[table/12][b]%9721;if v<0{v+=9721;}if v>4860{v-=9721;}output[b][table][n]=v as u16 as u8;output[b][table][16+n]=((v as u16)>>8)as u8;n+=1;}table+=1;}b+=1;}SmsBandLut(output)}
static SMS_BAND_LUT:SmsBandLut=sms_band_lut();

macro_rules! tail27_sms_band0 {
    () => {
        concat!("vmovdqa64 zmm27, [{c}]\n", tail27_sms_band0!(body "[{c}+128]"))
    };
    // The leaf body; `$rot` is the source of the rotation's Montgomery low factor.
    (body $rot:literal) => {
        concat!(
"vmovdqa64 zmm0, [{i}+0]\n",
"vmovdqa64 zmm9, [{i}+576]\n",
"vmovdqa64 zmm18, [{i}+1152]\n",


"vpsubw zmm28, zmm9, zmm18\n",
"vpmullw zmm30, zmm28, ", $rot, "\n",
"vpmulhw zmm28, zmm28, [{c}+64]\n",
"vpmulhw zmm30, zmm30, zmm27\n",
"vpsubw zmm28, zmm28, zmm30\n",
bfly!(0,9,18,28),
"vmovdqa64 zmm1, [{i}+64]\n",
"vmovdqa64 zmm10, [{i}+640]\n",
"vmovdqa64 zmm19, [{i}+1216]\n",
bar_a0!(1),


"vpsubw zmm28, zmm10, zmm19\n",
"vpmullw zmm30, zmm28, ", $rot, "\n",
"vpmulhw zmm28, zmm28, [{c}+64]\n",
"vpmulhw zmm30, zmm30, zmm27\n",
"vpsubw zmm28, zmm28, zmm30\n",
bfly!(1,10,19,28),
"vmovdqa64 zmm2, [{i}+128]\n",
"vmovdqa64 zmm11, [{i}+704]\n",
"vmovdqa64 zmm20, [{i}+1280]\n",
bar_a0!(2),


"vpsubw zmm28, zmm11, zmm20\n",
"vpmullw zmm30, zmm28, ", $rot, "\n",
"vpmulhw zmm28, zmm28, [{c}+64]\n",
"vpmulhw zmm30, zmm30, zmm27\n",
"vpsubw zmm28, zmm28, zmm30\n",
bfly!(2,11,20,28),
"vmovdqa64 zmm3, [{i}+192]\n",
"vmovdqa64 zmm12, [{i}+768]\n",
"vmovdqa64 zmm21, [{i}+1344]\n",


"vpsubw zmm28, zmm12, zmm21\n",
"vpmullw zmm30, zmm28, ", $rot, "\n",
"vpmulhw zmm28, zmm28, [{c}+64]\n",
"vpmulhw zmm30, zmm30, zmm27\n",
"vpsubw zmm28, zmm28, zmm30\n",
bfly!(3,12,21,28),
"vmovdqa64 zmm4, [{i}+256]\n",
"vmovdqa64 zmm13, [{i}+832]\n",
"vmovdqa64 zmm22, [{i}+1408]\n",


"vpsubw zmm28, zmm13, zmm22\n",
"vpmullw zmm30, zmm28, ", $rot, "\n",
"vpmulhw zmm28, zmm28, [{c}+64]\n",
"vpmulhw zmm30, zmm30, zmm27\n",
"vpsubw zmm28, zmm28, zmm30\n",
bfly!(4,13,22,28),
"vmovdqa64 zmm5, [{i}+320]\n",
"vmovdqa64 zmm14, [{i}+896]\n",
"vmovdqa64 zmm23, [{i}+1472]\n",


"vpsubw zmm28, zmm14, zmm23\n",
"vpmullw zmm30, zmm28, ", $rot, "\n",
"vpmulhw zmm28, zmm28, [{c}+64]\n",
"vpmulhw zmm30, zmm30, zmm27\n",
"vpsubw zmm28, zmm28, zmm30\n",
bfly!(5,14,23,28),
"vmovdqa64 zmm6, [{i}+384]\n",
"vmovdqa64 zmm15, [{i}+960]\n",
"vmovdqa64 zmm24, [{i}+1536]\n",


"vpsubw zmm28, zmm15, zmm24\n",
"vpmullw zmm30, zmm28, ", $rot, "\n",
"vpmulhw zmm28, zmm28, [{c}+64]\n",
"vpmulhw zmm30, zmm30, zmm27\n",
"vpsubw zmm28, zmm28, zmm30\n",
bfly!(6,15,24,28),
"vmovdqa64 zmm7, [{i}+448]\n",
"vmovdqa64 zmm16, [{i}+1024]\n",
"vmovdqa64 zmm25, [{i}+1600]\n",


"vpsubw zmm28, zmm16, zmm25\n",
"vpmullw zmm30, zmm28, ", $rot, "\n",
"vpmulhw zmm28, zmm28, [{c}+64]\n",
"vpmulhw zmm30, zmm30, zmm27\n",
"vpsubw zmm28, zmm28, zmm30\n",
bfly!(7,16,25,28),
"vmovdqa64 zmm8, [{i}+512]\n",
"vmovdqa64 zmm17, [{i}+1088]\n",
"vmovdqa64 zmm26, [{i}+1664]\n",


"vpsubw zmm28, zmm17, zmm26\n",
"vpmullw zmm30, zmm28, ", $rot, "\n",
"vpmulhw zmm28, zmm28, [{c}+64]\n",
"vpmulhw zmm30, zmm30, zmm27\n",
"vpsubw zmm28, zmm28, zmm30\n",
bfly!(8,17,26,28),
            bar_a0!(0),
            mont_mem!("t5", "", 3, 6, 28, $rot),
            bar_a0!(18),
            mont_mem!("t5", "+16", 21, 24, 29, $rot),
            bfly!(0, 3, 6, 28),
            pfw_next!(1728, 2304, 2880),
            bar_a0!(9),
            mont_mem!("t5", "+32", 12, 15, 28, $rot),
            bfly!(18, 21, 24, 29),
            pfw_next!(1920, 2496, 3072),
            mont_mem!("t5", "", 4, 7, 29, $rot),
            bfly!(9, 12, 15, 28),
            pfw_next!(2112, 2688, 3264),
            mont_mem!("t5", "+16", 22, 25, 28, $rot),
            bfly!(1, 4, 7, 29),
            pfw_next!(1792, 2368, 2944),
            mont_mem!("t5", "+32", 13, 16, 29, $rot),
            bfly!(19, 22, 25, 28),
            pfw_next!(1984, 2560, 3136),
            mont_mem!("t5", "", 5, 8, 28, $rot),
            bfly!(10, 13, 16, 29),
            pfw_next!(2176, 2752, 3328),
            mont_mem!("t5", "+16", 23, 26, 29, $rot),
            bfly!(2, 5, 8, 28),
            pfw_next!(1856, 2432, 3008),
            mont_mem!("t5", "+32", 14, 17, 28, $rot),
            bfly!(20, 23, 26, 29),
            pfw_next!(2048, 2624, 3200),
            bfly!(11, 14, 17, 28),
            pfw_next!(2240, 2816, 3392),
            level6_mem!(plain "", 0, 1, 2, 28, $rot),
            level6_mem!(plain "+16", 6, 7, 8, 29, $rot),
            bfly!(0, 1, 2, 28, 0, 64, 128),
            level6_mem!(plain "+32", 3, 4, 5, 28, $rot),
            bfly!(6, 7, 8, 29, 192, 256, 320),
            level6_mem!(plain "+48", 18, 19, 20, 29, $rot),
            bfly!(3, 4, 5, 28, 384, 448, 512),
            level6_mem!(plain "+64", 24, 25, 26, 28, $rot),
            bfly!(18, 19, 20, 29, 576, 640, 704),
            level6_mem!(plain "+80", 21, 22, 23, 29, $rot),
            bfly!(24, 25, 26, 28, 768, 832, 896),
            level6_mem!(plain "+96", 9, 10, 11, 28, $rot),
            bfly!(21, 22, 23, 29, 960, 1024, 1088),
            level6_mem!(plain "+112", 15, 16, 17, 29, $rot),
            bfly!(9, 10, 11, 28, 1152, 1216, 1280),
            level6_mem!(plain "+128", 12, 13, 14, 28, $rot),
            bfly!(15, 16, 17, 29, 1344, 1408, 1472),
            bfly!(12, 13, 14, 28, 1536, 1600, 1664),
)
    };
}

#[inline(never)]
#[target_feature(enable="avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn tail27_sms_band0_leaf(
    bp: *const i16,
    op: *mut i16,
    t4: *const u32,
    t5: *const u32,
    t6: *const u32,
    cv: *const i16,
) {
    core::arch::asm!(
        tail27_sms_band0!(),
        i = in(reg) bp,
        o = in(reg) op,
        
        t5 = in(reg) t5,
        t6 = in(reg) t6,
        c = in(reg) cv,
        out("zmm0") _,
        out("zmm1") _,
        out("zmm2") _,
        out("zmm3") _,
        out("zmm4") _,
        out("zmm5") _,
        out("zmm6") _,
        out("zmm7") _,
        out("zmm8") _,
        out("zmm9") _,
        out("zmm10") _,
        out("zmm11") _,
        out("zmm12") _,
        out("zmm13") _,
        out("zmm14") _,
        out("zmm15") _,
        out("zmm16") _,
        out("zmm17") _,
        out("zmm18") _,
        out("zmm19") _,
        out("zmm20") _,
        out("zmm21") _,
        out("zmm22") _,
        out("zmm23") _,
        out("zmm24") _,
        out("zmm25") _,
        out("zmm26") _,
        out("zmm27") _,
        out("zmm28") _,
        out("zmm29") _,
        out("zmm30") _,
        options(nostack)
    );
}
// Band 4's first level has the twiddle pair (-1, 1). With b1 = -a1 the rotation input is
// b1 - a2 = -(a1 + a2), so u = mont(-(a1 + a2), omega) = -mont(a1 + a2, omega) on every
// reachable input (|a1 + a2| <= 13,326 < 16,384). Computing u' = mont(a1 + a2, +omega) reuses
// the already-resident `zmm31` (+omp) and L1D-hot `[{c}+64]` (+om) with flipped +/- on u',
// eliminating 9 memory loads per block and 2 constant cache lines (`cv[9..10]`).
macro_rules! band4_fold {
    ($a0:literal, $a1:literal, $a2:literal, $rot:literal) => {
        concat!(
            "vpaddw zmm28, zmm", $a1, ", zmm", $a2, "\n",
            "vpmullw zmm30, zmm28, ", $rot, "\n",
            "vpmulhw zmm28, zmm28, [{c}+64]\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm28, zmm28, zmm30\n",
            "vpsubw zmm30, zmm", $a2, ", zmm", $a1, "\n",
            "vpsubw zmm", $a2, ", zmm", $a0, ", zmm", $a2, "\n",
            "vpsubw zmm", $a2, ", zmm", $a2, ", zmm28\n",
            "vpaddw zmm", $a1, ", zmm", $a0, ", zmm", $a1, "\n",
            "vpaddw zmm", $a1, ", zmm", $a1, ", zmm28\n",
            "vpaddw zmm", $a0, ", zmm", $a0, ", zmm30\n",
        )
    };
}
macro_rules! tail27_sms_band4 {
    () => {
        concat!(
            "vmovdqa64 zmm27, [{c}]\n",
            "vpxord zmm31, zmm31, zmm31\n",
            tail27_sms_band4!(body "", "zmm31", "[{c}+128]"),
        )
    };
    // The leaf body. Each first-level negation subtracts from the zero in `$z`, after `$zi`
    // (empty when `$z` already holds zero for the whole leaf); `$rot` is the source of the
    // rotation's Montgomery low factor.
    (body $zi:literal, $z:literal, $rot:literal) => {
        concat!(
"vmovdqa64 zmm0, [{i}+0]\n",
"vmovdqa64 zmm9, [{i}+576]\n",
"vmovdqa64 zmm18, [{i}+1152]\n",
band4_fold!(0,9,18,$rot),
"vmovdqa64 zmm1, [{i}+64]\n",
"vmovdqa64 zmm10, [{i}+640]\n",
"vmovdqa64 zmm19, [{i}+1216]\n",
bar_a0!(1),
band4_fold!(1,10,19,$rot),
"vmovdqa64 zmm2, [{i}+128]\n",
"vmovdqa64 zmm11, [{i}+704]\n",
"vmovdqa64 zmm20, [{i}+1280]\n",
bar_a0!(2),
band4_fold!(2,11,20,$rot),
"vmovdqa64 zmm3, [{i}+192]\n",
"vmovdqa64 zmm12, [{i}+768]\n",
"vmovdqa64 zmm21, [{i}+1344]\n",
band4_fold!(3,12,21,$rot),
"vmovdqa64 zmm4, [{i}+256]\n",
"vmovdqa64 zmm13, [{i}+832]\n",
"vmovdqa64 zmm22, [{i}+1408]\n",
band4_fold!(4,13,22,$rot),
"vmovdqa64 zmm5, [{i}+320]\n",
"vmovdqa64 zmm14, [{i}+896]\n",
"vmovdqa64 zmm23, [{i}+1472]\n",
band4_fold!(5,14,23,$rot),
"vmovdqa64 zmm6, [{i}+384]\n",
"vmovdqa64 zmm15, [{i}+960]\n",
"vmovdqa64 zmm24, [{i}+1536]\n",
band4_fold!(6,15,24,$rot),
"vmovdqa64 zmm7, [{i}+448]\n",
"vmovdqa64 zmm16, [{i}+1024]\n",
"vmovdqa64 zmm25, [{i}+1600]\n",
band4_fold!(7,16,25,$rot),
"vmovdqa64 zmm8, [{i}+512]\n",
"vmovdqa64 zmm17, [{i}+1088]\n",
"vmovdqa64 zmm26, [{i}+1664]\n",
band4_fold!(8,17,26,$rot),
            bar_a0!(9),
            mont_mem!("t5", "", 12, 15, 28, $rot),
            bar_a0!(0),
            mont_mem!("t5", "+16", 3, 6, 29, $rot),
            bfly!(9, 12, 15, 28),
            pfw_next!(1728, 2304, 2880),
            bar_a0!(18),
            mont_mem!("t5", "+32", 21, 24, 28, $rot),
            bfly!(0, 3, 6, 29),
            pfw_next!(1920, 2496, 3072),
            mont_mem!("t5", "", 13, 16, 29, $rot),
            bfly!(18, 21, 24, 28),
            pfw_next!(2112, 2688, 3264),
            mont_mem!("t5", "+16", 4, 7, 28, $rot),
            bfly!(10, 13, 16, 29),
            pfw_next!(1792, 2368, 2944),
            mont_mem!("t5", "+32", 22, 25, 29, $rot),
            bfly!(1, 4, 7, 28),
            pfw_next!(1984, 2560, 3136),
            mont_mem!("t5", "", 14, 17, 28, $rot),
            bfly!(19, 22, 25, 29),
            pfw_next!(2176, 2752, 3328),
            mont_mem!("t5", "+16", 5, 8, 29, $rot),
            bfly!(11, 14, 17, 28),
            pfw_next!(1856, 2432, 3008),
            mont_mem!("t5", "+32", 23, 26, 28, $rot),
            bfly!(2, 5, 8, 29),
            pfw_next!(2048, 2624, 3200),
            bfly!(20, 23, 26, 28),
            pfw_next!(2240, 2816, 3392),
            level6_mem!(plain "", 9, 10, 11, 28, $rot),
            level6_mem!(plain "+16", 15, 16, 17, 29, $rot),
            bfly!(9, 10, 11, 28, 0, 64, 128),
            level6_mem!(plain "+32", 12, 13, 14, 28, $rot),
            bfly!(15, 16, 17, 29, 192, 256, 320),
            level6_mem!(plain "+48", 0, 1, 2, 29, $rot),
            bfly!(12, 13, 14, 28, 384, 448, 512),
            level6_mem!(plain "+64", 6, 7, 8, 28, $rot),
            bfly!(0, 1, 2, 29, 576, 640, 704),
            level6_mem!(plain "+80", 3, 4, 5, 29, $rot),
            bfly!(6, 7, 8, 28, 768, 832, 896),
            level6_mem!(plain "+96", 18, 19, 20, 28, $rot),
            bfly!(3, 4, 5, 29, 960, 1024, 1088),
            level6_mem!(plain "+112", 24, 25, 26, 29, $rot),
            bfly!(18, 19, 20, 28, 1152, 1216, 1280),
            level6_mem!(plain "+128", 21, 22, 23, 28, $rot),
            bfly!(24, 25, 26, 29, 1344, 1408, 1472),
            bfly!(21, 22, 23, 28, 1536, 1600, 1664),
)
    };
}

#[inline(never)]
#[target_feature(enable="avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn tail27_sms_band4_leaf(
    bp: *const i16,
    op: *mut i16,
    t4: *const u32,
    t5: *const u32,
    t6: *const u32,
    cv: *const i16,
) {
    core::arch::asm!(
        tail27_sms_band4!(),
        i = in(reg) bp,
        o = in(reg) op,
        
        t5 = in(reg) t5,
        t6 = in(reg) t6,
        c = in(reg) cv,
        out("zmm0") _,
        out("zmm1") _,
        out("zmm2") _,
        out("zmm3") _,
        out("zmm4") _,
        out("zmm5") _,
        out("zmm6") _,
        out("zmm7") _,
        out("zmm8") _,
        out("zmm9") _,
        out("zmm10") _,
        out("zmm11") _,
        out("zmm12") _,
        out("zmm13") _,
        out("zmm14") _,
        out("zmm15") _,
        out("zmm16") _,
        out("zmm17") _,
        out("zmm18") _,
        out("zmm19") _,
        out("zmm20") _,
        out("zmm21") _,
        out("zmm22") _,
        out("zmm23") _,
        out("zmm24") _,
        out("zmm25") _,
        out("zmm26") _,
        out("zmm27") _,
        out("zmm28") _,
        out("zmm29") _,
        out("zmm30") _,out("zmm31") _,
        options(nostack)
    );
}

// Runs of the hot leaves. One call transforms the `n` consecutive in-place 27-vector blocks of
// one tail block index, i.e. that block of every lockstep pair batch of the quarter. The modulus
// stays in zmm27 and the rotation's Montgomery low factor in zmm31 for the whole run: a block
// neither reloads the modulus nor reads the rotation factor from the constant block for each of
// its 27 rotations, and the H blocks cost one call instead of H. The block bodies are the leaf
// texts above with that operand in zmm31, so every instruction computes the same words. Band 4
// takes the zero of its first-level negations from a zeroing idiom on the butterfly temporary,
// which is dead at each of those points, instead of from zmm31.
macro_rules! tail27_scaled_held {
    () => {
        tail27_scaled!(lut, plain, bfly, "zmm31")
    };
}
macro_rules! tail27_sms_band0_held {
    () => {
        tail27_sms_band0!(body "zmm31")
    };
}
macro_rules! tail27_sms_band4_held {
    () => {
        tail27_sms_band4!(body "vpxord zmm28, zmm28, zmm28\n", "zmm28", "zmm31")
    };
}

macro_rules! bfly_ip {
    ($a0:literal, $a1:literal, $a2:literal, $t:literal, $o0:literal, $o1:literal, $o2:literal) => {
        concat!(
            "vpaddw zmm30, zmm", $a1, ", zmm", $a2, "\n",
            "vpsubw zmm", $a2, ", zmm", $a0, ", zmm", $a2, "\n",
            "vpaddw zmm", $a2, ", zmm", $a2, ", zmm", $t, "\n",
            "vmovdqa64 [{i}+", $o1, "], zmm", $a2, "\n",
            "vpsubw zmm", $a1, ", zmm", $a0, ", zmm", $a1, "\n",
            "vpsubw zmm", $a1, ", zmm", $a1, ", zmm", $t, "\n",
            "vmovdqa64 [{i}+", $o2, "], zmm", $a1, "\n",
            "vpaddw zmm", $a0, ", zmm", $a0, ", zmm30\n",
            "vmovdqa64 [{i}+", $o0, "], zmm", $a0, "\n",
        )
    };
}

macro_rules! pfw_bp {
    ($off:literal) => {
        concat!("prefetchw [{pf_bp}+", $off, "]\n")
    };
}
macro_rules! pftw {
    ($off:literal) => {
        concat!("prefetcht0 [{pf_tw}", $off, "]\n")
    };
}

/// Level 4 for scaled bands (`j = 1, 2, 3, 5`) with `+om` permanently held in `zmm29` and
/// `t4[0..4]` register-cached in `(zmm8, zmm17, zmm26, zmm14)`:
/// - Freeing `zmm26` from `+om` lets `(w1, w1', w2)` stay live all the way into butterfly 8
///   (only `[{t4}+192]` is read from memory on butterfly 8 -> `34` loads/blk vs `38` in `stack3`),
///   eliminates the per-iteration `+om` preload (`-1` loop insn), and keeps butterflies `0..6`
///   2-way software-pipelined via `zmm28` and dead `zmm23`.
macro_rules! level4_reg {
    (plain $a0:literal, $a1:literal, $a2:literal, $o0:literal, $o1:literal, $o2:literal, $t:literal) => {
        concat!(
            "vmovdqa64 zmm", $a0, ", [{i}+", $o0, "]\n",
            "vmovdqa64 zmm", $a1, ", [{i}+", $o1, "]\n",
            "vmovdqa64 zmm", $a2, ", [{i}+", $o2, "]\n",
            "vpmullw zmm", $t, ", zmm", $a1, ", zmm17\n",
            "vpmulhw zmm", $a1, ", zmm", $a1, ", zmm8\n",
            "vpmulhw zmm", $t, ", zmm", $t, ", zmm27\n",
            "vpsubw zmm", $a1, ", zmm", $a1, ", zmm", $t, "\n",
            "vpmullw zmm", $t, ", zmm", $a2, ", zmm14\n",
            "vpmulhw zmm", $a2, ", zmm", $a2, ", zmm26\n",
            "vpmulhw zmm", $t, ", zmm", $t, ", zmm27\n",
            "vpsubw zmm", $a2, ", zmm", $a2, ", zmm", $t, "\n",
            "vpsubw zmm", $t, ", zmm", $a1, ", zmm", $a2, "\n",
            "vpmullw zmm30, zmm", $t, ", zmm31\n",
            "vpmulhw zmm", $t, ", zmm", $t, ", zmm29\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm", $t, ", zmm", $t, ", zmm30\n",
        )
    };
    (bar $a0:literal, $a1:literal, $a2:literal, $o0:literal, $o1:literal, $o2:literal, $t:literal) => {
        concat!(
            level4_reg!(plain $a0, $a1, $a2, $o0, $o1, $o2, $t),
            bar_a0!($a0),
        )
    };
}
macro_rules! tail27_l4_scaled {
    () => {
        concat!(
            "vmovdqa64 zmm8, [{t4}+0]\n",
            "vmovdqa64 zmm17, [{t4}+64]\n",
            "vmovdqa64 zmm26, [{t4}+128]\n",
            "vmovdqa64 zmm14, [{t4}+192]\n",
            level4_reg!(plain 0, 9, 18, 0, 576, 1152, 28),
            level4_reg!(plain 3, 12, 21, 192, 768, 1344, 23),
            bfly!(0, 9, 18, 28),
            level4_reg!(plain 6, 15, 24, 384, 960, 1536, 28),
            bfly!(3, 12, 21, 23),
            level4_reg!(bar 1, 10, 19, 64, 640, 1216, 23),
            bfly!(6, 15, 24, 28),
            level4_reg!(plain 4, 13, 22, 256, 832, 1408, 28),
            bfly!(1, 10, 19, 23),
            level4_reg!(plain 7, 16, 25, 448, 1024, 1600, 23),
            bfly!(4, 13, 22, 28),
            level4_reg!(bar 2, 11, 20, 128, 704, 1280, 28),
            bfly!(7, 16, 25, 23),
            // Butterfly 7 (5, 14, 23) split-pipelined: mont_tw uses only zmm30 (preserving u_6 in zmm28),
            // then bfly 6 completes, then butterfly 7's rotation runs into zmm28.
            "vmovdqa64 zmm23, [{i}+1472]\n",
            "vpmullw zmm30, zmm23, zmm14\n",
            "vpmulhw zmm23, zmm23, zmm26\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm23, zmm23, zmm30\n",
            "vmovdqa64 zmm14, [{i}+896]\n",
            "vpmullw zmm30, zmm14, zmm17\n",
            "vpmulhw zmm14, zmm14, zmm8\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm14, zmm14, zmm30\n",
            bfly!(2, 11, 20, 28),
            "vpsubw zmm28, zmm14, zmm23\n",
            "vpmullw zmm30, zmm28, zmm31\n",
            "vpmulhw zmm28, zmm28, zmm29\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm28, zmm28, zmm30\n",
            // Butterfly 8 (8, 17, 26) split-pipelined: uses dead zmm5 + zmm30 (preserving u_7 in zmm28)
            // so zmm26 (w2), zmm17 (w1'), zmm8 (w1), zmm29 (+om) all come from registers (only [{t4}+192]
            // read from memory), then a0 (zmm5) loads and bfly 7 completes before butterfly 8 rotates.
            "vmovdqa64 zmm5, [{i}+1664]\n",
            "vpmullw zmm30, zmm5, [{t4}+192]\n",
            "vpmulhw zmm26, zmm5, zmm26\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm26, zmm26, zmm30\n",
            "vmovdqa64 zmm5, [{i}+1088]\n",
            "vpmullw zmm30, zmm5, zmm17\n",
            "vpmulhw zmm17, zmm5, zmm8\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm17, zmm17, zmm30\n",
            "vmovdqa64 zmm5, [{i}+320]\n",
            bfly!(5, 14, 23, 28),
            "vpsubw zmm28, zmm17, zmm26\n",
            "vpmullw zmm30, zmm28, zmm31\n",
            "vpmulhw zmm28, zmm28, zmm29\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm28, zmm28, zmm30\n",
            "vmovdqa64 zmm8, [{i}+512]\n",
            bfly!(8, 17, 26, 28),
        )
    };
}

/// Level 4 for band 0 (`j = 0`), with `+om` permanently in `zmm29` (zero twiddle/`+om` loads,
/// `-1` loop insn) and full 9/9 2-way pipelining via `zmm28` and dead `zmm8`.
macro_rules! band0_prep {
    (plain $a0:literal, $a1:literal, $a2:literal, $o0:literal, $o1:literal, $o2:literal, $t:literal) => {
        concat!(
            "vmovdqa64 zmm", $a0, ", [{i}+", $o0, "]\n",
            "vmovdqa64 zmm", $a1, ", [{i}+", $o1, "]\n",
            "vmovdqa64 zmm", $a2, ", [{i}+", $o2, "]\n",
            "vpsubw zmm", $t, ", zmm", $a1, ", zmm", $a2, "\n",
            "vpmullw zmm30, zmm", $t, ", zmm31\n",
            "vpmulhw zmm", $t, ", zmm", $t, ", zmm29\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm", $t, ", zmm", $t, ", zmm30\n",
        )
    };
    (bar $a0:literal, $a1:literal, $a2:literal, $o0:literal, $o1:literal, $o2:literal, $t:literal) => {
        concat!(
            band0_prep!(plain $a0, $a1, $a2, $o0, $o1, $o2, $t),
            bar_a0!($a0),
        )
    };
}
macro_rules! tail27_l4_band0 {
    () => {
        concat!(
            band0_prep!(plain 0, 9, 18, 0, 576, 1152, 28),
            band0_prep!(plain 3, 12, 21, 192, 768, 1344, 8),
            bfly!(0, 9, 18, 28),
            band0_prep!(plain 6, 15, 24, 384, 960, 1536, 28),
            bfly!(3, 12, 21, 8),
            band0_prep!(bar 1, 10, 19, 64, 640, 1216, 8),
            bfly!(6, 15, 24, 28),
            band0_prep!(plain 4, 13, 22, 256, 832, 1408, 28),
            bfly!(1, 10, 19, 8),
            band0_prep!(plain 7, 16, 25, 448, 1024, 1600, 8),
            bfly!(4, 13, 22, 28),
            band0_prep!(bar 2, 11, 20, 128, 704, 1280, 28),
            bfly!(7, 16, 25, 8),
            band0_prep!(plain 5, 14, 23, 320, 896, 1472, 8),
            bfly!(2, 11, 20, 28),
            // Butterfly 8 (8, 17, 26) pipelined: compute u_8 in zmm28 while zmm8 holds u_7,
            // then finish bfly 7 and load a0 into zmm8.
            "vmovdqa64 zmm17, [{i}+1088]\n",
            "vmovdqa64 zmm26, [{i}+1664]\n",
            "vpsubw zmm28, zmm17, zmm26\n",
            "vpmullw zmm30, zmm28, zmm31\n",
            "vpmulhw zmm28, zmm28, zmm29\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm28, zmm28, zmm30\n",
            bfly!(5, 14, 23, 8),
            "vmovdqa64 zmm8, [{i}+512]\n",
            bfly!(8, 17, 26, 28),
        )
    };
}

/// Level 4 for band 4 (`j = 4`) with cyclic register rename, `+om` permanently in `zmm29`
/// (zero twiddle/`+om` loads, `-1` loop insn), and full 9/9 2-way pipelining via `zmm28` and dead `zmm26`.
macro_rules! band4_prep {
    (plain $a0:literal, $a1:literal, $a2:literal, $o0:literal, $o1:literal, $o2:literal, $t:literal) => {
        concat!(
            "vmovdqa64 zmm", $a0, ", [{i}+", $o0, "]\n",
            "vmovdqa64 zmm", $a1, ", [{i}+", $o1, "]\n",
            "vmovdqa64 zmm", $a2, ", [{i}+", $o2, "]\n",
            "vpaddw zmm", $t, ", zmm", $a1, ", zmm", $a2, "\n",
            "vpmullw zmm30, zmm", $t, ", zmm31\n",
            "vpmulhw zmm", $t, ", zmm", $t, ", zmm29\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm", $t, ", zmm", $t, ", zmm30\n",
        )
    };
    (bar $a0:literal, $a1:literal, $a2:literal, $o0:literal, $o1:literal, $o2:literal, $t:literal) => {
        concat!(
            band4_prep!(plain $a0, $a1, $a2, $o0, $o1, $o2, $t),
            bar_a0!($a0),
        )
    };
}
macro_rules! band4_bfly {
    ($a0:literal, $a1:literal, $a2:literal, $t:literal) => {
        concat!(
            "vpsubw zmm30, zmm", $a2, ", zmm", $a1, "\n",
            "vpsubw zmm", $a2, ", zmm", $a0, ", zmm", $a2, "\n",
            "vpsubw zmm", $a2, ", zmm", $a2, ", zmm", $t, "\n",
            "vpaddw zmm", $a1, ", zmm", $a0, ", zmm", $a1, "\n",
            "vpaddw zmm", $a1, ", zmm", $a1, ", zmm", $t, "\n",
            "vpaddw zmm", $a0, ", zmm", $a0, ", zmm30\n",
        )
    };
}
macro_rules! tail27_l4_band4_renamed {
    () => {
        concat!(
            band4_prep!(plain 18, 0, 9, 0, 576, 1152, 28),
            band4_prep!(plain 21, 3, 12, 192, 768, 1344, 26),
            band4_bfly!(18, 0, 9, 28),
            band4_prep!(plain 24, 6, 15, 384, 960, 1536, 28),
            band4_bfly!(21, 3, 12, 26),
            band4_prep!(bar 19, 1, 10, 64, 640, 1216, 26),
            band4_bfly!(24, 6, 15, 28),
            band4_prep!(plain 22, 4, 13, 256, 832, 1408, 28),
            band4_bfly!(19, 1, 10, 26),
            band4_prep!(plain 25, 7, 16, 448, 1024, 1600, 26),
            band4_bfly!(22, 4, 13, 28),
            band4_prep!(bar 20, 2, 11, 128, 704, 1280, 28),
            band4_bfly!(25, 7, 16, 26),
            band4_prep!(plain 23, 5, 14, 320, 896, 1472, 26),
            band4_bfly!(20, 2, 11, 28),
            // Butterfly 8 (26, 8, 17) pipelined: compute u_8 in zmm28 while zmm26 holds u_7,
            // then finish bfly 7 and load a0 into zmm26.
            "vmovdqa64 zmm8, [{i}+1088]\n",
            "vmovdqa64 zmm17, [{i}+1664]\n",
            "vpaddw zmm28, zmm8, zmm17\n",
            "vpmullw zmm30, zmm28, zmm31\n",
            "vpmulhw zmm28, zmm28, zmm29\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm28, zmm28, zmm30\n",
            band4_bfly!(23, 5, 14, 26),
            "vmovdqa64 zmm26, [{i}+512]\n",
            band4_bfly!(26, 8, 17, 28),
        )
    };
}

/// Split-pipeline twin Montgomery twiddle multiply using ONLY `zmm30` as temporary, leaving
/// the previous butterfly's rotation result `u` untouched in `zmm28` and `+om` permanently in `zmm29`.
macro_rules! mont_tw {
    ($tw:literal, $off:literal, $a1:literal, $a2:literal) => {
        concat!(
            "vpmullw zmm30, zmm", $a1, ", [{", $tw, "}+0", $off, "*16+64]\n",
            "vpmulhw zmm", $a1, ", zmm", $a1, ", [{", $tw, "}+0", $off, "*16+0]\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm", $a1, ", zmm", $a1, ", zmm30\n",
            "vpmullw zmm30, zmm", $a2, ", [{", $tw, "}+0", $off, "*16+192]\n",
            "vpmulhw zmm", $a2, ", zmm", $a2, ", [{", $tw, "}+0", $off, "*16+128]\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm", $a2, ", zmm", $a2, ", zmm30\n",
        )
    };
}

/// Split-pipeline omega rotation producing `u` in `zmm28` using permanent `+om` (`zmm29`) and
/// `+omp` (`zmm31`), leaving `zmm30` dead for the next butterfly's `mont_tw!` (and `bar_a0!`).
macro_rules! mont_rot_om29 {
    ($a1:literal, $a2:literal) => {
        concat!(
            "vpsubw zmm28, zmm", $a1, ", zmm", $a2, "\n",
            "vpmullw zmm30, zmm28, zmm31\n",
            "vpmulhw zmm28, zmm28, zmm29\n",
            "vpmulhw zmm30, zmm30, zmm27\n",
            "vpsubw zmm28, zmm28, zmm30\n",
        )
    };
}

/// Shared Level 5 + Level 6 body for all six bands over contiguous `SMS_TW56` (`t56`), with `+om`
/// permanently held in `zmm29` AND full 2-way split-pipelining across all 18 butterflies of L5+L6:
/// - Interleaving `mont_tw!(next)` (uses only `zmm30`) between `mont_rot_om29!(cur)` (output in
///   `zmm28`) and `bfly!(cur, 28)` keeps full 2-way pipelining in L5 AND L6 (and across the L5->L6
///   boundary) with ZERO extra registers, cutting 12 loads/blk + 1 loop insn vs `stack3` while
///   reducing Reservation Station dwell time for both `bfly` and `mont_rot`.
macro_rules! tail27_l56_shared {
    () => {
        concat!(
            bar_a0!(0),
            mont_tw!("t56", "", 3, 6),
            mont_rot_om29!(3, 6),
            pfw_bp!(0),
            bar_a0!(18),
            mont_tw!("t56", "+16", 21, 24),
            pfw_bp!(576),
            bfly!(0, 3, 6, 28),
            mont_rot_om29!(21, 24),
            pfw_bp!(1152),
            pftw!("-128"),
            bar_a0!(9),
            mont_tw!("t56", "+32", 12, 15),
            pfw_bp!(192),
            bfly!(18, 21, 24, 28),
            mont_rot_om29!(12, 15),
            mont_tw!("t56", "", 4, 7),
            pfw_bp!(768),
            bfly!(9, 12, 15, 28),
            mont_rot_om29!(4, 7),
            pftw!("-64"),
            mont_tw!("t56", "+16", 22, 25),
            pfw_bp!(1344),
            bfly!(1, 4, 7, 28),
            mont_rot_om29!(22, 25),
            mont_tw!("t56", "+32", 13, 16),
            pfw_bp!(384),
            bfly!(19, 22, 25, 28),
            mont_rot_om29!(13, 16),
            pftw!(""),
            mont_tw!("t56", "", 5, 8),
            pfw_bp!(960),
            bfly!(10, 13, 16, 28),
            mont_rot_om29!(5, 8),
            mont_tw!("t56", "+16", 23, 26),
            pfw_bp!(1536),
            bfly!(2, 5, 8, 28),
            mont_rot_om29!(23, 26),
            mont_tw!("t56", "+32", 14, 17),
            pfw_bp!(64),
            bfly!(20, 23, 26, 28),
            mont_rot_om29!(14, 17),
            pfw_bp!(640),

            // L5 -> L6 overlap: L6 butterfly 0 (1, 2) starts while L5 butterfly 8 (11, 14, 17) finishes.
            mont_tw!("t56", "+48", 1, 2),
            bfly!(11, 14, 17, 28),
            pfw_bp!(1216),
            mont_rot_om29!(1, 2),

            mont_tw!("t56", "+64", 7, 8),
            pfw_bp!(256),
            bfly_ip!(0, 1, 2, 28, 0, 64, 128),
            pftw!("+64"),
            pfw_bp!(832),
            mont_rot_om29!(7, 8),

            mont_tw!("t56", "+80", 4, 5),
            pfw_bp!(1408),
            bfly_ip!(6, 7, 8, 28, 192, 256, 320),
            pfw_bp!(448),
            mont_rot_om29!(4, 5),

            mont_tw!("t56", "+96", 19, 20),
            pfw_bp!(1024),
            bfly_ip!(3, 4, 5, 28, 384, 448, 512),
            pfw_bp!(1600),
            mont_rot_om29!(19, 20),

            mont_tw!("t56", "+112", 25, 26),
            pfw_bp!(128),
            bfly_ip!(18, 19, 20, 28, 576, 640, 704),
            pftw!("+128"),
            mont_rot_om29!(25, 26),

            mont_tw!("t56", "+128", 22, 23),
            pfw_bp!(704),
            bfly_ip!(24, 25, 26, 28, 768, 832, 896),
            pfw_bp!(1280),
            mont_rot_om29!(22, 23),

            mont_tw!("t56", "+144", 10, 11),
            pfw_bp!(320),
            bfly_ip!(21, 22, 23, 28, 960, 1024, 1088),
            pfw_bp!(896),
            mont_rot_om29!(10, 11),

            mont_tw!("t56", "+160", 16, 17),
            pfw_bp!(1472),
            bfly_ip!(9, 10, 11, 28, 1152, 1216, 1280),
            pftw!("+192"),
            mont_rot_om29!(16, 17),

            mont_tw!("t56", "+176", 13, 14),
            pfw_bp!(512),
            bfly_ip!(15, 16, 17, 28, 1344, 1408, 1472),
            pfw_bp!(1088),
            mont_rot_om29!(13, 14),
            bfly_ip!(12, 13, 14, 28, 1536, 1600, 1664),
            pfw_bp!(1664),
        )
    };
}

/// Unified run of all three SMS tail bands over contiguous `SMS_TW56` (`t56`) with exact
/// cross-block `bp` and `SMS_TW56[kk + 1]` prefetching.
/// - `kind_tw`: bits `0..2` = band kind (`0` = scaled, `1` = band 0, `2` = band 4); upper bits =
///   `tw_inc` (`384` when `n >= 9` and block `kk + 1` follows, else `0`). Keeping all 6 arguments
///   in registers allows `r3pair_tail_block_next` to tail-call directly without stack args.
/// - `next_bp`: exact `bp_{j+1}[0]` (skipping the 320B pad) when another block follows in this
///   claim, else already-hot `bp_j[n - 1]`.
#[inline(never)]
#[target_feature(enable="avx512f,avx512bw,avx512vl,avx512vbmi,avx512vbmi2,avx512vnni,gfni")]
unsafe fn tail27_sms_run(
    bp: *mut i16,
    n: usize,
    kind_tw: usize,
    t4: *const u32,
    t56: *const u32,
    next_bp: *const i16,
) {
    let kind = kind_tw & 3;
    let tw_inc = kind_tw & !3;
    debug_assert!(n > 0 && kind <= 2);
    debug_assert!(tw_inc == 0 || (tw_inc == 384 && n >= 9));
    let cv = tables::<9721>().cv.as_ptr() as *const i16;
    core::arch::asm!(
        "vmovdqa64 zmm27, [{c}]",
        "vmovdqa64 zmm29, [{c}+64]",
        "vmovdqa64 zmm31, [{c}+128]",
        "mov {tw_inc:e}, {kind:e}",
        "and {tw_inc:e}, -4",
        "and {kind:e}, 3",
        "lea {pf_bp}, [{i}+1728]",
        "cmp {n}, 1",
        "cmove {pf_bp}, {next_bp}",
        "lea {pf_tw}, [{t56}+128]",
        "test {kind}, {kind}",
        "jz 7f",
        "cmp {kind}, 1",
        "jne 8f",
        // Cold quarter entry (`j = 0`): hide L2 latency of first triple + first 4 t5 CLs during L4_band0.
        "prefetchw [{i}]",
        "prefetchw [{i}+576]",
        "prefetchw [{i}+1152]",
        "prefetcht0 [{t56}]",
        "prefetcht0 [{t56}+64]",
        "prefetcht0 [{t56}+128]",
        "prefetcht0 [{t56}+192]",
        "lea {kind}, [rip + 3f]",
        "jmp 3f",
        "8:",
        "lea {kind}, [rip + 4f]",
        "jmp 4f",
        "7:",
        "lea {kind}, [rip + 2f]",
        ".p2align 6",
        "2:",
        tail27_l4_scaled!(),
        "5:",
        tail27_l56_shared!(),
        "add {i}, 1728",
        "dec {n}",
        "jz 6f",
        "xor {tmp:e}, {tmp:e}",
        "cmp {n}, 8",
        "cmovbe {tmp}, {tw_inc}",
        "lea {pf_bp}, [{tmp}+{tmp}]",
        "lea {pf_bp}, [{pf_bp}+{pf_bp}]",
        "lea {pf_bp}, [{pf_bp}+{pf_bp}]",
        "cmove {tmp}, {pf_bp}",
        "add {pf_tw}, {tmp}",
        "lea {pf_bp}, [{i}+1728]",
        "cmp {n}, 1",
        "cmove {pf_bp}, {next_bp}",
        "jmp {kind}",
        ".p2align 6",
        "3:",
        tail27_l4_band0!(),
        "jmp 5b",
        ".p2align 6",
        "4:",
        tail27_l4_band4_renamed!(),
        "jmp 5b",
        "6:",
        i = inout(reg) bp => _,
        n = inout(reg) n => _,
        kind = inout(reg) kind_tw => _,
        t4 = in(reg) t4,
        t56 = in(reg) t56,
        next_bp = in(reg) next_bp,
        c = in(reg) cv,
        tw_inc = out(reg) _,
        pf_bp = out(reg) _,
        pf_tw = out(reg) _,
        tmp = out(reg) _,
        out("zmm0") _,
        out("zmm1") _,
        out("zmm2") _,
        out("zmm3") _,
        out("zmm4") _,
        out("zmm5") _,
        out("zmm6") _,
        out("zmm7") _,
        out("zmm8") _,
        out("zmm9") _,
        out("zmm10") _,
        out("zmm11") _,
        out("zmm12") _,
        out("zmm13") _,
        out("zmm14") _,
        out("zmm15") _,
        out("zmm16") _,
        out("zmm17") _,
        out("zmm18") _,
        out("zmm19") _,
        out("zmm20") _,
        out("zmm21") _,
        out("zmm22") _,
        out("zmm23") _,
        out("zmm24") _,
        out("zmm25") _,
        out("zmm26") _,
        out("zmm27") _,
        out("zmm28") _,
        out("zmm29") _,
        out("zmm30") _,
        out("zmm31") _,
        options(nostack)
    );
}

#[inline(always)]
unsafe fn tail27_scaled_run(bp: *mut i16, n: usize, t4: *const u32, t56: *const u32, _cv: *const i16) {
    let last_bp = bp.add(27 * 32 * (n - 1));
    tail27_sms_run(bp, n, 0, t4, t56, last_bp);
}

#[inline(always)]
unsafe fn tail27_sms_band0_run(bp: *mut i16, n: usize, t56: *const u32, _cv: *const i16) {
    let last_bp = bp.add(27 * 32 * (n - 1));
    tail27_sms_run(bp, n, 1, core::ptr::null(), t56, last_bp);
}

#[inline(always)]
unsafe fn tail27_sms_band4_run(bp: *mut i16, n: usize, t56: *const u32, _cv: *const i16) {
    let last_bp = bp.add(27 * 32 * (n - 1));
    tail27_sms_run(bp, n, 2, core::ptr::null(), t56, last_bp);
}

#[cfg(test)]
mod held_run_tests {
    use super::*;

    const BLOCK: usize = 27 * 32;
    #[repr(C, align(64))]
    struct Blocks([i16; 18 * BLOCK]);

    /// Each run equals its single-block leaf applied to every block, for all 24 twiddle sets, on
    /// arbitrary words (both are the same wrapping word operations), and writes only its blocks.
    #[test]
    fn held_runs_match_the_single_block_leaves() {
        let t = tables::<9721>();
        let cv = t.cv.as_ptr() as *const i16;
        let mut s = 0x2545_f491_4f6c_dd1du64;
        let mut rnd = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        for n in [1usize, 2, 7, 16] {
            for kk in 0..24 {
                let j = kk % 6;
                let mut input = Box::new(Blocks([0; 18 * BLOCK]));
                for (i, x) in input.0.iter_mut().enumerate() {
                    *x = match (i / BLOCK + i / 7 + kk) % 6 {
                        0 => 0,
                        1 => i16::MAX,
                        2 => i16::MIN,
                        3 => ((rnd() % 62_593) as i32 - 31_296) as i16,
                        _ => rnd() as i16,
                    };
                }
                let mut expected = Box::new(Blocks(input.0));
                let mut got = Box::new(Blocks(input.0));
                unsafe {
                    let t4 = SMS_BAND_T4.band_ptr(j);
                    let t5 = SMS_TWIDDLES.t5.as_ptr().add(12 * kk).cast::<u32>();
                    let t6 = SMS_TWIDDLES.t6.as_ptr().add(36 * kk).cast::<u32>();
                    let t56 = SMS_TW56.block_ptr(kk);
                    for b in 1..=n {
                        let (p, o) = (input.0.as_ptr().add(BLOCK * b), expected.0.as_mut_ptr().add(BLOCK * b));
                        match j {
                            0 => tail27_sms_band0_leaf(p, o, t4, t5, t6, cv),
                            4 => tail27_sms_band4_leaf(p, o, t4, t5, t6, cv),
                            _ => tail27_scaled_leaf(p, o, t4, t5, t6, cv),
                        }
                    }
                    let g = got.0.as_mut_ptr().add(BLOCK);
                    match j {
                        0 => tail27_sms_band0_run(g, n, t56, cv),
                        4 => tail27_sms_band4_run(g, n, t56, cv),
                        _ => tail27_scaled_run(g, n, t4, t56, cv),
                    }
                }
                assert!(got.0 == expected.0, "n={n} kk={kk}");
            }
        }
    }

    #[test]
    fn crossblk_prefetch_v2_matches_single_blocks() {
        let mut s = 0xd1b5_4a32_d192_ed03u64;
        let mut rnd = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        };
        const H: usize = 16;
        const BLK_WORDS: usize = 32 * r3pair_blk_vecs(H);
        #[repr(C, align(64))]
        struct Quarter([i16; 6 * BLK_WORDS]);
        for k in 0..4usize {
            let mut input = Box::new(Quarter([0; 6 * BLK_WORDS]));
            for (idx, x) in input.0.iter_mut().enumerate() {
                *x = match (idx + k) % 5 {
                    0 => 0,
                    1 => i16::MAX,
                    2 => i16::MIN,
                    _ => rnd() as i16,
                };
            }
            let mut expected = Box::new(Quarter(input.0));
            let mut got = Box::new(Quarter(input.0));
            unsafe {
                for j in 0..6usize {
                    r3pair_tail_block::<H>(expected.0.as_mut_ptr(), k, j);
                    r3pair_tail_block_next::<H>(got.0.as_mut_ptr(), k, j, j + 1 < 6);
                }
            }
            assert!(got.0 == expected.0, "k={k}");
        }
    }
}
