use super::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

pub(super) const CHILD: &str = "LABINIUS_MATCHED_PROOF_CHILD";
const ROUTES: usize = 4;
const BASE: usize = 0;
const MODULUS_ALIGNED_COMMITMENT: usize = 3_317_760;
const PROOF_BYTES: usize = 13_958_612;
const ORDERS: [[usize; ROUTES]; 8] = [[0, 1, 3, 2], [1, 2, 0, 3], [2, 3, 1, 0], [3, 0, 2, 1], [1, 0, 3, 2], [0, 2, 1, 3], [2, 3, 0, 1], [3, 1, 2, 0]];

struct TrialFiles(PathBuf);

impl Drop for TrialFiles {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn child(exe: &Path, args: &[String], path: &Path, route: usize) -> (u128, String) {
    let mut command = Command::new(exe);
    command.args(["--prove", path.to_str().expect("UTF-8 proof path"), "--table", &args[4]]);
    command.args(&args[5..]).env(CHILD, route.to_string());
    let start = Instant::now();
    let process = command.output().expect("fresh prover process");
    let ns = start.elapsed().as_nanos();
    let stderr = String::from_utf8(process.stderr).expect("prover stderr");
    assert!(process.status.success(), "route {route} failed: {stderr}");
    assert!(process.stdout.is_empty(), "unexpected child stdout");
    let phase = stderr.lines().filter_map(|line| line.strip_prefix("labinius-arm ")).collect::<Vec<_>>();
    let status = stderr.lines().filter_map(|line| line.strip_prefix("fullmatch-child ")).collect::<Vec<_>>();
    assert_eq!((phase.len(), status.len()), (1, 1), "{stderr}");
    assert_eq!(stderr.lines().count(), 2, "{stderr}");
    let mapped = cfg!(all(target_os = "linux", target_arch = "aarch64"));
    let sve = cfg!(target_feature = "sve");
    let cap = [30, 30, 32, 31][route];
    let path = format!("child={route} key_map={mapped} output_map={mapped} layout=2 sve={sve} fold_route={route} cap={cap}");
    let window = status[0].strip_prefix(&path).expect("ordinary cap route");
    assert!(matches!(window, " window=true" | " window=false"));
    (ns, format!("{} {}", phase[0], status[0]))
}

pub(super) fn compare(args: &[String]) {
    assert!((args.len() == 5 || args.len() == 7) && args[1] == "--prove" && args[3] == "--table");
    let seed = seed();
    if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        assert_eq!(threads(), 8);
        assert!(cfg!(target_feature = "sve"));
        assert!(std::arch::is_aarch64_feature_detected!("sha3"));
    }
    let q = if args.len() == 7 {
        assert_eq!(args[5], "--modulus");
        parse_modulus(&args[6]).expect("integer modulus")
    } else { MODULUS };
    assert_eq!(q, ntt::neon::sms::MODULUS);
    let target = Path::new(&args[2]);
    let folder = target.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."))
        .join(format!(".labinius-match-{}", std::process::id()));
    fs::create_dir(&folder).expect("fresh working directory in the output file system");
    let files = TrialFiles(folder);
    let exe = std::env::current_exe().expect("the original prover executable");
    let first_order = usize::from(seed[0]) % ORDERS.len();
    let rotation = usize::from(seed[1]) % ORDERS.len();
    // Keep the first pair on disk. The oracle must not read the witness before them.
    let first = ORDERS[first_order].map(|route| {
        let path = files.0.join(format!("first-{route}.bin"));
        let (ns, status) = child(&exe, args, &path, route);
        (route, path, ns, status)
    });
    let start = Instant::now();
    let values = read_table(&args[4]);
    let mut commitment = vec![0; MODULUS_ALIGNED_COMMITMENT];
    commit_integer(&values, q, &mut commitment);
    let reference_ns = start.elapsed().as_nanos();
    drop(values);
    let seed_hex = seed.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    eprintln!("fullmatch reference_ns={reference_ns} first_order={first_order} rotation={rotation} workers={} sve={} seed={seed_hex}",
        threads(), cfg!(target_feature = "sve"));
    let mut reference = None;
    let mut reference_hash = None;
    let mut check = |path: &Path| {
        let proof = fs::read(path).expect("complete child proof");
        fs::remove_file(path).expect("release child proof");
        assert_eq!(proof.len(), PROOF_BYTES);
        assert_eq!(u64::from_le_bytes(proof[20..28].try_into().unwrap()) as usize,
                   commitment.len());
        assert_eq!(&proof[4..20], &q.to_le_bytes());
        assert_eq!(&proof[28..28 + commitment.len()], commitment);
        assert_eq!(u64::from_le_bytes(proof[3_341_772..3_341_780].try_into().unwrap()), 10_616_832);
        if let Some(ref wire) = reference {
            assert!(&proof == wire);
        } else {
            reference_hash = Some(blake3::hash(&proof));
            reference = Some(proof);
        }
        reference_hash.expect("reference proof hash")
    };
    for (route, path, ns, status) in first {
        let proof_blake3 = check(&path);
        eprintln!("fullmatch first=use route={route} ns={ns} {status} equal=true proof_blake3={proof_blake3}");
    }
    let measured = if cfg!(target_os = "linux") { 8 } else { 0 };
    for round in 1usize..=measured {
        for route in ORDERS[(rotation + round - 1) % ORDERS.len()] {
            let path = files.0.join(format!("run-{round}-{route}.bin"));
            let (ns, status) = child(&exe, args, &path, route);
            let proof_blake3 = check(&path);
            eprintln!("fullmatch round={round} route={route} ns={ns} {status} equal=true proof_blake3={proof_blake3}");
        }
    }
    // The final file comes from a genuine ordinary control proof in a new child.
    let (ns, status) = child(&exe, args, target, BASE);
    let proof = fs::read(target).expect("closing proof");
    assert_eq!(proof, reference.expect("each trial produced a complete proof"));
    let proof_blake3 = blake3::hash(&proof);
    assert_eq!(Some(proof_blake3), reference_hash);
    eprintln!("fullmatch closing=ordinary bytes={} ns={ns} {status} equal=true proof_blake3={proof_blake3}", proof.len());
}

// Fresh-process driver derived from the public sealed-four comparison at
// https://github.com/Layr-Labs/labinius-fast-challenge/tree/07a6c19fd545c97a1ba1d00216f60b749d79fc77
// record ordinary ARM tree a132704889a4a26ae383f587a9aeab87d65c3da4.
// rotated30 ordinary ARM tree b3ecb5d8317e28f83c81018ffbbf7323500f1fe0.
// rotated32 ordinary ARM tree 501dca34b470a9344933b7d5dde9a31ef31ccc71.
// halo31 ordinary ARM tree f3101cba1503a9bc2631eecbf8e768618fcdf4b0.
