use labinius::{par, params::N};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

/// The commitment workers have joined. A published block already occupies its
/// final bytes; a missing flag means that the caller supplied no early output.
pub(super) fn run(
    blocks: usize,
    written: &[AtomicBool],
    workers: usize,
    lift: impl Fn(usize, &mut [i16; 32 * N]) + Sync,
) {
    let pending: Vec<_> = (0..blocks)
        .filter(|&b| !written.get(b).is_some_and(|flag| flag.load(Ordering::Acquire)))
        .collect();
    if pending.is_empty() {
        return;
    }
    let workers = workers.max(1);
    if pending.len() <= workers {
        // One pool ticket per actual block; run(1) executes on the caller.
        par::pool().run(pending.len(), |i| lift(pending[i], &mut [0; 32 * N]));
        return;
    }
    // During a longer drain, each runner reuses its inverse-transform scratch.
    let next = AtomicUsize::new(0);
    let placement = par::CorePlacement::for_logical(workers);
    let taken: Vec<_> = (0..workers).map(|_| AtomicBool::new(false)).collect();
    par::pool().run(workers, |_| {
        let _affinity = placement.as_ref().and_then(|p| p.pin(p.claim(&taken)));
        let mut residues = [0; 32 * N];
        while let Some(&block) = pending.get(next.fetch_add(1, Ordering::Relaxed)) {
            lift(block, &mut residues);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(blocks: usize, flags: &[bool], workers: usize) {
        let written: Vec<_> = flags.iter().copied().map(AtomicBool::new).collect();
        let calls: Vec<_> = (0..blocks).map(|_| AtomicUsize::new(0)).collect();
        run(blocks, &written, workers, |b, residues| {
            residues[32 * N - 1] = b as i16;
            calls[b].fetch_add(1, Ordering::Relaxed);
        });
        for (b, calls) in calls.iter().enumerate() {
            let missing = !flags.get(b).copied().unwrap_or(false);
            assert_eq!(calls.load(Ordering::Relaxed), usize::from(missing), "block {b}");
        }
    }

    #[test]
    fn sparse_dense_and_untracked_blocks_are_lifted_once() {
        for workers in [0, 1, 3, 8] {
            check(0, &[], workers);
            check(32, &[], workers);
            check(32, &[true; 35], workers);
            check(32, &[true; 30], workers);
            let mut flags = [true; 32];
            for b in [31, 0, 16, 15, 9, 20, 5, 27, 7] {
                flags[b] = false;
                check(32, &flags, workers);
            }
        }
    }
}
