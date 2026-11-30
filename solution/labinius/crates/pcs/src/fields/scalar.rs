use std::arch::x86_64::*;
use std::ops::{Add, AddAssign, Mul};

const GHASH_MOD: u128 = (1 << 7) | (1 << 2) | (1 << 1) | 1;

/// `repr(transparent)`: a `B128` is exactly the 16 little-endian bytes of its word, which is what
/// lets the witness table be read in place.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct B128(pub u128);

/// `repr(C)`: three consecutive limbs, 24 bytes, which the bit-slicing kernels read raw.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct F162(pub [u64; 3]);

#[inline]
fn clmul(a: u64, b: u64) -> u128 {
    unsafe {
        let r =
            _mm_clmulepi64_si128::<0x00>(_mm_set_epi64x(0, a as i64), _mm_set_epi64x(0, b as i64));
        let lo = _mm_cvtsi128_si64(r) as u64;
        let hi = _mm_extract_epi64::<1>(r) as u64;
        (lo as u128) | ((hi as u128) << 64)
    }
}

impl B128 {
    pub const ZERO: Self = Self(0);
    pub const ONE: Self = Self(1);

    #[inline]
    pub fn bit(self, i: usize) -> bool {
        (self.0 >> i) & 1 == 1
    }
}

impl Add for B128 {
    type Output = Self;
    #[inline]
    fn add(self, o: Self) -> Self {
        Self(self.0 ^ o.0)
    }
}

impl Mul for B128 {
    type Output = Self;
    #[inline]
    fn mul(self, o: Self) -> Self {
        let (a0, a1) = (self.0 as u64, (self.0 >> 64) as u64);
        let (b0, b1) = (o.0 as u64, (o.0 >> 64) as u64);
        let lo = clmul(a0, b0);
        let hi = clmul(a1, b1);
        let mid = clmul(a0 ^ a1, b0 ^ b1) ^ lo ^ hi;
        let p_lo = lo ^ (mid << 64);
        let p_hi = hi ^ (mid >> 64);
        let mut acc = p_lo;
        let mut h = p_hi;
        for _ in 0..2 {
            let c = clmul(h as u64, GHASH_MOD as u64)
                ^ ((clmul((h >> 64) as u64, GHASH_MOD as u64)) << 64);
            let carry = clmul((h >> 64) as u64, GHASH_MOD as u64) >> 64;
            acc ^= c;
            h = carry;
        }
        Self(acc)
    }
}

const M34: u64 = (1 << 34) - 1;

impl F162 {
    pub const ZERO: Self = Self([0; 3]);
    pub const ONE: Self = Self([1, 0, 0]);

    #[inline]
    pub fn from_b128(x: B128) -> Self {
        Self([x.0 as u64, (x.0 >> 64) as u64, 0])
    }
}

impl Add for F162 {
    type Output = Self;
    #[inline]
    fn add(self, o: Self) -> Self {
        Self([self.0[0] ^ o.0[0], self.0[1] ^ o.0[1], self.0[2] ^ o.0[2]])
    }
}

impl AddAssign for F162 {
    #[inline]
    fn add_assign(&mut self, o: Self) {
        *self = *self + o;
    }
}

impl Mul for F162 {
    type Output = Self;
    #[inline]
    fn mul(self, o: Self) -> Self {
        let a = self.0;
        let b = o.0;
        let mut p = [0u64; 6];
        for i in 0..3 {
            for j in 0..3 {
                let t = clmul(a[i], b[j]);
                p[i + j] ^= t as u64;
                p[i + j + 1] ^= (t >> 64) as u64;
            }
        }
        reduce_product(p)
    }
}

#[inline]
fn reduce_product(p: [u64; 6]) -> F162 {
    let h00 = (p[2] >> 34) | (p[3] << 30);
    let h01 = (p[3] >> 34) & ((1 << 17) - 1);
    let h10 = (p[3] >> 51) | (p[4] << 13);
    let h11 = (p[4] >> 51) | (p[5] << 13);
    F162([
        p[0] ^ h00 ^ h10,
        p[1] ^ h01 ^ h11 ^ (h00 << 17),
        (p[2] & M34) ^ (h01 << 17) ^ (h00 >> 47),
    ])
}

/// Accumulate images of a binary-linear map scaled by one common field element.
pub(super) fn add_scaled_images(out: &mut [F162], images: &[F162], scale: F162) {
    assert_eq!(out.len(), images.len());
    let [a, b, c] = scale.0;
    let (ab, ac, bc) = (a ^ b, a ^ c, b ^ c);
    for (dst, image) in out.iter_mut().zip(images) {
        let [x, y, z] = image.0;
        let ax = clmul(a, x);
        let by = clmul(b, y);
        let cz = clmul(c, z);
        // Coefficients of Y, Y^2, Y^3 for Y = X^64.
        let odd_lo = clmul(ab, x ^ y) ^ ax ^ by;
        let middle = clmul(ac, x ^ z) ^ ax ^ cz ^ by;
        let odd_hi = clmul(bc, y ^ z) ^ by ^ cz;
        *dst += reduce_product([
            ax as u64,
            (ax >> 64) as u64 ^ odd_lo as u64,
            (odd_lo >> 64) as u64 ^ middle as u64,
            (middle >> 64) as u64 ^ odd_hi as u64,
            (odd_hi >> 64) as u64 ^ cz as u64,
            (cz >> 64) as u64,
        ]);
    }
}

#[cfg(test)]
mod scaled_image_tests {
    use super::*;

    fn basis(bit: usize) -> F162 {
        let mut x = F162::ZERO;
        x.0[bit / 64] = 1 << (bit % 64);
        x
    }

    #[test]
    fn scaled_images_match_all_basis_products_and_dense_updates() {
        let images: Vec<_> = (0..162).map(basis).collect();
        let mut sum = images.clone();
        let mut expected = sum.clone();
        let dense = F162([u64::MAX, u64::MAX, M34]);
        for scale in (0..162).map(basis).chain([F162::ZERO, dense]) {
            add_scaled_images(&mut sum, &images, scale);
            for (dst, &image) in expected.iter_mut().zip(&images) {
                *dst += image * scale;
            }
            assert_eq!(sum, expected);
        }
        let mut state = 0xd7b1_ed5a_39c4_f061u64;
        let mut word = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut field = || F162([word(), word(), word() & M34]);
        let mut dst: Vec<_> = (0..128).map(|_| field()).collect();
        let mut reference = dst.clone();
        for _ in 0..24 {
            let scale = field();
            let row: Vec<_> = (0..dst.len()).map(|_| field()).collect();
            add_scaled_images(&mut dst, &row, scale);
            for (v, x) in reference.iter_mut().zip(row) {
                *v += scale * x;
            }
            assert_eq!(dst, reference);
        }
        add_scaled_images(&mut [], &[], dense);
    }
}
