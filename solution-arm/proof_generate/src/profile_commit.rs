//! Sampled commitment diagnostics. Clock and calibration follow the R11 quarter profile.
use std::time::Instant;

pub(super) const INDEX: usize = 0;
pub(super) const LOOKUP: usize = 1;
pub(super) const GUARDED: usize = 2;
pub(super) const REPLAY: usize = 3;
pub(super) const SINK: usize = 4;
pub(super) const INVERSE: usize = 5;
pub(super) const CLASS_REPAIR: usize = 6;
pub(super) const FLUSH: usize = 7;
pub(super) const BASE: usize = 8;
pub(super) const FINISH: usize = 9;
const LABELS: [&str; 10] = [
    "index", "lookup", "guarded", "replay", "sink", "inverse", "class_repair", "flush", "base", "finish",
];
pub(super) const PERIOD: usize = 32;
const CLOCK_CALIBRATION: u64 = 512;

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn cpu_ns() -> Option<u64> {
    #[repr(C)]
    struct TimeSpec {
        sec: std::ffi::c_long,
        nsec: std::ffi::c_long,
    }
    extern "C" {
        fn clock_gettime(clock: std::ffi::c_int, out: *mut TimeSpec) -> std::ffi::c_int;
    }
    #[cfg(target_os = "linux")]
    const THREAD_CPU: std::ffi::c_int = 3;
    #[cfg(target_os = "macos")]
    const THREAD_CPU: std::ffi::c_int = 16;
    let mut value = TimeSpec { sec: 0, nsec: 0 };
    // AArch64 Linux and macOS use two C longs for timespec.
    (unsafe { clock_gettime(THREAD_CPU, &mut value) } == 0)
        .then(|| value.sec as u64 * 1_000_000_000 + value.nsec as u64)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn cpu_ns() -> Option<u64> { None }

#[derive(Default)]
pub(super) struct Worker {
    first: usize,
    cols: usize,
    pub(super) transforms: u64,
    elapsed: [u64; LABELS.len()],
    counts: [u64; LABELS.len()],
    clock_reads: u64,
    calibration_ns: u64,
    start_ns: u64,
    end_ns: u64,
    cpu_started: Option<u64>,
    cpu_elapsed: Option<u64>,
}

impl Worker {
    pub(super) fn new(first: usize, cols: usize, dispatch: Instant) -> Self {
        let now = Instant::now();
        for _ in 0..CLOCK_CALIBRATION {
            std::hint::black_box(Instant::now());
        }
        let calibration_ns = now.elapsed().as_nanos() as u64;
        let cpu_started = cpu_ns();
        Self { first, cols, calibration_ns, start_ns: dispatch.elapsed().as_nanos() as u64,
               cpu_started, ..Self::default() }
    }

    #[inline(always)]
    pub(super) fn begin(&mut self) -> Instant {
        self.clock_reads += 1;
        Instant::now()
    }

    #[inline(always)]
    pub(super) fn split(&mut self, phase: usize, before: Option<Instant>) -> Option<Instant> {
        before.map(|t| {
            let now = self.begin();
            self.elapsed[phase] += now.duration_since(t).as_nanos() as u64;
            self.counts[phase] += 1;
            now
        })
    }

    pub(super) fn finish(&mut self, dispatch: Instant) {
        self.end_ns = dispatch.elapsed().as_nanos() as u64;
        self.cpu_elapsed = self.cpu_started.zip(cpu_ns()).and_then(|(a,b)| b.checked_sub(a));
    }

    fn elapsed_ns(&self) -> u64 { self.end_ns - self.start_ns }

    fn adjusted(&self) -> [u64; LABELS.len()] {
        std::array::from_fn(|i| {
            let count = self.counts[i];
            let x = self.elapsed[i].saturating_sub(self.calibration_ns * count / CLOCK_CALIBRATION);
            if i <= GUARDED && count != 0 { x * self.transforms / count } else { x }
        })
    }

    fn print(&self) {
        let estimates = self.adjusted();
        let residual = self.elapsed_ns() as i64 - estimates.iter().sum::<u64>() as i64;
        let cpu = self.cpu_elapsed.map_or_else(|| "unavailable".into(), |n| n.to_string());
        let overhead = self.calibration_ns * self.clock_reads / CLOCK_CALIBRATION;
        eprint!("diag_commit_profile worker first={} cols={} transforms={} start_ns={} end_ns={} wall_ns={} thread_cpu_ns={cpu} clock_reads={} cal_reads={CLOCK_CALIBRATION} cal_ns={} clock_read_estimate_ns={overhead} residual_estimate_ns={residual}",
                self.first, self.cols, self.transforms, self.start_ns, self.end_ns, self.elapsed_ns(),
                self.clock_reads, self.calibration_ns);
        for (i, phase) in LABELS.iter().enumerate() {
            eprint!(" {phase}_observations={} {phase}_raw_ns={} {phase}_adjusted_ns={}",
                    self.counts[i], self.elapsed[i], estimates[i]);
        }
        eprintln!();
    }
}

pub(super) fn report(mut workers: Vec<Worker>, expected: usize, wall_ns: u64) {
    assert_eq!(workers.len(), expected);
    workers.sort_by_key(|w| w.first);
    for w in &workers { w.print(); }
    let critical = workers.iter().max_by_key(|w| w.end_ns).unwrap();
    let earliest = workers.iter().map(|w| w.end_ns).min().unwrap();
    let latest_start = workers.iter().map(|w| w.start_ns).max().unwrap();
    eprintln!("diag_commit_profile end workers={expected} period={PERIOD} wall_ns={wall_ns} entry_skew_ns={} exit_skew_ns={} critical_first={} critical_wall_ns={} hooks=false",
              latest_start - workers.iter().map(|w| w.start_ns).min().unwrap(),
              critical.end_ns - earliest, critical.first, critical.elapsed_ns());
}
