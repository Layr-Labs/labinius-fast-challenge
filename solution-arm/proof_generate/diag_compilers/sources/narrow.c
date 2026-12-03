// Same 648 slots by eight columns and centered residues as narrow_base_compact.
#include <stdint.h>
#include <arm_neon.h>
#define COUNT (648 * 8)

#if FAMILY == 0
void KERNEL(const int64_t *restrict src, int16_t *restrict dst) {
    for (unsigned i = 0; i < COUNT; ++i) {
        int64_t r = src[i] % 9721;
        dst[i] = (int16_t)(r - 9721 * (r > 4860) + 9721 * (r < -4860));
    }
}
#elif FAMILY == 1 || FAMILY == 2
static inline int32x2_t quotient(int64x2_t x) {
    float64x2_t q = vmulq_n_f64(vcvtq_f64_s64(x), 1.0 / 9721.0);
    return vmovn_s64(vcvtnq_s64_f64(q));
}
static inline int32x2_t residue(int64x2_t x) {
    return vmovn_s64(vsubq_s64(x, vmull_n_s32(quotient(x), 9721)));
}
static inline int16x8_t pack(int32x2_t a, int32x2_t b, int32x2_t c, int32x2_t d) {
    return vcombine_s16(vmovn_s32(vcombine_s32(a,b)), vmovn_s32(vcombine_s32(c,d)));
}
void KERNEL(const int64_t *restrict src, int16_t *restrict dst) {
    for (unsigned i = 0; i < COUNT; i += 8) {
        int64x2_t a = vld1q_s64(src+i), b = vld1q_s64(src+i+2);
        int64x2_t c = vld1q_s64(src+i+4), d = vld1q_s64(src+i+6);
#if FAMILY == 1
        int16x8_t result = pack(residue(a), residue(b), residue(c), residue(d));
#else
        // The centered result fits i16. Its low 16 bits therefore suffice.
        int16x8_t low = pack(vmovn_s64(a), vmovn_s64(b), vmovn_s64(c), vmovn_s64(d));
        int16x8_t q = pack(quotient(a), quotient(b), quotient(c), quotient(d));
        int16x8_t result = vmlsq_n_s16(low, q, 9721);
#endif
        vst1q_s16(dst+i, result);
    }
}
#elif FAMILY == 3
extern void diag_promoted_narrow(const int64_t *, int16_t *);
void KERNEL(const int64_t *src, int16_t *dst) { diag_promoted_narrow(src, dst); }
#elif FAMILY == 4
extern int sink_reference(const int16_t *, const void *, void *, unsigned long, int16_t *, const int32_t *);
int KERNEL(const int16_t *xs, const void *keys, void *base, unsigned long groups,
           int16_t *digits, const int32_t *coefficients) {
    return sink_reference(xs, keys, base, groups, digits, coefficients);
}
#endif
