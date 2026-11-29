// A full, contiguous C104 sweep can reuse one front. All hot calls between
// the FPSR clear and read stay in the generated assembly.
use super::*;

#[repr(C)]
struct Context {
    words: [*const u8; LANES],
    next: [*const u8; LANES],
    nib: *mut uint8x16_t,
    front: *mut int16x8_t,
    output: *mut int16x8_t,
    lut: *const i16,
    kc: *const i16,
    c: *const i16,
    t: *const i16,
    count: usize,
}

const _: () = assert!(N == 648 && LANES == 8 && LOCK == 8 && CHUNK == 104 &&
    PF_L1 == 4 && PF_T == 16 && core::mem::size_of::<Context>() == 192);

core::arch::global_asm!(include_str!("sms_sweep_mask.S"), options(raw));

unsafe extern "C" {
    fn labinius_sweep_clip_mask_v1(
        ctx: *const core::ffi::c_void, first: usize,
    ) -> u64;
}

#[inline(never)]
pub(super) unsafe fn full_sweep(
    words: [&[(*const u8, usize); LANES]; 2], t: usize, e: usize,
    nib: &mut [uint8x16_t; N / 4], front: &mut [int16x8_t; N],
    output: &mut [[int16x8_t; N]; SWEEP], kern: &Kernel,
) {
    let next_e = if t == 0 { e } else { e + CHUNK };
    let ctx = Context {
        words: words[t].map(|(base, _)| base.add(e * 64)),
        next: words[1 - t].map(|(base, _)| base.wrapping_add(next_e * 64)),
        nib: nib.as_mut_ptr(),
        front: front.as_mut_ptr(),
        output: output.as_mut_ptr().cast(),
        lut: super::super::weighted::LUT.as_ptr().cast(),
        kc: kern.kc.as_ptr().cast(),
        c: kern.c.as_ptr().cast(),
        t: kern.t6.as_ptr().cast(),
        count: CHUNK,
    };
    let mut failed = labinius_sweep_clip_mask_v1((&ctx as *const Context).cast(), 0);
    // Each bit names one four-transform group. Repair only after the
    // speculative sweep ends, while the original inputs are still available.
    while failed != 0 {
        let first = 4 * failed.trailing_zeros() as usize;
        restore_group(&ctx, words[t], e, first, kern);
        failed &= failed - 1;
    }
}

#[cold]
#[inline(never)]
unsafe fn restore_group(
    ctx: &Context, words: &[(*const u8, usize); LANES],
    e: usize, first: usize, kern: &Kernel,
) {
    let saved: u64;
    core::arch::asm!("mrs {saved}, fpsr", saved = out(reg) saved, options(nostack));
    let nib = &mut *ctx.nib.cast::<[uint8x16_t; N / 4]>();
    let front = &mut *ctx.front.cast::<[int16x8_t; N]>();
    for i in first..first + 4 {
        let input = pass_words(words, crate::RING_ELEMENTS, e, i);
        indices_asm(&input, nib);
        lut_pass2(nib, front, kern);
        replay_tail(front, &mut *ctx.output.cast::<[int16x8_t; N]>().add(i), kern);
    }
    core::arch::asm!("msr fpsr, {saved}", saved = in(reg) saved, options(nostack));
}
