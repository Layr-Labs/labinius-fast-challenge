//! Cold erasure recovery for one flush group using the zero ternary key projection.
use super::ternary_key::CLASSES;
use super::*;

const _: () = {
    assert!(N % (2 * CLASSES) == 0);
    assert!(P1 % 3 == 1);
    assert!((N / CLASSES) as i32 * FLUSH as i32 * ((P1 as i32 - 1) / 2) + 2 < i32::MAX);
};

#[derive(Clone, Copy)]
pub(super) struct Flag {
    chunk: usize,
    digit: u8,
    slot: u16,
    lane: u8,
    canonical: i16,
}

fn sign(s: usize) -> i32 {
    if (s / CLASSES) & 1 == 0 {
        1
    } else {
        -1
    }
}

pub(super) fn mean_projection(mean: &[i32], chunks: usize) -> Vec<i32> {
    let mut sums = vec![0i64; chunks.div_ceil(FLUSH) * DIGITS * CLASSES];
    for (i, row) in mean.chunks_exact(N).enumerate() {
        let at = ((i / DIGITS) / FLUSH * DIGITS + i % DIGITS) * CLASSES;
        for (s, &v) in row.iter().enumerate() {
            sums[at + s % CLASSES] += i64::from(sign(s)) * i64::from(v);
        }
    }
    sums.into_iter().map(|v| v.rem_euclid(3) as i32).collect()
}

#[cold]
#[inline(never)]
pub(super) unsafe fn capture(
    r: usize,
    mr: &[i16],
    y: &[int16x8_t; N],
    ctx: &Repair,
    flags: &mut Vec<Flag>,
) {
    let d = r - 1;
    let thr = vdupq_n_s16(ctx.a.threshold[ctx.c * DIGITS + d]);
    super::super::inverse_lazy_replay_digit(y, |s, x| {
        let v = canonical(vsubq_s16(x, vld1q_dup_s16(mr.as_ptr().add(s))));
        let f = vcgeq_s16(vabsq_s16(v), thr);
        if vmaxvq_u16(f) == 0 {
            return;
        }
        let bits: [u16; 8] = core::mem::transmute(f);
        let raw: [i16; 8] = core::mem::transmute(v);
        for l in 0..8 {
            if bits[l] != 0 {
                flags.push(Flag {
                    chunk: ctx.c,
                    digit: d as u8,
                    slot: s as u16,
                    lane: l as u8,
                    canonical: raw[l],
                });
            }
        }
    });
}

fn correction(flag: Flag) -> i32 {
    if flag.canonical < 0 {
        P1 as i32
    } else {
        -(P1 as i32)
    }
}
fn bucket(f: &Flag) -> usize {
    usize::from(f.digit) * CLASSES + usize::from(f.slot) % CLASSES
}
fn allowed(f: Flag, adj: i32, a: &SmsMatrix) -> bool {
    let b = P1 as i32 - i32::from(a.threshold[f.chunk * DIGITS + usize::from(f.digit)]);
    (i32::from(f.canonical) + adj).abs() <= b
}

#[cold]
#[inline(never)]
pub(super) unsafe fn resolve(
    flags: &mut Vec<Flag>,
    a: &SmsMatrix,
    c: usize,
    words: &[(*const u8, usize); LANES],
    dev16: &[int16x8_t],
    dev: &mut [int32x4_t],
) {
    flags.sort_unstable_by_key(|f| (bucket(f), f.lane, f.chunk, f.slot));
    let mean = a.ternary_mean(c);
    let out = dev.as_mut_ptr().cast::<i32>();
    for bin in flags.chunk_by(|x, y| bucket(x) == bucket(y)) {
        let k = bucket(&bin[0]);
        let (d, class) = (k / CLASSES, k % CLASSES);
        let row = &dev16[d * N..][..N];
        let mut lo = vdupq_n_s32(mean[k]);
        let mut hi = lo;
        for p in (class..N).step_by(2 * CLASSES) {
            let x = *row.get_unchecked(p);
            let y = *row.get_unchecked(p + CLASSES);
            lo = vsubw_s16(vaddw_s16(lo, vget_low_s16(x)), vget_low_s16(y));
            hi = vsubw_high_s16(vaddw_high_s16(hi, x), y);
        }
        let sums: [i32; 8] = core::mem::transmute([lo, hi]);
        for lane_cases in bin.chunk_by(|x, y| x.lane == y.lane) {
            let lane = usize::from(lane_cases[0].lane);
            let mut want = -sums[lane];
            let add = |f: Flag, x: i32| {
                if x != 0 {
                    *out.add((d * N + usize::from(f.slot)) * LANES + lane) += x;
                }
            };
            let exact = |f: Flag| {
                i32::try_from(
                    repair(words[lane], a, f.chunk, d, usize::from(f.slot))
                        - i64::from(f.canonical),
                )
                .unwrap()
            };
            if let [x, y] = *lane_cases {
                let mut solutions = 0;
                let mut selected = (0, 0);
                for p in [0, correction(x)] {
                    for q in [0, correction(y)] {
                        if (p * sign(x.slot as usize) + q * sign(y.slot as usize) - want)
                            .rem_euclid(3)
                            == 0
                            && allowed(x, p, a)
                            && allowed(y, q, a)
                        {
                            solutions += 1;
                            selected = (p, q);
                        }
                    }
                }
                if solutions == 1 {
                    add(x, selected.0);
                    add(y, selected.1);
                    continue;
                }
            }
            let (&last, earlier) = lane_cases.split_last().unwrap();
            for &f in earlier {
                let x = exact(f);
                add(f, x);
                want -= x * sign(f.slot as usize);
            }
            let x = correction(last);
            let result = if want.rem_euclid(3) == 0 {
                0
            } else if (x * sign(last.slot as usize) - want).rem_euclid(3) == 0
                && allowed(last, x, a)
            {
                x
            } else {
                exact(last)
            };
            add(last, result);
        }
    }
    flags.clear();
}
