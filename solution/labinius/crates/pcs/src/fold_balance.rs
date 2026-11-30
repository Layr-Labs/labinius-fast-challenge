/// First nonempty prefix bearing at least half the pair work. Each group's
/// offsets start at zero and already include both signs and their padding.
pub(crate) fn split(pairs: usize, groups: usize, terms_before: impl Fn(usize) -> usize) -> usize {
    if pairs == 0 {
        return 0;
    }
    const CALL_COST: usize = 24;
    let cost = |end| terms_before(end) + end * groups * CALL_COST;
    let target = cost(pairs).div_ceil(2);
    let (mut lo, mut hi) = (1, pairs);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        if cost(mid) < target {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::split;

    fn compare(pairs: usize, offsets: &[Vec<usize>]) -> usize {
        let weights: Vec<usize> = (0..pairs)
            .map(|q| offsets.iter().map(|g| g[q + 1] - g[q] + 24).sum())
            .collect();
        let total: usize = weights.iter().sum();
        let mut prefix = 0;
        let expected = weights
            .iter()
            .position(|w| {
                prefix += w;
                2 * prefix >= total
            })
            .map_or(pairs, |q| q + 1);
        let actual = split(pairs, offsets.len(), |k| offsets.iter().map(|g| g[k]).sum());
        assert_eq!(actual, expected);
        actual
    }

    #[test]
    fn ties_empty_groups_and_dominant_endpoints() {
        assert_eq!(compare(0, &[]), 0);
        assert_eq!(compare(122, &[]), 1);
        assert_eq!(compare(122, &[vec![0; 123]]), 61);
        assert_eq!(compare(3, &[vec![0, 0, 0, 0]]), 2);
        assert_eq!(compare(3, &[vec![0, 200, 200, 200]]), 1);
        assert_eq!(compare(3, &[vec![0, 0, 0, 200]]), 3);
    }

    #[test]
    fn uneven_padded_groups_match_the_pair_scan() {
        let mut seed = 0x9234_a301u32;
        for pairs in [1, 2, 3, 31, 64, 121, 122] {
            let mut offsets = Vec::new();
            for _ in 0..32 {
                let mut row = vec![0];
                for _ in 0..pairs {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    row.push(row.last().unwrap() + 2 * ((seed >> 23) as usize));
                }
                offsets.push(row);
                compare(pairs, &offsets);
            }
        }
    }

    #[test]
    fn official_geometry_bounds_prefix_reads() {
        // Equal padded ranges put the exact tie at pair 61.
        let reads = std::cell::Cell::new(0);
        let boundary = split(122, 32, |k| {
            reads.set(reads.get() + 32);
            32 * 480 * k
        });
        assert_eq!(boundary, 61);
        assert!(reads.get() <= 8 * 32);
        assert_eq!((122 + boundary) * 32, 5856);
    }
}
