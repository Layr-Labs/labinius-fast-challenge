//! Inversion of the public GHASH coordinates used by the field switch.
use super::scalar::B128;

/// Multiply in the GHASH polynomial basis to build the Frobenius table at compile time.
const fn polynomial_product(mut a: u128, mut b: u128) -> u128 {
    let mut product = 0;
    while b != 0 {
        if b & 1 != 0 {
            product ^= a;
        }
        let carry = a >> 127;
        a = (a << 1) ^ (carry * 0x87);
        b >>= 1;
    }
    product
}

// Row j maps a nibble at bits 4*j..4*j+4 under x -> x^(2^31).
static FROBENIUS31: [[u128; 16]; 32] = {
    let mut image_of_x = 2;
    let mut i = 0;
    while i < 31 {
        image_of_x = polynomial_product(image_of_x, image_of_x);
        i += 1;
    }
    let mut rows = [[0; 16]; 32];
    let mut basis = 1;
    let mut j = 0;
    while j < rows.len() {
        let mut bit = 1;
        while bit < 16 {
            let mut n = 0;
            while n < bit {
                rows[j][bit + n] = rows[j][n] ^ basis;
                n += 1;
            }
            basis = polynomial_product(basis, image_of_x);
            bit *= 2;
        }
        j += 1;
    }
    rows
};

fn frobenius31(x: B128) -> B128 {
    let mut result = 0;
    for (rows, byte) in FROBENIUS31.chunks_exact(2).zip(x.0.to_le_bytes()) {
        result ^= rows[0][usize::from(byte & 15)] ^ rows[1][usize::from(byte >> 4)];
    }
    B128(result)
}

/// `x^-1` in `B128` (`x^(2^128 - 2)`); `x` must be nonzero.
pub(super) fn b128_inv(x: B128) -> B128 {
    #[inline(always)]
    fn sqn(mut a: B128, n: usize) -> B128 {
        for _ in 0..n {
            a = a * a;
        }
        a
    }
    let t1 = x;
    let t2 = sqn(t1, 1) * t1;
    let t3 = sqn(t2, 1) * t1;
    let t6 = sqn(t3, 3) * t3;
    let t7 = sqn(t6, 1) * t1;
    let t14 = sqn(t7, 7) * t7;
    let t15 = sqn(t14, 1) * t1;
    let t30 = sqn(t15, 15) * t15;
    let t31 = sqn(t30, 1) * t1;
    let t62 = frobenius31(t31) * t31;
    let t63 = sqn(t62, 1) * t1;
    let t126 = sqn(frobenius31(frobenius31(t63)), 1) * t63;
    let t127 = sqn(t126, 1) * t1;
    t127 * t127
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repeated_squares(mut x: B128, count: usize) -> B128 {
        for _ in 0..count {
            x = x * x;
        }
        x
    }

    #[test]
    fn every_nibble_image_matches_repeated_squaring() {
        for j in 0..32 {
            for n in 0..16u128 {
                let x = B128(n << (4 * j));
                assert_eq!(frobenius31(x), repeated_squares(x, 31));
            }
        }
    }

    #[test]
    fn combined_images_and_inverse_match_field_arithmetic() {
        let mut state = 0x8798_b151_9714_9173_80f6_b22b_4129_3bafu128;
        let dense = (0..256).map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            B128(state)
        });
        for x in [B128::ZERO, B128::ONE, B128(1 << 127), B128(u128::MAX)]
            .into_iter().chain(dense)
        {
            assert_eq!(frobenius31(x), repeated_squares(x, 31));
            assert_eq!(repeated_squares(frobenius31(frobenius31(x)), 1), repeated_squares(x, 63));
            if x == B128::ZERO {
                assert_eq!(b128_inv(x), B128::ZERO);
            } else {
                assert_eq!(x * b128_inv(x), B128::ONE);
            }
        }
    }
}
