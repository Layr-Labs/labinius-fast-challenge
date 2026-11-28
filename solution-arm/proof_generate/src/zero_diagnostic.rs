//! Compare three same-modulus commitments with the independent integer result.
use super::*;
use std::time::Instant;

pub(super) fn paired(values: &[B128], candidate: &ntt::neon::sms::SmsMatrix, out: &mut [u8]) {
    use ntt::neon::{sms, sms_c64, sms_leader};
    const ORDER: [[usize; 3]; 6] =
        [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [2, 1, 0], [1, 0, 2]];
    assert_eq!(sms::MODULUS, sms_c64::MODULUS);
    assert_eq!(sms::MODULUS, sms_leader::MODULUS);
    assert_eq!(values.len(), 4 * RING_ELEMENTS * COLUMNS);
    assert_eq!(out.len(), COLUMNS * rq::N * 5);
    assert!(candidate.certified);
    sms_leader::map_key(&LEADER_DATA.0);
    sms_c64::map_key(&C64_DATA.0);
    let leader = sms_leader::SmsMatrix::from_images(
        &LEADER_DATA.0, &LEADER_MEANS.0, &LEADER_MU.0, &LEADER_META.0, &LEADER_DIGITS.0,
        &LEADER_MEAN_INT.0, &LEADER_THRESHOLD.0, RING_ELEMENTS,
    ).expect("embedded c846 control matrix");
    let c64 = unsafe { sms_c64::SmsMatrix::from_images(
        &C64_DATA.0, &C64_MEANS.0, &C64_MU.0, &C64_META.0, &C64_DIGITS.0,
        &C64_MEAN_INT.0, &C64_SIDE.0, RING_ELEMENTS,
    ) }.expect("embedded C64 control matrix");
    assert!(c64.certified);

    let workers = threads();
    let modulus = sms::MODULUS;
    let mut reference = vec![0; out.len()];
    let start = Instant::now();
    commit_integer(values, modulus, &mut reference);
    eprintln!("zero72 oracle_ns={} bytes={} workers={} elements={} columns={} q={} sve={}",
        start.elapsed().as_nanos(), out.len(), workers, RING_ELEMENTS, COLUMNS, modulus,
        cfg!(target_feature = "sve"));

    let mut buffers: [Vec<u8>; 3] = core::array::from_fn(|_| vec![0; out.len()]);
    let rotation = usize::from(seed()[0]) % ORDER.len();
    for round in 0usize..=ORDER.len() {
        for route in ORDER[(rotation + round.saturating_sub(1)) % ORDER.len()] {
            let output = &mut buffers[route];
            output.fill(0);
            let start = Instant::now();
            match route {
                0 => sms_leader::commit_v::<17>(values, &leader, workers, modulus, output, false),
                1 => sms_c64::commit_v::<17>(values, &c64, workers, modulus, output, false),
                _ => sms::commit_v::<17>(values, candidate, workers, modulus, output, false),
            }
            let ns = start.elapsed().as_nanos();
            assert!(output == &reference, "full commitment at route {route}");
            eprintln!("zero72 round={} route={} ns={}", round, route, ns);
        }
    }
    // Independent copies collect worker counts after the last timed round.
    use ntt::neon::{sms_profile_c64, sms_profile_c72, sms_profile_leader};
    sms_profile_leader::map_key(&LEADER_DATA.0);
    sms_profile_c64::map_key(&C64_DATA.0);
    sms_profile_c72::map_key(&SMS_DATA.0);
    let leader = sms_profile_leader::SmsMatrix::from_images(
        &LEADER_DATA.0, &LEADER_MEANS.0, &LEADER_MU.0, &LEADER_META.0, &LEADER_DIGITS.0,
        &LEADER_MEAN_INT.0, &LEADER_THRESHOLD.0, RING_ELEMENTS,
    ).expect("profile c846 matrix");
    let c64 = unsafe { sms_profile_c64::SmsMatrix::from_images(
        &C64_DATA.0, &C64_MEANS.0, &C64_MU.0, &C64_META.0, &C64_DIGITS.0,
        &C64_MEAN_INT.0, &C64_SIDE.0, RING_ELEMENTS,
    ) }.expect("profile C64 matrix");
    let c72 = unsafe { sms_profile_c72::SmsMatrix::from_images(
        &SMS_DATA.0, &SMS_MEANS.0, &SMS_MU.0, &SMS_META.0, &SMS_DIGITS.0,
        &SMS_MEAN_INT.0, &SMS_SIDE.0, &SMS_PARITY.0, RING_ELEMENTS,
    ) }.expect("profile C72 matrix");
    let mut counted = vec![0; out.len()];
    for route in ORDER[rotation] {
        counted.fill(0);
        match route {
            0 => sms_profile_leader::commit_v::<17>(values, &leader, workers, modulus, &mut counted, false),
            1 => sms_profile_c64::commit_v::<17>(values, &c64, workers, modulus, &mut counted, false),
            _ => sms_profile_c72::commit_v::<17>(values, &c72, workers, modulus, &mut counted, false),
        }
        assert!(counted == reference && counted == buffers[route]);
        eprintln!("zero72_profile route={} verified_bytes={}", route, counted.len());
    }
    out.copy_from_slice(&buffers[2]);
}
