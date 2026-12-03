// Included in the same private module as narrow_base_compact. All benchmark
// pointers address disjoint, page-aligned full slot arrays.
#[inline(never)]
#[no_mangle]
pub unsafe extern "C" fn diag_promoted_narrow(src: *const i64, dst: *mut i16) {
    let base = core::slice::from_raw_parts(src.cast::<int64x2_t>(), 4 * N);
    narrow_base_compact(base, &mut *dst.cast::<[int16x8_t; N]>());
}

#[inline(never)]
#[no_mangle]
pub unsafe extern "C" fn diag_rust_scalar(src: *const i64, dst: *mut i16) {
    let input = &*src.cast::<[i64; 8 * N]>();
    let output = &mut *dst.cast::<[i16; 8 * N]>();
    for (x, y) in input.iter().zip(output) {
        let r = x % 9721;
        *y = (r - 9721 * i64::from(r > 4860) + 9721 * i64::from(r < -4860)) as i16;
    }
}

#[inline(never)]
#[no_mangle]
pub unsafe extern "C" fn diag_rust_packed(src: *const i64, dst: *mut i16) {
    #[inline(always)]
    unsafe fn quot(x: int64x2_t) -> int32x2_t {
        vmovn_s64(vcvtnq_s64_f64(vmulq_n_f64(vcvtq_f64_s64(x), 1.0 / 9721.0)))
    }
    #[inline(always)]
    unsafe fn pack(a: int32x2_t, b: int32x2_t, c: int32x2_t, d: int32x2_t) -> int16x8_t {
        vcombine_s16(vmovn_s32(vcombine_s32(a, b)), vmovn_s32(vcombine_s32(c, d)))
    }
    for slot in 0..N {
        let ptr = src.add(8 * slot);
        let a = vld1q_s64(ptr);
        let b = vld1q_s64(ptr.add(2));
        let c = vld1q_s64(ptr.add(4));
        let d = vld1q_s64(ptr.add(6));
        let low = pack(vmovn_s64(a), vmovn_s64(b), vmovn_s64(c), vmovn_s64(d));
        let q = pack(quot(a), quot(b), quot(c), quot(d));
        vst1q_s16(dst.add(8 * slot), vmlsq_n_s16(low, q, 9721));
    }
}

#[inline(never)]
#[no_mangle]
pub unsafe extern "C" fn diag_rust_wrap(src: *const i64, dst: *mut i16) {
    diag_promoted_narrow(src, dst);
}

#[inline(never)]
#[no_mangle]
pub unsafe extern "C" fn diag_promoted_sink(xs: *const i16, keys: *const i16,
                                            acc: *mut i64, digits: *mut i16) -> u32 {
    let xs = &*xs.cast::<[[int16x8_t; N]; SWEEP]>();
    let acc = core::slice::from_raw_parts_mut(acc.cast::<int64x2_t>(), 4 * N);
    sink_sve_seq_peel::<false>(xs, keys, acc, 13, digits.cast()) as u32
}

#[inline(never)]
#[no_mangle]
pub unsafe extern "C" fn diag_rust_sink_wrap(xs: *const i16, keys: *const i16,
                                             acc: *mut i64, digits: *mut i16) -> u32 {
    diag_promoted_sink(xs, keys, acc, digits)
}
