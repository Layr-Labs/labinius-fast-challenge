//! Matched whole commitments on the proof's input, with an independent integer check.
use super::*;
use ntt::neon::{sms, sms_leader};
use std::time::Instant;

pub(super) fn compare(values: &[B128], seed: &[u8; 32], modulus: u128) -> Vec<u8> {
    assert_eq!(values.len(), 4 * RING_ELEMENTS * COLUMNS);
    assert_eq!(modulus, sms::MODULUS);
    assert_eq!(modulus, sms_leader::MODULUS);
    let workers = threads();
    let len = COLUMNS * rq::N * 5;
    let leader = sms_leader::SmsMatrix::from_images(
        &LEADER_DATA.0, &LEADER_MEANS.0, &LEADER_MU.0, &LEADER_META.0, &LEADER_DIGITS.0,
        &LEADER_MEAN_INT.0, &LEADER_THRESHOLD.0, RING_ELEMENTS,
    ).expect("exact c846 key");
    let candidate = unsafe { sms::SmsMatrix::from_images(
        &SMS_DATA.0, &SMS_MEANS.0, &SMS_MU.0, &SMS_META.0, &SMS_DIGITS.0, &SMS_MEAN_INT.0,
        &SMS_SIDE.0, RING_ELEMENTS,
    ) }.expect("exact C96 key");
    assert!(candidate.certified);
    let leader_remap = leader.data.as_ptr().cast::<u8>() != LEADER_DATA.0.as_ptr();
    let candidate_remap = candidate.data.as_ptr().cast::<u8>() != SMS_DATA.0.as_ptr();

    let mut reference = vec![0; len];
    let start = Instant::now();
    commit_integer(values, modulus, &mut reference);
    eprintln!("hex96 oracle_ns={} bytes={len} workers={workers} elements={} columns={} q={modulus} sve={} leader_remap={leader_remap} candidate_remap={candidate_remap}",
        start.elapsed().as_nanos(), RING_ELEMENTS, COLUMNS, cfg!(target_feature = "sve"));

    let mut buffers = [vec![0; len], vec![0; len]];
    let rotation = usize::from(seed[0]) & 1;
    for round in 0usize..=6 {
        let first = (rotation + round.saturating_sub(1)) & 1;
        for route in [first, 1 - first] {
            let out = &mut buffers[route];
            out.fill(0);
            let start = Instant::now();
            if route == 0 {
                sms_leader::commit_v::<17>(values, &leader, workers, modulus, out, false);
            } else {
                sms::commit_v::<17>(values, &candidate, workers, modulus, out, false);
            }
            let elapsed = start.elapsed().as_nanos();
            assert!(out.as_slice() == reference.as_slice(), "whole commitment for route {route}");
            eprintln!("hex96 round={round} route={route} ns={elapsed} equal=true");
        }
    }
    reference
}
