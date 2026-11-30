use std::ops::Range;

const HUGE_PAGE: usize = 2 << 20;

/// Divide the pages of two separately aligned images among the population tasks.
/// Page numbering crosses the image boundary, but each returned range is local
/// to one image and ends at its actual byte length.
pub(super) fn ranges(lengths: [usize; 2], task: usize, tasks: usize) -> [Range<usize>; 2] {
    assert!(task < tasks);
    let pages = lengths.map(|bytes| bytes.div_ceil(HUGE_PAGE));
    let total = pages[0] + pages[1];
    let (base, extra) = (total / tasks, total % tasks);
    let start = task * base + task.min(extra);
    let end = start + base + usize::from(task < extra);

    let bytes_at = |page: usize, length: usize| page.saturating_mul(HUGE_PAGE).min(length);
    let pairs = |page| bytes_at(page, lengths[0]);
    let parity = |page: usize| bytes_at(page.saturating_sub(pages[0]), lengths[1]);
    [pairs(start)..pairs(end), parity(start)..parity(end)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn independent_images_covered_once_in_whole_pages() {
        let lengths = [
            0,
            1,
            HUGE_PAGE - 1,
            HUGE_PAGE,
            HUGE_PAGE + 1,
            9 * HUGE_PAGE + 17,
        ];
        for a in lengths {
            for b in lengths {
                for tasks in [1, 2, 3, 8, 17] {
                    let mut next = [0; 2];
                    let mut least = usize::MAX;
                    let mut most = 0;
                    for task in 0..tasks {
                        let mut assigned = 0;
                        for (i, r) in ranges([a, b], task, tasks).into_iter().enumerate() {
                            assert_eq!(r.start, next[i]);
                            assert!(r.start <= r.end && r.end <= [a, b][i]);
                            if !r.is_empty() {
                                assert_eq!(r.start % HUGE_PAGE, 0);
                            }
                            assigned += r.len().div_ceil(HUGE_PAGE);
                            next[i] = r.end;
                        }
                        least = least.min(assigned);
                        most = most.max(assigned);
                    }
                    assert_eq!(next, [a, b]);
                    assert!(most - least <= 1);
                }
            }
        }
    }

    #[test]
    fn fixed_shape_populates_all_eight_shares() {
        let pair_bytes = 4 * (4096 / 2) * 648 * 7;
        let parity_bytes = 8 * 6 * 4096 * 20;
        let assigned: [usize; 8] = std::array::from_fn(|task| {
            ranges([pair_bytes, parity_bytes], task, 8)
                .iter()
                .map(Range::len)
                .sum()
        });
        assert_eq!(assigned.iter().sum::<usize>(), pair_bytes + parity_bytes);
        assert_eq!(assigned.iter().max(), Some(&(3 * HUGE_PAGE)));
        assert!(assigned.iter().all(|&bytes| bytes > 0));
    }
}
