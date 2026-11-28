use super::*;
use ntt::neon::{sms, sms17497, sms17497_plan149};
use std::time::{Duration, Instant};

type FoldFn = fn(&[B128], &[ShortChallenge]) -> Vec<RingElement648>;
const ORDER: [[usize; 4]; 4] = [[0, 1, 3, 2], [1, 2, 0, 3], [2, 3, 1, 0], [3, 0, 2, 1]];
const MODULI: [u128; 4] = [sms::MODULUS, sms17497::MODULUS, sms17497::MODULUS, sms17497::MODULUS];

fn ns(duration: Duration) -> u64 {
    duration.as_nanos().try_into().unwrap()
}

fn output_buffer(modulus: u128) -> Vec<u8> {
    let mut buffer = vec![0; COLUMNS * rq::N * rq::coefficient_bytes(modulus)];
    for page in buffer.chunks_mut(4096) {
        unsafe { core::ptr::write_volatile(page.as_mut_ptr(), 0); }
    }
    buffer
}

#[inline(never)]
fn execute(
    seed: &[u8; 32], modulus: u128, values: &[B128], mut commitment: Vec<u8>,
    commit_fn: &dyn Fn(&mut [u8]), fold_fn: FoldFn,
) -> (ProofParts, [u64; 4], u64) {
    let start = Instant::now();
    let mut lap = start;
    let mut phases = [0; 4];
    commit_fn(&mut commitment);
    labinius::par::pool();
    let now = Instant::now();
    phases[0] = ns(now.duration_since(lap));
    lap = now;
    // No output prefault here: the switch that follows runs on every core from its first
    // round, and idle population workers measurably slowed it. The final encode faults the
    // file pages itself, in parallel.
    let mut t = transcript(seed, modulus, &commitment);
    let lo = t.sample_b128(b"r-lo", 7);
    let hi = t.sample_b128(b"r-hi", LOG_PACKED);
    let (partials, rounds, coords, opened) = switch_proof(values, &lo, &hi, &mut t);
    t.absorb_f162(&[opened]);
    let now = Instant::now();
    phases[1] = ns(now.duration_since(lap));
    lap = now;
    let (p0, _) = split_point(&coords);
    let row = RowEvaluation::of(row_evaluate(values, &p0));
    let now = Instant::now();
    phases[2] = ns(now.duration_since(lap));
    lap = now;
    let challenges = folding_challenges(&mut t, &row);
    let folded = FoldedWitness::of(fold_fn(values, &challenges));
    let now = Instant::now();
    phases[3] = ns(now.duration_since(lap));
    let proof = ProofParts {
        modulus,
        commitment,
        partials: partials.iter().map(|v| v.0).collect(),
        rounds,
        opened: opened.0,
        row: wire::pack_row_evaluation(&row),
        folded,
    };
    (proof, phases, ns(start.elapsed()))
}

pub(super) fn run(seed: &[u8; 32], values: &[B128]) -> Vec<u8> {
    let legacy = sms::SmsMatrix::from_images(
        &SMS_DATA.0, &SMS_MEANS.0, &SMS_MU.0, &SMS_META.0, &SMS_DIGITS.0,
        &SMS_MEAN_INT.0, &SMS_THRESHOLD.0, RING_ELEMENTS,
    ).expect("the current leader key image");
    let plan = sms17497_plan149::SmsMatrix::from_images(
        &P17497_DATA.0, &P17497_PLAN149_MEANS.0, &P17497_MU.0, &P17497_META.0,
        &P17497_DIGITS.0, &P17497_MEAN_INT.0, &P17497_THRESHOLD.0, RING_ELEMENTS,
    ).expect("the Plan 149 key image");
    let affine = matrix17497();
    assert_eq!(plan.data.as_ptr(), affine.data.as_ptr());
    let legacy_remapped = legacy.data.as_ptr().cast::<u8>() != SMS_DATA.0.as_ptr();
    let prime_remapped = affine.data.as_ptr().cast::<u8>() != P17497_DATA.0.as_ptr();
    let workers = threads();
    let rotation = usize::from(seed[0]) % ORDER.len();
    eprintln!(
        "cross_diag begin workers={workers} legacy_remapped={legacy_remapped} prime_remapped={prime_remapped} sve={} rotation={rotation}",
        cfg!(target_feature = "sve"),
    );

    let references = [sms::MODULUS, sms17497::MODULUS].map(|q| {
        let (proof, [commit, _, _, _], total) = execute(
            seed, q, values, output_buffer(q), &|out| commit_general(values, q, out), fold_alternate,
        );
        let bytes = output::encode_vec(&proof);
        assert_eq!(bytes.len(), 13_958_612);
        let digest = blake3::hash(&bytes).to_hex();
        eprintln!("cross_diag oracle q={q} commit_ns={commit} total_ns={total} bytes=13958612 blake3={digest}");
        bytes
    });

    let commit_legacy = |out: &mut [u8]| sms::commit_v::<17>(values, &legacy, workers, sms::MODULUS, out, false);
    let commit_plan = |out: &mut [u8]| sms17497_plan149::commit(values, &plan, workers, sms17497::MODULUS, out, false);
    let commit_affine = |out: &mut [u8]| sms17497::commit(values, &affine, workers, sms17497::MODULUS, out, false);
    let committers: [&dyn Fn(&mut [u8]); 4] = [&commit_legacy, &commit_plan, &commit_affine, &commit_affine];
    let folders: [FoldFn; 4] = [super::fold, super::fold, super::fold, fold_alternate];
    for round in 0..=4 {
        let order = ORDER[(rotation + round) % ORDER.len()];
        for (position, route) in order.into_iter().enumerate() {
            let q = MODULI[route];
            let (proof, [commit, switch, row, fold], total) = execute(
                seed, q, values, output_buffer(q), committers[route], folders[route],
            );
            let actual = output::encode_vec(&proof);
            assert!(actual == references[usize::from(route != 0)], "complete proof differs for route {route}");
            eprintln!(
                "cross_diag sample round={round} position={position} route={route} q={q} total_ns={total} commit_ns={commit} switch_ns={switch} row_ns={row} fold_ns={fold} bytes=13958612 equal=true",
            );
        }
    }
    let [_, candidate] = references;
    candidate
}

pub(super) fn close(reference: &[u8], proof: &ProofParts) {
    assert!(output::encode_vec(proof) == reference, "ordinary candidate proof differs");
    eprintln!("cross_diag closing q={} bytes=13958612 equal=true", proof.modulus);
}

fn fold_alternate(values: &[B128], challenges: &[ShortChallenge]) -> Vec<RingElement648> {
    // The NEON bit-sliced fold's 16-plane counters hold sums below 2^15.
    #[cfg(target_arch = "aarch64")]
    if challenges.iter().map(|c| c.weight).sum::<usize>() < 1 << 15 {
        return fold_neon_alternate(values, challenges);
    }
    // The scheduled bit-sliced fold's 15-bit counters hold the total weight plus its padding.
    if let Some(out) = fold_scheduled(values, challenges) {
        return out;
    }
    // The bit-sliced fold's 16-plane counters hold sums below 2^15.
    if challenges.iter().map(|c| c.weight).sum::<usize>() < 1 << 15 {
        return fold_bitsliced(values, challenges);
    }
    fold_bytes(values, challenges)
}

/// The NEON bit-sliced fold (`fold_bits::neon`): 128-lane blocks, negacyclic slot pairs,
/// plain-op full adders, the elements written in place.
#[cfg(target_arch = "aarch64")]
fn fold_neon_alternate(values: &[B128], challenges: &[ShortChallenge]) -> Vec<RingElement648> {
    use labinius::fold_bits as fb;
    const _: () = assert!(COLUMN_LEN % fb::neon_alternate::LANES == 0 && fb::N == rq::N);
    let cs: Vec<fb::Challenge> = challenges
        .iter()
        .map(|c| fb::Challenge {
            positions: c.positions,
            signs: c.signs,
            weight: c.weight,
        })
        .collect();
    // SAFETY: `B128` is `repr(transparent)` over `u128`.
    let words = unsafe { core::slice::from_raw_parts(values.as_ptr() as *const u128, values.len()) };
    fb::neon_alternate::fold(words, COLUMN_LEN, &cs, threads())
}

