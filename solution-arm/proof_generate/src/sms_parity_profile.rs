use super::super::profile::{self, Phase::*};
// Reversed one-bit windows for exact parity of a folded digit product.
use super::{CHUNK, DIGITS, N, P1, SmsMatrix};
use std::arch::aarch64::*;

const PLANE: usize = 28;
pub(super) const ROW: usize = 2 * 4 * PLANE;
const _: () = assert!(N == 648 && (N / 2 + 3) / 32 + 17 <= PLANE);
const P: i32 = P1 as i32;
const CUTOFF: i32 = 420;

/// The certificate excludes deviations above 10,140 in magnitude.
pub(super) fn lift(r: i32, mean: i32, parity: u8) -> Option<i32> {
    if (i32::from(parity) ^ mean ^ r) & 1 == 0 {
        Some(r)
    } else if r.abs() >= CUTOFF {
        Some(r - P * r.signum())
    } else {
        None
    }
}

pub(super) fn pack(digits: &[i8]) -> Vec<u8> {
    let mut packed = vec![0; digits.len() / N * ROW];
    for (digit, key) in digits.chunks_exact(N).zip(packed.chunks_exact_mut(ROW)) {
        let bit = |k: i32| (digit.get(k as usize).copied().unwrap_or(0) & 1) as u8;
        for half in 0..2 {
            let top = ((half + 1) * (N / 2) - 1) as i32;
            for i in 0..N / 2 + 511 {
                let x = top - i as i32;
                let v = bit(x) ^ if half == 0 {
                    bit(x + N as i32) ^ bit(x + (N * 3 / 2) as i32)
                } else {
                    bit(x + (N / 2) as i32)
                };
                key[(half * 4 + i % 4) * PLANE + i / 32] |= v << ((i / 4) % 8);
            }
        }
    }
    packed
}

#[inline(always)]
unsafe fn xor_three(a: uint8x16_t, b: uint8x16_t, c: uint8x16_t) -> uint8x16_t {
    #[cfg(target_feature = "sha3")]
    { veor3q_u8(a, b, c) }
    #[cfg(not(target_feature = "sha3"))]
    { veorq_u8(veorq_u8(a, b), c) }
}

/// The caller provides a real column and the matching packed digit image.
#[inline(never)]
pub(super) unsafe fn point(
    col: (*const u8, usize), a: &SmsMatrix, chunk: usize, digit: usize, k: usize,
) -> u8 {
    let _section = profile::Mark::new(profile::Phase::Parity);
    let start = chunk * CHUNK;
    let count = CHUNK.min(a.elements - start);
    let key = a.packed_parity.as_ptr().add((start * DIGITS + digit) * ROW);
    point_bits(col.0.add(start * col.1), col.1, key, count, k)
}

#[inline(always)]
unsafe fn point_bits(mut words: *const u8, stride: usize, key: *const u8, count: usize, k: usize) -> u8 {
    let half = usize::from(k >= N / 2);
    let t = (half + 1) * (N / 2) - 1 - k;
    let mut offsets: [*const u8; 4] = core::array::from_fn(|j| {
        let i = t + j;
        key.add((half * 4 + i % 4) * PLANE + i / 32)
    });
    let right: [int8x16_t; 4] = core::array::from_fn(|j| vdupq_n_s8(-((((t + j) / 4) % 8) as i8)));
    let left: [int8x16_t; 4] = core::array::from_fn(|j| vaddq_s8(right[j], vdupq_n_s8(8)));
    let mut lo = vdupq_n_u8(0);
    let mut hi = lo;
    for _ in 0..count {
        let products: [uint8x16_t; 4] = core::array::from_fn(|j| {
            let p = offsets[j];
            let mask = vorrq_u8(vshlq_u8(vld1q_u8(p), right[j]),
                               vshlq_u8(vld1q_u8(p.add(1)), left[j]));
            vandq_u8(vld1q_u8(words.add(16 * j)), mask)
        });
        lo = xor_three(lo, products[0], products[1]);
        hi = xor_three(hi, products[2], products[3]);
        words = words.wrapping_add(stride);
        for p in &mut offsets { *p = p.wrapping_add(DIGITS * ROW); }
    }
    vaddvq_u8(vcntq_u8(veorq_u8(lo, hi))) & 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c72_parity_lift_matches_all_deviations_inside_the_bound() {
        for d in -10140..=10140 {
            let r = i32::from(crate::ntt::centered(i64::from(d), P1));
            for mean in [-1_053_721, -11, 0, 19, 967_502] {
                let bit = ((d + mean) & 1) as u8;
                let got = lift(r, mean, bit);
                if (d - r) & 1 == 0 || r.abs() >= CUTOFF {
                    assert_eq!(got, Some(d));
                } else {
                    assert_eq!(got, None);
                }
            }
        }
        assert_eq!(lift(419, 0, 0), None);
        assert_eq!(lift(-419, 0, 0), None);
        assert_eq!(lift(420, 0, 1), Some(-9301));
        assert_eq!(lift(-420, 0, 1), Some(9301));
    }

    #[test]
    fn c72_parity_windows_match_all_single_bit_products() {
        let mut digit = [0i8; N];
        for (i, x) in digit.iter_mut().enumerate() {
            *x = (((i * 109 + i * i * 269) ^ (i / 12) ^ (i / 31)) % 127) as i8 - 63;
        }
        let bits = pack(&digit);
        let at = |x: i32| i32::from(digit.get(x as usize).copied().unwrap_or(0));
        for i in 0..512 {
            let mut words = [0u128; 4];
            words[i % 4] = 1u128 << (i / 4);
            for k in 0..N {
                let x = k as i32 - i as i32;
                let expected = if k < N / 2 {
                    at(x) - at(x + 648) - at(x + 972)
                } else {
                    at(x) + at(x + 324)
                };
                let got = unsafe { point_bits(words.as_ptr().cast(), 64, bits.as_ptr(), 1, k) };
                assert_eq!(got, (expected & 1) as u8, "coefficient {k}, witness bit {i}");
            }
        }
    }
}
