use super::*;
use ntt::neon::{sms,sms_bare,sms_group,sms_predicate};
use std::time::Instant;

pub(super) fn compare(values: &[B128], seed: &[u8;32], q: u128) -> Vec<u8> {
    assert_eq!(values.len(),4*RING_ELEMENTS*COLUMNS);
    assert_eq!(q,sms::MODULUS);
    let workers=threads();
    let len=COLUMNS*rq::N*5;
    macro_rules! load {
        ($module:ident, $data:ident, $means:ident, $mu:ident, $meta:ident, $digits:ident, $int:ident, $side:ident) => {{
            $module::map_key(&$data.0);
            let m=unsafe {$module::SmsMatrix::from_images(&$data.0,&$means.0,&$mu.0,&$meta.0,&$digits.0,&$int.0,&$side.0,RING_ELEMENTS)}
                .expect("exact frozen route image");
            assert!(m.certified);
            let mapped=m.data.as_ptr().cast::<u8>()!=$data.0.as_ptr();
            (m,mapped)
        }};
    }
    let (bare,map0)=load!(sms_bare,BARE_DATA,BARE_MEANS,BARE_MU,BARE_META,BARE_DIGITS,BARE_MEAN_INT,BARE_SIDE);
    let (composed,map1)=load!(sms,SMS_DATA,SMS_MEANS,SMS_MU,SMS_META,SMS_DIGITS,SMS_MEAN_INT,SMS_SIDE);
    let (group,map2)=load!(sms_group,GROUP_DATA,GROUP_MEANS,GROUP_MU,GROUP_META,GROUP_DIGITS,GROUP_MEAN_INT,GROUP_SIDE);
    let (predicate,map3)=load!(sms_predicate,PREDICATE_DATA,PREDICATE_MEANS,PREDICATE_MU,PREDICATE_META,PREDICATE_DIGITS,PREDICATE_MEAN_INT,PREDICATE_SIDE);
    let mut integer=vec![0;len];
    let t=Instant::now();
    commit_integer(values,q,&mut integer);
    eprintln!("facetwidth oracle_ns={} bytes={len} workers={workers} map0={map0} map1={map1} map2={map2} map3={map3} sve={}",
        t.elapsed().as_nanos(),cfg!(target_feature="sve"));

    const ORDER:[[usize;4];4]=[[0,1,3,2],[1,2,0,3],[2,3,1,0],[3,0,2,1]];
    let rotate=usize::from(seed[0])&3;
    let mut wire=None;
    for round in 0usize..=4 {
        for route in ORDER[(rotate+round.saturating_sub(1))&3] {
            let mut out=vec![0;len];
            let mut timer=Timer(Instant::now(),Vec::new());
            let start=Instant::now();
            match route {
                0=>sms_bare::commit_v::<17>(values,&bare,workers,q,&mut out,false),
                1=>sms::commit_v::<17>(values,&composed,workers,q,&mut out,false),
                2=>sms_group::commit_v::<17>(values,&group,workers,q,&mut out,false),
                3=>sms_predicate::commit_v::<17>(values,&predicate,workers,q,&mut out,false),
                _=>unreachable!(),
            }
            let commit=start.elapsed().as_nanos();
            timer.lap("commit");
            let dense=route!=0;
            let (proof,[switch_ns,row_ns,fold_ns])=prove_body(seed,q,values,&mut timer,out,dense);
            let ns=start.elapsed().as_nanos();
            assert!(proof.commitment==integer);
            let encoded=output::encode_vec(&proof);
            if let Some(ref expected)=wire { assert!(expected==&encoded); }
            else { wire=Some(encoded); }
            eprintln!("facetwidth round={round} route={route} ns={ns} commit_ns={commit} switch_ns={switch_ns} row_ns={row_ns} fold_ns={fold_ns} switch={} equal=true",
                if dense {4096} else {0});
        }
    }
    wire.expect("complete proof wire")
}
