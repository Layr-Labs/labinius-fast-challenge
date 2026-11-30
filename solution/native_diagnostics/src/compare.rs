use std::hint::black_box;
use std::time::Instant;

// Stop each timer before the complete-output check and logging.
pub fn run<T: PartialEq>(case: &str, variants: &mut [(&str, &mut dyn FnMut() -> T); 4]) {
    let [v0, v1, v2, v3] = variants;
    let mut grouped: [(&str, usize, &mut dyn FnMut() -> T); 4] = [
        (v0.0, 0, v0.1),
        (v1.0, 0, v1.1),
        (v2.0, 0, v2.1),
        (v3.0, 0, v3.1),
    ];
    run_grouped(case, &mut grouped);
}

// Balanced 8-sample Latin square where variants sharing the same `group` id are asserted
// bit-exact equal on every pass, and all variants are asserted deterministic across rounds.
pub fn run_grouped<T: PartialEq>(case: &str, variants: &mut [(&str, usize, &mut dyn FnMut() -> T); 4]) {
    const ORDERS: [[usize; 4]; 8] = [
        [0, 1, 3, 2], [1, 2, 0, 3], [2, 3, 1, 0], [3, 0, 2, 1],
        [3, 0, 2, 1], [2, 3, 1, 0], [1, 2, 0, 3], [0, 1, 3, 2],
    ];
    let mut expected: [Option<T>; 4] = [None, None, None, None];
    let mut samples = [[0u128; 8]; 4];
    println!("native-diag case={case} variants=4 validation_passes=1 warmups=2 samples=8");
    for (name, group, run) in variants.iter_mut() {
        let g = *group;
        let clock = Instant::now();
        let output = black_box(run());
        let ns = clock.elapsed().as_nanos();
        let phase = if let Some(reference) = &expected[g] {
            assert!(reference == &output, "native-diag mismatch case={case} variant={name} group={g}");
            "validation"
        } else {
            expected[g] = Some(output);
            "calibration"
        };
        println!("native-diag case={case} variant={name} group={g} phase={phase} elapsed_ns={ns} equality=ok");
    }
    for round in 0..10 {
        for position in 0..4 {
            let index = match round {
                0 => position,
                1 => 3 - position,
                _ => ORDERS[round - 2][position],
            };
            let (name, group, run) = &mut variants[index];
            let g = *group;
            let clock = Instant::now();
            let output = black_box(run());
            let ns = clock.elapsed().as_nanos();
            assert!(expected[g].as_ref() == Some(&output), "native-diag mismatch case={case} variant={name} group={g}");
            let phase = if round < 2 { "warmup" } else { "sample" };
            let trial = if round < 2 { round + 1 } else { round - 1 };
            println!("native-diag case={case} variant={name} phase={phase} round={trial} position={} elapsed_ns={ns} equality=ok", position + 1);
            if round >= 2 {
                samples[index][round - 2] = ns;
            }
        }
    }
    for ((name, _, _), times) in variants.iter().zip(&mut samples) {
        times.sort_unstable();
        let min = times[0];
        let median = (times[3] + times[4]) as f64 / 2.0;
        println!("native-diag case={case} variant={name} samples=8 min_ns={min} median_ns={median:.1} median_ms={:.3}", median / 1e6);
    }
}
