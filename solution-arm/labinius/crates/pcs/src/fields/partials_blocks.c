// Source of the partial-evaluations block loop embedded as assembly (fields/partials_blocks.S).
// Generated with: gcc-13 -O3 -mcpu=neoverse-v2 -S (see gen script). Semantics match the Rust
// loop in `partial_evals_sets_tiled` for a full pass of PASS tables:
//   for each block q: prefetch block q+2's tile into L2, transpose the 64 rows of block q into
//   8 byte-pattern tables, and add the 128 lookups x 8 tables into the block's 128 sums.
#include <stdint.h>
#include <stddef.h>
#include <string.h>
#include <arm_neon.h>

static inline __attribute__((always_inline)) void patterns(const uint8_t *p, uint8_t *out) {
  uint8x16_t v[8];
  for (int i = 0; i < 8; i++) v[i] = vld1q_u8(p + 16 * i);
  const uint8x16_t m1 = vdupq_n_u8(0x55), m2 = vdupq_n_u8(0x33);
  for (int i = 0; i < 8; i += 2) { uint8x16_t x = v[i], y = v[i + 1]; v[i] = vbslq_u8(m1, x, vshlq_n_u8(y, 1)); v[i + 1] = vbslq_u8(m1, vshrq_n_u8(x, 1), y); }
  static const int ii[4] = {0, 1, 4, 5};
  for (int k = 0; k < 4; k++) { int i = ii[k]; uint8x16_t x = v[i], y = v[i + 2]; v[i] = vbslq_u8(m2, x, vshlq_n_u8(y, 2)); v[i + 2] = vbslq_u8(m2, vshrq_n_u8(x, 2), y); }
  for (int i = 0; i < 4; i++) { uint8x16_t x = v[i], y = v[i + 4]; v[i] = vsliq_n_u8(x, y, 4); v[i + 4] = vsriq_n_u8(y, x, 4); }
  for (int t = 0; t < 8; t++) vst1q_u8(out + 16 * t, v[t]);
}

// tabs: 8 tables x 256 entries of 16 bytes (contiguous). words: the witness words (16 bytes
// each). sums: blocks x 128 entries. stride, base, end in words; blocks >= 1.
void labinius_partials_blocks_v1(const uint8x16_t *tabs, const uint8_t *words, size_t stride,
                                 size_t base, size_t end, size_t blocks, uint8x16_t *sums) {
  uint8_t pats[8 * 128] __attribute__((aligned(64)));
  // One base register per table, so each lookup is LDR q [base, offset] (GCC otherwise shares
  // one base and adds every offset to it first), and the mask in one register.
  const uint8_t *tb[8];
  for (int x = 0; x < 8; x++) {
    tb[x] = (const uint8_t *)tabs + 4096 * x;
    __asm__("" : "+r"(tb[x]));
  }
  uint64_t mask = 0xff0;
  __asm__("" : "+r"(mask));
  for (size_t q = 0; q < blocks; q++) {
    size_t ahead = q + 2, at = base;
    if (ahead >= blocks) { ahead -= blocks; at = base + 64; }
    if (ahead < blocks && ahead != q && at + 64 <= end) {
      const uint8_t *p = words + 16 * (ahead * stride + at);
      for (int o = 0; o < 1024; o += 64) __asm__ volatile("prfm pldl2keep, [%0]" :: "r"(p + o));
    }
    const uint8_t *src = words + 16 * (q * stride + base);
    for (int x = 0; x < 8; x++) patterns(src + 128 * x, pats + 128 * x);
    uint8x16_t *sum = sums + 128 * q;
    for (int kb = 0; kb < 128; kb += 8) {
      uint64_t idx[8];
      for (int x = 0; x < 8; x++) memcpy(&idx[x], pats + 128 * x + kb, 8);
#pragma GCC unroll 8
      for (int kk = 0; kk < 8; kk++) {
        // Byte offset of each lookup (pattern byte kk times 16) in one instruction: UBFIZ for the
        // low byte, AND with a shifted operand for the others; left to itself GCC emits
        // UBFX + ADD (shifted) + LDR, one more instruction per lookup.
        uint64_t o[8];
#pragma GCC unroll 8
        for (int x = 0; x < 8; x++) {
          if (kk == 0) __asm__("ubfiz %0, %1, 4, 8" : "=r"(o[x]) : "r"(idx[x]));
          else __asm__("and %0, %1, %2, lsr %3" : "=r"(o[x]) : "r"(mask), "r"(idx[x]), "i"(8 * kk - 4));
        }
#define V(x) vld1q_u8(tb[x] + o[x])
        uint8x16_t a = veor3q_u8(V(0), V(1), V(2)), b = veor3q_u8(V(3), V(4), V(5));
        uint8x16_t c = veor3q_u8(sum[kb + kk], V(6), V(7));
        sum[kb + kk] = veor3q_u8(c, a, b);
#undef V
      }
    }
  }
}
