//! One projection of the sixteen digit and class parities per G16.
use super::*;
use std::io::Read;

pub(super) const GROUP: usize = 16;
pub(super) const WORKERS: usize = 8;
pub(super) const TOTAL_COLUMNS: usize = 1024;
pub(super) const WORKER_COLUMNS: usize = TOTAL_COLUMNS / WORKERS;
pub(super) type Ring = [u64; 11];
type Weights = [u64; 6];
type FieldWeights = [[[u64; 3]; 4]; DIGITS];
type Middle = [u64; 12];

include!("adjoint_layout.rs");

#[repr(C, align(64))]
#[derive(Clone, Copy)]
pub(super) struct Raw([u64; 8]);

impl Raw {
    pub(super) const ZERO: Self = Self([0; 8]);
}

pub(super) struct Challenge {
    key: Vec<Middle>,
    output: FieldWeights,
}

fn decode_draws(random: [u8; 40]) -> Weights {
    let word = |start| u64::from_le_bytes(random[start..start + 8].try_into().unwrap());
    let half = |start| u64::from(u32::from_le_bytes(random[start..start + 4].try_into().unwrap()));
    [word(0), word(8), word(16), word(24), half(32), half(36)]
}

fn entropy() -> std::io::Result<Weights> {
    let mut random = [0u8; 40];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut random)?;
    Ok(decode_draws(random))
}

// T^82 = T*v and v = T^81. Split the input at bit 81 before applying sigma.
fn effective(a: u128, c: usize) -> [u64; 3] {
    const MASK: u128 = (1 << 81) - 1;
    const A: u128 = MASK / 7;
    const B: u128 = A << 1;
    const C: u128 = A << 2;
    let (low, high) = (a & MASK, a >> 81);
    let lo = (low & (A | C)) ^ (high & (B | C));
    let hi = (low & (B | C)) ^ (high & (A | B));
    let (lo, hi) = match c % 3 {
        0 => (lo, hi),
        1 => (lo ^ hi, lo),
        _ => (hi, lo ^ hi),
    };
    [lo as u64, (lo >> 64) as u64 | (hi as u64) << 17, (hi >> 47) as u64]
}

fn output_weights(draws: &Weights) -> FieldWeights {
    use core::arch::aarch64::vmull_p64;
    let product = |a, b| unsafe { vmull_p64(a, b) };
    let u = u64::from(draws[4] as u32);
    let v = u64::from(draws[5] as u32);
    let factors = [1, u, v, product(u, v) as u64];
    core::array::from_fn(|d| core::array::from_fn(|c| effective(product(draws[d], factors[c]), c)))
}


impl Challenge {
    pub fn new(base: &[Ring], elements: usize) -> Option<Self> {
        if elements != 4096 || base.len() != elements * DIGITS { return None; }
        let weights = entropy().ok()?;
        let mut key = vec![[0; 12]; elements];
        unsafe { adjoint_factored_middle(base.as_ptr(), &weights, elements, key.as_mut_ptr()); }
        let output = output_weights(&weights);
        Some(Self { key, output })
    }

    #[inline]
    pub unsafe fn accumulate(&self, raw: &[Raw], start: usize, tag: &mut u64) {
        *tag ^= adjoint_middle12_pair(raw.as_ptr().cast(), self.key.as_ptr().add(start), raw.len());
    }

    #[inline(never)]
    pub unsafe fn matches(&self, tag: u64, parity: &[[u8; N]; DIGITS]) -> bool {
        let rows = parity.each_ref().map(|r| adjoint_row(r));
        tag == adjoint_projected_tag(rows.as_ptr(), &self.output)
    }
}

extern "C" {
    fn adjoint_factored_middle(rows: *const Ring, weights: *const Weights, count: usize, out: *mut Middle);
    fn adjoint_middle12_pair(raw: *const u64, key: *const Middle, count: usize) -> u64;
    fn adjoint_projected_tag(rows: *const Ring, weights: *const FieldWeights) -> u64;
    pub(super) fn labinius_column_indices(words: *const *const u8, idx: *mut u8, dst: *mut Raw);
    pub(super) fn labinius_column_seed(words: *const *const u8, idx: *mut u8, dst: *mut Raw);
}

core::arch::global_asm!(include_str!("column_indices.S"),
                        entry = sym labinius_column_indices,
                        seed = sym labinius_column_seed);
