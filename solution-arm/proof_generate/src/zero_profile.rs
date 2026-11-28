//! Per-worker CPU times and counts for the diagnostic copies only.
use std::cell::RefCell;

#[derive(Copy, Clone)]
pub(super) enum Phase {
    Forward, Sink, Saturation, Inverse, InverseReplay, Scan, Flush,
    BaseInverse, Parity, Literal, ColdClass, WholeClass,
}
use Phase::*;
const PHASES: [(Phase, &str); 12] = [
    (Forward, "forward"), (Sink, "sink"), (Saturation, "saturation"),
    (Inverse, "inverse"), (InverseReplay, "inverse_replay"),
    (Scan, "scan"), (Flush, "flush"), (BaseInverse, "base_inverse"),
    (Parity, "parity"), (Literal, "literal"), (ColdClass, "cold_class"),
    (WholeClass, "whole_class"),
];

#[derive(Default)]
struct Profile {
    nanos: [u64; PHASES.len()],
    counts: [usize; PHASES.len()],
    transforms: usize,
}

thread_local! {
    static STATS: RefCell<Profile> = RefCell::new(Profile::default());
}

#[cfg(target_os = "macos")]
fn cpu_ns() -> u64 {
    extern "C" { fn clock_gettime_nsec_np(clock: i32) -> u64; }
    // CLOCK_THREAD_CPUTIME_ID, as used by the R12 worker probe.
    unsafe { clock_gettime_nsec_np(16) }
}

#[cfg(target_os = "linux")]
fn cpu_ns() -> u64 {
    #[repr(C)]
    struct Timespec { sec: i64, nsec: i64 }
    extern "C" { fn clock_gettime(clock: i32, time: *mut Timespec) -> i32; }
    let mut now = Timespec { sec: 0, nsec: 0 };
    assert_eq!(unsafe { clock_gettime(3, &mut now) }, 0);
    now.sec as u64 * 1_000_000_000 + now.nsec as u64
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
compile_error!("thread CPU timing requires the Darwin or Linux clock API");

pub(super) struct Worker {
    route: usize,
    first: usize,
    columns: usize,
    start: u64,
}

impl Worker {
    pub(super) fn start(route: usize, first: usize, columns: usize) -> Self {
        STATS.with(|s| *s.borrow_mut() = Profile::default());
        Self { route, first, columns, start: cpu_ns() }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let total = cpu_ns() - self.start;
        STATS.with(|s| {
            use std::fmt::Write;
            let p = s.borrow();
            let mut line = format!("zero72_worker route={} first={} columns={} cpu_ns={} transforms={}",
                                   self.route, self.first, self.columns, total, p.transforms);
            for (phase, name) in PHASES {
                write!(line, " {name}_calls={} {name}_ns={}",
                       p.counts[phase as usize], p.nanos[phase as usize]).unwrap();
            }
            eprintln!("{line}");
        });
    }
}

pub(super) struct Mark {
    phase: Phase,
    start: u64,
}

impl Mark {
    #[inline]
    pub(super) fn new(phase: Phase) -> Self {
        Self { phase, start: cpu_ns() }
    }
}

impl Drop for Mark {
    fn drop(&mut self) {
        let elapsed = cpu_ns() - self.start;
        STATS.with(|s| {
            let mut s = s.borrow_mut();
            s.counts[self.phase as usize] += 1;
            s.nanos[self.phase as usize] += elapsed;
        });
    }
}

pub(super) fn count(phase: Phase) {
    STATS.with(|s| s.borrow_mut().counts[phase as usize] += 1);
}

pub(super) fn transforms(n: usize) {
    STATS.with(|s| s.borrow_mut().transforms += n);
}
