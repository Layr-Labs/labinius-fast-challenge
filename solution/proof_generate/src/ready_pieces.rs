use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

/// One producer per lifted block. A hash piece becomes available exactly when
/// its last input block is published, even when adjacent producers race.
pub(super) struct ReadyPieces {
    blocks_needed: Vec<u64>,
    pieces_touching: Vec<u64>,
    written: AtomicU64,
    ready: AtomicU64,
}

impl ReadyPieces {
    pub(super) fn new(ranges: &[Range<usize>], bytes: usize, block_bytes: usize) -> Option<Self> {
        let blocks = bytes.div_ceil(block_bytes);
        if ranges.is_empty() || ranges.len() > 64 || blocks > 64 {
            return None;
        }
        let mut blocks_needed = vec![0; ranges.len()];
        let mut pieces_touching = vec![0; blocks];
        for (piece, range) in ranges.iter().enumerate() {
            assert!(range.start <= range.end && range.end <= bytes);
            if range.is_empty() {
                continue;
            }
            let first = range.start / block_bytes;
            let last = (range.end - 1) / block_bytes;
            for block in first..=last {
                blocks_needed[piece] |= 1u64 << block;
                pieces_touching[block] |= 1u64 << piece;
            }
        }
        Some(Self {
            blocks_needed,
            pieces_touching,
            written: AtomicU64::new(0),
            ready: AtomicU64::new(0),
        })
    }

    pub(super) fn publish(&self, block: usize) {
        let bit = 1u64 << block;
        // Acquiring the preceding RMW carries every earlier producer's writes.
        // Use this exact transition: a later load could let two producers enqueue
        // a straddling piece, including after the first enqueue was consumed.
        let before = self.written.fetch_or(bit, Ordering::AcqRel);
        if before & bit != 0 {
            return;
        }
        let after = before | bit;
        let mut touching = self.pieces_touching[block];
        let mut newly_ready = 0;
        while touching != 0 {
            let piece = touching.trailing_zeros() as usize;
            let needed = self.blocks_needed[piece];
            if after & needed == needed {
                newly_ready |= 1u64 << piece;
            }
            touching &= touching - 1;
        }
        if newly_ready != 0 {
            self.ready.fetch_or(newly_ready, Ordering::Release);
        }
    }

    pub(super) fn take(&self) -> Option<usize> {
        let mut ready = self.ready.load(Ordering::Relaxed);
        while ready != 0 {
            match self.ready.compare_exchange_weak(
                ready,
                ready & (ready - 1),
                Ordering::Acquire,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Some(ready.trailing_zeros() as usize),
                Err(current) => ready = current,
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;

    #[test]
    fn out_of_order_and_duplicate_publications_are_exactly_once() {
        let ranges = [0..3, 3..9, 9..9, 9..16, 0..16];
        for order in [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1]] {
            let queue = ReadyPieces::new(&ranges, 16, 4).unwrap();
            let mut written = [false; 4];
            let mut seen = [false; 5];
            for block in order {
                written[block] = true;
                queue.publish(block);
                while let Some(i) = queue.take() {
                    assert!(!seen[i]);
                    seen[i] = true;
                }
                for (i, r) in ranges.iter().enumerate() {
                    assert_eq!(seen[i], !r.is_empty() && r.clone().all(|b| written[b / 4]));
                }
                queue.publish(block);
                assert_eq!(queue.take(), None);
            }
        }
    }

    #[test]
    fn highest_bit_partial_last_block_and_unrepresentable_plans() {
        let ranges: Vec<_> = (0..64).map(|i| 2 * i..2 * i + 1).collect();
        let queue = ReadyPieces::new(&ranges, 127, 2).unwrap();
        queue.publish(63);
        assert_eq!(queue.take(), Some(63));
        assert_eq!(queue.take(), None);
        assert!(ReadyPieces::new(&ranges, 129, 2).is_none());
        assert!(ReadyPieces::new(&vec![0..1; 65], 1, 1).is_none());
        assert!(ReadyPieces::new(&[], 1, 1).is_none());
    }

    #[test]
    fn official_geometry_matches_serial_blake3_at_every_coverage() {
        use labinius::Transcript;
        let domain = b"labinius-fast/v1";
        let seed = [0x31; 32];
        let modulus = 35_039_150_080u128.to_le_bytes();
        let block_bytes = 32 * 648 * 5;
        let mut body = vec![0; 32 * block_bytes];
        blake3::Hasher::new()
            .update(b"tail work fixture")
            .finalize_xof()
            .fill(&mut body);

        let mut head = Transcript::new(domain);
        head.absorb_bytes(&seed);
        head.absorb_u64(31);
        head.absorb_u64(10);
        head.absorb_bytes(&modulus);
        let ranges = head.parallel_pieces(body.len(), 8);
        assert_eq!(ranges.len(), 52);

        let mut oracle = blake3::Hasher::new();
        for field in [domain.as_slice(), seed.as_slice()] {
            oracle
                .update(&(field.len() as u64).to_le_bytes())
                .update(field);
        }
        oracle
            .update(&31u64.to_le_bytes())
            .update(&10u64.to_le_bytes());
        for field in [modulus.as_slice(), body.as_slice()] {
            oracle
                .update(&(field.len() as u64).to_le_bytes())
                .update(field);
        }
        let label = b"after-commitment";
        oracle
            .update(&0u64.to_le_bytes())
            .update(&(label.len() as u64).to_le_bytes())
            .update(label);
        let mut expected = [0; 96];
        oracle.finalize_xof().fill(&mut expected);

        for early in [0, 17, 32] {
            let queue = ReadyPieces::new(&ranges, body.len(), block_bytes).unwrap();
            let mut wire = vec![0xa5; body.len()];
            let mut known = vec![None; ranges.len()];
            for t in 0..32 {
                let block = (13 * t + 7) % 32;
                let bytes = block * block_bytes..(block + 1) * block_bytes;
                wire[bytes.clone()].copy_from_slice(&body[bytes]);
                if t < early {
                    queue.publish(block);
                    while let Some(i) = queue.take() {
                        let part = &wire[ranges[i].clone()];
                        assert_eq!(part, &body[ranges[i].clone()]);
                        assert!(known[i]
                            .replace(head.parallel_piece_cv(body.len(), 8, i, part))
                            .is_none());
                    }
                }
            }
            let count = known.iter().flatten().count();
            match early {
                0 => assert_eq!(count, 0),
                32 => assert_eq!(count, 52),
                _ => assert!((1..52).contains(&count)),
            }
            let mut t = head.clone();
            t.absorb_bytes_parallel_with(&wire, 8, &|i| known[i]);
            let mut actual = [0; 96];
            t.fill(label, &mut actual);
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn concurrent_claim_observes_every_contributing_writer() {
        let ranges: Vec<_> = (0..8).flat_map(|i| [i..i + 1, i..8]).collect();
        let queue = ReadyPieces::new(&ranges, 8, 1).unwrap();
        let payload = [const { AtomicU64::new(0) }; 8];
        let seen = AtomicU64::new(0);
        let start = Barrier::new(8);
        let run = |block: usize| {
            start.wait();
            payload[block].store(100 + block as u64, Ordering::Relaxed);
            queue.publish(block);
            while let Some(i) = queue.take() {
                assert_eq!(seen.fetch_or(1 << i, Ordering::Relaxed) & (1 << i), 0);
                for b in ranges[i].clone() {
                    assert_eq!(payload[b].load(Ordering::Relaxed), 100 + b as u64);
                }
            }
        };
        std::thread::scope(|s| {
            for block in 0..8 {
                let run = &run;
                s.spawn(move || run(block));
            }
        });
        assert_eq!(seen.into_inner(), (1 << ranges.len()) - 1);
    }
}
