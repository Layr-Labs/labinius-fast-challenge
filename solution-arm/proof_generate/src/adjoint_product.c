#include <arm_neon.h>
#include <stddef.h>
#include <stdint.h>

typedef uint64x2_t Vec;

static inline Vec mul(uint64_t a, uint64_t b) {
    return vreinterpretq_u64_p128(vmull_p64(a, b));
}

static inline Vec high_mul(Vec a, Vec b) {
    return vreinterpretq_u64_p128(
        vmull_high_p64(vreinterpretq_p64_u64(a), vreinterpretq_p64_u64(b)));
}

static inline uint64_t middle(const uint64_t *raw, const uint64_t *key, size_t n, int vector) {
    Vec m = {0}, u = {0}, v = {0};
    for (size_t i = 0; i < n; ++i, raw += 8, key += 12) {
        for (int j = 0; j < 4; ++j) {
            const uint64_t *k = key + 3*j;
            const Vec w = vld1q_u64(raw + 2*j);
            const uint64_t lo = vgetq_lane_u64(w, 0), hi = vgetq_lane_u64(w, 1);
            if (vector) {
                const Vec lm = vld1q_u64(k);
                const Vec sum = veorq_u64(w, vextq_u64(w, w, 1));
                m = veorq_u64(m, high_mul(sum, lm));
                u = veorq_u64(u, high_mul(w, vextq_u64(lm, lm, 1)));
            } else {
                m = veorq_u64(m, mul(lo ^ hi, k[1]));
                u = veorq_u64(u, mul(hi, k[0]));
            }
            v = veorq_u64(v, mul(lo, k[2]));
        }
    }
    return vgetq_lane_u64(veorq_u64(m, u), 1) ^ vgetq_lane_u64(veorq_u64(m, v), 0);
}

// Each raw row is four 128-bit witness planes. Each key row contains four
// triples (c0^c1, c1, c2^c1). Return limb 2 of the sum of the raw products.
uint64_t adjoint_middle12(const uint64_t *raw, const uint64_t *key, size_t n) {
    return middle(raw, key, n, 0);
}

uint64_t adjoint_middle12_vector(const uint64_t *raw, const uint64_t *key, size_t n) {
    return middle(raw, key, n, 1);
}

static inline Vec add_pair(Vec sum, Vec a, Vec b) {
    const Vec lo = mul(vgetq_lane_u64(a, 0), vgetq_lane_u64(b, 0));
    return veorq_u64(veorq_u64(sum, lo), high_mul(a, b));
}

// Use the same key format, with each vector holding a limb from two planes.
uint64_t adjoint_middle12_pair(const uint64_t *raw, const uint64_t *key, size_t n) {
    Vec m = {0}, u = {0}, v = {0};
    for (size_t i = 0; i < n; ++i, raw += 8, key += 12) {
        for (int j = 0; j < 2; ++j) {
            const uint64x2x2_t w = vld2q_u64(raw+4*j);
            const uint64x2x3_t c = vld3q_u64(key+6*j);
            m = add_pair(m, veorq_u64(w.val[0], w.val[1]), c.val[1]);
            u = add_pair(u, w.val[1], c.val[0]);
            v = add_pair(v, w.val[0], c.val[2]);
        }
    }
    return vgetq_lane_u64(veorq_u64(m, u), 1) ^ vgetq_lane_u64(veorq_u64(m, v), 0);
}
