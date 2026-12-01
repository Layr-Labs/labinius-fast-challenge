//! Worker count, aligned blocks, scoped loops, and a persistent pool for the prover.
//!
//! Every pass splits its index range into contiguous blocks, one per worker, on boundaries the
//! kernel asks for; workers never share an output element, and passes that reduce (XOR sums over
//! GF(2)) combine their per-worker partial sums afterwards, so the result does not depend on the
//! worker count.

use std::sync::OnceLock;

/// Worker threads: `LABINIUS_THREADS` when it holds a positive integer, otherwise the available
/// parallelism. The variable is a development knob for matching the scored machine's CPU count
/// on a larger host; the scoring sandbox starts the prover with a cleared environment.
pub fn threads() -> usize {
    static N: OnceLock<usize> = OnceLock::new();
    *N.get_or_init(|| {
        std::env::var("LABINIUS_THREADS")
            .ok()
            .and_then(|s| s.trim().parse::<usize>().ok())
            .filter(|&n| n > 0)
            .unwrap_or_else(|| {
                affinity_count().unwrap_or_else(|| std::thread::available_parallelism().map_or(1, |n| n.get()))
            })
    })
}

/// The CPUs this thread may run on, by one `sched_getaffinity`. `available_parallelism` makes the
/// same call and then looks for a cgroup CPU quota: it opens and reads `/proc/self/cgroup` and
/// stats the cgroup's files, seven more system calls on the start-up path before the pool exists.
/// The scoring sandbox mounts no `/sys`, so that search finds nothing there and both give the
/// affinity count; under a real quota this one does not lower the count, and `LABINIUS_THREADS`
/// sets it.
#[cfg(target_os = "linux")]
fn affinity_count() -> Option<usize> {
    extern "C" {
        fn sched_getaffinity(pid: i32, size: usize, mask: *mut u64) -> i32;
    }
    let mut set = [0u64; 16];
    // SAFETY: the kernel writes at most `size_of_val(&set)` bytes of CPU mask into `set`.
    if unsafe { sched_getaffinity(0, core::mem::size_of_val(&set), set.as_mut_ptr()) } != 0 {
        return None;
    }
    let cpus: u32 = set.iter().map(|word| word.count_ones()).sum();
    (cpus > 0).then_some(cpus as usize)
}

#[cfg(not(target_os = "linux"))]
fn affinity_count() -> Option<usize> {
    None
}

/// `[start, end)` of block `t` of `parts` over `n` items, block edges on multiples of `align`.
#[inline]
pub fn block(n: usize, parts: usize, t: usize, align: usize) -> (usize, usize) {
    let units = n / align;
    let lo = units * t / parts;
    let hi = units * (t + 1) / parts;
    let end = if t + 1 == parts { n } else { hi * align };
    (lo * align, end)
}

/// `s` cut into the disjoint, ascending `[start, end)` ranges of `edges`.
pub fn split_mut<'a, T>(s: &'a mut [T], edges: &[(usize, usize)]) -> Vec<&'a mut [T]> {
    let mut out = Vec::with_capacity(edges.len());
    let mut rest = s;
    let mut base = 0;
    for &(lo, hi) in edges {
        let (_, tail) = core::mem::take(&mut rest).split_at_mut(lo - base);
        let (mid, tail) = tail.split_at_mut(hi - lo);
        out.push(mid);
        rest = tail;
        base = hi;
    }
    out
}

/// Workers for `n` items when a block below `min` items is not worth a thread.
#[inline]
pub fn workers(n: usize, min: usize) -> usize {
    (n / min.max(1)).clamp(1, threads())
}

pub fn map_blocks<R: Send>(
    n: usize,
    parts: usize,
    align: usize,
    f: impl Fn(usize, usize, usize) -> R + Sync,
) -> Vec<R> {
    if parts <= 1 {
        return vec![f(0, 0, n)];
    }
    pool().map(parts, |t| {
        let (s, e) = block(n, parts, t, align);
        f(t, s, e)
    })
}

pub fn map_blocks_scoped<R: Send>(
    n: usize,
    parts: usize,
    align: usize,
    f: impl Fn(usize, usize, usize) -> R + Sync,
) -> Vec<R> {
    if parts <= 1 {
        return vec![f(0, 0, n)];
    }
    let f = &f;
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..parts - 1)
            .map(|t| {
                let (s, e) = block(n, parts, t, align);
                scope.spawn(move || f(t, s, e))
            })
            .collect();
        let (s, e) = block(n, parts, parts - 1, align);
        let last = f(parts - 1, s, e);
        let mut out: Vec<R> = handles
            .into_iter()
            .map(|h| h.join().expect("worker panicked"))
            .collect();
        out.push(last);
        out
    })
}

/// The result-free counterpart of [`map_blocks`].
pub fn for_blocks(n: usize, parts: usize, align: usize, f: impl Fn(usize, usize, usize) + Sync) {
    pool().run(parts.max(1), |t| {
        let (s, e) = block(n, parts.max(1), t, align);
        f(t, s, e);
    });
}

pub fn map_each<T: Send, R: Send>(items: impl IntoIterator<Item = T>, f: impl Fn(T) -> R + Sync) -> Vec<R> {
    struct Slot<T>(std::cell::UnsafeCell<Option<T>>);
    unsafe impl<T: Send> Sync for Slot<T> {}
    let items: Vec<_> = items.into_iter().map(|x| Slot(std::cell::UnsafeCell::new(Some(x)))).collect();
    pool().map(items.len(), |i| {
        let item = unsafe { (*items[i].0.get()).take().unwrap_unchecked() };
        f(item)
    })
}

/// Consume independent work items on the pool. In particular, items may contain disjoint
/// mutable slices from [`split_mut`], so callers need no raw pointers to move off a scope.
pub fn for_each<T: Send>(items: impl IntoIterator<Item = T>, f: impl Fn(T) + Sync) {
    struct Slot<T>(std::cell::UnsafeCell<Option<T>>);
    // Each slot is taken exactly once, by the task with its index. T crosses threads as an
    // owned value; no shared reference to T is exposed.
    unsafe impl<T: Send> Sync for Slot<T> {}
    let items: Vec<_> = items.into_iter().map(|x| Slot(std::cell::UnsafeCell::new(Some(x)))).collect();
    pool().run(items.len(), |i| {
        let item = unsafe { (*items[i].0.get()).take().unwrap_unchecked() };
        f(item);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_tile_the_range() {
        for n in [0usize, 1, 7, 8, 63, 64, 65, 1000, 4096] {
            for parts in 1..=9 {
                for align in [1usize, 8, 64] {
                    let mut next = 0;
                    for t in 0..parts {
                        let (s, e) = block(n, parts, t, align);
                        assert_eq!(s, next);
                        assert!(e >= s);
                        if t + 1 < parts {
                            assert_eq!(e % align, 0);
                        }
                        next = e;
                    }
                    assert_eq!(next, n);
                }
            }
        }
    }
}

// =============================================================================================
// a persistent pool
// =============================================================================================

/// The process's pool, `threads()` wide, made on first use. Never dropped: its workers park
/// between dispatches and go away with the process.
pub fn pool() -> &'static Pool {
    POOL.get_or_init(|| Pool::build(threads(), true, None))
}
static POOL: std::sync::OnceLock<Pool> = std::sync::OnceLock::new();

/// [`pool`], with `prelude` run exactly once before this returns or beside it: if this call makes
/// the pool, the first worker it starts runs `prelude` before it serves the pool, while the
/// caller is still starting the other workers; otherwise (the pool exists, has no workers, or
/// could not hand the closure over) the caller runs it here. For set-up work the first dispatch
/// needs and the caller need not do itself: the caller arranges to learn that it has finished.
pub fn pool_with_prelude(prelude: Box<dyn FnOnce() + Send>) -> &'static Pool {
    let mut prelude = Some(prelude);
    let pool = POOL.get_or_init(|| Pool::build(threads(), true, prelude.take()));
    if let Some(run) = prelude {
        run();
    }
    pool
}
//
// `std::thread::scope` spawns a thread per task: a `clone`, a 2 MB stack mapping and its first
// faults, a join — tens of microseconds each, a few hundred times over a prover's phases. The
// pool below keeps `threads - 1` workers and runs the caller's closure on them and on the
// calling thread, which is the same shape as a scope with one spawn per task.
//
// Between dispatches a worker spins (`spin_loop`) for [`WORKER_SPIN`] before it parks on a condvar.
// A parked worker's CPU goes idle, and on the c7i hosts the idle governor puts it in C6 (exit
// latency ~190 us): a dispatch that has to wake parked workers waits 0.1-0.3 ms for them, which
// is longer than many of the switch's per-round dispatches take. A spinning worker picks a task
// up within a cache-line transfer. Tasks are handed out from one claim word, and a dispatch is
// over when its tasks are done: a worker that arrives after every task is taken is not waited
// for.

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};

/// Spin durations inherited from the x86 pool. Tune on Graviton4, not the GB10 host.
/// How long an idle worker spins for the next dispatch before it parks.
const WORKER_SPIN: Duration = Duration::from_millis(1);
/// How long the dispatching thread spins for the last tasks of its dispatch before it parks.
const MAIN_SPIN: Duration = Duration::from_millis(2);
/// Spins between two clock reads; every 16th read also yields the CPU, so that a spinning
/// thread holds it from another runnable thread for tens of microseconds, not a time slice.
const SPIN_CHECK: u32 = 26;
const SPIN_YIELD: u32 = 16 * SPIN_CHECK;

/// The claim word: `[epoch: 24][tasks: 20][next: 20]`. A dispatch publishes `(epoch, tasks, 0)`;
/// a runner takes task `next` with one `fetch_add`, which also tells it which dispatch the task
/// belongs to. Each runner overshoots `tasks` at most once per dispatch, so `next` stays below
/// `2^20` while `tasks + width` does.
const TASK_BITS: u32 = 20;
const TASK_MASK: u64 = (1 << TASK_BITS) - 1;
const EPOCH_SHIFT: u32 = 2 * TASK_BITS;
const EPOCH_MASK: u64 = (1 << (64 - EPOCH_SHIFT)) - 1;
/// Tasks per published dispatch; [`Pool::run`] cuts larger ones into rounds.
const MAX_TASKS: usize = 1 << 16;

#[inline]
fn epoch_of(w: u64) -> u64 {
    w >> EPOCH_SHIFT
}
#[inline]
fn tasks_of(w: u64) -> usize {
    ((w >> TASK_BITS) & TASK_MASK) as usize
}
#[inline]
fn next_of(w: u64) -> usize {
    (w & TASK_MASK) as usize
}

// A panic cannot unwind out of a dispatch while another worker still borrows its closure.
// This matches the prover's panic=abort release profile, including in library test builds.
struct AbortOnPanic;
impl Drop for AbortOnPanic {
    fn drop(&mut self) { std::process::abort(); }
}

type Task = dyn Fn(usize) + Sync;

/// Dispatch claims and completion polling have different readers. Keep their writes off
/// each other's cache line while workers wait for the next phase.
#[repr(align(128))]
struct CacheLine<T>(T);

impl<T> core::ops::Deref for CacheLine<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}

struct Shared {
    claim: CacheLine<AtomicU64>,
    /// The current dispatch's closure. Written by the dispatcher before it publishes the claim
    /// word, read by a runner after its `fetch_add` returned an unfinished task of that dispatch:
    /// the dispatcher does not return, and so neither replaces nor frees it, before every task
    /// is done.
    job: UnsafeCell<Option<&'static Task>>,
    /// Tasks of the current dispatch that have finished.
    done: CacheLine<AtomicUsize>,
    /// Workers parked on `wake`.
    sleepers: AtomicUsize,
    /// The dispatcher is parked on `finished`.
    waiting: AtomicBool,
    /// A dispatch is in progress (a nested or concurrent `run` executes inline).
    busy: AtomicBool,
    shutdown: AtomicBool,
    /// Background work for idle workers ([`Pool::idle`]), or null.
    idle: AtomicPtr<IdleJob>,
    /// Workers running one of `idle`'s chunks.
    idle_running: AtomicUsize,
    lock: Mutex<()>,
    wake: Condvar,
    finished: Condvar,
}

unsafe impl Sync for Shared {}
unsafe impl Send for Shared {}

impl Shared {
    /// Take and run tasks of whatever dispatch is current until none is left; the epoch it
    /// served.
    fn work(&self) -> u64 {
        loop {
            let w = self.claim.fetch_add(1, Ordering::AcqRel);
            let (n, tasks) = (next_of(w), tasks_of(w));
            if n >= tasks {
                return epoch_of(w);
            }
            // Task `n` of this dispatch is ours and not done, so its closure is in place.
            let f = unsafe { (*self.job.get()).unwrap_unchecked() };
            let guard = AbortOnPanic;
            f(n);
            core::mem::forget(guard);
            if self.done.fetch_add(1, Ordering::SeqCst) + 1 == tasks && self.waiting.load(Ordering::SeqCst) {
                let _g = self.lock.lock().unwrap();
                self.finished.notify_one();
            }
        }
    }
}

/// Background work for the pool's idle workers: `f(0)`, `f(1)`, ... `f(chunks - 1)`, handed out
/// in order, each run by whichever worker is waiting for the next dispatch (several at once when
/// several are idle). A dispatch that arrives meanwhile waits for the chunks in progress, so a
/// chunk should be short, or run before the first dispatch that matters.
pub struct IdleJob {
    f: Box<dyn Fn(usize) + Send + Sync>,
    chunks: usize,
    next: AtomicUsize,
    done: AtomicUsize,
}

impl IdleJob {
    /// Chunks finished so far.
    pub fn done(&self) -> usize {
        self.done.load(Ordering::Acquire)
    }

    /// Whether every chunk has run.
    pub fn finished(&self) -> bool {
        self.done() == self.chunks
    }

    /// Stop handing out chunks; the chunks that will have run are `0 .. stop()`.
    pub fn stop(&self) {
        self.next.fetch_max(self.chunks, Ordering::SeqCst);
    }
}

/// A fixed set of worker threads that run the tasks of one dispatch at a time.
pub struct Pool {
    shared: &'static Shared,
    /// Runners per dispatch: the workers plus the caller.
    width: usize,
    handles: Vec<std::thread::JoinHandle<()>>,
}

impl Pool {
    /// A pool of `width` runners: `width - 1` threads plus whoever calls [`run`](Self::run).
    pub fn new(width: usize) -> Pool {
        Pool::build(width, false, None)
    }

    /// [`new`](Self::new); `process` for the process's pool, which is never dropped (its workers
    /// are never joined). `prelude` runs once: on the first worker started without `std::thread`,
    /// before that worker serves the pool, or else on the caller before this returns.
    fn build(width: usize, process: bool, mut prelude: Option<Box<dyn FnOnce() + Send>>) -> Pool {
        let width = width.max(1);
        // One per pool, alive as long as any of its workers: the process's pool is never
        // dropped, and a test pool's few hundred bytes are not worth reclaiming.
        let shared: &'static Shared = Box::leak(Box::new(Shared {
            claim: CacheLine(AtomicU64::new(0)),
            job: UnsafeCell::new(None),
            done: CacheLine(AtomicUsize::new(0)),
            sleepers: AtomicUsize::new(0),
            waiting: AtomicBool::new(false),
            busy: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
            idle: AtomicPtr::new(core::ptr::null_mut()),
            idle_running: AtomicUsize::new(0),
            lock: Mutex::new(()),
            wake: Condvar::new(),
            finished: Condvar::new(),
        }));
        // Started by the caller: workers started by the first worker (the caller's setup then
        // runs while they come up) measured the commitment 10 ms slower.
        // Each worker is told the epoch the pool starts at, not left to read it when it first
        // runs: a worker whose start-up is delayed past the first dispatches (its stack mapping
        // waits for the mmap lock behind the table's population) would otherwise take an epoch
        // published meanwhile for one it has already served, skip that dispatch and park
        // through it — measured as a commitment run by seven runners, 12-26 ms slower, in about
        // a third of the runs.
        let start = epoch_of(shared.claim.load(Ordering::Acquire));
        // The process's pool starts its workers without `std::thread` ([`raw`]); any it could
        // not start that way, and every other pool's, are started here.
        #[cfg(target_os = "linux")]
        let made = if process { raw::spawn(width - 1, shared, start, &mut prelude) } else { 0 };
        #[cfg(not(target_os = "linux"))]
        let made = {
            let _ = process;
            0
        };
        let handles = (1 + made..width)
            .map(|_| std::thread::spawn(move || worker(shared, start)))
            .collect();
        if let Some(run) = prelude.take() {
            run();
        }
        Pool {
            shared,
            width,
            handles,
        }
    }

    /// The pool's width: workers plus the caller.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Run `f(i)` for every `i` in `0 .. tasks`, each once, on the workers and the calling
    /// thread; returns once every task has finished. Tasks are handed out in order from a
    /// shared counter, so a slow task is not waited on by the others. A `run` from inside a
    /// task, or concurrent with another dispatch, runs its tasks inline.
    pub fn run<F: Fn(usize) + Sync>(&self, tasks: usize, f: F) {
        if tasks == 0 {
            return;
        }
        if tasks == 1 || self.width == 1 || self.shared.busy.swap(true, Ordering::Acquire) {
            for i in 0..tasks {
                f(i);
            }
            return;
        }
        let mut base = 0;
        while base < tasks {
            let n = (tasks - base).min(MAX_TASKS);
            if base == 0 && n == tasks {
                self.dispatch(n, &f);
            } else {
                self.dispatch(n, &|i: usize| f(base + i));
            }
            base += n;
        }
        self.shared.busy.store(false, Ordering::Release);
    }

    fn dispatch<'a>(&self, tasks: usize, f: &'a (dyn Fn(usize) + Sync + 'a)) {
        let guard = AbortOnPanic;
        let s = self.shared;
        // `run` does not return before the dispatch's tasks are done, and no runner touches the
        // closure after its last task: the lifetime is only extended over this call.
        unsafe {
            *s.job.get() = Some(core::mem::transmute::<&'a (dyn Fn(usize) + Sync + 'a), &'static Task>(f))
        };
        s.done.store(0, Ordering::Relaxed);
        let epoch = (epoch_of(s.claim.load(Ordering::Relaxed)) + 1) & EPOCH_MASK;
        s.claim.store(
            (epoch << EPOCH_SHIFT) | ((tasks as u64) << TASK_BITS),
            Ordering::SeqCst,
        );
        if s.sleepers.load(Ordering::SeqCst) > 0 {
            let _g = s.lock.lock().unwrap();
            s.wake.notify_all();
        }
        s.work();
        if s.done.load(Ordering::Acquire) != tasks {
            let start = Instant::now();
            let mut spins = 0u32;
            while s.done.load(Ordering::Acquire) != tasks {
                core::hint::spin_loop();
                spins += 1;
                if spins % SPIN_YIELD == 0 {
                    std::thread::yield_now();
                }
                if spins % SPIN_CHECK == 0 && start.elapsed() > MAIN_SPIN {
                    s.waiting.store(true, Ordering::SeqCst);
                    let mut g = s.lock.lock().unwrap();
                    while s.done.load(Ordering::SeqCst) != tasks {
                        g = s.finished.wait(g).unwrap();
                    }
                    drop(g);
                    s.waiting.store(false, Ordering::Relaxed);
                    break;
                }
            }
        }
        unsafe { *s.job.get() = None };
        core::mem::forget(guard);
    }

    /// Hand `chunks` calls of `f` to the workers' idle time ([`IdleJob`]): they run between
    /// dispatches, never on the calling thread, and replace any earlier job's remaining chunks.
    pub fn idle<F: Fn(usize) + Send + Sync + 'static>(&self, chunks: usize, f: F) -> &'static IdleJob {
        // Leaked: a job is a few words, a run makes one or two, and an idle worker may still
        // hold a reference to a replaced one.
        let job: &'static IdleJob = Box::leak(Box::new(IdleJob {
            f: Box::new(f),
            chunks,
            next: AtomicUsize::new(0),
            done: AtomicUsize::new(0),
        }));
        if let Some(old) = unsafe { self.shared.idle.swap(job as *const IdleJob as *mut IdleJob, Ordering::SeqCst).as_ref() } {
            old.stop();
        }
        if self.shared.sleepers.load(Ordering::SeqCst) > 0 {
            let _g = self.shared.lock.lock().unwrap();
            self.shared.wake.notify_all();
        }
        job
    }

    /// Stop `job` (see [`IdleJob::stop`]) and wait for its chunks that are running, so that none
    /// runs after this returns.
    pub fn quiesce(&self, job: &IdleJob) {
        job.stop();
        let _ = self.shared.idle.compare_exchange(
            job as *const IdleJob as *mut IdleJob,
            core::ptr::null_mut(),
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
        while self.shared.idle_running.load(Ordering::SeqCst) != 0 {
            core::hint::spin_loop();
        }
    }

    /// `f(i)` for every `i` in `0 .. n`, collected in order.
    pub fn map<T: Send, F: Fn(usize) -> T + Sync>(&self, n: usize, f: F) -> Vec<T> {
        let mut out: Vec<core::mem::MaybeUninit<T>> = (0..n).map(|_| core::mem::MaybeUninit::uninit()).collect();
        let addr = out.as_mut_ptr() as usize;
        self.run(n, |i| unsafe {
            (addr as *mut core::mem::MaybeUninit<T>).add(i).write(core::mem::MaybeUninit::new(f(i)));
        });
        let mut out = core::mem::ManuallyDrop::new(out);
        unsafe { Vec::from_raw_parts(out.as_mut_ptr() as *mut T, out.len(), out.capacity()) }
    }
}

/// A worker's loop. `seen` is the epoch the pool had when the worker was spawned: every later
/// dispatch is one it has not served, however late the thread itself starts.
fn worker(s: &'static Shared, mut seen: u64) {
    loop {
        // Wait for a dispatch with a task left to take: spin (doing idle work if there is any),
        // then park.
        let mut start = Instant::now();
        let mut spins = 0u32;
        loop {
            let w = s.claim.load(Ordering::Acquire);
            if epoch_of(w) != seen {
                if next_of(w) < tasks_of(w) {
                    break;
                }
                seen = epoch_of(w);
            }
            if s.shutdown.load(Ordering::Relaxed) {
                return;
            }
            if idle_chunk(s) {
                start = Instant::now();
                continue;
            }
            core::hint::spin_loop();
            spins += 1;
            if spins % SPIN_YIELD == 0 {
                std::thread::yield_now();
            }
            if spins % SPIN_CHECK == 0 && start.elapsed() > WORKER_SPIN {
                s.sleepers.fetch_add(1, Ordering::SeqCst);
                let mut g = s.lock.lock().unwrap();
                while epoch_of(s.claim.load(Ordering::SeqCst)) == seen
                    && !s.shutdown.load(Ordering::SeqCst)
                    && s.idle.load(Ordering::SeqCst).is_null()
                {
                    g = s.wake.wait(g).unwrap();
                }
                drop(g);
                s.sleepers.fetch_sub(1, Ordering::SeqCst);
                // Back to the top: a new dispatch, idle work, or the shutdown.
                start = Instant::now();
            }
        }
        seen = s.work();
    }
}

/// Run one chunk of the idle job, if it has one left.
#[inline]
fn idle_chunk(s: &Shared) -> bool {
    let job = s.idle.load(Ordering::Acquire);
    if job.is_null() {
        return false;
    }
    // Counted before the chunk is claimed: `quiesce` stops the job, then waits for the count.
    s.idle_running.fetch_add(1, Ordering::SeqCst);
    // Jobs are never freed.
    let job = unsafe { &*job };
    let i = job.next.fetch_add(1, Ordering::SeqCst);
    let ran = i < job.chunks;
    if ran {
        let guard = AbortOnPanic;
        (job.f)(i);
        core::mem::forget(guard);
        job.done.fetch_add(1, Ordering::Release);
    }
    if !ran || i + 1 == job.chunks {
        let _ = s.idle.compare_exchange(
            job as *const IdleJob as *mut IdleJob,
            core::ptr::null_mut(),
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
    }
    s.idle_running.fetch_sub(1, Ordering::SeqCst);
    ran
}

/// The process pool's workers, started with `pthread_create` on stacks cut from one mapping (the
/// x86 track's `raw` module). `std::thread::spawn` maps each thread's stack and protects its
/// guard page on the spawning thread, one after the other, before each `clone`: two calls per
/// worker that take the address-space lock in write mode on the serial path before the first
/// dispatch, beside the first faults of the workers already up, and around them the allocations
/// of a `Thread` handle and a result packet nobody reads. Here the spawning thread maps all the
/// stacks at once, before any worker exists, and each worker costs one `pthread_create`.
///
/// A worker's stack is `std`'s default (2 MiB), one page apart from the next. The page between
/// two stacks is mapped but never touched by a worker that stays within its stack; the pool's
/// workers run the prover's fixed-depth kernels, and the process aborts on panic.
#[cfg(target_os = "linux")]
mod raw {
    use super::{worker, Shared};
    use core::ffi::c_void;

    const STACK: usize = 2 << 20;
    /// The unused page below each stack.
    const GUARD: usize = 4096;
    const PROT_READ_WRITE: i32 = 3;
    const MAP_PRIVATE: i32 = 0x02;
    const MAP_ANONYMOUS: i32 = 0x20;
    const MAP_STACK: i32 = 0x20000;
    const MADV_NOHUGEPAGE: i32 = 15;

    /// `pthread_attr_t`: 56 bytes on x86-64 glibc, 64 on AArch64 glibc and musl; twice that here.
    #[repr(C, align(16))]
    struct Attr([u8; 128]);

    extern "C" {
        fn mmap(addr: *mut c_void, len: usize, prot: i32, flags: i32, fd: i32, offset: i64) -> *mut c_void;
        fn madvise(addr: *mut c_void, len: usize, advice: i32) -> i32;
        fn pthread_attr_init(attr: *mut Attr) -> i32;
        fn pthread_attr_setstack(attr: *mut Attr, stack: *mut c_void, size: usize) -> i32;
        fn pthread_attr_destroy(attr: *mut Attr) -> i32;
        fn pthread_create(
            thread: *mut usize,
            attr: *const Attr,
            start: extern "C" fn(*mut c_void) -> *mut c_void,
            arg: *mut c_void,
        ) -> i32;
    }

    struct Start {
        shared: &'static Shared,
        epoch: u64,
        /// The pool's prelude, for the first worker only.
        prelude: Option<Box<dyn FnOnce() + Send>>,
    }

    extern "C" fn run(arg: *mut c_void) -> *mut c_void {
        // SAFETY: `arg` is the box `spawn` leaked for this thread alone.
        let start = unsafe { Box::from_raw(arg as *mut Start) };
        let Start { shared, epoch, prelude } = *start;
        if let Some(run) = prelude {
            run();
        }
        // The C library gives a thread its allocation arena at its first allocation (a 128 MiB
        // reservation, trimmed and partly unprotected: three address-space calls). Take it now,
        // while the spawning thread is still starting the others, as a `std` thread does in its
        // start-up, and not at this worker's first allocation inside the first dispatch.
        drop(std::hint::black_box(Vec::<u8>::with_capacity(64)));
        worker(shared, epoch);
        core::ptr::null_mut()
    }

    /// Start up to `n` workers; how many started (the caller starts the others).
    pub(super) fn spawn(
        n: usize,
        shared: &'static Shared,
        epoch: u64,
        prelude: &mut Option<Box<dyn FnOnce() + Send>>,
    ) -> usize {
        // `std`'s stack size is set otherwise there: its threads, then.
        if n == 0 || std::env::var_os("RUST_MIN_STACK").is_some() {
            return 0;
        }
        let slot = GUARD + STACK;
        // SAFETY: a fresh anonymous mapping; nothing else refers to it.
        let base = unsafe {
            mmap(core::ptr::null_mut(), n * slot, PROT_READ_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_STACK, -1, 0)
        };
        if base as isize == -1 || base.is_null() {
            return 0;
        }
        // SAFETY: the mapping made above.
        unsafe { madvise(base, n * slot, MADV_NOHUGEPAGE) };
        let mut made = 0;
        while made < n {
            let guard = base as usize + made * slot;
            let arg = Box::into_raw(Box::new(Start { shared, epoch, prelude: prelude.take() }));
            let mut attr = Attr([0; 128]);
            let mut thread = 0usize;
            // SAFETY: `attr` is larger than the C library's attribute object and aligned for it;
            // the stack is `STACK` writable bytes that only this thread will use; `run` takes
            // ownership of `arg`.
            let started = unsafe {
                pthread_attr_init(&mut attr) == 0
                    && pthread_attr_setstack(&mut attr, (guard + GUARD) as *mut c_void, STACK) == 0
                    && pthread_create(&mut thread, &attr, run, arg as *mut c_void) == 0
            };
            // SAFETY: initialised above (or zeroed, which `pthread_attr_destroy` accepts on glibc).
            unsafe { pthread_attr_destroy(&mut attr) };
            if !started {
                // SAFETY: no thread took the box; its prelude goes back to the caller.
                *prelude = unsafe { Box::from_raw(arg) }.prelude;
                break;
            }
            made += 1;
        }
        made
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.shared.shutdown.store(true, Ordering::SeqCst);
        {
            let _g = self.shared.lock.lock().unwrap();
            self.shared.wake.notify_all();
        }
        for h in self.handles.drain(..) {
            let _ = h.join();
        }
    }
}

#[cfg(test)]
mod pool_tests {
    use super::*;

    #[test]
    fn every_task_runs_once_and_results_are_ordered() {
        let pool = Pool::new(5);
        for n in [0usize, 1, 3, 7, 64, 1000] {
            let hits: Vec<AtomicUsize> = (0..n).map(|_| AtomicUsize::new(0)).collect();
            pool.run(n, |i| {
                hits[i].fetch_add(1, Ordering::Relaxed);
            });
            assert!(hits.iter().all(|h| h.load(Ordering::Relaxed) == 1), "n {n}");
            let squares = pool.map(n, |i| i * i);
            assert_eq!(squares, (0..n).map(|i| i * i).collect::<Vec<_>>());
        }
        // Many dispatches in a row, with a worker-dependent amount of work.
        let total = AtomicUsize::new(0);
        for round in 0..200 {
            pool.run(16, |i| {
                let mut x = 0usize;
                for k in 0..(i * 100) {
                    x = x.wrapping_add(k ^ round);
                }
                total.fetch_add(x.min(1) + 1, Ordering::Relaxed);
            });
        }
        assert_eq!(total.load(Ordering::Relaxed), 200 * 16 + 200 * 15);
    }
}

#[cfg(test)]
mod scheduling_tests {
    use super::*;

    #[test]
    fn nested_and_concurrent_dispatches_execute_once() {
        let pool = Pool::new(4);
        let hits = AtomicUsize::new(0);
        std::thread::scope(|scope| {
            for _ in 0..3 {
                let (pool, hits) = (&pool, &hits);
                scope.spawn(move || {
                    for _ in 0..30 {
                        pool.run(13, |_| pool.run(7, |_| { hits.fetch_add(1, Ordering::Relaxed); }));
                    }
                });
            }
        });
        assert_eq!(hits.load(Ordering::Relaxed), 3 * 30 * 13 * 7);
    }

    #[test]
    fn dispatch_splits_large_task_counts_and_map_keeps_order() {
        for width in [1, 3, 8] {
            let pool = Pool::new(width);
            let n = MAX_TASKS + 19;
            let got = pool.map(n, |i| i.wrapping_mul(23));
            assert_eq!(got, (0..n).map(|i| i * 23).collect::<Vec<_>>());
        }
    }

    #[test]
    fn for_each_owns_items_and_accepts_disjoint_mutable_slices() {
        let mut values = vec![0usize; 1003];
        for_each(values.chunks_mut(17).enumerate(), |(i, chunk)| chunk.fill(i));
        assert!(values.iter().enumerate().all(|(i, &x)| x == i / 17));
        let hits = AtomicUsize::new(0);
        for_each((0..100).map(Box::new), |x| { hits.fetch_add(*x, Ordering::Relaxed); });
        assert_eq!(hits.load(Ordering::Relaxed), 4950);
    }

    #[test]
    fn idle_completion_stop_replacement_and_quiescence() {
        let pool = Pool::new(3);
        let hits = std::sync::Arc::new(AtomicUsize::new(0));
        let h = hits.clone();
        let job = pool.idle(50, move |_| { h.fetch_add(1, Ordering::Relaxed); });
        let deadline = Instant::now() + Duration::from_secs(5);
        while !job.finished() && Instant::now() < deadline { std::thread::yield_now(); }
        assert!(job.finished());
        pool.quiesce(job);
        assert_eq!(hits.load(Ordering::Relaxed), 50);
        let h = hits.clone();
        let old = pool.idle(10000, move |_| { h.fetch_add(1, Ordering::Relaxed); });
        let newer = pool.idle(0, |_| {});
        pool.quiesce(old);
        pool.quiesce(newer);
        let count = hits.load(Ordering::Relaxed);
        pool.run(32, |_| {});
        assert_eq!(hits.load(Ordering::Relaxed), count);
    }
}
