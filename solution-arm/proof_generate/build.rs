//! Build the fixed public commitment key and the digit means. Public parameters
//! determine both images independently of the input seed and table.
#![allow(dead_code, unused_imports)]
use std::env;
use std::path::PathBuf;

#[cfg(target_arch = "aarch64")]
#[path = "src/ntt.rs"]
mod ntt;
#[cfg(target_arch = "aarch64")]
#[path = "src/rq.rs"]
mod rq;

/// Ring elements per column (`parameters`: 2^24 words / 1024 columns / 4); the prover checks the
/// image's length before it uses it.
const RING_ELEMENTS: usize = 4096;

fn main() {
    let dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    for f in ["build.rs", "src/ntt.rs", "src/ntt_neon.rs", "src/ntt_hybrid.rs", "src/ntt_sms.rs", "src/sms_lattice4.rs", "src/sms_lattice4_encode.rs", "src/sms_key_shape.rs", "src/sms_zero.rs", "src/sms_gap.rs", "src/sms_scan487.S", "src/ntt_neon_weighted_tables.rs", "src/rq.rs"] {
        println!("cargo:rerun-if-changed={f}");
    }
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_ARCH");
    // The hybrid matrix is no longer the default's: its image stays empty and `--modulus` with
    // the hybrid modulus builds it at run time.
    std::fs::write(dir.join("hybrid-matrix.bin"), Vec::<u8>::new()).expect("write the matrix image");
    println!("cargo:rerun-if-changed=src/ntt_neon_weighted_bare.rs");
    println!("cargo:rerun-if-changed=src/ntt_neon_weighted_bare_tables.rs");
    println!("cargo:rerun-if-changed=src/ntt_neon_weighted_bare_tests.rs");
    println!("cargo:rerun-if-changed=src/ntt_sms_bare.rs");
    println!("cargo:rerun-if-changed=src/ntt_sms_refined.rs");
    println!("cargo:rerun-if-changed=src/ntt_sms_saved.rs");
    println!("cargo:rerun-if-changed=src/sms_key_shape_saved.rs");
    println!("cargo:rerun-if-changed=src/sms_lattice4_saved.rs");
    println!("cargo:rerun-if-changed=src/sms_zero_bare.rs");
    println!("cargo:rerun-if-changed=src/sms_zero_refined.rs");
    println!("cargo:rerun-if-changed=src/sms_zero_saved.rs");
    for (name,bytes) in ["saved-data.bin", "saved-means.bin", "saved-mu.bin", "saved-meta.bin", "saved-digits.bin", "saved-mean-int.bin", "saved-side.bin"].into_iter().zip(comparison_images(0)) {
        std::fs::write(dir.join(name),bytes).expect("exact comparison image");
    }
    for (name,bytes) in ["bare-data.bin", "bare-means.bin", "bare-mu.bin", "bare-meta.bin", "bare-digits.bin", "bare-mean-int.bin", "bare-side.bin"].into_iter().zip(comparison_images(1)) {
        std::fs::write(dir.join(name),bytes).expect("exact comparison image");
    }
    for (name,bytes) in ["refined-data.bin", "refined-means.bin", "refined-mu.bin", "refined-meta.bin", "refined-digits.bin", "refined-mean-int.bin", "refined-side.bin"].into_iter().zip(comparison_images(2)) {
        std::fs::write(dir.join(name),bytes).expect("exact comparison image");
    }
    let [data, means, mu, meta, digits, mean_int, mean_side] = sms_images();
    for (name, bytes) in [
        ("sms-data.bin", data),
        ("sms-means.bin", means),
        ("sms-mu.bin", mu),
        ("sms-meta.bin", meta),
        ("sms-digits.bin", digits),
        ("sms-mean-int.bin", mean_int),
        ("sms-side.bin", mean_side),
    ] {
        std::fs::write(dir.join(name), bytes).expect("write an SMS image");
    }
}

#[cfg(target_arch = "aarch64")]
fn sms_images() -> [Vec<u8>; 7] {
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("aarch64") {
        return Default::default();
    }
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let m = ntt::neon::sms::matrix(RING_ELEMENTS, workers);
    println!("cargo:warning=SMS C104 hex certificate active: {}", m.certified);
    m.images()
}

#[cfg(not(target_arch = "aarch64"))]
fn sms_images() -> [Vec<u8>; 7] {
    Default::default()
}

#[cfg(target_arch = "aarch64")]
fn image() -> Vec<u8> {
    // The build script runs on the host; embed only for an AArch64 target as well.
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("aarch64") {
        return Vec::new();
    }
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let m = ntt::neon::hybrid::matrix(RING_ELEMENTS, workers);
    m.data.iter().flat_map(|v| v.to_le_bytes()).collect()
}

#[cfg(not(target_arch = "aarch64"))]
fn image() -> Vec<u8> {
    Vec::new()
}

#[cfg(target_arch = "aarch64")]
fn comparison_images(route: usize) -> [Vec<u8>;7] {
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("aarch64") { return Default::default(); }
    let workers=std::thread::available_parallelism().map_or(1,|n|n.get());
    match route {
        0=>ntt::neon::sms_saved::matrix(RING_ELEMENTS,workers).images(),
        1=>ntt::neon::sms_bare::matrix(RING_ELEMENTS,workers).images(),
        2=>ntt::neon::sms_refined::matrix(RING_ELEMENTS,workers).images(),
        _=>unreachable!(),
    }
}
#[cfg(not(target_arch = "aarch64"))]
fn comparison_images(_: usize) -> [Vec<u8>;7] { Default::default() }
