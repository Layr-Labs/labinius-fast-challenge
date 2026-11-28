//! Matched full-column commitment timing for the frozen leader and C64.
use super::*;
use std::time::Instant;

pub(super) fn paired(values: &[B128], candidate: &ntt::neon::sms::SmsMatrix, out: &mut [u8]) {
    use ntt::neon::{sms, sms_leader};
    assert_eq!(sms::MODULUS, sms_leader::MODULUS);
    assert_eq!(values.len(), 4 * RING_ELEMENTS * COLUMNS);
    assert_eq!(out.len(), COLUMNS * rq::N * 5);
    assert!(candidate.certified);
    sms_leader::map_key(&LEADER_DATA.0);
    let leader = sms_leader::SmsMatrix::from_images(
        &LEADER_DATA.0, &LEADER_MEANS.0, &LEADER_MU.0, &LEADER_META.0,
        &LEADER_DIGITS.0, &LEADER_MEAN_INT.0, &LEADER_THRESHOLD.0, RING_ELEMENTS,
    ).expect("embedded c846 control matrix");

    let workers = threads();
    let q = sms::MODULUS;
    let mut reference = vec![0; out.len()];
    let start = Instant::now();
    commit_integer(values, q, &mut reference);
    eprintln!("zero_dual oracle_ns={} bytes={} workers={} elements={} columns={} q={} sve={}",
        start.elapsed().as_nanos(), out.len(), workers, RING_ELEMENTS, COLUMNS, q,
        cfg!(target_feature = "sve"));

    let mut buffers = [vec![0; out.len()], vec![0; out.len()]];
    let order = usize::from(seed()[0] & 1);
    for pair in 0..7 {
        let first = (order + pair) % 2;
        for route in [first, 1 - first] {
            let output = &mut buffers[route];
            output.fill(0);
            let start = Instant::now();
            if route == 0 {
                sms_leader::commit_v::<17>(values, &leader, workers, q, output, false);
            } else {
                sms::commit_v::<17>(values, candidate, workers, q, output, false);
            }
            let ns = start.elapsed().as_nanos();
            assert!(output == &reference, "full commitment at route {route}");
            eprintln!("zero_dual pair={} route={} ns={}", pair, route, ns);
        }
    }
    out.copy_from_slice(&buffers[1]);
}
