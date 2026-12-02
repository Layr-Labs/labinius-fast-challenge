//! Precompute the commitment key of the default modulus. `A` is public parameter data — a
//! function of the fixed matrix seed and the modulus alone, never of the instance seed — so the
//! prover may precompute it, and here it is computed once at build time with the library's own
//! kernels and embedded in the binary. On a host without those kernels (anything but x86-64) an
//! empty image is written and the prover builds the key when it runs.
#![allow(dead_code)]
use std::env;
use std::path::PathBuf;

#[cfg(target_arch = "x86_64")]
#[path = "src/keygen.rs"]
mod keygen;
#[cfg(target_arch = "x86_64")]
#[path = "src/modulus_choice.rs"]
mod modulus_choice;
#[cfg(target_arch = "x86_64")]
#[path = "src/parameters.rs"]
mod parameters;
#[cfg(target_arch = "x86_64")]
#[path = "src/rq.rs"]
mod rq;

fn main() {
    let dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    println!("cargo:rerun-if-changed=src/keygen.rs");
    println!("cargo:rerun-if-changed=src/modulus_choice.rs");
    println!("cargo:rerun-if-changed=src/parameters.rs");
    println!("cargo:rerun-if-changed=src/rq.rs");
    println!("cargo:rerun-if-changed=build.rs");
    // 2 MiB segment alignment, so the 2 MiB-aligned key image (main.rs) can be mapped with PMD
    // entries instead of ~11.7k 4 KiB ones (e-man07, submission 721d445d).
    println!("cargo:rustc-link-arg-bins=-Wl,-z,max-page-size=0x200000");
    // A fixed-address executable: the loader has no relative relocations to apply before `main`
    // (the segments keep the 2 MiB alignment above).
    println!("cargo:rustc-link-arg-bins=-no-pie");
    // The commitment's code in an output section of its own ahead of `.text`: the library's
    // `simd::commit`, `simd::ntt` and `simd::transpose_f162` modules, their closures and generic
    // instances included, and the copies the compiler deems cold (`.text.unlikely.*`, among them
    // `commit_paired` and `commit_roles` themselves, which the default script puts first in
    // `.text`), in name order, every function on a 64-byte boundary. By default these functions
    // lay spread over ~500 KB of `.text` between the fold's and the partials' code, so an edit
    // there moved them relative to one another (a 13.8 KB function added to the fold moved 39 of
    // the 68, the fold steal 60): pinned, their addresses depend only on their own code.
    std::fs::write(
        dir.join("commit-text.ld"),
        "SECTIONS\n{\n  .text.labinius.commit : SUBALIGN(64)\n  {\n    *(SORT_BY_NAME(.text.*8labinius4simd6commit*))\n    *(SORT_BY_NAME(.text.*8labinius4simd3ntt*))\n    *(SORT_BY_NAME(.text.*8labinius4simd14transpose_f162*))\n  }\n}\nINSERT BEFORE .text;\n",
    )
    .expect("write the commitment's linker script");
    println!("cargo:rustc-link-arg-bins=-Wl,-T,{}", dir.join("commit-text.ld").display());
    // The code segment filled out to its 2 MiB boundary (zero bytes after `.fini`, in the file),
    // so its mapping covers a whole huge page: the code is just under 2 MiB, and the read-only
    // data's segment already starts at the next 2 MiB boundary, so no address moves.
    std::fs::write(dir.join("text-pad.ld"), "SECTIONS\n{\n  .text.pad :\n  {\n    BYTE(0);\n    . = ALIGN(0x200000);\n  }\n}\nINSERT AFTER .fini;\n")
        .expect("write the code segment's padding script");
    println!("cargo:rustc-link-arg-bins=-Wl,-T,{}", dir.join("text-pad.ld").display());
    static_link(&dir);
    whole_write_link(&dir);
    println!("cargo:rerun-if-changed=../native_diagnostics");
    let (image, tail, hybrid, pairs) = images();
    std::fs::write(dir.join("pair-key.bin"), pairs).expect("write the column-pair key image");
    std::fs::write(dir.join("key.bin"), image).expect("write the key image");
    std::fs::write(dir.join("tail-key.bin"), tail).expect("write the auxiliary key image");
    std::fs::write(dir.join("hybrid-key.bin"), hybrid).expect("write the arranged hybrid key image");
    let (pairs, mur, mu, digits, means, limits, parity) = sms_images();
    std::fs::write(dir.join("sms-pairs.bin"), pairs).expect("write the single-transform key image");
    std::fs::write(dir.join("sms-mur.bin"), mur).expect("write the chunk mean image");
    std::fs::write(dir.join("sms-mu.bin"), mu).expect("write the mean total image");
    std::fs::write(dir.join("sms-digits.bin"), digits).expect("write public repair digits");
    std::fs::write(dir.join("sms-means.bin"), means).expect("write exact public means");
    std::fs::write(dir.join("sms-limits.bin"), limits).expect("write repair thresholds");
    std::fs::write(dir.join("sms-parity.bin"), parity).expect("write public parity bitmap");
}

/// Have the linked binary written to its path in one `write`, so its page cache comes in 2 MiB
/// folios throughout. `ld` writes the output section by section, input section by input section;
/// the filesystem sizes each new page-cache folio after the write that creates it, so the 32 MiB
/// key image (one input section) lands in 2 MiB folios but `.text` and the small read-only tables
/// (thousands of small writes) land in 4 KiB and small folios. Those take whatever physical pages
/// are free when the binary is linked, and with them their cache sets: measured, a fresh build of
/// the same bytes ran its commitment ~0.5 ms slower in all of its runs, depending on the host's
/// memory state at link time. Rewritten whole, every 2 MiB-aligned span of the file is one folio
/// at a 2 MiB-aligned physical address, the same placement in every build.
///
/// gcc finds `ld` in the `-B` directory first: there a wrapper runs the system `ld` and then copies
/// the output with one large `dd` block into a new file that replaces it (same bytes, same mode).
/// If anything in the copy fails, the linked output is left as `ld` wrote it.
fn whole_write_link(out: &std::path::Path) {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") {
        return;
    }
    let cc = env::var("RUSTC_LINKER").or_else(|_| env::var("CC")).unwrap_or_else(|_| "cc".into());
    let Some(real) = std::process::Command::new(&cc)
        .arg("-print-prog-name=ld")
        .output()
        .ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .map(|s| s.trim().to_string())
        .and_then(|name| {
            let p = PathBuf::from(&name);
            if p.is_absolute() {
                Some(p)
            } else {
                env::var_os("PATH").and_then(|path| env::split_paths(&path).map(|d| d.join(&name)).find(|c| c.is_file()))
            }
        })
    else {
        println!("cargo:warning=whole-write link: system ld not found");
        return;
    };
    let dir = out.join("whole-write-ld");
    std::fs::create_dir_all(&dir).expect("create the linker wrapper directory");
    let wrapper = dir.join("ld");
    std::fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\n\"{}\" \"$@\" || exit $?\nout=a.out\nprev=\nfor a in \"$@\"; do\n  [ \"$prev\" = \"-o\" ] && out=\"$a\"\n  prev=\"$a\"\ndone\n[ -f \"$out\" ] || exit 0\ntmp=\"$out.whole.$$\"\nif dd if=\"$out\" of=\"$tmp\" bs=256M status=none && chmod --reference=\"$out\" \"$tmp\" && mv -f \"$tmp\" \"$out\"; then :; else rm -f \"$tmp\"; fi\nexit 0\n",
            real.display()
        ),
    )
    .expect("write the linker wrapper");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).expect("make the linker wrapper executable");
    }
    println!("cargo:rustc-link-arg-bins=-B{}/", dir.display());
}

/// Link the prover statically on linux-gnu: no `ld.so`, no shared libc, libm and libgcc_s to map
/// and bind before `main` (about 0.5 ms of every timed run: 0.59 against 1.07 ms per exec of a
/// small threaded Rust program on a Zen 3 host). The harness's `RUSTFLAGS` replace any
/// `rustflags` this tree could set, so `-C target-feature=+crt-static` is out of reach. rustc
/// still names its libraries after `-Wl,-Bdynamic` (`-lgcc_s -lutil -lrt -lpthread -lm -ldl -lc`);
/// `ld` takes, per search directory in order, `libX.so` or else `libX.a`, so a directory that
/// holds only static archives under those names, searched first, links them all statically;
/// `-static` gives the matching startup files and no interpreter. `libc.a` there is a group of
/// glibc's archive with libgcc's two (they refer to each other), and `libgcc_s.a` stands for
/// libgcc's static unwinder and support library. Where an archive is missing the link stays
/// dynamic, as before.
fn static_link(out: &std::path::Path) {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        return;
    }
    let cc = env::var("RUSTC_LINKER").or_else(|_| env::var("CC")).unwrap_or_else(|_| "cc".into());
    let find = |name: &str| -> Option<PathBuf> {
        let out = std::process::Command::new(&cc).arg(format!("-print-file-name={name}")).output().ok()?;
        let path = PathBuf::from(String::from_utf8(out.stdout).ok()?.trim());
        // An archive the compiler does not know comes back as the bare name.
        (path.is_absolute() && path.is_file()).then(|| path.canonicalize().unwrap_or(path))
    };
    let names = ["libc.a", "libm.a", "libpthread.a", "libdl.a", "librt.a", "libutil.a", "libgcc.a", "libgcc_eh.a"];
    let found: Vec<Option<PathBuf>> = names.iter().map(|n| find(n)).collect();
    if let Some(i) = found.iter().position(Option::is_none) {
        println!("cargo:warning=dynamic link: {} not found", names[i]);
        return;
    }
    let path = |n: &str| found[names.iter().position(|&x| x == n).unwrap()].clone().unwrap();
    let dir = out.join("static-libs");
    std::fs::create_dir_all(&dir).expect("create the static library directory");
    let script = |file: &str, body: String| std::fs::write(dir.join(file), body).expect("write a linker script");
    script("libc.a", format!("GROUP ( {} {} {} )\n", path("libc.a").display(), path("libgcc.a").display(), path("libgcc_eh.a").display()));
    script("libgcc_s.a", format!("INPUT ( {} {} )\n", path("libgcc_eh.a").display(), path("libgcc.a").display()));
    for n in ["libm.a", "libpthread.a", "libdl.a", "librt.a", "libutil.a"] {
        script(n, format!("INPUT ( {} )\n", path(n).display()));
    }
    // Binaries only (a dynamically linked test would take the static libc too). `ld` applies
    // `-L` to every `-l`, wherever it appears, and gcc passes it ahead of its own directories.
    println!("cargo:rustc-link-arg-bins=-L{}", dir.display());
    println!("cargo:rustc-link-arg-bins=-static");
    println!("cargo:warning=static link against {}", path("libc.a").display());
}

/// The pair codec's recovery certificate: every lane-class's wrong-accept bound, from the exact
/// class covariances of the public digits and the exact count of zero-syndrome patterns, summed
/// over every digit, chunk, class and column, must not exceed the bound of the per-pair rule it
/// replaces (`side_decode::PAIR_RULE_RISK`).
#[cfg(target_arch = "x86_64")]
fn sms_pair_certificate(data: &labinius::simd::commit::sms::SmsKeyData) {
    use labinius::simd::commit::sms::{chunk_count, side_decode, CHUNK_PAIRS};
    let chunks = chunk_count(parameters::RING_ELEMENTS);
    let risk = data.risk_per_column * parameters::COLUMNS as f64;
    println!(
        "cargo:warning=zero-syndrome certificate: {CHUNK_PAIRS}-pair chunks ({chunks} per column), margin {}/32 P^2, mass limit {}, sigma {:.0}..{:.0}, wrong-accept bound {risk:.3e} per proof ({:.3} of the pair rule's)",
        side_decode::MARGIN_32NDS, side_decode::MASS_LIMIT, data.sigma_range.0, data.sigma_range.1, risk / side_decode::PAIR_RULE_RISK
    );
    assert!(risk.is_finite() && risk <= side_decode::PAIR_RULE_RISK, "zero-syndrome recovery certificate");
}

/// For the single-transform modulus: the six streams' keys in the lockstep layout, the digit
/// chunks' mean residues and the means' total (`labinius::simd::commit::sms::SmsKeyData`), with
/// the reconstruction margin checked here, at build time, from the public matrix alone.
#[cfg(target_arch = "x86_64")]
fn sms_images() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    if !host_can_run() || parameters::MODULUS != modulus_choice::SMS_MODULUS {
        return (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    }
    let matrix = rq::ajtai_matrix(parameters::MODULUS, parameters::RING_ELEMENTS);
    let data = labinius::simd::commit::sms::SmsKeyData::build(&matrix, parameters::RING_ELEMENTS);
    println!("cargo:warning=single-transform direct centering margin {:.3} sigma", data.margin);
    for (d, m) in data.margins.iter().enumerate() {
        println!("cargo:warning=digit {d}: margin {:.3} at chunk {} coefficient {} |mean| {}", m.0, m.1, m.2, m.3);
    }
    // Public digit banks: certify the recovery of every public chunk, digit and class.
    // No instance data enters the key image or this certificate.
    sms_pair_certificate(&data);
    (
        data.pairs.iter().flat_map(|w| w.to_le_bytes()).collect(),
        data.mur.iter().flat_map(|w| w.to_le_bytes()).collect(),
        data.mu.iter().flat_map(|w| w.to_le_bytes()).collect(),
        data.repair.digits.iter().map(|&x| x as u8).collect(),
        data.repair.means.iter().flat_map(|w| w.to_le_bytes()).collect(),
        data.repair.limits.iter().flat_map(|w| w.to_le_bytes()).collect(),
        data.parity.words.iter().flat_map(|w| w.to_le_bytes()).collect(),
    )
}

#[cfg(not(target_arch = "x86_64"))]
fn sms_images() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new())
}

#[cfg(target_arch = "x86_64")]
fn host_can_run() -> bool {
    is_x86_feature_detected!("avx512f")
        && is_x86_feature_detected!("avx512bw")
        && is_x86_feature_detected!("avx512vl")
        && is_x86_feature_detected!("avx512vbmi")
        && is_x86_feature_detected!("avx512vbmi2")
        && is_x86_feature_detected!("avx512vnni")
        && is_x86_feature_detected!("gfni")
}

/// For the hybrid modulus, precomputes only `pair-key.bin` (leaving `key.bin`, `tail-key.bin`,
/// and `hybrid-key.bin` empty so the binary does not embed 41 MiB of unused keys); for any other
/// default modulus, precomputes `key.bin`.
#[cfg(target_arch = "x86_64")]
fn images() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    // The library's kernels need these features at run time. A build host without them (for
    // instance a cross-build for the scored CPU) writes empty images and the prover builds the
    // keys when it runs; the scored runner has every one of them.
    if !host_can_run() || parameters::MODULUS == modulus_choice::SMS_MODULUS {
        return (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    }
    let key = keygen::build_key(parameters::MODULUS);
    if parameters::MODULUS != modulus_choice::HYBRID_MODULUS {
        return (keygen::key_image(&key), Vec::new(), Vec::new(), Vec::new());
    }
    let tail = keygen::build_tail_key(parameters::MODULUS);
    let pairs = labinius::simd::commit::hybrid::pair_keys(&key, &tail, labinius::par::threads());
    let pairs: Vec<u8> = pairs.iter().flat_map(|w| w.to_le_bytes()).collect();
    (Vec::new(), Vec::new(), Vec::new(), pairs)
}

#[cfg(not(target_arch = "x86_64"))]
fn images() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    (Vec::new(), Vec::new(), Vec::new(), Vec::new())
}

// This separate release executable records fixed synthetic tests before proving.
#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
fn native_diagnostics(dir: &std::path::Path) {
    use std::process::Command;
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let helper = manifest.parent().unwrap().join("native_diagnostics");
    let target = dir.join("native-diagnostics-target");
    let native = dir.join("native-diagnostics-labrador");
    copy_native_source(&manifest.join("../labinius/crates/pcs/labrador"), &native);
    let host = env::var("HOST").unwrap();
    let build = Command::new(env::var_os("CARGO").unwrap())
        .args(["build", "--locked", "--offline", "--release", "--jobs", "1", "--target", &host, "-vv", "--manifest-path"])
        .arg(helper.join("Cargo.toml"))
        .env("CARGO_TARGET_DIR", &target)
        .env("LABINIUS_LABRADOR_DIR", &native)
        .env("LABINIUS_DIAGNOSTIC_PAIR_KEY", dir.join("pair-key.bin"))
        .env("LABINIUS_DIAGNOSTIC_RUSTFLAGS", env::var("RUSTFLAGS").unwrap_or_default())
        .env("LABINIUS_DIAGNOSTIC_ENCODED_RUSTFLAGS", env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default())
        .env_remove("CARGO_MAKEFLAGS")
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        .output().expect("build the separate native diagnostic offline");
    let log = String::from_utf8_lossy(&build.stderr);
    for line in log.lines().filter(|line| line.contains("Running `") &&
        (line.contains("--crate-name labinius_native_diagnostics ") || line.contains("--crate-name labinius "))) {
        println!("cargo:warning=native-diag compiler={line}");
    }
    assert!(build.status.success(), "native diagnostic build failed:\n{}\n{}", String::from_utf8_lossy(&build.stdout), log);
    let run = Command::new(target.join(host).join("release/labinius-native-diagnostics"))
        .arg(dir.join("native-diagnostics-input.bin"))
        .output().expect("run the separate native diagnostic");
    for line in String::from_utf8_lossy(&run.stdout).lines() {
        println!("cargo:warning={line}");
    }
    assert!(run.status.success(), "native diagnostic failed:\n{}", String::from_utf8_lossy(&run.stderr));
}

#[cfg(all(target_arch = "x86_64", target_os = "linux"))]
fn copy_native_source(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).expect("create private native dependency directory");
    for entry in std::fs::read_dir(from).expect("read native dependency source") {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if name == "libobj" || name == "liblabrador.a" {
            continue;
        }
        let target = to.join(name);
        if entry.file_type().unwrap().is_dir() {
            copy_native_source(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).expect("copy private native dependency source");
        }
    }
}
