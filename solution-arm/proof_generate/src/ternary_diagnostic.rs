//! Time the complete C128 and C144 commitments against one exact integer reference.
use super::*;
use std::time::Instant;

pub(super) fn compare(seed: &[u8; 32], values: &[B128]) -> Vec<u8> {
    use ntt::neon::sms as c128;
    use ntt::neon_c144::sms as c144;

    const WIDTH: usize = COLUMNS * rq::N * 5;
    const _: () = assert!(c128::MODULUS == c144::MODULUS);
    const _: () = assert!(c128::CHUNK == 128 && c144::CHUNK == 144);
    assert_eq!(values.len(), RING_ELEMENTS * COLUMNS * 4);
    assert_eq!(rq::coefficient_bytes(MODULUS), 5);
    let workers = threads();

    c128::map_key(&SMS_DATA.0);
    c144::map_key(&C144_DATA.0);
    let control = c128::SmsMatrix::from_images(
        &SMS_DATA.0, &SMS_MEANS.0, &SMS_MU.0, &SMS_META.0,
        &SMS_DIGITS.0, &SMS_MEAN_INT.0, &SMS_THRESHOLD.0, RING_ELEMENTS,
    ).expect("exact c846 C128 key image");
    let candidate = c144::SmsMatrix::from_images(
        &C144_DATA.0, &C144_MEANS.0, &C144_MU.0, &C144_META.0,
        &C144_DIGITS.0, &C144_MEAN_INT.0, &C144_THRESHOLD.0, RING_ELEMENTS,
    ).expect("exact ternary C144 key image");

    let mut expected = vec![0; WIDTH];
    let start = Instant::now();
    commit_integer(values, MODULUS, &mut expected);
    let oracle_ns = start.elapsed().as_nanos();
    eprintln!("ternary_dual oracle_ns={oracle_ns} bytes={WIDTH} q={MODULUS} workers={workers} elements={RING_ELEMENTS} columns={COLUMNS} sve={}", cfg!(target_feature = "sve"));

    let mut buffers = [vec![0; WIDTH], vec![0; WIDTH]];
    let bias = usize::from(seed[0] & 1);
    for pair in 0..7 {
        let first = (bias + pair) % 2;
        for route in [first, 1 - first] {
            let out = &mut buffers[route];
            out.fill(0);
            let start = Instant::now();
            if route == 0 {
                c128::commit_v::<17>(values, &control, workers, MODULUS, out, false);
            } else {
                c144::commit_v::<17>(values, &candidate, workers, MODULUS, out, false);
            }
            let ns = start.elapsed().as_nanos();
            assert_eq!(out.as_slice(), expected.as_slice(), "full commitment at route {route}");
            eprintln!("ternary_dual pair={pair} route={route} warm={} ns={ns} verified_bytes={WIDTH}", pair != 0);
        }
    }
    expected
}
