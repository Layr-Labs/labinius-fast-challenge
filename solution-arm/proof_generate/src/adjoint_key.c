#include <arm_neon.h>
#include <stddef.h>
#include <stdint.h>

typedef struct {
    uint64x2_t low;
    uint64_t high;
} Field;

typedef struct {
    uint64x2_t low, high;
} Wide;

static const uint64_t mask34 = (UINT64_C(1) << 34) - 1;

static inline Wide wide_plus(Wide a, Wide b) {
    return (Wide){veorq_u64(a.low, b.low), veorq_u64(a.high, b.high)};
}

static inline void unpack(const uint64_t row[11], Field out[4]) {
    const uint64_t a = row[8], b = row[9], c = row[10];
    out[0] = (Field){vld1q_u64(row), a & mask34};
    out[1] = (Field){vld1q_u64(row + 2), ((a >> 34) | (b << 30)) & mask34};
    out[2] = (Field){vld1q_u64(row + 4), (b >> 4) & mask34};
    out[3] = (Field){vld1q_u64(row + 6), ((b >> 38) | (c << 26)) & mask34};
}

static inline void pack(uint64_t row[11], const Field a[4]) {
    for (size_t i = 0; i < 4; ++i) vst1q_u64(row + 2*i, a[i].low);
    row[8] = a[0].high | (a[1].high << 34);
    row[9] = (a[1].high >> 30) | (a[2].high << 4) | (a[3].high << 38);
    row[10] = a[3].high >> 26;
}

static inline uint64x2_t clmul(uint64_t x, uint64_t y) {
    return vreinterpretq_u64_p128(vmull_p64(x, y));
}

// Multiplication of a field polynomial of degree at most 161 by one short scalar.
static inline Wide short_product(Field a, uint64_t scalar) {
    const uint64x2_t x = clmul(vgetq_lane_u64(a.low, 0), scalar);
    const uint64x2_t y = clmul(vgetq_lane_u64(a.low, 1), scalar);
    const uint64x2_t z = clmul(a.high, scalar);
    const uint64x2_t zero = vdupq_n_u64(0);
    return (Wide){veorq_u64(x, vextq_u64(zero, y, 1)),
                  veorq_u64(z, vextq_u64(y, zero, 1))};
}

static inline Wide times_t(Wide a) {
    const uint64x2_t c0 = vshrq_n_u64(a.low, 63);
    const uint64x2_t c1 = vshrq_n_u64(a.high, 63);
    return (Wide){vorrq_u64(vshlq_n_u64(a.low, 1), vextq_u64(vdupq_n_u64(0), c0, 1)),
                  vorrq_u64(vshlq_n_u64(a.high, 1), vextq_u64(c0, c1, 1))};
}

// Each reduced input has degree at most 225. Its upper 64 bits fold once.
static inline Field reduce(Wide a) {
    const uint64_t w2 = vgetq_lane_u64(a.high, 0), w3 = vgetq_lane_u64(a.high, 1);
    const uint64_t top = (w2 >> 34) | (w3 << 30);
    const uint64x2_t correction = {top, top << 17};
    return (Field){veorq_u64(a.low, correction), (w2 & mask34) ^ (top >> 47)};
}

// (a0 + U a1) (s0 + U s1) with U^2 = T. Defer interpolation across digits.
// This fragment follows the ordinary key writer so it can use its Field type.
static inline void twist_middle(Field d, unsigned i, uint64_t out[3]) {
    const uint64_t lane_mask = UINT64_C(0x9249249249249249);
    const uint64x2_t masks[3] = {{lane_mask, lane_mask << 2},
                                {lane_mask << 1, lane_mask},
                                {lane_mask << 2, lane_mask << 1}};
    const uint64x2_t keep = {UINT64_MAX, (UINT64_C(1) << 17) - 1};
    const uint64x2_t p = masks[i % 3], q = masks[(i+1) % 3];

    // D' = low + v*high with v = T^81. Each half has 81 bits.
    const uint64x2_t low = d.low & keep;
    const uint64x2_t upper = vextq_u64(d.low, vdupq_n_u64(d.high), 1);
    const uint64x2_t carry = {d.high << 47, 0};
    const uint64x2_t high = vsriq_n_u64(carry, upper, 17);
    const uint64x2_t sum = low ^ high;
    // On residue i, i+1, i+2, multiply (low, high) by 1, v, v^2 respectively.
    const uint64x2_t a = vbicq_u64(low, q) ^ vbicq_u64(high, p);
    const uint64x2_t b = vbicq_u64(high, q) ^ vbicq_u64(sum, p);
    const uint64x2_t both = a ^ b;

    // C = ((a XOR b) << 30) XOR (a >> 51) XOR (b << 111).
    const uint64_t a0 = vgetq_lane_u64(a, 0), a1 = vgetq_lane_u64(a, 1);
    const uint64_t b0 = vgetq_lane_u64(b, 0), b1 = vgetq_lane_u64(b, 1);
    const uint64_t s0 = vgetq_lane_u64(both, 0), s1 = vgetq_lane_u64(both, 1);
    const uint64_t lo = (s0 << 30) | (a0 >> 51) | (a1 << 13);
    const uint64_t mid = (s0 >> 34) | (s1 << 30) | (b0 << 47);
    const uint64_t hi = (b0 >> 17) | (b1 << 47);
    out[0] = lo ^ mid;
    out[1] = mid;
    out[2] = hi ^ mid;
}

// This fragment follows the fixed h=82 writer and uses its field arithmetic.
static inline Field factored_step(Field term, uint32_t scalar, Field shifted, unsigned wrap) {
    const Wide lifted = {shifted.low, {shifted.high, 0}};
    const Wide addend = wrap ? times_t(lifted) : lifted;
    return reduce(wide_plus(short_product(term, scalar), addend));
}

// rows[element][digit][11], draws = [r0, r1, r2, r3, u32, v32], out[element][12].
void adjoint_factored_middle(const uint64_t *rows, const uint64_t *draws, size_t n, uint64_t *out) {
    if (!n) return;
    const uint32_t u = (uint32_t)draws[4], v = (uint32_t)draws[5];
    for (size_t i = 0; i < n; ++i, rows += 44, out += 12) {
        Wide sum[4] = {0};
        for (size_t d = 0; d < 4; ++d) {
            Field b[4];
            unpack(rows + 11*d, b);
            const uint64_t r = draws[d];
            for (size_t j = 0; j < 4; ++j)
                sum[j] = wide_plus(sum[j], short_product(b[j], r));
        }
        const Field f0 = reduce(sum[0]), f1 = reduce(sum[1]);
        const Field f2 = reduce(sum[2]), f3 = reduce(sum[3]);
        // Multiply by X + u, with X^4 = T.
        const Field g0 = factored_step(f0, u, f3, 1);
        const Field g1 = factored_step(f1, u, f0, 0);
        const Field g2 = factored_step(f2, u, f1, 0);
        const Field g3 = factored_step(f3, u, f2, 0);
        // Multiply by X^2 + v. Reverse the coefficients for the adjoint.
        twist_middle(factored_step(g3, v, g1, 0), 0, out);
        twist_middle(factored_step(g2, v, g0, 0), 1, out + 3);
        twist_middle(factored_step(g1, v, g3, 1), 2, out + 6);
        twist_middle(factored_step(g0, v, g2, 1), 3, out + 9);
    }
}

// The output parity polynomials have 162 coefficients. Multiply by their
// effective weights, reduce modulo T^162+T^81+1, and keep bits 98 through 161.
uint64_t adjoint_projected_tag(const uint64_t *rows, const uint64_t *weights) {
    uint64_t z[6] = {0};
    for (size_t d=0; d<4; ++d, rows+=11) {
        Field p[4];
        unpack(rows,p);
        for (size_t c=0; c<4; ++c, weights+=3) {
            const uint64_t a[3] = {vgetq_lane_u64(p[c].low,0), vgetq_lane_u64(p[c].low,1), p[c].high};
            for (size_t i=0; i<3; ++i) for (size_t j=0; j<3; ++j) {
                const uint64x2_t v = clmul(a[i],weights[j]);
                z[i+j] ^= vgetq_lane_u64(v,0);
                z[i+j+1] ^= vgetq_lane_u64(v,1);
            }
        }
    }
    const uint64_t h0=(z[2]>>34)|(z[3]<<30), h1=(z[3]>>34)|(z[4]<<30), h2=(z[4]>>34)|(z[5]<<30);
    const uint64_t r1=z[1]^h1^(h0<<17);
    const uint64_t r2=(z[2]&mask34)^h2^(h0>>47)^(h1<<17);
    const uint64_t r3=(h1>>47)^(h2<<17);
    const uint64_t u0=(r2>>34)|(r3<<30), u1=r3>>34;
    const uint64_t mid=r1^u1^(u0<<17);
    const uint64_t hi=(r2&mask34)^(u0>>47)^(u1<<17);
    return (mid>>34)|(hi<<30);
}
