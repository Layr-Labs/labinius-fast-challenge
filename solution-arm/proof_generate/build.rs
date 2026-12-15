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
    for f in ["build.rs", "src/ntt.rs", "src/ntt_neon.rs", "src/ntt_neon_forward_diagonal.rs", "src/ntt_neon_inv_asm.rs", "src/ntt_hybrid.rs", "src/ntt_sms.rs", "src/sms_lattice4.rs", "src/sms_lattice4_encode.rs", "src/sms_key_shape.rs", "src/sms_zero.rs", "src/sms_gap.rs", "src/sms_scan487.S", "src/ntt_neon_weighted_tables.rs", "src/rq.rs"] {
        println!("cargo:rerun-if-changed={f}");
    }
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_ARCH");
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_FEATURE");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        std::fs::write(
            dir.join("text-pad.ld"),
            "SECTIONS\n{\n  .text.pad :\n  {\n    BYTE(0);\n    . = ALIGN(0x200000);\n  }\n}\nINSERT AFTER .fini;\n",
        )
        .expect("write the code segment's padding script");
        println!("cargo:rustc-link-arg-bins=-Wl,-T,{}", dir.join("text-pad.ld").display());
    }
    static_link(&dir);
    whole_write_link(&dir);
    // The hybrid matrix is no longer the default's: its image stays empty and `--modulus` with
    // the hybrid modulus builds it at run time.
    std::fs::write(dir.join("hybrid-matrix.bin"), Vec::<u8>::new()).expect("write the matrix image");
    let [data, means, mu, meta, digits, mean_int, mean_side, phases] = sms_images();
    for (name, bytes) in [
        ("sms-data.bin", data),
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

/// Link the prover as a fixed-address, statically linked executable on linux-gnu (the x86 track's
/// link step, after terrapinelf and pepedesigner): no `ld.so` to map and bind `libc.so.6`,
/// `libm.so.6` and `libgcc_s.so.1` before `main`, and no relative relocations to apply. The
/// harness's `RUSTFLAGS` replace any `rustflags` this tree could set, so
/// `-C target-feature=+crt-static` is out of reach; the linker arguments of a build script are not.
/// rustc names its libraries after `-Wl,-Bdynamic` (`-lgcc_s -lutil -lrt -lpthread -lm -ldl -lc`);
/// `ld` takes, per search directory in order, `libX.so` or else `libX.a`, so a directory that holds
/// only linker scripts naming the static archives, searched first, links them all statically, and
/// `-static` selects the matching startup files and drops the interpreter. `libc.a` there is a
/// group of glibc's archive with libgcc's two (they refer to each other); `libgcc_s.a` stands for
/// libgcc's static unwinder and support library. `-no-pie` overrides rustc's `-pie`. If any
/// archive is missing, nothing is emitted and the link stays the dynamic PIE it was.
fn static_link(out: &std::path::Path) {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("linux") || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        return;
    }
    println!("cargo:rerun-if-env-changed=RUSTC_LINKER");
    println!("cargo:rerun-if-env-changed=CC");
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
    println!("cargo:rustc-link-arg-bins=-no-pie");
    println!("cargo:rustc-link-arg-bins=-L{}", dir.display());
    println!("cargo:rustc-link-arg-bins=-static");
    println!("cargo:warning=static link against {}", path("libc.a").display());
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

/// Have the linked binary written to its path in one `write`, so its page cache comes in 2 MiB
/// folios throughout (ported from x86 ee89c1db by kaankolcu).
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
