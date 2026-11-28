//! Full in-memory proving with the same witness and integer commitment oracle.
use super::*;
use std::time::Instant;

pub(super) fn paired(seed: &[u8; 32], q: u128, values: &[B128]) -> ProofParts {
    use ntt::neon::{sms, sms_control, sms_leader, sms_refined};
    // Each route has each position once, and each ordered pair is adjacent once.
    const ORDER: [[usize; 4]; 4] =
        [[0, 1, 3, 2], [1, 2, 0, 3], [2, 3, 1, 0], [3, 0, 2, 1]];
    assert_eq!(q, sms_leader::MODULUS);
    assert_eq!(q, sms_control::MODULUS);
    assert_eq!(q, sms::MODULUS);
    assert_eq!(q, sms_refined::MODULUS);
    assert_eq!(values.len(), 4 * RING_ELEMENTS * COLUMNS);
    sms_leader::map_key(&LEADER_DATA.0);
    sms_control::map_key(&SMS_DATA.0);
    sms_refined::map_key(&REFINED_DATA.0);
    let leader = sms_leader::SmsMatrix::from_images(
        &LEADER_DATA.0, &LEADER_MEANS.0, &LEADER_MU.0, &LEADER_META.0, &LEADER_DIGITS.0,
        &LEADER_MEAN_INT.0, &LEADER_THRESHOLD.0, RING_ELEMENTS,
    ).expect("the c846 key and means");
    let control = unsafe { sms_control::SmsMatrix::from_images(
        &SMS_DATA.0, &SMS_MEANS.0, &SMS_MU.0, &SMS_META.0, &SMS_DIGITS.0,
        &SMS_MEAN_INT.0, &SMS_SIDE.0, RING_ELEMENTS,
    ) }.expect("the frozen C96 key and means");
    let saved = unsafe { sms::SmsMatrix::from_images(
        &SMS_DATA.0, &SMS_MEANS.0, &SMS_MU.0, &SMS_META.0, &SMS_DIGITS.0,
        &SMS_MEAN_INT.0, &SMS_SIDE.0, RING_ELEMENTS,
    ) }.expect("the saved C96 key and means");
    let refined = unsafe { sms_refined::SmsMatrix::from_images(
        &REFINED_DATA.0, &REFINED_MEANS.0, &REFINED_MU.0, &REFINED_META.0, &REFINED_DIGITS.0,
        &REFINED_MEAN_INT.0, &REFINED_SIDE.0, RING_ELEMENTS,
    ) }.expect("the refined C96 key and means");
    assert!(control.certified && saved.certified && refined.certified);
    let leader_remap = leader.data.as_ptr().cast::<u8>() != LEADER_DATA.0.as_ptr();
    let control_remap = control.data.as_ptr().cast::<u8>() != SMS_DATA.0.as_ptr();
    let saved_remap = saved.data.as_ptr().cast::<u8>() != SMS_DATA.0.as_ptr();
    let refined_remap = refined.data.as_ptr().cast::<u8>() != REFINED_DATA.0.as_ptr();
    assert_eq!([control_remap, saved_remap, refined_remap], [leader_remap; 3]);

    let workers = threads();
    let size = COLUMNS * rq::N * 5;
    let mut reference = vec![0; size];
    let start = Instant::now();
    commit_integer(values, q, &mut reference);
    eprintln!("scan96 oracle_ns={} bytes={} workers={} elements={} columns={} q={} sve={} leader_remap={leader_remap} control_remap={control_remap} saved_remap={saved_remap} refined_remap={refined_remap}",
        start.elapsed().as_nanos(), size, workers, RING_ELEMENTS, COLUMNS, q, cfg!(target_feature = "sve"));

    labinius::par::pool();
    let mut reference_wire = None;
    let mut closing = None;
    let rotation = usize::from(seed[0]) % ORDER.len();
    for round in 0usize..=2 * ORDER.len() {
        for route in ORDER[(rotation + round.saturating_sub(1)) % ORDER.len()] {
            let mut commitment = vec![0; size];
            for offset in (0..size).step_by(4096) {
                unsafe { std::ptr::write_volatile(commitment.as_mut_ptr().add(offset), 0); }
            }
            let mut timer = Timer(Instant::now(), Vec::with_capacity(3));
            let start = Instant::now();
            match route {
                0 => sms_leader::commit_v::<17>(values, &leader, workers, q, &mut commitment, false),
                1 => sms_control::commit_v::<17>(values, &control, workers, q, &mut commitment, false),
                2 => sms::commit_v::<17>(values, &saved, workers, q, &mut commitment, false),
                _ => sms_refined::commit_v::<17>(values, &refined, workers, q, &mut commitment, false),
            }
            let commit_ns = start.elapsed().as_nanos();
            let proof = prove_tail(seed, q, values, &mut timer, commitment);
            let prove_ns = start.elapsed().as_nanos();
            assert!(proof.commitment == reference, "full integer commitment at route {route}");
            let wire = output::encode_vec(&proof);
            let expected = reference_wire.get_or_insert_with(|| wire.clone());
            assert!(wire == *expected, "full proof bytes at route {route}");
            eprintln!("scan96 round={} route={} commit_ns={} prove_ns={}", round, route, commit_ns, prove_ns);
            if route == 3 && round == 2 * ORDER.len() {
                closing = Some(proof);
            }
        }
    }
    closing.expect("the closing refined proof")
}
