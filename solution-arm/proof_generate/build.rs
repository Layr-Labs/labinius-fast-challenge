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
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_FEATURE");
    // The hybrid matrix is no longer the default's: its image stays empty and `--modulus` with
    // the hybrid modulus builds it at run time.
    std::fs::write(dir.join("hybrid-matrix.bin"), Vec::<u8>::new()).expect("write the matrix image");
    let images = sms_images();
    let layouts = ["data", "means", "mu", "meta", "digits", "mean-int", "side", "phase"];
    let [phase, interleaved, count] = images;
    assert_eq!(phase, count, "count changes the scan only");
    assert_eq!(phase[3], [2]);
    assert_eq!(interleaved[3], [3]);
    assert_eq!(phase[7].len(), 207360);
    assert_eq!(interleaved[7].len(), phase[7].len());
    for (index, name) in layouts.into_iter().enumerate() {
        std::fs::write(dir.join(format!("sms-{name}.bin")), &phase[index]).unwrap();
        if index == 3 || index == 7 {
            std::fs::write(dir.join(format!("sms-interleaved-{name}.bin")), &interleaved[index]).unwrap();
        } else {
            assert_eq!(phase[index], interleaved[index], "image {name}");
        }
    }
    build_peer(&dir);
}

fn build_peer(dir: &std::path::Path) {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux")
        || env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("aarch64") {
        return;
    }
    // The donor checked in the scheduled GCC 13 instruction stream. Assemble it with
    // the target GNU toolchain so the linked kernel uses exactly those instructions.
    let source = "../labinius/crates/pcs/src/fields/partials_blocks.S";
    println!("cargo:rerun-if-changed={source}");
    let object = dir.join("partials_blocks.o");
    let gcc = env::var_os("CC").unwrap_or_else(|| "/usr/bin/gcc-13".into());
    println!("cargo:rerun-if-env-changed=CC");
    let status = std::process::Command::new(gcc)
        .args(["-march=armv8.2-a+sha3", "-c", source, "-o"])
        .arg(&object).status().expect("target GCC");
    assert!(status.success());
    println!("cargo:rustc-link-arg={}", object.display());


}

#[cfg(target_arch = "aarch64")]
fn sms_images() -> [[Vec<u8>; 8]; 3] {
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("aarch64") {
        return Default::default();
    }
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let m = ntt::neon::sms::matrix(RING_ELEMENTS, workers);
    println!("cargo:warning=SMS C104 hex certificate active: {}", m.certified);
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        assert!(env::var("CARGO_CFG_TARGET_FEATURE").unwrap().split(',').any(|f| f == "sve"));
    }
    let interleaved = ntt::neon::sms_interleaved::matrix(RING_ELEMENTS, workers);
    let count = ntt::neon::sms_candidate::matrix(RING_ELEMENTS, workers);
    assert!(m.certified && interleaved.certified && count.certified);
    [m.images(true), interleaved.images(true), count.images(true)]
}

#[cfg(not(target_arch = "aarch64"))]
fn sms_images() -> [[Vec<u8>; 8]; 3] {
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
