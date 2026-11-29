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
    for f in ["build.rs", "src/ntt.rs", "src/ntt_neon.rs", "src/ntt_neon_forward_diagonal.rs", "src/ntt_hybrid.rs", "src/ntt_sms.rs", "src/sms_lattice4.rs", "src/sms_lattice4_encode.rs", "src/sms_key_shape.rs", "src/sms_zero.rs", "src/sms_gap.rs", "src/sms_scan487.S", "src/ntt_neon_weighted_tables.rs", "src/rq.rs"] {
        println!("cargo:rerun-if-changed={f}");
    }
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_ARCH");
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_FEATURE");
    // The hybrid matrix is no longer the default's: its image stays empty and `--modulus` with
    // the hybrid modulus builds it at run time.
    std::fs::write(dir.join("hybrid-matrix.bin"), Vec::<u8>::new()).expect("write the matrix image");
    let [data, means, mu, meta, digits, mean_int, mean_side, phases] = sms_images();
    let data_csm = permute_csm(&data, RING_ELEMENTS);
    for (name, bytes) in [
        ("sms-data.bin", data),
        ("sms-data-csm.bin", data_csm),
        ("sms-means.bin", means),
        ("sms-mu.bin", mu),
        ("sms-meta.bin", meta),
        ("sms-digits.bin", digits),
        ("sms-mean-int.bin", mean_int),
        ("sms-side.bin", mean_side),
        ("sms-phase.bin", phases),
    ] {
        std::fs::write(dir.join(name), bytes).expect("write an SMS image");
    }
}

fn permute_csm(data: &[u8], elements: usize) -> Vec<u8> {
    if data.is_empty() {
        return Vec::new();
    }
    const N: usize = 648;
    const ROWS: usize = 5;
    const LOCK: usize = 8;
    const CHUNK: usize = 104;
    const ENTRY_BYTES: usize = ROWS * LOCK * 2;
    assert_eq!(data.len(), elements.div_ceil(LOCK) * N * ENTRY_BYTES);
    let mut out = vec![0u8; data.len()];
    let mut e = 0usize;
    while e < elements {
        let end = ((e / CHUNK + 1) * CHUNK).min(elements);
        let groups = (end - e).div_ceil(LOCK);
        let base_off = (e / LOCK) * N * ENTRY_BYTES;
        for s in 0..N {
            for g in 0..groups {
                let src = base_off + (g * N + s) * ENTRY_BYTES;
                let dst = base_off + (s * groups + g) * ENTRY_BYTES;
                out[dst..dst + ENTRY_BYTES].copy_from_slice(&data[src..src + ENTRY_BYTES]);
            }
        }
        e = end;
    }
    out
}

#[cfg(target_arch = "aarch64")]
fn sms_images() -> [Vec<u8>; 8] {
    if env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("aarch64") {
        return Default::default();
    }
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let m = ntt::neon::sms::matrix(RING_ELEMENTS, workers);
    println!("cargo:warning=SMS C104 hex certificate active: {}", m.certified);
    let use_phase = env::var("CARGO_CFG_TARGET_FEATURE")
        .is_ok_and(|features| features.split(',').any(|f| f == "sve"));
    m.images(use_phase, true)
}

#[cfg(not(target_arch = "aarch64"))]
fn sms_images() -> [Vec<u8>; 8] {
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
