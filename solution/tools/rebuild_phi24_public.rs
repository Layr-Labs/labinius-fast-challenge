//! Regenerate only fixed public parameters; never reads LABINIUS_SEED or a witness table.
#![allow(dead_code)]
include!("../labinius/crates/pcs/src/simd/phi24_lattice_core.rs");
#[path = "../proof_generate/src/parameters.rs"]
mod parameters;
#[path = "../proof_generate/src/rq.rs"]
mod rq;

fn rotate_y(mut a: [i64; 8], power: usize) -> [i64; 8] {
    for _ in 0..power {
        a = [-a[7], a[0], a[1], a[2], a[3] + a[7], a[4], a[5], a[6]];
    }
    a
}

fn encode_multi_rot(q: [i64; 8], base_power: usize, rots: usize, width: usize, budget: usize) -> ([i64; 40], usize) {
    let mut best_r = [0i64; 40];
    let mut best_cost = i64::MAX;
    let mut total_gen = 0usize;
    let step = 12 / rots.max(1);
    for t in 0..rots {
        let p = (base_power + t * step) % 24;
        let mut target = rotate_y(q, p);
        for v in &mut target {
            *v = (*v + M / 2).rem_euclid(M) - M / 2;
        }
        let (res, gen) = encode_parent_beam(target, &BASES[0], width, budget);
        total_gen += gen;
        let c = cost(&res, &BASES[0]);
        let mut unrot = [0i64; 40];
        let inv_p = (24 - p) % 24;
        for d in 0..5 {
            let a = std::array::from_fn(|k| res[8 * d + k]);
            let b = rotate_y(a, inv_p);
            assert_eq!(
                (0..4).map(|k| norm(a[k], a[k + 4])).sum::<i64>(),
                (0..4).map(|k| norm(b[k], b[k + 4])).sum::<i64>()
            );
            unrot[8 * d..8 * d + 8].copy_from_slice(&b);
        }
        let ok_cur = unrot.iter().all(|&v| (-32..32).contains(&v));
        let ok_best = best_cost != i64::MAX && best_r.iter().all(|&v| (-32..32).contains(&v));
        if best_cost == i64::MAX || (ok_cur && !ok_best) || (ok_cur == ok_best && c < best_cost) {
            best_cost = c;
            best_r = unrot;
        }
    }
    (best_r, total_gen)
}

fn main() {
    use std::io::Write;
    use std::sync::atomic::{AtomicI8, AtomicUsize, Ordering};
    let mut smoke = false;
    let mut output = None;
    for arg in std::env::args().skip(1) {
        if arg == "--smoke" {
            smoke = true;
        } else {
            assert!(output.replace(arg).is_none(), "one output filename");
        }
    }
    let output = output.unwrap_or_else(|| "phi24-digits5.regenerated.bin".to_owned());
    let count = if smoke { 4 } else { parameters::RING_ELEMENTS };
    let n = 648;
    let matrix = rq::ajtai_matrix(parameters::MODULUS, parameters::RING_ELEMENTS);
    let digits: Vec<_> = (0..5 * count * n).map(|_| AtomicI8::new(0)).collect();
    let next = AtomicUsize::new(0);
    let nodes = AtomicUsize::new(0);
    let caps = AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            let matrix = &matrix;
            let digits = &digits;
            let next = &next;
            let nodes = &nodes;
            let caps = &caps;
            scope.spawn(move || loop {
                let e = next.fetch_add(1, Ordering::Relaxed);
                if e >= count {
                    break;
                }
                for j in 0..81 {
                    let q: [i64; 8] = std::array::from_fn(|k| {
                        let x = (matrix[e * n + j + 81 * k] % (M as u128)) as i64;
                        if x >= M / 2 { x - M } else { x }
                    });
                    let mut h = blake3::Hasher::new();
                    h.update(b"labinius-public-phi24-d5-rotate-v1");
                    h.update(&((e * 81 + j) as u64).to_le_bytes());
                    let hash = h.finalize();
                    let base_p = (u64::from_le_bytes(hash.as_bytes()[..8].try_into().unwrap()) % 24) as usize;
                    let (mut result, generated) = encode_multi_rot(q, base_p, 4, 512, 4_000_000);
                    nodes.fetch_add(generated, Ordering::Relaxed);
                    if result.iter().any(|&v| !(-32..32).contains(&v)) {
                        let (upgraded, gen2) = encode_multi_rot(q, base_p, 12, 4096, 4_000_000);
                        result = upgraded;
                        nodes.fetch_add(gen2, Ordering::Relaxed);
                        caps.fetch_add(1, Ordering::Relaxed);
                    }
                    verify_octet(0, q, result);
                    for d in 0..5 {
                        for k in 0..8 {
                            let v = result[8 * d + k];
                            assert!((-32..32).contains(&v), "six-bit signed coefficient range");
                            digits[d * count * n + e * n + j + 81 * k].store(v as i8, Ordering::Relaxed);
                        }
                    }
                }
                eprintln!("encoded public ring {e}/{count}");
            });
        }
    });
    let raw: Vec<i8> = digits.into_iter().map(|x| x.into_inner()).collect();
    let mut packed = Vec::with_capacity((raw.len() * 6 + 7) / 8);
    let (mut word, mut bits) = (0u32, 0);
    for &v in &raw {
        word |= ((v as u8 & 63) as u32) << bits;
        bits += 6;
        if bits >= 8 {
            packed.push(word as u8);
            word >>= 8;
            bits -= 8;
        }
    }
    if bits > 0 {
        packed.push(word as u8);
    }
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&output).expect("create a new public asset output");
    file.write_all(&packed).unwrap();
    println!(
        "public_rings={count} bytes={} nodes={} upgrades={} maxdigit={} blake3={}",
        packed.len(),
        nodes.load(Ordering::Relaxed),
        caps.load(Ordering::Relaxed),
        raw.iter().map(|v| v.unsigned_abs()).max().unwrap(),
        blake3::hash(&packed).to_hex()
    );
}
