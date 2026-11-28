use super::*;
use ntt::neon::{sms, sms_c96, sms_c112, sms_leader};
use std::time::Instant;

pub(super) struct Expected {
    pub commitment: Vec<u8>,
    pub proof: Vec<u8>,
}

pub(super) fn compare(values: &[B128], seed: &[u8;32], q: u128) -> Expected {
    let workers=threads();
    let len=COLUMNS*rq::N*5;
    assert_eq!(values.len(),4*RING_ELEMENTS*COLUMNS);
    assert_eq!(q,sms::MODULUS);
    assert_eq!(q,sms_c96::MODULUS);
    let control=unsafe { sms_c96::SmsMatrix::from_images(
        &C96_DATA.0,&C96_MEANS.0,&C96_MU.0,&C96_META.0,&C96_DIGITS.0,
        &C96_MEAN_INT.0,&C96_SIDE.0,RING_ELEMENTS,
    ) }.expect("frozen guarded C96");
    let candidate=unsafe { sms::SmsMatrix::from_images(
        &SMS_DATA.0,&SMS_MEANS.0,&SMS_MU.0,&SMS_META.0,&SMS_DIGITS.0,
        &SMS_MEAN_INT.0,&SMS_SIDE.0,RING_ELEMENTS,
    ) }.expect("frozen C104");
    let c112=unsafe { sms_c112::SmsMatrix::from_images(
        &C112_DATA.0,&C112_MEANS.0,&C112_MU.0,&C112_META.0,&C112_DIGITS.0,
        &C112_MEAN_INT.0,&C112_SIDE.0,RING_ELEMENTS,
    ) }.expect("frozen C112");
    let leader=sms_leader::SmsMatrix::from_images(
        &LEADER_DATA.0,&LEADER_MEANS.0,&LEADER_MU.0,&LEADER_META.0,&LEADER_DIGITS.0,
        &LEADER_MEAN_INT.0,&LEADER_THRESHOLD.0,RING_ELEMENTS,
    ).expect("exact c846");
    let c112_remap=c112.data.as_ptr().cast::<u8>()!=C112_DATA.0.as_ptr();
    let leader_remap=leader.data.as_ptr().cast::<u8>()!=LEADER_DATA.0.as_ptr();
    assert!(control.certified&&candidate.certified&&c112.certified);
    let c96_remap=control.data.as_ptr().cast::<u8>()!=C96_DATA.0.as_ptr();
    let c104_remap=candidate.data.as_ptr().cast::<u8>()!=SMS_DATA.0.as_ptr();
    let mut reference=vec![0;len];
    let start=Instant::now();
    commit_integer(values,q,&mut reference);
    eprintln!("hex104 oracle_ns={} bytes={len} workers={workers} c96_remap={c96_remap} c104_remap={c104_remap} c112_remap={c112_remap} leader_remap={leader_remap} sve={}",
              start.elapsed().as_nanos(),cfg!(target_feature="sve"));
    let calculate=|route,out: &mut [u8]| {
        match route {
            0=>sms_c96::commit_v::<17>(values,&control,workers,q,out,false),
            1=>sms::commit_v::<17>(values,&candidate,workers,q,out,false),
            2=>sms_c112::commit_v::<17>(values,&c112,workers,q,out,false),
            3=>sms_leader::commit_v::<17>(values,&leader,workers,q,out,false),
            _=>unreachable!(),
        }

    };
    const ORDER: [[usize;4];4] = [[0,1,3,2],[1,2,0,3],[2,3,1,0],[3,0,2,1]];
    let rotation=usize::from(seed[0])&3;
    let mut buffers: [Vec<u8>;4]=core::array::from_fn(|_| vec![0;len]);
    for round in 0usize..=4 {
        for route in ORDER[(rotation+round.saturating_sub(1))&3] {
            let out=&mut buffers[route];
            out.fill(0);
            let start=Instant::now();
            calculate(route,out);
            let ns=start.elapsed().as_nanos();
            assert!(out.as_slice()==reference.as_slice());
            eprintln!("hex104 commit round={round} route={route} ns={ns} equal=true");
        }
    }
    let mut exact=None;
    // Matched whole proof computation before encoding or writing a file.
    for round in 0usize..=4 {
        for route in ORDER[(rotation+round.saturating_sub(1))&3] {
            let mut commitment=vec![0;len];
            let mut timer=Timer(Instant::now(),Vec::new());
            let start=Instant::now();
            calculate(route,&mut commitment);
            labinius::par::pool();
            timer.lap("commit");
            let proof=prove_body(seed,q,values,&mut timer,commitment);
            let ns=start.elapsed().as_nanos();
            assert!(proof.commitment==reference);
            let encoded=output::encode_vec(&proof);
            if let Some(ref expected)=exact {
                assert!(expected==&encoded);
            } else {
                exact=Some(encoded);
            }
            eprintln!("hex104 whole round={round} route={route} ns={ns} equal=true");
        }
    }
    Expected{commitment:reference,proof:exact.expect("complete dry proof")}
}
