use super::*;

/// Independent full-table commitments and balanced warmed pairs. This module
/// is present only in the diagnostic tree.
pub(super) fn paired(values: &[B128], joint: &ntt::neon::sms17497::SmsMatrix, out: &mut [u8]) {
    use ntt::neon::{sms, sms17497};
    use std::time::Instant;
    let workers=threads();
    let shape=[values.len(),RING_ELEMENTS,COLUMNS,out.len(),workers];
    assert_eq!(values.len(),4*RING_ELEMENTS*COLUMNS);
    assert_eq!(out.len(),COLUMNS*rq::N*5);
    sms::map_key(&SMS_DATA.0);
    let control=sms::SmsMatrix::from_images(
        &SMS_DATA.0,&SMS_MEANS.0,&SMS_MU.0,&SMS_META.0,&SMS_DIGITS.0,
        &SMS_MEAN_INT.0,&SMS_THRESHOLD.0,RING_ELEMENTS,
    ).expect("embedded control matrix");
    eprintln!("r18 routes sve={} control_remapped={} candidate_remapped={}",
        cfg!(target_feature="sve"),
        control.data.as_ptr().cast::<u8>() != SMS_DATA.0.as_ptr(),
        joint.data.as_ptr().cast::<u8>() != P17497_DATA.0.as_ptr());

    let mut reference=[vec![0;out.len()],vec![0;out.len()]];
    let moduli=[sms::MODULUS,sms17497::MODULUS];
    for r in 0..2 {
        let start=Instant::now();
        commit_general(values,moduli[r],&mut reference[r]);
        eprintln!("r18 oracle=full q={} ns={} bytes={} workers={} elements={} columns={}",
            moduli[r],start.elapsed().as_nanos(),reference[r].len(),shape[4],shape[1],shape[2]);
    }
    let mut results=[vec![0;out.len()],vec![0;out.len()]];
    let seed=seed();
    for pair in 0..=6 {
        let first=(usize::from(seed[0])+pair)&1;
        for route in [first,1-first] {
            results[route].fill(0);
            let start=Instant::now();
            if route==0 {
                sms::commit_v::<17>(values,&control,workers,moduli[0],&mut results[0],false);
            } else {
                sms17497::commit(values,joint,workers,moduli[1],&mut results[1],false);
            }
            let elapsed=start.elapsed().as_nanos();
            assert_eq!(results[route],reference[route],"full commitment at q={}",moduli[route]);
            eprintln!("r18 pair={} warm={} route={} q={} ns={} verified_bytes={}",
                pair,pair!=0,route,moduli[route],elapsed,out.len());
        }
    }
    out.copy_from_slice(&results[1]);
}
