//! Little-endian 162-bit field elements with no gaps between adjacent elements.

/// Four 162-bit values fill ten 64-bit words and one byte. Their first bits
/// land at positions 0, 34, 4 and 38 within the respective output words.
#[inline]
fn quartet(values: [[u64; 3]; 4]) -> [u8; 81] {
    const HIGH_MASK: u64 = (1 << 34) - 1;
    let [a, b, c, d] = values;
    let words = [
        a[0],
        a[1],
        (a[2] & HIGH_MASK) | (b[0] << 34),
        (b[0] >> 30) | (b[1] << 34),
        (b[1] >> 30) | (b[2] << 34),
        ((b[2] & HIGH_MASK) >> 30) | (c[0] << 4),
        (c[0] >> 60) | (c[1] << 4),
        (c[1] >> 60) | ((c[2] & HIGH_MASK) << 4) | (d[0] << 38),
        (d[0] >> 26) | (d[1] << 38),
        (d[1] >> 26) | (d[2] << 38),
    ];
    let mut bytes = [0; 81];
    for (slot, word) in bytes.chunks_exact_mut(8).zip(words) {
        slot.copy_from_slice(&word.to_le_bytes());
    }
    bytes[80] = (d[2] >> 26) as u8;
    bytes
}

pub(super) fn pack(mut values: impl ExactSizeIterator<Item = [u64; 3]>) -> Vec<u8> {
    let count = values.len();
    let mut bytes = Vec::with_capacity((count * 162).div_ceil(8));
    for _ in 0..count / 4 {
        let group = core::array::from_fn(|_| values.next().expect("four complete elements"));
        bytes.extend_from_slice(&quartet(group));
    }
    let tail = count % 4;
    if tail != 0 {
        let group = core::array::from_fn(|_| values.next().unwrap_or_default());
        bytes.extend_from_slice(&quartet(group)[..(tail * 162).div_ceil(8)]);
    }
    bytes
}

#[cfg(test)]
mod tests {
    use super::pack;

    fn bit_reference(values: &[[u64; 3]]) -> Vec<u8> {
        let mut bytes = vec![0; (values.len() * 162).div_ceil(8)];
        for (index, limbs) in values.iter().enumerate() {
            for bit in 0..162 {
                let pos = index * 162 + bit;
                let value = (limbs[bit / 64] >> (bit % 64)) & 1;
                bytes[pos / 8] |= (value as u8) << (pos % 8);
            }
        }
        bytes
    }

    #[test]
    fn every_input_bit_at_each_alignment() {
        for slot in 0..4 {
            for bit in 0..192 {
                let mut values = [[0; 3]; 4];
                values[slot][bit / 64] = 1 << (bit % 64);
                assert_eq!(pack(values.into_iter()), bit_reference(&values));
            }
        }
    }

    #[test]
    fn empty_partial_and_full_rows_match_the_bit_stream() {
        let mut state = 0x55aa1234abcd6789u64;
        let values: Vec<_> = (0..1025)
            .map(|_| std::array::from_fn(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state
            }))
            .collect();
        for count in [0, 1, 2, 3, 4, 5, 6, 7, 8, 1023, 1024, 1025] {
            let row = &values[..count];
            assert_eq!(pack(row.iter().copied()), bit_reference(row));
        }
    }
}
