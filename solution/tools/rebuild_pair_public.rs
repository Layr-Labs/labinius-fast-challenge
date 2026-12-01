//! Regenerate the pair codec's public digit image; never reads LABINIUS_SEED or a witness table.
//! `labinius-rebuild-pair-public OUT` writes the 6-bit image of the public matrix's shaped digits.
#![allow(dead_code)]
#[path = "../labinius/crates/pcs/src/simd/sms_pair_codec.rs"]
mod codec;
#[path = "../proof_generate/src/parameters.rs"]
mod parameters;
#[path = "../proof_generate/src/rq.rs"]
mod rq;
fn main() {
    let out = std::env::args().nth(1).expect("output path");
    let elements = codec::PUBLIC_ELEMENTS;
    assert_eq!(elements, parameters::RING_ELEMENTS);
    let a = rq::ajtai_matrix(parameters::MODULUS, elements);
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let digits = codec::encode_all(&a, elements, threads);
    assert!(codec::check(&a, &digits));
    std::fs::write(&out, codec::pack6(&digits, elements)).expect("write the image");
}
