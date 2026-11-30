use super::CONDUCTOR243;
use std::sync::LazyLock;

pub(super) static ROOTS: LazyLock<[(f64, f64); CONDUCTOR243]> = LazyLock::new(|| {
    core::array::from_fn(|m| {
        let angle = 2.0 * std::f64::consts::PI * (m as f64) / (CONDUCTOR243 as f64);
        (angle.cos(), angle.sin())
    })
});

/// Resolve just the roots the fast screen could not classify. Mask bit zero
/// denotes the first unit of this block. Set bits beyond the slice are padding.
pub(super) fn within_mask(
    positions: &[u8],
    signs: u32,
    bound_sq: f64,
    units: &[u16],
    mut mask: u64,
) -> bool {
    let roots = &*ROOTS;
    while mask != 0 {
        let k = mask.trailing_zeros() as usize;
        let Some(&unit) = units.get(k) else { break };
        let (mut re, mut im) = (0.0, 0.0);
        for (i, &position) in positions.iter().enumerate() {
            let (r, j) = roots[(usize::from(position) * usize::from(unit)) % CONDUCTOR243];
            if signs & (1 << i) == 0 {
                re += r;
                im += j;
            } else {
                re += -r;
                im += -j;
            }
        }
        // Match the dense binary64 comparison, including its two rounded products.
        if re * re + im * im > bound_sq {
            return false;
        }
        mask &= mask - 1;
    }
    true
}
