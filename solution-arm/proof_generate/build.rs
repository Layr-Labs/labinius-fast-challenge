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
    let [data, means, mu, meta, digits, mean_int, mean_side] = sms_images();
    let image = if meta.as_slice() == [1] { adjoint_image(&digits) } else { Vec::new() };
    std::fs::write(dir.join("sms-adjoint.bin"), image).expect("write the adjoint base image");
    build_adjoint(&dir);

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
    println!("cargo:warning=SMS C128 hex certificate active: {}", m.certified);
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


include!("src/adjoint_layout.rs");

fn adjoint_image(digits: &[u8]) -> Vec<u8> {
    assert_eq!(digits.len(), RING_ELEMENTS * 4 * 648);
    let mut image = Vec::with_capacity(RING_ELEMENTS * 4 * 88);
    for row in digits.chunks_exact(648) {
        for word in adjoint_twisted_row(row) { image.extend_from_slice(&word.to_le_bytes()); }
    }
    image
}

fn build_adjoint(dir: &std::path::Path) {
    use std::process::Command;
    let target = env::var("TARGET").unwrap();
    if !target.starts_with("aarch64-") { return; }
    let features = env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    let arch = if features.split(',').any(|f| f == "sve2") {
        "-mcpu=neoverse-v2+crypto"
    } else if target.ends_with("apple-darwin") && env::var("HOST").as_deref() == Ok(target.as_str()) {
        "-mcpu=native"
    } else { "-march=armv8.4-a+crypto" };
    for file in ["src/column_indices.S", "src/column_code.rs", "src/adjoint_layout.rs"] {
        println!("cargo:rerun-if-changed={file}");
    }
    let archive = dir.join("libcolumn_adjoint.a");
    let mut objects = Vec::new();
    for stem in ["adjoint_key", "adjoint_product"] {
        let file = format!("src/{stem}.c");
        println!("cargo:rerun-if-changed={file}");
        let object = dir.join(format!("{stem}.o"));
        assert!(Command::new("clang").arg(format!("--target={target}"))
            .args(["-O3", "-std=c11", arch, "-c"]).arg(file).arg("-o")
            .arg(&object).status().unwrap().success());
        objects.push(object);
    }
    assert!(Command::new("ar").arg("crs").arg(archive).args(objects).status().unwrap().success());
    println!("cargo:rustc-link-search=native={}", dir.display());
    println!("cargo:rustc-link-lib=static=column_adjoint");
}
