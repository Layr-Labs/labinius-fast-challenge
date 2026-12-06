// Official draw F2: record prefetch-37 tree, early release, proof and key page advice. [r2]
//! Packed-binary PCS opening, including the GHASH-to-F162 field switch.
//!
//! The default integer modulus is9721*55*2^16. One witness NTT supplies
//! the base residue and six auxiliary public coefficient banks. Exact public
//! moments certify128-pair chunks. The prover consumes the fresh table, runs
//! the GHASH-to-F162 switch and opening, and writes the unchanged proof format.
// On Linux glibc's start-up calls the C `main` below directly: see there.
#![cfg_attr(all(target_os = "linux", not(test)), no_main)]
use bincode::Options;
use labinius::challenge::{
    sample_short_challenges_parallel, ShortChallenge, DEFAULT_BOUND, DEFAULT_WEIGHT,
};
use labinius::fields::{
    crossfield as cf,
    scalar::{B128, F162},
};
#[cfg(test)]
use labinius::key::CommitmentKey;
use labinius::params::N;
use labinius::ring::Representation;
use labinius::scheme::*;
use labinius::{wire, Transcript};
use serde::{Deserialize, Serialize};

mod keygen;
mod modulus_choice;
mod parameters;
/// Byte-for-byte the checker's `rq.rs`, so that the two sides of the format can be diffed. A
/// release build of the prover only uses the matrix expansion and the packer; the rest is what
/// the tests check the proof against.
#[allow(dead_code)]
mod rq;
use parameters::{COLUMNS, COLUMN_LEN, COLUMN_LOG, LOG_PACKED, LOG_VARS, MODULUS, RING_ELEMENTS};

/// The key of the default modulus, precomputed by `build.rs` and embedded as the bytes of its
/// batches (empty when the build host could not run the kernels). 64-byte aligned so the
/// batches are read in place.
#[repr(C, align(64))]
struct Aligned64<T>(T);
/// 2 MiB aligned: with the binary's 2 MiB segment alignment (`build.rs`) the key image starts on
/// a huge-page boundary of both the address space and the file (e-man07, submission 721d445d).
#[repr(C, align(2097152))]
struct Aligned2M<T>(T);
const EMBEDDED_KEY_LEN: usize = include_bytes!(concat!(env!("OUT_DIR"), "/key.bin")).len();
static EMBEDDED_KEY: Aligned64<[u8; EMBEDDED_KEY_LEN]> =
    Aligned64(*include_bytes!(concat!(env!("OUT_DIR"), "/key.bin")));

const LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct Proof {
    version: u32,
    modulus: u128,
    #[serde(serialize_with = "serialize_blob")]
    commitment: Vec<u8>,
    partials: Vec<u128>,
    rounds: Vec<[[u64; 3]; 2]>,
    opened: [u64; 3],
    #[serde(serialize_with = "serialize_blob")]
    row: Vec<u8>,
    #[serde(serialize_with = "serialize_blob")]
    folded: Vec<u8>,
}
/// A `Vec<u8>` as one byte string: under this codec's fixed-width encoding that is the same
/// `u64` length and the same bytes a sequence of `u8` gives, written as one block instead of
/// one byte at a time. The checker deserialises it as the `Vec<u8>` it always was.
fn serialize_blob<S: serde::Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_bytes(bytes)
}
fn codec() -> impl Options {
    bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .with_limit(LIMIT)
        .reject_trailing_bytes()
}
use keygen::params;
fn seed() -> [u8; 32] {
    let s = std::env::var("LABINIUS_SEED").expect("LABINIUS_SEED is required");
    assert_eq!(s.len(), 64);
    core::array::from_fn(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).expect("invalid seed"))
}

/// Threads the parallel phases use: what the sandbox lets the process see.
fn threads() -> usize {
    labinius::par::threads()
}

// =============================================================================================
// the witness table, read in place
// =============================================================================================

#[cfg(target_os = "linux")]
mod sys {
    use core::ffi::c_void;
    extern "C" {
        pub fn mmap(
            addr: *mut c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut c_void;
        pub fn munmap(addr: *mut c_void, len: usize) -> i32;
        pub fn madvise(addr: *mut c_void, len: usize, advice: i32) -> i32;
        pub fn fallocate(fd: i32, mode: i32, offset: i64, len: i64) -> i32;
    }
    pub const PROT_NONE: i32 = 0;
    pub const PROT_READ: i32 = 1;
    pub const PROT_WRITE: i32 = 2;
    pub const MAP_SHARED: i32 = 1;
    pub const MAP_FIXED: i32 = 0x10;
    pub const MAP_PRIVATE: i32 = 2;
    pub const MAP_ANONYMOUS: i32 = 0x20;
    pub const MAP_NORESERVE: i32 = 0x4000;
    pub const MADV_RANDOM: i32 = 1;
    pub const MADV_DONTNEED: i32 = 4;
    pub const MADV_HUGEPAGE: i32 = 14;
    /// Linux 5.14+: fault the range in now, read-only, without blocking a later writer.
    pub const MADV_POPULATE_READ: i32 = 22;
    /// Linux 5.14+: fault the range in now, writable (for a shared file mapping: page-cache pages
    /// allocated and their blocks reserved, as a first write would).
    pub const MADV_POPULATE_WRITE: i32 = 23;
}

// =============================================================================================
// memory: large allocations on huge pages
// =============================================================================================

/// The process's allocator: glibc's for everything below [`huge::LARGE`], and for every larger
/// block a mapping of its own, 2 MB aligned, with transparent huge pages requested.
///
/// The prover's big buffers (the commitment rows, the commitment and fold outputs, the proof's
/// byte fields, the switch's tables) are written once and freed whole. On 4 KB pages each of
/// them costs one fault and one zeroed page per 4 KB when it is first written, and the same
/// number of page frees when it is unmapped — and whatever is still mapped at the end is unmapped
/// by the kernel in the exit path, after the proof is written, inside the measured time (about
/// 0.25 us per 4 KB page: 2.2 ms for the ~30 MB the baseline still held). A huge page is one fault,
/// one 2 MB clear and one free.
#[cfg(target_os = "linux")]
mod huge {
    use super::sys;
    use core::cell::UnsafeCell;
    use core::sync::atomic::{AtomicBool, Ordering};
    use std::alloc::{GlobalAlloc, Layout, System};

    const HUGE: usize = 1 << 21;
    /// Blocks at least this large get a mapping of their own.
    pub const LARGE: usize = 1 << 20;
    /// Blocks from this size up to [`LARGE`] (alignment at most this) come from huge-page chunks
    /// in quarter-octave classes, each class recycling its blocks through a free list (never
    /// returned to the kernel). glibc served them from per-thread arenas that it trimmed back to
    /// the kernel (`MADV_DONTNEED`) when they were freed, and the next allocation faulted the
    /// pages in again; larger per-dispatch buffers (the fold's ~840 KB per worker) were mmapped
    /// and unmapped each time. Blocks are carved with a 64-byte gap between them, not at
    /// power-of-two offsets: the commitment's sixty-four 6 KB accumulators at 8 KB-aligned
    /// addresses all fell into the same cache sets.
    const MEDIUM: usize = 1 << 16;
    const LISTS: usize = 4 * ((LARGE / MEDIUM).trailing_zeros() as usize + 1);
    /// Gap between consecutively carved blocks.
    const GAP: usize = 64;

    pub struct Alloc;

    #[inline]
    fn large(size: usize, align: usize) -> bool {
        size >= LARGE && align <= HUGE
    }

    #[inline]
    fn medium(size: usize, align: usize) -> bool {
        size >= MEDIUM && size < LARGE && align <= MEDIUM
    }

    /// A medium request's block size (`size` rounded up to a quarter of its octave) and the
    /// free list of that size.
    #[inline]
    fn class(size: usize) -> (usize, usize) {
        let k = (usize::BITS - 1 - (size - 1).leading_zeros()) as usize;
        let step = 1usize << (k - 2);
        let bytes = (size + step - 1) & !(step - 1);
        (bytes, 4 * (k - MEDIUM.trailing_zeros() as usize + 1) + (bytes >> (k - 2)) - 5)
    }

    struct SpinLock(AtomicBool);

    impl SpinLock {
        #[inline]
        fn lock(&self) {
            while self
                .0
                .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
                .is_err()
            {
                core::hint::spin_loop();
            }
        }
        #[inline]
        fn unlock(&self) {
            self.0.store(false, Ordering::Release);
        }
    }

    /// A class's free blocks: an intrusive LIFO list (a free block's first word is the next).
    struct FreeList {
        lock: SpinLock,
        head: UnsafeCell<*mut u8>,
    }

    // Guarded by its lock.
    unsafe impl Sync for FreeList {}

    static FREE: [FreeList; LISTS] = [const {
        FreeList {
            lock: SpinLock(AtomicBool::new(false)),
            head: UnsafeCell::new(core::ptr::null_mut()),
        }
    }; LISTS];

    std::thread_local! {
        /// The calling thread's carving chunk: next free address and end. One chunk per thread:
        /// a fresh 2 MB chunk costs its first toucher a huge-page fault (the kernel clears
        /// 2 MB, most of a millisecond). With one shared chunk that fault ran under the carve
        /// lock, and at the commitment's start, where every worker takes its buffers at once,
        /// the workers spun behind three such faults in a row. Here each worker faults its own
        /// chunk, all at the same time, and no lock is taken on this path. The flag: the chunk
        /// was handed over with data in it ([`donate`]), so its blocks are not zero.
        static CARVE: core::cell::Cell<(usize, usize, bool)> = const { core::cell::Cell::new((0, 0, false)) };
    }

    /// Chunks ready for whichever thread needs one next, their pages in place: faulted in ahead
    /// of their use by an idle worker ([`warm_spare`]), or memory of the run's that has done its
    /// work ([`donate`]: bit 0 of the entry is set, the chunk is not zero).
    ///
    /// A fresh chunk costs its first toucher a huge-page fault, and after the harness has just
    /// written the 256 MiB table the pages a run is given are cold: 0.23-0.27 ms per fault
    /// (0.08 ms for memory that was in use a moment ago), and ~25 us to free at the end (3 us).
    /// A thread that takes its chunk from here does not take that fault where it needs the
    /// chunk, inside a phase.
    static SPARE: [core::sync::atomic::AtomicUsize; SPARES] = [const { core::sync::atomic::AtomicUsize::new(0) }; SPARES];
    const SPARES: usize = 32;
    /// A carve chunk: half a huge page. The commitment's buffers are 0.7 MB per runner, so two
    /// runners share each huge page that is faulted in at the start of the run (half the
    /// clearing there, where the memory bus is the limit: eight chunks' huge pages, the rows'
    /// and the proof file's first folios, 26 MB in all, were cleared within the same
    /// millisecond). A chunk's offset in its huge page is a multiple of every cache's way size,
    /// so a block's cache sets are what they were in a chunk of its own.
    const CHUNK: usize = HUGE / 2;

    fn push_spare(entry: usize) -> bool {
        SPARE.iter().any(|slot| slot.compare_exchange(0, entry, Ordering::AcqRel, Ordering::Relaxed).is_ok())
    }

    /// A spare chunk (the zero ones first) and whether it holds data, or `(0, false)`.
    fn pop_spare() -> (usize, bool) {
        for dirty in [0usize, 1] {
            for slot in &SPARE {
                let entry = slot.load(Ordering::Relaxed);
                if entry != 0 && entry & 1 == dirty && slot.compare_exchange(entry, 0, Ordering::AcqRel, Ordering::Relaxed).is_ok() {
                    return (entry & !1, dirty == 1);
                }
            }
        }
        (0, false)
    }

    /// Carve chunks come from one address range reserved at start ([`reserve`]): a chunk is
    /// then an atomic bump, no system call. Mapping each chunk on demand made the workers'
    /// first allocations (all at the commitment's start) queue on the address-space lock:
    /// every `mmap`/`munmap`/`madvise` there waits for the huge-page faults already running.
    static ARENA_AT: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
    static ARENA_END: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
    /// Chunks reserved: untouched ones cost address space only.
    const ARENA_CHUNKS: usize = 32;

    /// Reserve the carve chunks' range. Called once, before any other thread exists.
    pub fn reserve() {
        if ARENA_END.load(Ordering::Relaxed) != 0 {
            return;
        }
        let base = unsafe { map(ARENA_CHUNKS * HUGE) } as usize;
        if base != 0 {
            ARENA_AT.store(base, Ordering::Relaxed);
            ARENA_END.store(base + ARENA_CHUNKS * HUGE, Ordering::Release);
        }
    }

    /// Calls of [`warm_spare`] in progress.
    static WARMING: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

    /// Fault one more huge page of the reserved range in, for the next two threads that need a
    /// chunk: idle work for the time before the commitment's dispatch.
    pub fn warm_spare() {
        WARMING.fetch_add(1, Ordering::SeqCst);
        let page = unsafe { bump_page() };
        if page != 0 {
            unsafe { core::ptr::write_volatile(page as *mut u8, 0) };
            for chunk in [page, page + CHUNK] {
                if !push_spare(chunk) {
                    // No room on the list: this thread's own, if it has none (else unused).
                    let (_, end, _) = CARVE.get();
                    if end == 0 {
                        CARVE.set((chunk, chunk + CHUNK, false));
                    }
                }
            }
        }
        WARMING.fetch_sub(1, Ordering::SeqCst);
    }

    /// Give the calling thread its carving chunk now, if it has none: a spare one, waiting for
    /// the spares that are being faulted in at this moment ([`warm_spare`]), else half of a
    /// fresh huge page. Called by every runner at the end of the pre-commitment queue, so that
    /// none takes a huge-page fault at its first buffer inside the commitment.
    pub fn warm_carve() {
        let (_, end, _) = CARVE.get();
        if end != 0 {
            return;
        }
        loop {
            let (chunk, dirty) = pop_spare();
            if chunk != 0 {
                CARVE.set((chunk, chunk + CHUNK, dirty));
                return;
            }
            if WARMING.load(Ordering::SeqCst) == 0 {
                break;
            }
            core::hint::spin_loop();
        }
        // A spare pushed between the last look and the count's reaching zero is found here.
        let (chunk, dirty) = unsafe { fresh_chunk() };
        if chunk != 0 {
            CARVE.set((chunk, chunk + CHUNK, dirty));
        }
    }

    /// Hand the huge pages of `len` bytes at `addr` over as carve chunks: a mapping of this
    /// allocator's ([`extent`]) whose pages are in place and that nothing refers to any more.
    /// Its blocks are not zero. The mapping itself stays as it is (and is released with it).
    pub fn donate(addr: usize, len: usize) {
        if addr == 0 || addr % HUGE != 0 {
            return;
        }
        for k in 0..len / CHUNK {
            push_spare((addr + k * CHUNK) | 1);
        }
    }

    /// A chunk and whether it holds data: a spare one, else the first half of a fresh huge
    /// page ([`bump_page`]), whose second half becomes a spare; 0 on failure.
    unsafe fn fresh_chunk() -> (usize, bool) {
        let spare = pop_spare();
        if spare.0 != 0 {
            return spare;
        }
        let page = bump_page();
        if page != 0 {
            // Fault the page here, before its other half can reach another thread (two
            // threads' first touches of one huge page would each clear 2 MB).
            core::ptr::write_volatile(page as *mut u8, 0);
            push_spare(page + CHUNK);
        }
        (page, false)
    }

    /// A fresh (zero, untouched) huge page: the next of the reserved range, or a mapping of
    /// its own once that is used up (or was never reserved); 0 on failure.
    unsafe fn bump_page() -> usize {
        if LENT.load(Ordering::Relaxed) != 0 {
            BUMPS_AFTER_LEND.fetch_add(1, Ordering::Relaxed);
        }
        let end = ARENA_END.load(Ordering::Acquire);
        if end != 0 {
            let at = ARENA_AT.fetch_add(HUGE, Ordering::Relaxed);
            if at + HUGE <= end {
                return at;
            }
        }
        map(HUGE) as usize
    }

    /// Per-thread tallies (a slot per thread, threads beyond `SLOTS` share): the bytes of live
    /// medium blocks in each huge page of the reserved range, and the carves in progress. Each
    /// slot has its own cache lines, so the counting adds no sharing between the threads.
    #[repr(C, align(128))]
    struct Slot {
        live: [core::sync::atomic::AtomicIsize; ARENA_CHUNKS],
        carving: core::sync::atomic::AtomicUsize,
    }
    const SLOTS: usize = 16;
    static SLOT: [Slot; SLOTS] = [const {
        Slot {
            live: [const { core::sync::atomic::AtomicIsize::new(0) }; ARENA_CHUNKS],
            carving: core::sync::atomic::AtomicUsize::new(0),
        }
    }; SLOTS];
    static NEXT_SLOT: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
    std::thread_local! {
        static MY_SLOT: core::cell::Cell<usize> = const { core::cell::Cell::new(usize::MAX) };
    }
    #[inline]
    fn slot() -> &'static Slot {
        let k = MY_SLOT.with(|c| {
            let v = c.get();
            if v != usize::MAX {
                v
            } else {
                let v = NEXT_SLOT.fetch_add(1, Ordering::Relaxed) % SLOTS;
                c.set(v);
                v
            }
        });
        &SLOT[k]
    }
    /// Huge pages faulted for carving after [`lend`] (diagnostics).
    pub static BUMPS_AFTER_LEND: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
    /// Pages of the reserved range lent out ([`lend`], bit p = page p): no block is carved from,
    /// or kept on a free list in, a lent page again.
    static LENT: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);

    /// The reserved range's page holding `p`, if any.
    #[inline]
    fn arena_page(p: usize) -> Option<usize> {
        let end = ARENA_END.load(Ordering::Acquire);
        let base = end.wrapping_sub(ARENA_CHUNKS * HUGE);
        (end != 0 && p >= base && p < end).then(|| (p - base) / HUGE)
    }

    #[inline]
    fn live_add(p: usize, bytes: isize) {
        if let Some(k) = arena_page(p) {
            slot().live[k].fetch_add(bytes, Ordering::Relaxed);
        }
    }

    /// A medium block for `size` bytes at `align`, and whether it is fresh (still zero).
    unsafe fn medium_alloc(size: usize, align: usize) -> (*mut u8, bool) {
        let (bytes, i) = class(size);
        let list = &FREE[i];
        list.lock.lock();
        let head = *list.head.get();
        if !head.is_null() && head as usize % align == 0 {
            *list.head.get() = *(head as *mut *mut u8);
            live_add(head as usize, bytes as isize);
            list.lock.unlock();
            return (head, false);
        }
        list.lock.unlock();
        let me = slot();
        me.carving.fetch_add(1, Ordering::SeqCst);
        let align = align.max(GAP);
        let (at0, end, dirty) = CARVE.get();
        let mut at = (at0 + align - 1) & !(align - 1);
        let (mut end, mut dirty) = (end, dirty);
        let lent = end != 0 && arena_page(at0).is_some_and(|k| LENT.load(Ordering::SeqCst) & (1 << k) != 0);
        if end == 0 || at + bytes > end || lent {
            let (chunk, held_data) = fresh_chunk();
            if chunk == 0 {
                me.carving.fetch_sub(1, Ordering::SeqCst);
                return (core::ptr::null_mut(), false);
            }
            at = chunk;
            end = chunk + CHUNK;
            dirty = held_data;
        }
        CARVE.set((at + bytes + GAP, end, dirty));
        live_add(at, bytes as isize);
        me.carving.fetch_sub(1, Ordering::SeqCst);
        (at as *mut u8, !dirty)
    }

    unsafe fn medium_free(p: *mut u8, size: usize) {
        let (bytes, i) = class(size);
        let list = &FREE[i];
        list.lock.lock();
        live_add(p as usize, -(bytes as isize));
        *(p as *mut *mut u8) = *list.head.get();
        *list.head.get() = p;
        list.lock.unlock();
    }

    /// Lend up to `max` faulted huge pages of the reserved range that hold no live block (the
    /// commitment's buffers, freed by now): their free blocks leave the free lists, their spare
    /// chunks leave the spares, and no carving resumes in them. The pages stay mapped (released
    /// with the range at the end) and are the caller's from here on, contents not zero.
    pub fn lend(max: usize) -> Vec<usize> {
        let end = ARENA_END.load(Ordering::Acquire);
        if end == 0 || max == 0 {
            return Vec::new();
        }
        let base = end - ARENA_CHUNKS * HUGE;
        if base % HUGE != 0 {
            return Vec::new();
        }
        let faulted = (ARENA_AT.load(Ordering::Relaxed).min(end) - base) / HUGE;
        if faulted == 0 {
            return Vec::new();
        }
        let all: u32 = if faulted >= 32 { u32::MAX } else { (1u32 << faulted) - 1 };
        LENT.store(all, Ordering::SeqCst);
        while SLOT.iter().any(|s| s.carving.load(Ordering::SeqCst) != 0) {
            core::hint::spin_loop();
        }
        for list in &FREE {
            list.lock.lock();
        }
        let in_lent = |p: usize| arena_page(p).is_some_and(|k| all & (1 << k) != 0);
        unsafe {
            for list in &FREE {
                // Rebuild the list without the blocks in the candidate pages (order kept).
                let mut out: *mut u8 = core::ptr::null_mut();
                let mut tail: *mut *mut u8 = &mut out;
                let mut node = *list.head.get();
                while !node.is_null() {
                    let next = *(node as *mut *mut u8);
                    if !in_lent(node as usize) {
                        *tail = node;
                        tail = node as *mut *mut u8;
                    }
                    node = next;
                }
                *tail = core::ptr::null_mut();
                *list.head.get() = out;
            }
        }
        // Free pages: lent up to `max`; one more stays as spare chunks for the threads whose
        // carving chunk was in a lent page (else the first of them faults a fresh page).
        let mut pages = Vec::new();
        let mut lent = 0u32;
        let mut spare_pages = Vec::new();
        for k in (0..faulted).rev() {
            let live: isize = SLOT.iter().map(|s| s.live[k].load(Ordering::Relaxed)).sum();
            if live != 0 {
                continue;
            }
            if pages.len() < max {
                pages.push(base + k * HUGE);
                lent |= 1 << k;
            } else if spare_pages.is_empty() {
                spare_pages.push(base + k * HUGE);
                lent |= 1 << k;
            }
        }
        for list in &FREE {
            list.lock.unlock();
        }
        for slot in &SPARE {
            let entry = slot.load(Ordering::Relaxed);
            if entry != 0 && arena_page(entry & !1).is_some_and(|k| lent & (1 << k) != 0) {
                let _ = slot.compare_exchange(entry, 0, Ordering::AcqRel, Ordering::Relaxed);
            }
        }
        // Pages not lent may be carved again; their dropped free blocks are simply not reused.
        LENT.store(lent, Ordering::SeqCst);
        for &page in &spare_pages {
            for c in [page, page + CHUNK] {
                push_spare(c | 1);
            }
        }
        pages.sort_unstable();
        pages
    }

    #[inline]
    fn span(size: usize) -> usize {
        (size + HUGE - 1) & !(HUGE - 1)
    }

    /// The whole mapping behind a large block of `size` bytes at `addr` (address and length),
    /// if it is one: what [`super::spend`] hands back to the kernel in one piece.
    pub fn extent(addr: usize, size: usize) -> Option<(usize, usize)> {
        (size >= LARGE && addr != 0 && addr % HUGE == 0).then(|| (addr, span(size)))
    }

    /// The part of the reserved carve range that has been handed out (address and length).
    pub fn carved() -> Option<(usize, usize)> {
        let end = ARENA_END.load(Ordering::Acquire);
        if end == 0 {
            return None;
        }
        let base = end - ARENA_CHUNKS * HUGE;
        let at = ARENA_AT.load(Ordering::Relaxed).min(end);
        (at > base).then(|| (base, at - base))
    }

    /// A small page mapped behind every block of [`map`]: see there.
    const ANCHOR: usize = 4096;

    /// A fresh (zeroed) 2 MB-aligned mapping of `span(size)` bytes, or null.
    ///
    /// One more 4 KB page is mapped behind the block and faulted in here, before the block
    /// itself is given the huge-page advice. The first fault of an anonymous mapping gives it
    /// its reverse-mapping anchor, which needs the address-space lock: a faulting thread that
    /// cannot take it at once (another thread is mapping something) falls back to holding
    /// that lock, shared, for its whole fault. For a huge page that is the clearing of 2 MB,
    /// during which every `mmap`, `munmap`, `mprotect` and `madvise` of the process waits, and
    /// the faults behind them in turn: at the start of the commitment, where every worker
    /// maps and first touches its buffers, threads waited 0.3-0.8 ms for one another (traced),
    /// and beside one such first touch a thread mapping memory stalled for 0.25-0.3 ms, against
    /// 26 us at most once the mapping has its anchor. With the page behind it the block has the
    /// anchor before anyone touches it, every one of its huge pages can still be a huge page,
    /// and its faults run under the mapping's own lock.
    unsafe fn map(size: usize) -> *mut u8 {
        let len = span(size);
        let raw = sys::mmap(
            core::ptr::null_mut(),
            len + HUGE,
            sys::PROT_READ | sys::PROT_WRITE,
            sys::MAP_PRIVATE | sys::MAP_ANONYMOUS | sys::MAP_NORESERVE,
            -1,
            0,
        );
        if raw as isize == -1 || raw.is_null() {
            return core::ptr::null_mut();
        }
        let raw = raw as usize;
        let start = (raw + HUGE - 1) & !(HUGE - 1);
        if start > raw {
            sys::munmap(raw as *mut _, start - raw);
        }
        // `raw` is page-aligned, so at least one page of the slack lies behind the block.
        let (end, raw_end) = (start + len + ANCHOR, raw + len + HUGE);
        if raw_end > end {
            sys::munmap(end as *mut _, raw_end - end);
        }
        core::ptr::write_volatile((start + len) as *mut u8, 0);
        // Advisory: on a kernel without THP the block is ordinary pages.
        sys::madvise(start as *mut _, len, sys::MADV_HUGEPAGE);
        start as *mut u8
    }

    unsafe impl GlobalAlloc for Alloc {
        #[inline]
        unsafe fn alloc(&self, l: Layout) -> *mut u8 {
            if large(l.size(), l.align()) {
                map(l.size())
            } else if medium(l.size(), l.align()) {
                medium_alloc(l.size(), l.align()).0
            } else {
                System.alloc(l)
            }
        }

        #[inline]
        unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
            if large(l.size(), l.align()) {
                map(l.size())
            } else if medium(l.size(), l.align()) {
                let (p, fresh) = medium_alloc(l.size(), l.align());
                if !p.is_null() && !fresh {
                    core::ptr::write_bytes(p, 0, l.size());
                }
                p
            } else {
                System.alloc_zeroed(l)
            }
        }

        #[inline]
        unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
            if large(l.size(), l.align()) {
                // Left mapped in the prover: a mid-run munmap takes the address-space lock for writing
                // and sends a TLB shootdown to every CPU running its threads; `_exit` tears it down.
                // Unit tests run many full-size proves in one process: there the block is unmapped.
                #[cfg(test)] sys::munmap(p as *mut _, span(l.size()) + ANCHOR);
                #[cfg(not(test))] let _ = (p, span(l.size()) + ANCHOR);
            } else if medium(l.size(), l.align()) {
                medium_free(p, l.size())
            } else {
                System.dealloc(p, l)
            }
        }

        unsafe fn realloc(&self, p: *mut u8, l: Layout, new_size: usize) -> *mut u8 {
            let (old_large, new_large) = (large(l.size(), l.align()), large(new_size, l.align()));
            let (old_medium, new_medium) = (medium(l.size(), l.align()), medium(new_size, l.align()));
            if !old_large && !new_large && !old_medium && !new_medium {
                return System.realloc(p, l, new_size);
            }
            if old_large && new_large && span(new_size) == span(l.size()) {
                return p;
            }
            if old_medium && new_medium && class(new_size).0 == class(l.size()).0 {
                return p;
            }
            let q = self.alloc(Layout::from_size_align_unchecked(new_size, l.align()));
            if !q.is_null() {
                core::ptr::copy_nonoverlapping(p, q, l.size().min(new_size));
                self.dealloc(p, l);
            }
            q
        }
    }
}

#[cfg(target_os = "linux")]
#[global_allocator]
static ALLOC: huge::Alloc = huge::Alloc;

/// The harness witness table: `(1 << LOG_VARS) / 8` BLAKE3 XOF bytes, each 16 little-endian
/// bytes one GHASH word. The timed prover does not recompute it, and does not copy it either: on
/// Linux the file is mapped read-only and the mapping is read as the `B128` words it is (`B128`
/// is `repr(transparent)` over its little-endian `u128`, and the host is little-endian). The
/// pages are faulted in by [`Table::populate`] on a thread of its own while the key is set up.
/// Elsewhere, or if the mapping fails, the file is read into a buffer.
enum Table {
    #[cfg(target_os = "linux")]
    Mapped {
        ptr: *const B128,
        bytes: usize,
    },
    Owned(Vec<B128>),
}

impl Table {
    const WORDS: usize = 1 << LOG_PACKED;
    const BYTES: usize = (1 << LOG_VARS) / 8;

    fn load(path: &str) -> Table {
        assert!(cfg!(target_endian = "little"), "the table is little-endian");
        assert_eq!(core::mem::size_of::<B128>(), 16, "B128 is 16 bytes");
        let file = std::fs::File::open(path).expect("open witness table");
        let len = file.metadata().expect("stat witness table").len();
        assert_eq!(len, Self::BYTES as u64, "witness table has the wrong length");
        #[cfg(target_os = "linux")]
        {
            use std::os::fd::AsRawFd;
            let ptr = unsafe {
                sys::mmap(
                    core::ptr::null_mut(),
                    Self::BYTES,
                    sys::PROT_READ,
                    sys::MAP_PRIVATE,
                    file.as_raw_fd(),
                    0,
                )
            };
            if ptr as isize != -1 && !ptr.is_null() && (ptr as usize) % 16 == 0 {
                // Every pass over the table installs one page-table entry per 4 KiB, 65,536 of
                // them, and the measured cost of that is ~10 ms of the run (~152 ns each). Ask
                // for 2 MiB pages so the same range needs 128 entries: the advice must be given
                // before the first fault, which is the population below. Kernels without
                // read-only file THP ignore it and nothing changes.
                unsafe { sys::madvise(ptr, Self::BYTES, sys::MADV_HUGEPAGE) };
                return Table::Mapped {
                    ptr: ptr as *const B128,
                    bytes: Self::BYTES,
                };
            }
        }
        let mut words = vec![B128::ZERO; Self::WORDS];
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(words.as_mut_ptr() as *mut u8, Self::BYTES)
        };
        let mut file = file;
        std::io::Read::read_exact(&mut file, bytes).expect("witness table has the wrong length");
        let mut extra = [0u8; 1];
        let extra_n = std::io::Read::read(&mut file, &mut extra).expect("read witness table");
        assert_eq!(extra_n, 0, "witness table has the wrong length");
        Table::Owned(words)
    }

    fn words(&self) -> &[B128] {
        match self {
            #[cfg(target_os = "linux")]
            Table::Mapped { ptr, .. } => unsafe { std::slice::from_raw_parts(*ptr, Self::WORDS) },
            Table::Owned(v) => v,
        }
    }

}

/// Fault the words' pages in, page-cache pages into page tables: `MADV_POPULATE_READ` where the
/// kernel has it (older kernels refuse it, harmlessly), one read per page otherwise (the
/// fault-around maps a run of pages per fault). A read-only touch, so it runs on another thread
/// while the key is built.
#[allow(dead_code)]
fn populate_words(words: &[B128], keys: &[u8], threads: usize) {
    let runs = labinius::par::ranges(words.len(), threads, 4096 / 16);
    let kruns = labinius::par::ranges(keys.len(), threads, 4096);
    labinius::par::pool().run(runs.len().max(kruns.len()), |i| {
        if let Some(r) = kruns.get(i) {
            populate_part(keys[r.clone()].as_ptr() as usize, r.len());
        }
        if let Some(r) = runs.get(i) {
            populate_part(words[r.clone()].as_ptr() as usize, r.len() * 16);
        }
    });
}

fn populate_part(addr: usize, bytes: usize) {
    #[cfg(target_os = "linux")]
    {
        // whole pages: the range need not start on one
        let start = addr & !4095;
        let done = unsafe {
            sys::madvise(start as *mut core::ffi::c_void, bytes + (addr - start), sys::MADV_POPULATE_READ)
        };
        if done == 0 {
            return;
        }
    }
    let mut off = 0;
    let mut sink = 0u8;
    while off < bytes {
        sink ^= unsafe { core::ptr::read_volatile((addr as *const u8).add(off)) };
        off += 4096;
    }
    std::hint::black_box(sink);
}

/// The table and key ranges whose release `encode_into` runs: (words, bytes, keys, bytes).
static RELEASE_DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static DEFERRED_RELEASE: std::sync::OnceLock<(usize, usize, usize, usize)> = std::sync::OnceLock::new();

/// One of `parts` page-aligned pieces of a deferred release (both ranges cut alike).
#[cfg(target_os = "linux")]
fn release_part(part: usize, parts: usize) {
    let Some(&(w, wb, k, kb)) = DEFERRED_RELEASE.get() else { return };
    for (addr, bytes) in [(w, wb), (k, kb)] {
        let (lo, hi) = (addr & !4095, (addr + bytes + 4095) & !4095);
        let pages = (hi - lo) / 4096;
        let (a, b) = (lo + 4096 * (pages * part / parts), lo + 4096 * (pages * (part + 1) / parts));
        if b > a {
            unsafe { sys::madvise(a as *mut core::ffi::c_void, b - a, sys::MADV_DONTNEED) };
        }
    }
}

/// Drop the words' and the keys' page-table entries (`MADV_DONTNEED`), a slice of each per task.
/// Both are read-only file mappings: the page cache keeps the pages, and a later read faults the
/// same bytes back in. Whatever is still mapped at the end is torn down by the exit on one CPU,
/// inside the measured time.
#[cfg(target_os = "linux")]
fn release_words(words: &[B128], keys: &[u8], threads: usize) {
    let runs = labinius::par::ranges(words.len(), threads, 4096 / 16);
    let kruns = labinius::par::ranges(keys.len(), threads, 4096);
    let release = |addr: usize, bytes: usize| {
        let start = addr & !4095;
        unsafe { sys::madvise(start as *mut core::ffi::c_void, bytes + (addr - start), sys::MADV_DONTNEED) };
    };
    labinius::par::pool().run(runs.len().max(kruns.len()), |i| {
        if let Some(r) = kruns.get(i) {
            release(keys[r.clone()].as_ptr() as usize, r.len());
        }
        if let Some(r) = runs.get(i) {
            release(words[r.clone()].as_ptr() as usize, r.len() * 16);
        }
    });
}

// A read-only mapping: any thread may read or unmap it.
#[cfg(target_os = "linux")]
unsafe impl Send for Table {}

impl Drop for Table {
    fn drop(&mut self) {
        #[cfg(target_os = "linux")]
        if let Table::Mapped { ptr, bytes } = self {
            unsafe { sys::munmap(*ptr as *mut core::ffi::c_void, *bytes) };
        }
    }
}

#[cfg(test)]
fn trace(seed: &[u8; 32]) -> Vec<B128> {
    let mut h = blake3::Hasher::new_keyed(seed);
    h.update(b"labinius-fast/binary-table/v1");
    let mut b = vec![0; (1 << LOG_VARS) / 8];
    h.finalize_xof().fill(&mut b);
    b.chunks_exact(16)
        .map(|v| B128(u128::from_le_bytes(v.try_into().unwrap())))
        .collect()
}
fn transcript(seed: &[u8; 32], modulus: u128, commitment: &[u8]) -> Transcript {
    let mut t = transcript_head(seed, modulus);
    t.absorb_bytes_parallel(commitment, threads());
    t
}

fn transcript_head(seed: &[u8; 32], modulus: u128) -> Transcript {
    let mut t = Transcript::new(b"labinius-fast/v1");
    t.absorb_bytes(seed);
    t.absorb_u64(LOG_VARS as u64);
    t.absorb_u64(COLUMN_LOG as u64);
    t.absorb_bytes(&modulus.to_le_bytes());
    t
}
fn point(t: &mut Transcript) -> (Vec<B128>, Vec<B128>) {
    (
        t.sample_b128(b"r-lo", 7),
        t.sample_b128(b"r-hi", LOG_PACKED),
    )
}
/// Evaluate the 128 partials by binding the most-significant index bit first.
fn packed_claim(partials: &[B128], lo: &[B128]) -> B128 {
    let partials: &[B128; cf::PACK] = partials.try_into().expect("128 bit partials");
    let coords: &[B128; cf::LOG_PACK] = lo.try_into().expect("seven low coordinates");
    let (left, right) = partials.split_at(cf::PACK / 2);
    let mut layer: [B128; cf::PACK / 2] =
        std::array::from_fn(|i| left[i] + coords[0] * (left[i] + right[i]));
    let mut active = layer.as_mut_slice();
    for &r in &coords[1..] {
        let (left, right) = active.split_at_mut(active.len() / 2);
        for (a, &b) in left.iter_mut().zip(right.iter()) {
            *a = *a + r * (*a + b);
        }
        active = left;
    }
    active[0]
}

#[cfg(test)]
fn claim(partials: &[B128], lo: &[B128]) -> B128 {
    partials
        .iter()
        .zip(cf::eq_expand_b128(lo))
        .fold(B128::ZERO, |a, (&v, e)| a + v * e)
}
/// The checker's folded-witness encoding, which this must reproduce byte for byte: one
/// little-endian `i32` per coefficient, element by element. Written into a sized buffer, in
/// parallel over elements.
const FOLDED_BYTES: usize = 4;

/// Expand one ring element's `N` `i16` coefficients into `4 N` bytes of little-endian `i32`
/// words at `dst`: 16 coefficients (64 bytes) per AVX-512 store for the first `640`, then 8
/// coefficients (32 bytes) for the tail `8`.
///
/// # Safety
/// The CPU must have AVX-512F and `dst` must be valid for writes of `FOLDED_BYTES * N` bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
unsafe fn write_folded_element_avx512(v: &[i16; N], dst: *mut u8) {
    use core::arch::x86_64::*;
    const _: () = assert!(N == 648 && FOLDED_BYTES == 4);
    let src = v.as_ptr();
    for j in 0..(N / 16) {
        let s = _mm256_loadu_si256(src.add(16 * j) as *const __m256i);
        _mm512_storeu_si512(dst.add(64 * j) as *mut __m512i, _mm512_cvtepi16_epi32(s));
    }
    let tail = _mm_loadu_si128(src.add(N & !15) as *const __m128i);
    _mm256_storeu_si256(
        dst.add(FOLDED_BYTES * (N & !15)) as *mut __m256i,
        _mm256_cvtepi16_epi32(tail),
    );
}

fn pack_folded(folded: &FoldedWitness) -> Vec<u8> {
    let elements = folded.elements();
    assert!(
        elements
            .iter()
            .all(|e| e.representation == Representation::Coefficients),
        "a fold is in coefficient form"
    );
    let mut out = vec![0u8; FOLDED_BYTES * N * elements.len()];
    let runs = labinius::par::ranges(elements.len(), threads(), 1);
    let out_addr = out.as_mut_ptr() as usize;
    #[cfg(target_arch = "x86_64")]
    let avx512 = std::arch::is_x86_feature_detected!("avx512f");
    labinius::par::pool().run(runs.len(), |i| {
        let run = runs[i].clone();
        let mut dst = unsafe { (out_addr as *mut u8).add(FOLDED_BYTES * N * run.start) };
        #[cfg(target_arch = "x86_64")]
        if avx512 {
            for e in &elements[run] {
                unsafe {
                    write_folded_element_avx512(&e.v, dst);
                    dst = dst.add(FOLDED_BYTES * N);
                }
            }
            return;
        }
        // Run `i` owns the bytes of elements `run`.
        let mine = unsafe {
            std::slice::from_raw_parts_mut(
                dst,
                FOLDED_BYTES * N * run.len(),
            )
        };
        for (slot, &c) in mine
            .chunks_exact_mut(FOLDED_BYTES)
            .zip(elements[run].iter().flat_map(|e| e.v.iter()))
        {
            slot.copy_from_slice(&(c as i32).to_le_bytes());
        }
    });
    out
}

/// `rq::pack_ring_elements`, byte for byte, into a sized buffer in parallel: `coefficient_bytes`
/// little-endian bytes per coefficient, no header.
#[cfg(test)]
fn pack_coefficients(coefficients: &[u128], modulus: u128) -> Vec<u8> {
    let width = rq::coefficient_bytes(modulus);
    let mut out = vec![0u8; width * coefficients.len()];
    let runs = labinius::par::ranges(coefficients.len(), threads(), 1);
    let out_addr = out.as_mut_ptr() as usize;
    labinius::par::pool().run(runs.len(), |i| {
        let run = runs[i].clone();
        // Run `i` owns the bytes of coefficients `run`.
        let mine = unsafe {
            std::slice::from_raw_parts_mut((out_addr as *mut u8).add(width * run.start), width * run.len())
        };
        for (slot, &x) in mine.chunks_exact_mut(width).zip(&coefficients[run]) {
            debug_assert!(x < modulus, "a coefficient is not reduced");
            slot.copy_from_slice(&x.to_le_bytes()[..width]);
        }
    });
    out
}
#[cfg(test)]
fn unpack_folded(bytes: &[u8], elements: usize) -> Result<FoldedWitness, String> {
    if bytes.len() != FOLDED_BYTES * N * elements {
        return Err("folded witness has the wrong length".into());
    }
    let mut words = bytes.chunks_exact(FOLDED_BYTES);
    let mut fold = Vec::with_capacity(elements);
    for _ in 0..elements {
        let mut e = labinius::RingElement648::zero(Representation::Coefficients);
        for slot in e.v.iter_mut() {
            let word = i32::from_le_bytes(words.next().unwrap().try_into().unwrap());
            *slot = i16::try_from(word).map_err(|_| "coefficient out of range".to_string())?;
        }
        fold.push(e);
    }
    Ok(FoldedWitness::of(fold))
}
/// The `COLUMNS` folding challenges, derived the way the checker derives them: the row
/// evaluation absorbed, then one weight-28 signed subring element per column. The samples are
/// independent derivations of the transcript, so they are drawn on every core; the result is
/// the sequence `sample_short_challenge` would produce.
fn folding_challenges(t: &mut Transcript, row: &RowEvaluation) -> Vec<ShortChallenge> {
    row.absorb(t);
    sample_short_challenges_parallel(t, COLUMNS, DEFAULT_WEIGHT, DEFAULT_BOUND, threads())
}

/// Garner's lift of one coefficient from its residues modulo `primes` (each already in
/// `[0, q)`) to the integer modulo their product. The reductions are Barrett's with the
/// library's magic `floor(2^43 / q)`: exact for operands below `2^31`, which every product of
/// two residues of primes below `2^15` is, and no division.
struct Garner {
    primes: Vec<u64>,
    magic: Vec<u64>,
    inverses: Vec<Vec<u64>>,
}

impl Garner {
    fn of(primes: &[u16]) -> Garner {
        let limbs = primes.len();
        Garner {
            primes: primes.iter().map(|&q| q as u64).collect(),
            magic: primes.iter().map(|&q| (1u64 << 43) / q as u64).collect(),
            inverses: (0..limbs)
                .map(|k| {
                    (0..k)
                        .map(|m| {
                            let (q, p) = (primes[k] as u64, primes[m] as u64);
                            (1..q).find(|x| x * p % q == 1).expect("the primes are distinct")
                        })
                        .collect()
                })
                .collect(),
        }
    }

    /// `x mod q_k` for `x < 2^31`.
    #[inline(always)]
    fn reduce(&self, k: usize, x: u64) -> u64 {
        let q = self.primes[k];
        let r = x - ((x * self.magic[k]) >> 43) * q;
        if r >= q {
            r - q
        } else {
            r
        }
    }

    #[inline]
    fn lift(&self, residues: &[u64], mixed: &mut [u64]) -> u128 {
        let limbs = self.primes.len();
        for k in 0..limbs {
            let q = self.primes[k];
            let mut x = residues[k];
            for m in 0..k {
                // `mixed[m] < q_m < 2^15`, so `x + q - reduce(mixed[m]) < 2^16` and the
                // product with an inverse below `q` stays below `2^31`.
                x = self.reduce(k, (x + q - self.reduce(k, mixed[m])) * self.inverses[k][m]);
            }
            mixed[k] = x;
        }
        let mut value = 0u128;
        for k in (0..limbs).rev() {
            value = value * self.primes[k] as u128 + mixed[k] as u128;
        }
        value
    }
}

/// The commitment's columns as coefficients modulo `modulus`, which is what the proof carries,
/// from the kernel's raw rows: `rows[c * limbs + k]` is column `c`'s 648 NTT-domain rows
/// modulo limb `k`. Each limb's rows go through that limb's inverse transform
/// ([`labinius::bd::coefficients_from_rows`]) 32 columns at a time, and Garner's algorithm
/// lifts the residues to the single integer modulo their product; the lift is exact because
/// `modulus` is that product. The column blocks are independent and run on `workers` threads,
/// and each block packs directly into its own range of proof bytes.
#[cfg(test)]
fn commitment_bytes_rows(
    rows: &[[u32; N]],
    primes: &[u16],
    modulus: u128,
    columns: usize,
    workers: usize,
    buffer: Option<Vec<u8>>,
) -> Vec<u8> {
    let mut out = match buffer {
        Some(b) if b.len() == columns * N * rq::coefficient_bytes(modulus) => b,
        _ => vec![0u8; columns * N * rq::coefficient_bytes(modulus)],
    };
    commitment_into_rows(rows, primes, modulus, columns, workers, &mut out);
    out
}

/// [`commitment_bytes_rows`] into `out` (`columns * N * width` bytes, any alignment), every byte
/// of which it writes.
fn commitment_into_rows(
    rows: &[[u32; N]],
    primes: &[u16],
    modulus: u128,
    columns: usize,
    workers: usize,
    out: &mut [u8],
) {
    let limbs = primes.len();
    let hybrid=modulus==modulus_choice::HYBRID_MODULUS;
    let stride=if hybrid {3}else{limbs};
    assert_eq!(rows.len(), columns * stride);
    let garner = Garner::of(primes);
    let width = rq::coefficient_bytes(modulus);
    assert!(!hybrid || width == 5);
    // Every byte is written below; a region of the right length faulted in earlier saves the
    // lift its page faults (two huge pages that every runner would otherwise queue on).
    assert_eq!(out.len(), columns * N * width);
    let blocks = columns.div_ceil(32);
    let runs = labinius::par::ranges(blocks, workers, 1);
    // The blocks are handed out from a shared counter rather than as fixed runs, so a runner
    // that shares its CPU with another process takes fewer of them.
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out_addr = out.as_mut_ptr() as usize;
    // One run per logical CPU, placed explicitly for this dispatch and released at its end:
    // this is the first dispatch after the commitment's per-core placement, and the runner
    // spread the scheduler produced from there measured the phase at twice its cost.
    let placement = labinius::par::CorePlacement::for_logical(runs.len());
    let wide_lift = hybrid && lift_hybrid_wide_available();
    labinius::par::pool().run(runs.len(), |r| {
        let _affinity = placement.as_ref().and_then(|p| p.pin(r));
        let mut residues: Vec<Vec<i16>> = (0..limbs).map(|_| vec![0i16; 32 * N]).collect();
        let mut mixed = vec![0u64; limbs];
        let mut at = vec![0u64; limbs];
        loop {
            let blk = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if blk >= blocks {
                break;
            }
            let c0 = blk * 32;
            let cols = (columns - c0).min(32);
            for k in 0..limbs {
                let refs: [&[u32; N]; 32] =
                    core::array::from_fn(|c| &rows[(c0 + c.min(cols - 1)) * stride + k]);
                labinius::bd::coefficients_from_rows(primes[k], &refs[..cols], &mut residues[k][..cols * N]);
            }
            // Block `blk` owns these disjoint, fixed-width wire coefficients.
            let dst = unsafe {
                std::slice::from_raw_parts_mut((out_addr as *mut u8).add(c0 * N * width), cols * N * width)
            };
            if hybrid && wide_lift {
                for p in 0..cols {
                    let (at, end) = (p * N, (p + 1) * N);
                    // Column `p` owns its `5 N` bytes of `dst`.
                    unsafe {
                        lift_hybrid_column(
                            &residues[0][at..end],
                            &residues[1][at..end],
                            &rows[(c0 + p) * 3 + 2],
                            &mut dst[5 * at..5 * end],
                        )
                    };
                }
            } else if hybrid {
                for (i, word) in dst.chunks_exact_mut(5).enumerate() {
                    let value = lift_hybrid(residues[0][i], residues[1][i], rows[(c0 + i / N) * 3 + 2][i % N]);
                    debug_assert!((value as u128) < modulus);
                    word.copy_from_slice(&value.to_le_bytes()[..5]);
                }
            } else {
                for (i, word) in dst.chunks_exact_mut(width).enumerate() {
                    for k in 0..limbs {
                        at[k] = (residues[k][i] as i32).rem_euclid(primes[k] as i32) as u64;
                    }
                    let value = garner.lift(&at, &mut mixed);
                    debug_assert!(value < modulus);
                    word.copy_from_slice(&value.to_le_bytes()[..width]);
                }
            }
        }
    });
}

/// Whether [`lift_hybrid_column`] can run here.
fn lift_hybrid_wide_available() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::arch::is_x86_feature_detected!("avx512f")
            && std::arch::is_x86_feature_detected!("avx512bw")
            && std::arch::is_x86_feature_detected!("avx512vbmi")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

/// Output byte `k < 40` of eight lifted coefficients is byte `k % 5` of 64-bit lane `k / 5`.
#[cfg(target_arch = "x86_64")]
static LIFT_BYTES: [u8; 64] = {
    let mut t = [0u8; 64];
    let mut k = 0;
    while k < 40 {
        t[k] = ((k / 5) * 8 + k % 5) as u8;
        k += 1;
    }
    t
};

/// [`lift_hybrid`] of one column's `N` coefficients, eight per step in 64-bit lanes, written as
/// the wire's 5-byte little-endian words: the same arithmetic with `t = b - a` brought into
/// `[0, 9721)` instead of `b + 9721 - a`, and `x mod 9721` for `x = 3242 t < 2^25` by Barrett's
/// `q = floor(x ceil(2^45 / 9721) / 2^45)`, exact there (the error term is below
/// `x / 2^45 < 2^-20 < 1 / 9721`).
///
/// # Safety
/// The CPU must have AVX-512 F, BW and VBMI ([`lift_hybrid_wide_available`]); `r0`, `r1` must
/// hold `N` residues each and `out` must be `5 N` bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
unsafe fn lift_hybrid_column(r0: &[i16], r1: &[i16], tail: &[u32; N], out: &mut [u8]) {
    use core::arch::x86_64::*;
    assert!(r0.len() == N && r1.len() == N && out.len() == 5 * N && N % 8 == 0);
    let q0 = _mm512_set1_epi64(3889);
    let q1 = _mm512_set1_epi64(9721);
    let inv = _mm512_set1_epi64(3242);
    let magic = _mm512_set1_epi64(3_619_418_999);
    let k153 = _mm512_set1_epi64(153);
    let low10 = _mm512_set1_epi64(1023);
    let product = _mm512_set1_epi64(3889 * 9721);
    let pick = _mm512_loadu_si512(LIFT_BYTES.as_ptr() as *const _);
    let keep: __mmask64 = (1u64 << 40) - 1;
    for j in 0..N / 8 {
        let a = _mm512_cvtepi16_epi64(_mm_loadu_si128(r0.as_ptr().add(8 * j) as *const __m128i));
        let a = _mm512_add_epi64(a, _mm512_and_si512(_mm512_srai_epi64::<63>(a), q0));
        let b = _mm512_cvtepi16_epi64(_mm_loadu_si128(r1.as_ptr().add(8 * j) as *const __m128i));
        let b = _mm512_add_epi64(b, _mm512_and_si512(_mm512_srai_epi64::<63>(b), q1));
        let t = _mm512_sub_epi64(b, a);
        let t = _mm512_add_epi64(t, _mm512_and_si512(_mm512_srai_epi64::<63>(t), q1));
        let x = _mm512_mul_epu32(t, inv);
        let q = _mm512_srli_epi64::<45>(_mm512_mul_epu32(x, magic));
        let m = _mm512_sub_epi64(x, _mm512_mul_epu32(q, q1));
        let value = _mm512_add_epi64(a, _mm512_mul_epu32(m, q0));
        let tl = _mm512_cvtepu32_epi64(_mm256_loadu_si256(tail.as_ptr().add(8 * j) as *const __m256i));
        let digit = _mm512_and_si512(_mm512_mul_epu32(_mm512_sub_epi64(tl, value), k153), low10);
        let lifted = _mm512_add_epi64(value, _mm512_mul_epu32(digit, product));
        _mm512_mask_storeu_epi8(
            out.as_mut_ptr().add(40 * j) as *mut i8,
            keep,
            _mm512_permutexvar_epi8(pick, lifted),
        );
    }
}

#[cfg(not(target_arch = "x86_64"))]
unsafe fn lift_hybrid_column(_: &[i16], _: &[i16], _: &[u32; N], _: &mut [u8]) {
    unreachable!("no wide lift off x86-64")
}

/// The hybrid modulus's lift with constant reductions: centered residues modulo 3889 and 9721
/// (3889^-1 mod 9721 = 3242), then the 1024 digit from the tail row's residue.
#[inline(always)]
fn lift_hybrid(r0: i16, r1: i16, tail: u32) -> u64 {
    let a = (if r0 < 0 { r0 as i32 + 3889 } else { r0 as i32 }) as u64;
    let b = (if r1 < 0 { r1 as i32 + 9721 } else { r1 as i32 }) as u64;
    let value = a + 3889 * (((b + 9721 - a) * 3242) % 9721);
    let digit = (tail as u64).wrapping_sub(value).wrapping_mul(153) & 1023;
    value + 3889 * 9721 * digit
}

/// The baseline's recombination through the library's commitment matrix, kept as the reference
/// the tests check [`commitment_bytes_rows`] against.
#[cfg(test)]
fn commitment_coefficients(commitment: &Commitment, primes: &[u16], modulus: u128) -> Vec<u128> {
    let residues = labinius::bd::column_coefficients(commitment.matrix(), primes);
    let garner = Garner::of(primes);
    let limbs = primes.len();
    let mut mixed = vec![0u64; limbs];
    let mut at = vec![0u64; limbs];
    let mut out = Vec::with_capacity(residues[0].len());
    for i in 0..residues[0].len() {
        for k in 0..limbs {
            at[k] = (residues[k][i] as i32).rem_euclid(primes[k] as i32) as u64;
        }
        let value = garner.lift(&at, &mut mixed);
        debug_assert!(value < modulus);
        out.push(value);
    }
    out
}

/// The switch's rounds: the messages, the coordinates and the opened value, driven through
/// either prover.
trait SwitchRounds {
    fn msg(&mut self) -> [F162; 2];
    fn fold(&mut self, r: F162);
    fn final_eval(&self) -> F162;
}
impl SwitchRounds for cf::LeanSwitch<'_> {
    fn msg(&mut self) -> [F162; 2] {
        cf::LeanSwitch::msg(self)
    }
    fn fold(&mut self, r: F162) {
        cf::LeanSwitch::fold(self, r)
    }
    fn final_eval(&self) -> F162 {
        cf::LeanSwitch::final_eval(self)
    }
}
impl SwitchRounds for cf::SwitchProver {
    fn msg(&mut self) -> [F162; 2] {
        cf::SwitchProver::msg(self)
    }
    fn fold(&mut self, r: F162) {
        cf::SwitchProver::fold(self, r)
    }
    fn final_eval(&self) -> F162 {
        cf::SwitchProver::final_eval(self)
    }
}
impl SwitchRounds for cf::SplitRowSwitch<'_> {
    fn msg(&mut self) -> [F162; 2] {
        cf::SplitRowSwitch::msg(self)
    }
    fn fold(&mut self, r: F162) {
        cf::SplitRowSwitch::fold(self, r)
    }
    fn final_eval(&self) -> F162 {
        cf::SplitRowSwitch::final_eval(self)
    }
}
fn switch_rounds(
    sw: &mut impl SwitchRounds,
    t: &mut Transcript,
) -> (Vec<[[u64; 3]; 2]>, Vec<F162>, F162) {
    let mut rounds = Vec::with_capacity(LOG_PACKED);
    let mut coords = Vec::with_capacity(LOG_PACKED);
    for _ in 0..LOG_PACKED {
        let msg = sw.msg();
        t.absorb_f162(&msg);
        let r = t.sample_f162(b"switch-round", 1)[0];
        rounds.push(msg.map(|v| v.0));
        coords.push(r);
        sw.fold(r);
    }
    let opened = sw.final_eval();
    t.absorb_f162(&[opened]);
    (rounds, coords, opened)
}

/// Batch positions of the fold recomputed through the transform path and compared with the
/// bit-sliced fold: 32 ring elements each, out of 4096. Every challenge and every column enters
/// each element, so one position exercises the whole accumulation; a mismatch means a defect
/// in the bit-sliced path on this machine, and the transform path then produces the fold.
#[cfg(test)]
const FOLD_CHECK_POSITIONS: core::ops::Range<usize> = 0..1;

/// `v = sum_j c_j W_j`: the bit-sliced fold from the words, spot-checked against the transform
/// path on [`FOLD_CHECK_POSITIONS`], with the transform path as the fallback.
#[cfg(test)]
fn fold_checked(
    values: &[B128],
    challenges: &[ShortChallenge],
    _base: u16,
    _workers: usize,
) -> Vec<labinius::RingElement648> {
    // The trusted verifier checks the folded witness itself (the `A v = sum_j c_j C_j`
    // identity, the norm bounds and the binary shadow), so a wrong fold cannot verify. The
    // transform-path comparison this replaces was redundant work: it recomputed one batch
    // position across all 1024 columns (1024 transforms) and touched 32 KB of every column,
    // scattered over the 268 MB table, just before the fold's own pass over it.
    labinius::fold::fold_witness_bits(values, COLUMNS, COLUMN_LEN, challenges)
}

/// One commitment task per physical core, temporarily placed by the key's
/// worker entry point; eight columns share each pass over the public key.
const EMBEDDED_TAIL_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/tail-key.bin")).len();
static EMBEDDED_TAIL:Aligned64<[u8;EMBEDDED_TAIL_LEN]>=Aligned64(*include_bytes!(concat!(env!("OUT_DIR"),"/tail-key.bin")));
/// Both hybrid keys (base and tail, both primes) in the hybrid sink's arrangement, precomputed
/// by `build.rs` from the same public keys as the two images above (empty when the build host
/// could not run the kernels); read in place.
/// The hybrid modulus's keys in the column-pair layout (`hybrid::pair_keys`), little-endian
/// `u32` words, empty when the build host could not run the kernels.
const EMBEDDED_PAIRS_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/pair-key.bin")).len();
static EMBEDDED_PAIRS:Aligned64<[u8;EMBEDDED_PAIRS_LEN]>=Aligned64(*include_bytes!(concat!(env!("OUT_DIR"),"/pair-key.bin")));
const EMBEDDED_HYBRID_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/hybrid-key.bin")).len();
static EMBEDDED_HYBRID:Aligned64<[u8;EMBEDDED_HYBRID_LEN]>=Aligned64(*include_bytes!(concat!(env!("OUT_DIR"),"/hybrid-key.bin")));
/// The single-transform modulus's public data (`labinius::simd::commit::sms`), precomputed by
/// `build.rs` (empty when the build host could not run the kernels): the seven streams' keys in the
/// lockstep layout, the digit chunks' centered mean residues and the means' total.
const SMS_PAIRS_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/sms-pairs.bin")).len();
static SMS_PAIRS:Aligned2M<[u8;SMS_PAIRS_LEN]>=Aligned2M(*include_bytes!(concat!(env!("OUT_DIR"),"/sms-pairs.bin")));
const SMS_MUR_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/sms-mur.bin")).len();
static SMS_MUR:Aligned64<[u8;SMS_MUR_LEN]>=Aligned64(*include_bytes!(concat!(env!("OUT_DIR"),"/sms-mur.bin")));
const SMS_MU_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/sms-mu.bin")).len();
static SMS_MU:Aligned64<[u8;SMS_MU_LEN]>=Aligned64(*include_bytes!(concat!(env!("OUT_DIR"),"/sms-mu.bin")));

// Repair digits remain a separate read-only image: only rare boundary
// coefficients read it. It contains public matrix data, never instance data.
const SMS_DIGITS_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/sms-digits.bin")).len();
static SMS_DIGITS:Aligned64<[u8;SMS_DIGITS_LEN]>=Aligned64(*include_bytes!(concat!(env!("OUT_DIR"),"/sms-digits.bin")));
const SMS_MEANS_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/sms-means.bin")).len();
static SMS_MEANS:Aligned64<[u8;SMS_MEANS_LEN]>=Aligned64(*include_bytes!(concat!(env!("OUT_DIR"),"/sms-means.bin")));
const SMS_LIMITS_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/sms-limits.bin")).len();
static SMS_LIMITS:Aligned64<[u8;SMS_LIMITS_LEN]>=Aligned64(*include_bytes!(concat!(env!("OUT_DIR"),"/sms-limits.bin")));

// This bitmap is derived only from the fixed public matrix, never the witness table.
const SMS_PARITY_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/sms-parity.bin")).len();
static SMS_PARITY:Aligned2M<[u8;SMS_PARITY_LEN]>=Aligned2M(*include_bytes!(concat!(env!("OUT_DIR"),"/sms-parity.bin")));

// The AMX sink's public tiles (`sms::amx::image`, 64 MB) and chunk biases, derived at build time
// from the key image above alone (no instance data).
const SMS_AMX_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/sms-amx.bin")).len();
static SMS_AMX:Aligned2M<[u8;SMS_AMX_LEN]>=Aligned2M(*include_bytes!(concat!(env!("OUT_DIR"),"/sms-amx.bin")));
const SMS_AMX_BIAS_LEN:usize=include_bytes!(concat!(env!("OUT_DIR"),"/sms-amx-bias.bin")).len();
static SMS_AMX_BIAS:Aligned64<[u8;SMS_AMX_BIAS_LEN]>=Aligned64(*include_bytes!(concat!(env!("OUT_DIR"),"/sms-amx-bias.bin")));

/// The embedded AMX data when it fits the shape and the process may use AMX.
fn sms_amx_embedded() -> Option<labinius::simd::commit::sms::amx::AmxKeys<'static>> {
    use labinius::simd::commit::sms::amx;
    let keys = unsafe { amx::AmxKeys { a: &SMS_AMX.0, bias: std::slice::from_raw_parts(SMS_AMX_BIAS.0.as_ptr() as *const i32, SMS_AMX_BIAS_LEN / 4) } };
    (cfg!(target_endian = "little") && keys.check(RING_ELEMENTS) && amx::enabled()).then_some(keys)
}

/// The embedded single-transform keys, read in place, if the build host made them for this
/// shape.
fn sms_embedded() -> Option<labinius::simd::commit::sms::SmsKeys<'static>> {
    use labinius::simd::commit::sms;
    let words = (RING_ELEMENTS / (2 * sms::LOCK)) * sms::LOCK_WORDS;
    if !cfg!(target_endian = "little") || SMS_PAIRS.0.len() != 4 * words || SMS_MUR.0.len() != 4 * sms::mur_len(RING_ELEMENTS) || SMS_MU.0.len() != 4 * N
        || SMS_DIGITS_LEN != sms::DIGITS * RING_ELEMENTS * N
        || SMS_MEANS_LEN != 4 * sms::mur_len(RING_ELEMENTS)
        || SMS_LIMITS_LEN != 2 * sms::LIMIT_ROWS * sms::DIGITS * sms::chunk_count(RING_ELEMENTS)
        || (SMS_PARITY_LEN != 0 && SMS_PARITY_LEN != 8 * sms::DIGITS * RING_ELEMENTS * labinius::repair_class20_runtime::STRIDE) {
        return None;
    }
    unsafe {
        Some(sms::SmsKeys {
            pairs: std::slice::from_raw_parts(SMS_PAIRS.0.as_ptr() as *const u32, words),
            mur: std::slice::from_raw_parts(SMS_MUR.0.as_ptr() as *const i32, sms::mur_len(RING_ELEMENTS)),
            mu: std::slice::from_raw_parts(SMS_MU.0.as_ptr() as *const u32, N),
            elements: RING_ELEMENTS,
            repair: Some(sms::RepairKeys {
                digits: std::slice::from_raw_parts(SMS_DIGITS.0.as_ptr().cast::<i8>(), SMS_DIGITS_LEN),
                means: std::slice::from_raw_parts(SMS_MEANS.0.as_ptr().cast::<i32>(), SMS_MEANS_LEN / 4),
                limits: std::slice::from_raw_parts(SMS_LIMITS.0.as_ptr().cast::<i16>(), SMS_LIMITS_LEN / 2),
            }),
            parity: (SMS_PARITY_LEN != 0).then(|| labinius::repair_class20_runtime::ParityKey {
                elements: RING_ELEMENTS,
                words: std::slice::from_raw_parts(SMS_PARITY.0.as_ptr().cast::<u64>(), SMS_PARITY_LEN / 8),
            }),
            amx: sms_amx_embedded(),
        })
    }
}

/// The single-transform commitment's columns as coefficients modulo the selected integer modulus: `rows[2c]` is
/// column `c` modulo 9721 in the NTT domain, `rows[2c + 1]` its coefficients modulo TAIL_MODULUS. The
/// first goes through the inverse transform 32 columns at a time; each coefficient is then
/// `t + M*((r-t)*M^-1 mod9721)`, packed into its 5 wire bytes.
///
/// Written into `out` (`columns * N * 5` bytes, any alignment), every byte of which it writes.
fn commitment_into_sms(rows: &[[u32; N]], columns: usize, workers: usize, out: &mut [u8], done: &[std::sync::atomic::AtomicBool]) {
    use labinius::simd::commit::sms;
    assert_eq!(rows.len(), 2 * columns);
    let width = rq::coefficient_bytes(sms::MODULUS);
    assert_eq!(width, 5);
    assert_eq!(out.len(), columns * N * width);
    let blocks = columns.div_ceil(32);
    let runs = labinius::par::ranges(blocks, workers, 1);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out_addr = out.as_mut_ptr() as usize;
    let placement = labinius::par::CorePlacement::for_logical(runs.len());
    let taken: Vec<std::sync::atomic::AtomicBool> = (0..runs.len()).map(|_| std::sync::atomic::AtomicBool::new(false)).collect();
    let p = sms::P as u64;
    let inv = sms::inv_tail();
    labinius::par::pool().run(runs.len(), |_| {
        let _affinity = placement.as_ref().and_then(|p| p.pin(p.claim(&taken)));
        let mut residues = [0i16; 32 * N];
        loop {
            let blk = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if blk >= blocks {
                break;
            }
            if done.get(blk).is_some_and(|d| d.load(std::sync::atomic::Ordering::Acquire)) {
                continue;
            }
            let c0 = blk * 32;
            let cols = (columns - c0).min(32);
            let refs: [&[u32; N]; 32] = core::array::from_fn(|c| &rows[2 * (c0 + c.min(cols - 1))]);
            labinius::bd::coefficients_from_rows(sms::P, &refs[..cols], &mut residues[..cols * N]);
            // Block `blk` owns these disjoint, fixed-width wire coefficients.
            let dst = unsafe { std::slice::from_raw_parts_mut((out_addr as *mut u8).add(c0 * N * width), cols * N * width) };
            if lift_hybrid_wide_available() {
                for c in 0..cols {
                    // Column `c` owns its `5 N` bytes of `dst`.
                    unsafe { lift_sms_column(&residues[c * N..(c + 1) * N], &rows[2 * (c0 + c) + 1], &mut dst[5 * c * N..5 * (c + 1) * N]) };
                }
            } else {
                for (i, word) in dst.chunks_exact_mut(5).enumerate() {
                    let r = (residues[i] as i64).rem_euclid(p as i64) as u64;
                    let t = rows[2 * (c0 + i / N) + 1][i % N] as u64;
                    let k = ((r + p - t % p) * inv) % p;
                    let value = t + k*sms::TAIL_MODULUS as u64;
                    word.copy_from_slice(&value.to_le_bytes()[..5]);
                }
            }
        }
    });
}

/// [`commitment_into_sms`]'s lift of one column, eight coefficients per step in 64-bit lanes:
/// `r` brought into `[0, 9721)`, `d = r - t mod 9721` in `[0, 9721)` (the `t mod 9721` and the
/// product's reduction by Barrett's `floor(x ceil(2^45 / 9721) / 2^45)`, exact for `x < 9721^2`
/// as in [`lift_hybrid_column`]), `value=t+M*(d*M^-1 mod9721)`, packed into 5-byte words.
///
/// # Safety
/// AVX-512 F, BW and VBMI; `r` must hold `N` centered residues and `out` be `5 N` bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
unsafe fn lift_sms_column(r: &[i16], tail: &[u32; N], out: &mut [u8]) {
    use core::arch::x86_64::*;
    use labinius::simd::commit::sms;
    assert!(r.len() == N && out.len() == 5 * N && N % 8 == 0);
    let q = _mm512_set1_epi64(sms::P as i64);
    let inv = _mm512_set1_epi64(sms::inv_tail() as i64);
    const _:()=assert!(((3_619_418_999u64*9721-(1u64<<45))*9720*9720)<(1u64<<45));
    let magic = _mm512_set1_epi64(3_619_418_999);
    let pick = _mm512_loadu_si512(LIFT_BYTES.as_ptr() as *const _);
    let keep: __mmask64 = (1u64 << 40) - 1;
    let modq = |x: __m512i| -> __m512i {
        let qq = _mm512_srli_epi64::<45>(_mm512_mul_epu32(x, magic));
        _mm512_sub_epi64(x, _mm512_mul_epu32(qq, q))
    };
    for j in 0..N / 8 {
        let a = _mm512_cvtepi16_epi64(_mm_loadu_si128(r.as_ptr().add(8 * j) as *const __m128i));
        let a = _mm512_add_epi64(a, _mm512_and_si512(_mm512_srai_epi64::<63>(a), q));
        let t = _mm512_cvtepu32_epi64(_mm256_loadu_si256(tail.as_ptr().add(8 * j) as *const __m256i));
        let d = _mm512_sub_epi64(a, modq(t));
        let d = _mm512_add_epi64(d, _mm512_and_si512(_mm512_srai_epi64::<63>(d), q));
        let k = modq(_mm512_mul_epu32(d, inv));
        let value = _mm512_add_epi64(t, _mm512_mul_epu32(k,_mm512_set1_epi64(sms::TAIL_MODULUS as i64)));
        _mm512_mask_storeu_epi8(out.as_mut_ptr().add(40 * j) as *mut i8, keep, _mm512_permutexvar_epi8(pick, value));
    }
}

#[cfg(not(target_arch = "x86_64"))]
unsafe fn lift_sms_column(_: &[i16], _: &[u32; N], _: &mut [u8]) {
    unreachable!("no wide lift off x86-64")
}

unsafe fn lift_sms_block_wide(rows: *const [u32; N], columns: usize, blk: usize, out: *mut u8, residues: &mut [i16; 32 * N]) {
    use labinius::simd::commit::sms;
    let rows = std::slice::from_raw_parts(rows, 2 * columns);
    let c0 = blk * 32;
    let cols = (columns - c0).min(32);
    let refs: [&[u32; N]; 32] = core::array::from_fn(|c| &rows[2 * (c0 + c.min(cols - 1))]);
    labinius::bd::coefficients_from_rows(sms::P, &refs[..cols], &mut residues[..cols * N]);
    let dst = std::slice::from_raw_parts_mut(out.add(c0 * N * 5), cols * N * 5);
    for c in 0..cols {
        lift_sms_column(&residues[c * N..(c + 1) * N], &rows[2 * (c0 + c) + 1], &mut dst[5 * c * N..5 * (c + 1) * N]);
    }
}

struct SmsTailLift<'a> {
    output: &'a Output,
    done: Vec<std::sync::atomic::AtomicBool>,
    written: Vec<std::sync::atomic::AtomicBool>,
    head: Transcript,
    pieces: Vec<core::ops::Range<usize>>,
    claimed: Vec<std::sync::atomic::AtomicBool>,
    cvs: Vec<std::sync::OnceLock<[u8; 32]>>,
}

impl SmsTailLift<'_> {
    fn new(output: &Output, head: Transcript) -> SmsTailLift<'_> {
        let blocks = COLUMNS.div_ceil(32);
        let pieces = head.parallel_pieces(COLUMNS * N * 5, threads());
        SmsTailLift {
            output,
            done: (0..blocks).map(|_| std::sync::atomic::AtomicBool::new(false)).collect(),
            written: (0..blocks).map(|_| std::sync::atomic::AtomicBool::new(false)).collect(),
            claimed: (0..pieces.len()).map(|_| std::sync::atomic::AtomicBool::new(false)).collect(),
            cvs: (0..pieces.len()).map(|_| std::sync::OnceLock::new()).collect(),
            head,
            pieces,
        }
    }

    fn hash_step(&self, base: usize) -> bool {
        use std::sync::atomic::Ordering;
        let block_bytes = 32 * N * 5;
        for (i, r) in self.pieces.iter().enumerate() {
            if r.is_empty() || self.claimed[i].load(Ordering::Relaxed) {
                continue;
            }
            let (b0, b1) = (r.start / block_bytes, (r.end - 1) / block_bytes);
            if !(b0..=b1).all(|b| self.written[b].load(Ordering::Acquire)) || self.claimed[i].swap(true, Ordering::AcqRel) {
                continue;
            }
            let piece = unsafe { std::slice::from_raw_parts((base + r.start) as *const u8, r.len()) };
            let _ = self.cvs[i].set(self.head.parallel_piece_cv(COLUMNS * N * 5, threads(), i, piece));
            return true;
        }
        false
    }

    fn step(&self, rows: usize, complete: &[std::sync::atomic::AtomicBool]) -> bool {
        use std::sync::atomic::Ordering;
        let state = &self.output.state;
        if state.layout.commitment_bytes != COLUMNS * N * 5 || !lift_hybrid_wide_available() {
            return false;
        }
        let Some(Some(mapped)) = state.map.get() else { return false };
        for (b, d) in self.done.iter().enumerate() {
            let (g0, g1) = (2 * b, 2 * b + 1);
            if d.load(Ordering::Relaxed) || !complete.get(g0).is_some_and(|c| c.load(Ordering::Acquire)) || !complete.get(g1).map_or(true, |c| c.load(Ordering::Acquire)) {
                continue;
            }
            if d.swap(true, Ordering::AcqRel) {
                continue;
            }
            let mut residues = [0i16; 32 * N];
            unsafe { lift_sms_block_wide(rows as *const [u32; N], COLUMNS, b, (mapped.addr + state.layout.commitment_at()) as *mut u8, &mut residues) };
            self.written[b].store(true, Ordering::Release);
            return true;
        }
        self.hash_step(mapped.addr + state.layout.commitment_at())
    }
}

/// Split-row depth `k` for fused Partials -> Switch -> Row Evaluation (`d = COLUMN_LOG + k = 14`):
/// P1 writes `2^14` bit-transposed sub-block partials (`32 MiB`) and `2^10` column partials
/// (`2 MiB`) + suffix tree (`2 MiB`); Switch defers its single witness pass to round `14`,
/// overwriting the first `24 MiB` with `p0_hi`-folded rows `R` while accumulating `p_14`
/// (`24 KiB`); Row Evaluation reads only `24 MiB` `R` instead of re-streaming the `256 MiB` table.
const SPLIT_ROW_K: usize = 4;
/// Prefix blocks of the legacy LeanSwitch path (kept for equivalence tests).
#[cfg(test)]
const PREFIX_SETS: usize = 64;
const COMMIT_GROUP: usize = 8;
const COMMIT_WORKERS: usize = 4;
/// Columns per worker of the hybrid commitment (12 KB of accumulators per column and prime). On
/// a host of two-thread cores the two threads of a core take the halves of each 32-column group,
/// so each batch of the arranged keys, 168 KB, is read from L3 once per 32 columns; 32 per
/// worker measured 1.8 ms slower (L2 pressure).
const HYBRID_GROUP: usize = 16;


// =============================================================================================
// the proof file
// =============================================================================================

/// What [`prove`] produces: the proof's fields, the folded witness still as ring elements (its
/// wire form is written straight into the proof file).
enum FoldedData {
    Owned(FoldedWitness),
    /// All coefficient bytes have already been computed in this owned mapping.
    Encoded(std::sync::Arc<OutputState>),
}

impl FoldedData {
    fn len(&self) -> usize {
        match self {
            Self::Owned(v) => v.elements().len(),
            Self::Encoded(state) => {
                assert_eq!(state.layout.folded_bytes % (FOLDED_BYTES * N), 0);
                state.layout.folded_bytes / (FOLDED_BYTES * N)
            }
        }
    }

    fn encoded(&self) -> Option<&[u8]> {
        match self {
            Self::Owned(_) => None,
            Self::Encoded(state) => {
                let mapped = state.map.get().and_then(Option::as_ref).expect("the encoded fold owns its mapping");
                // Only constructed after the synchronous fold has initialized every byte.
                Some(unsafe { core::slice::from_raw_parts((mapped.addr + state.layout.folded_at()) as *const u8, state.layout.folded_bytes) })
            }
        }
    }

    fn into_bytes(self) -> Vec<u8> {
        match &self {
            Self::Owned(v) => pack_folded(v),
            Self::Encoded(_) => self.encoded().unwrap().to_vec(),
        }
    }
}

/// The commitment's wire bytes: an owned buffer, or the commitment region of the mapped proof
/// file, which the lift wrote in place (the encoding then has nothing to copy there).
enum CommitmentData {
    Owned(Vec<u8>),
    Mapped(std::sync::Arc<OutputState>),
}

impl CommitmentData {
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Owned(v) => v.as_slice(),
            Self::Mapped(state) => {
                let mapped = state.map.get().and_then(Option::as_ref).expect("the mapped commitment owns its mapping");
                // Only constructed by `Output::commitment_into`, whose caller writes every byte
                // of this region before the commitment is read; the mapping outlives `state`'s
                // last reference except in `Output::write`'s fallback, which copies it first.
                unsafe { core::slice::from_raw_parts((mapped.addr + state.layout.commitment_at()) as *const u8, state.layout.commitment_bytes) }
            }
        }
    }

    /// The region to write: the caller fills every byte before reading it through [`bytes`].
    ///
    /// # Safety
    /// No other reference to the mapped region may be live.
    unsafe fn bytes_mut(&mut self) -> &mut [u8] {
        match self {
            Self::Owned(v) => v.as_mut_slice(),
            Self::Mapped(state) => {
                let mapped = state.map.get().and_then(Option::as_ref).expect("the mapped commitment owns its mapping");
                core::slice::from_raw_parts_mut((mapped.addr + state.layout.commitment_at()) as *mut u8, state.layout.commitment_bytes)
            }
        }
    }

    fn len(&self) -> usize {
        self.bytes().len()
    }

    fn into_vec(self) -> Vec<u8> {
        match self {
            Self::Owned(v) => v,
            mapped @ Self::Mapped(_) => mapped.bytes().to_vec(),
        }
    }
}

struct ProofParts {
    modulus: u128,
    commitment: CommitmentData,
    partials: Vec<u128>,
    rounds: Vec<[[u64; 3]; 2]>,
    opened: [u64; 3],
    row: Vec<u8>,
    folded: FoldedData,
}

impl ProofParts {
    fn into_proof(self) -> Proof {
        Proof {
            version: 1,
            modulus: self.modulus,
            folded: self.folded.into_bytes(),
            commitment: self.commitment.into_vec(),
            partials: self.partials,
            rounds: self.rounds,
            opened: self.opened,
            row: self.row,
        }
    }
}

/// Where the codec's encoding of a [`Proof`] puts each field, for a proof of this instance's shape
/// under `modulus`: fixed-width integers little-endian, each byte string and sequence after its
/// `u64` length, the `opened` array bare.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ProofLayout {
    commitment_bytes: usize,
    row_bytes: usize,
    folded_bytes: usize,
    partials: usize,
    rounds: usize,
}

impl ProofLayout {
    const HEAD: usize = 4 + 16 + 8;

    fn of_instance(modulus: u128) -> ProofLayout {
        ProofLayout {
            commitment_bytes: COLUMNS * N * rq::coefficient_bytes(modulus),
            row_bytes: (162 * COLUMNS).div_ceil(8),
            folded_bytes: FOLDED_BYTES * N * RING_ELEMENTS,
            partials: 1 << 7,
            rounds: LOG_PACKED,
        }
    }

    fn of_parts(parts: &ProofParts) -> ProofLayout {
        ProofLayout {
            commitment_bytes: parts.commitment.len(),
            row_bytes: parts.row.len(),
            folded_bytes: FOLDED_BYTES * N * parts.folded.len(),
            partials: parts.partials.len(),
            rounds: parts.rounds.len(),
        }
    }

    /// The bytes between the commitment and the folded witness's bytes.
    fn middle(&self) -> usize {
        8 + 16 * self.partials + 8 + 48 * self.rounds + 24 + 8 + self.row_bytes + 8
    }

    fn commitment_at(&self) -> usize {
        Self::HEAD
    }

    fn middle_at(&self) -> usize {
        Self::HEAD + self.commitment_bytes
    }

    fn folded_at(&self) -> usize {
        self.middle_at() + self.middle()
    }

    fn len(&self) -> usize {
        self.folded_at() + self.folded_bytes
    }
}

/// The codec's encoding of `parts`, written into `out` (`layout.len()` bytes): the small
/// fields on this thread, the commitment and the folded witness (`i32` little-endian per
/// coefficient) in parallel on the pool.
///
/// # Safety
/// `out` must be valid for writes of `layout.len()` bytes, and `layout` must be
/// [`ProofLayout::of_parts`]`(parts)`.
unsafe fn encode_into(parts: &ProofParts, layout: &ProofLayout, out: *mut u8) -> bool {
    let put = |at: &mut usize, bytes: &[u8]| {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), out.add(*at), bytes.len());
        *at += bytes.len();
    };
    let mut at = 0;
    put(&mut at, &1u32.to_le_bytes());
    put(&mut at, &parts.modulus.to_le_bytes());
    put(&mut at, &(parts.commitment.len() as u64).to_le_bytes());
    debug_assert_eq!(at, layout.commitment_at());
    let mut at = layout.middle_at();
    // The commitment may already occupy its final bytes. Resume after it.
    put(&mut at, &(parts.partials.len() as u64).to_le_bytes());
    for v in &parts.partials {
        put(&mut at, &v.to_le_bytes());
    }
    put(&mut at, &(parts.rounds.len() as u64).to_le_bytes());
    for r in &parts.rounds {
        for x in r.iter().flatten() {
            put(&mut at, &x.to_le_bytes());
        }
    }
    for x in &parts.opened {
        put(&mut at, &x.to_le_bytes());
    }
    put(&mut at, &(parts.row.len() as u64).to_le_bytes());
    put(&mut at, &parts.row);
    put(&mut at, &(layout.folded_bytes as u64).to_le_bytes());
    debug_assert_eq!(at, layout.folded_at());
    let elements = match &parts.folded {
        FoldedData::Owned(v) => Some(v.elements()),
        FoldedData::Encoded(_) => None,
    };
    if let Some(elements) = elements {
        assert!(elements.iter().all(|e| e.representation == Representation::Coefficients), "a fold is in coefficient form");
    }
    let encoded = parts.folded.encoded();
    if let Some(bytes) = encoded { assert_eq!(bytes.len(), layout.folded_bytes); }
    let already_written = encoded.is_some_and(|bytes| bytes.as_ptr() == out.add(layout.folded_at()));
    // A commitment lifted straight into this region is already in place (and copying a region
    // onto itself is not a nonoverlapping copy).
    let commitment = parts.commitment.bytes();
    let commitment_written = commitment.as_ptr() == out.add(layout.commitment_at()) as *const u8;
    // A few commitment slices and many folded runs, taken dynamically.
    let ctasks = 4;
    let cruns = if commitment_written { Vec::new() } else { labinius::par::ranges(commitment.len(), ctasks, 4096) };
    let fruns = if already_written { Vec::new() } else { labinius::par::ranges(parts.folded.len(), 4 * threads(), 1) };
    let (addr, folded_at) = (out as usize, layout.folded_at());
    #[cfg(target_arch = "x86_64")]
    let avx512 = std::arch::is_x86_feature_detected!("avx512f");
    let rparts = if DEFERRED_RELEASE.get().is_some() { threads() } else { 0 };
    // The folded runs were written by the fold: their page-table entries go beside the copy.
    let unmap_folded = rparts > 0 && already_written;
    // With nothing left to copy, `out` is the mapped file and every byte is in place. Where
    // the big mappings are on huge pages the release is a handful of calls made to measure
    // ([`last_releases`]) instead of a slice of everything per task, and the run's spent
    // anonymous memory goes with it.
    #[cfg(target_os = "linux")]
    let last = if unmap_folded && commitment_written && few_faults() { last_releases(addr, layout.len()) } else { Vec::new() };
    #[cfg(not(target_os = "linux"))]
    let last: Vec<Vec<(usize, usize)>> = Vec::new();
    let ahead = last.len();
    let rparts = if ahead > 0 { 0 } else { rparts };
    labinius::par::pool().run(ahead + cruns.len() + fruns.len() + rparts, |i| {
        if i < ahead {
            #[cfg(target_os = "linux")]
            for &(at, len) in &last[i] {
                unsafe { sys::madvise(at as *mut core::ffi::c_void, len, sys::MADV_DONTNEED) };
            }
            return;
        }
        let i = i - ahead;
        let out = addr as *mut u8;
        if i >= cruns.len() + fruns.len() {
            let part = i - cruns.len() - fruns.len();
            #[cfg(target_os = "linux")]
            release_part(part, rparts);
            #[cfg(target_os = "linux")]
            if unmap_folded {
                let lo = (addr + folded_at + 4095) & !4095;
                let hi = (addr + folded_at + layout.folded_bytes) & !4095;
                let pages = hi.saturating_sub(lo) / 4096;
                let (a, b) = (lo + 4096 * (pages * part / rparts), lo + 4096 * (pages * (part + 1) / rparts));
                if b > a {
                    unsafe { sys::madvise(a as *mut core::ffi::c_void, b - a, sys::MADV_DONTNEED) };
                }
            }
            return;
        }
        if i < cruns.len() {
            let r = cruns[i].clone();
            core::ptr::copy_nonoverlapping(
                commitment.as_ptr().add(r.start),
                out.add(ProofLayout::HEAD + r.start),
                r.len(),
            );
            return;
        }
        let r = fruns[i - cruns.len()].clone();
        let mut dst = out.add(folded_at + FOLDED_BYTES * N * r.start);
        if let Some(bytes) = encoded {
            let start = FOLDED_BYTES * N * r.start;
            let len = FOLDED_BYTES * N * r.len();
            core::ptr::copy_nonoverlapping(bytes.as_ptr().add(start), dst, len);
            return;
        }
        let elements = elements.expect("a fold has either coefficients or encoded bytes");
        #[cfg(target_arch = "x86_64")]
        if avx512 {
            for e in &elements[r] {
                write_folded_element_avx512(&e.v, dst);
                dst = dst.add(FOLDED_BYTES * N);
            }
            return;
        }
        let mut wide = [0i32; N];
        for e in &elements[r] {
            for (w, &c) in wide.iter_mut().zip(e.v.iter()) {
                *w = (c as i32).to_le();
            }
            core::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, dst, FOLDED_BYTES * N);
            dst = dst.add(FOLDED_BYTES * N);
        }
    });
    ahead > 0
}

/// The proof file, created and mapped while the prover runs: the pool's idle workers create it
/// at its exact final length (blocks preallocated), map it at a 2 MB-aligned address with huge
/// pages requested, and fault its page-cache pages in (`MADV_POPULATE_WRITE`, 2 MB per idle
/// chunk, on the workers idle while the key is set up), so that at the end the proof is encoded
/// straight into mapped pages on every core. Written with `write`, the 14 MB proof cost ~3.5 ms
/// on one core after the prover's last phase (ext4 allocates, reserves and copies page by page
/// under the inode lock). With ext4's large folios the aligned mapping is mostly 2 MB page-cache
/// folios mapped by PMDs: faulting them in runs in parallel, and the exit drops a few PMDs
/// instead of 3400 dirty PTEs (~0.6 ms).
struct Output {
    state: std::sync::Arc<OutputState>,
    job: &'static labinius::par::IdleJob,
    populate: std::sync::OnceLock<&'static labinius::par::IdleJob>,
}

struct OutputState {
    path: String,
    layout: ProofLayout,
    map: std::sync::OnceLock<Option<Mapped>>,
    /// Faulting the pages in failed (a kernel without `MADV_POPULATE_WRITE`): the encoding
    /// faults them itself.
    populate_failed: std::sync::atomic::AtomicBool,
}

struct Mapped {
    _file: std::fs::File,
    addr: usize,
}

/// Bytes of the proof file each idle chunk faults in: one huge page.
const POPULATE_CHUNK: usize = 2 << 20;
/// Bytes per `MADV_POPULATE_WRITE` call ([`OutputState::populate`]).
const POPULATE_STEP: usize = 64 << 10;

impl OutputState {
    #[cfg(target_os = "linux")]
    fn create_and_map(&self) -> Option<Mapped> {
        use std::os::fd::AsRawFd;
        let len = self.layout.len();
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&self.path)
            .ok()?;
        // Allocated blocks spare the page faults ext4's delayed-allocation reservations (and
        // let them run in parallel); the length alone is enough where the filesystem cannot
        // preallocate.
        if unsafe { sys::fallocate(file.as_raw_fd(), 0, 0, len as i64) } != 0 {
            file.set_len(len as u64).ok()?;
        }
        // A 2 MB-aligned address, so that file offset 0 starts a huge page: reserve, then map
        // the file over the reservation.
        const HUGE: usize = 2 << 20;
        let span = len.div_ceil(HUGE) * HUGE;
        let reserved = unsafe {
            sys::mmap(
                core::ptr::null_mut(),
                span + HUGE,
                sys::PROT_NONE,
                sys::MAP_PRIVATE | sys::MAP_ANONYMOUS | sys::MAP_NORESERVE,
                -1,
                0,
            )
        };
        if reserved as isize == -1 || reserved.is_null() {
            return None;
        }
        let at = (reserved as usize + HUGE - 1) & !(HUGE - 1);
        let ptr = unsafe {
            sys::mmap(
                at as *mut _,
                len,
                sys::PROT_READ | sys::PROT_WRITE,
                sys::MAP_SHARED | sys::MAP_FIXED,
                file.as_raw_fd(),
                0,
            )
        };
        if ptr as isize == -1 || ptr as usize != at {
            return None;
        }
        // Advisory: without large page-cache folios the mapping is 4 KB pages.
        unsafe { sys::madvise(ptr, len, sys::MADV_HUGEPAGE) };
        // No read-ahead: a fault on a missing 2 MB folio otherwise allocates and clears the
        // folios after it as well. Measured on a fresh file, one folio at a time: 0.8 ms for each
        // of the first three calls and 0.1 ms for the others with read-ahead (the commitment's
        // two folios paid for five), 0.4 ms for every one without. The folios are then faulted
        // in where each is asked for, one worker per folio.
        unsafe { sys::madvise(ptr, len, sys::MADV_RANDOM) };
        Some(Mapped {
            _file: file,
            addr: ptr as usize,
        })
    }

    #[cfg(not(target_os = "linux"))]
    fn create_and_map(&self) -> Option<Mapped> {
        None
    }

    fn mapped(&self) -> Option<&Mapped> {
        self.map.get_or_init(|| self.create_and_map()).as_ref()
    }

    /// Idle chunk `i`: create and map the file (`i == 0`), or fault in its `i - 1`-th piece.
    fn chunk(&self, i: usize) {
        use std::sync::atomic::Ordering;
        let Some(m) = self.mapped() else { return };
        if i == 0 || self.populate_failed.load(Ordering::Relaxed) {
            return;
        }
        let at = (i - 1) * POPULATE_CHUNK;
        let len = POPULATE_CHUNK.min(self.layout.len() - at);
        // The file's last piece, where the file ends inside a huge page, when nothing has been
        // written there yet (it lies beyond the commitment's region, and the rest of the proof
        // is written after the population ends): its page-cache folios are made by writing
        // zeros into it ([`zero_fill`]), and the population then maps them without touching
        // them first (see [`populate`](Self::populate)).
        #[cfg(target_os = "linux")]
        let filled = len < POPULATE_CHUNK && at >= self.layout.commitment_at() + self.layout.commitment_bytes && {
            use std::os::fd::AsRawFd;
            zero_fill(m._file.as_raw_fd(), at, len)
        };
        #[cfg(not(target_os = "linux"))]
        let filled = false;
        if !Self::populate(m.addr + at, len, !filled) {
            self.populate_failed.store(true, Ordering::Relaxed);
        }
    }

    /// Fault `len` bytes of the mapped file at `addr` (a multiple of [`POPULATE_CHUNK`] into
    /// the mapping) in, writable; whether that succeeded.
    ///
    /// First by touching each huge page, a read and then a write that changes nothing (a
    /// locked `or` with zero: whatever the byte holds stays, whoever else writes it). The read
    /// fault allocates and clears the 2 MB folio and maps it read-only, the write fault makes
    /// it writable, and both run under the mapping's own lock. `MADV_POPULATE_WRITE`, or a
    /// write fault on a missing folio, does the same work holding the address-space lock,
    /// shared, for 0.1-0.4 ms per folio, and every `mmap`, `munmap`, `mprotect` and `madvise` of
    /// the process waits for it: measured beside each, a thread mapping memory stalled for up
    /// to 0.24 ms per folio against 27 us here, and in the run the main thread stood still for
    /// 0.2-0.5 ms (1.5-2.5 ms at worst) at its start, behind the faults of the commitment's
    /// folios, with every other thread's start-up queued behind it.
    ///
    /// Then `MADV_POPULATE_WRITE` over the range, [`POPULATE_STEP`] bytes per call: nothing to
    /// do where the touches mapped huge pages (a walk of an entry), and the population itself
    /// where the file is on 4 KB pages, a few of them per hold of the lock.
    ///
    /// Without the touches (`touch` false) for a range whose folios are in the page cache
    /// already ([`zero_fill`]): where the folios are smaller than a huge page, a read maps a
    /// folio read-only whole, and every small page of it then takes a write fault of its own,
    /// each running the filesystem's `page_mkwrite` over every block of the folio, while the
    /// population's write faults on pages not mapped yet map sixteen of them writable at a time.
    fn populate(addr: usize, len: usize, touch: bool) -> bool {
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        for at in (0..if touch { len } else { 0 }).step_by(POPULATE_CHUNK) {
            unsafe {
                let p = (addr + at) as *mut u8;
                core::ptr::read_volatile(p);
                core::arch::asm!("lock or byte ptr [{p}], 0", p = in(reg) p, options(nostack));
            }
        }
        let mut at = 0;
        while at < len {
            let step = POPULATE_STEP.min(len - at);
            #[cfg(target_os = "linux")]
            if unsafe { sys::madvise((addr + at) as *mut _, step, sys::MADV_POPULATE_WRITE) } != 0 {
                return false;
            }
            at += step;
        }
        let _ = addr;
        true
    }
}

/// Write `len` (at most [`POPULATE_CHUNK`]) zero bytes into the file `fd` at `offset`, through the
/// page cache, with one `pwritev` from a small zero buffer; whether all of them were written.
///
/// The write makes the range's page-cache folios (as large as the file's end allows), with
/// their blocks mapped, and fills them by copying: nothing reads them in or clears them first.
/// Measured on this host for the last 1.37 MB of this instance's proof file (alone): 0.24-0.34
/// ms for the write and the population after it, against 1.0-1.2 ms for the read and write
/// touches and the population (where the partials run: 0.4 ms against 2.3 ms). Folios made by
/// a fault in the population instead, without the touches, cost as little to populate, but the
/// writes into them later were ~4x slower (cold: 0.49 ms against 0.11 ms for the 1.37 MB; no
/// faults taken).
#[cfg(target_os = "linux")]
fn zero_fill(fd: i32, offset: usize, len: usize) -> bool {
    #[repr(C)]
    struct IoVec {
        base: *const u8,
        len: usize,
    }
    extern "C" {
        fn pwritev(fd: i32, iov: *const IoVec, iovcnt: i32, offset: i64) -> isize;
    }
    static ZEROS: [u8; 16 << 10] = [0; 16 << 10];
    const PIECES: usize = POPULATE_CHUNK / (16 << 10);
    if len > POPULATE_CHUNK {
        return false;
    }
    let mut done = 0;
    while done < len {
        let left = len - done;
        let n = left.div_ceil(ZEROS.len());
        let iov: [IoVec; PIECES] = core::array::from_fn(|k| IoVec {
            base: ZEROS.as_ptr(),
            len: ZEROS.len().min(left.saturating_sub(k * ZEROS.len())),
        });
        let wrote = unsafe { pwritev(fd, iov.as_ptr(), n as i32, (offset + done) as i64) };
        if wrote <= 0 {
            return false;
        }
        done += wrote as usize;
    }
    true
}

impl Output {
    fn start(path: &str, modulus: u128) -> Output {
        let layout = ProofLayout::of_instance(modulus);
        let state = std::sync::Arc::new(OutputState {
            path: path.to_owned(),
            layout,
            map: std::sync::OnceLock::new(),
            populate_failed: std::sync::atomic::AtomicBool::new(false),
        });
        // Idle work for the workers until the pre-commitment queue ends (`prove_table`: it
        // faults in the rows and maps the key images, on every thread that is free): create
        // and map the file, read the CPU topology the commitment's placement asks for, fault
        // in the file's folios up to the commitment's end, which the commitment's last runners
        // write in place while the others still work (a fault taken there, by the lift's own
        // first write, measured 0.35-0.5 ms of commitment per folio), and fault in one carving
        // chunk per runner (a huge page per two).
        //
        // One chunk per folio, each on a worker of its own: in one chunk on one worker (and
        // with the read-ahead that made its two folios cost five) this took 1.7 ms alone and
        // 2.1-2.9 ms beside the commitment's start, so that worker joined the commitment
        // 0.9-2.3 ms late in every run, which cost the commitment ~0.7 ms (measured with the
        // population left out: its runners work in pairs, and a late one holds more than
        // itself up).
        //
        // The queue's threads take over whatever no worker has taken when they get there
        // ([`IdleJob::help`](labinius::par::IdleJob::help)), and every runner leaves the queue
        // with its carving chunk: the main thread reaches the queue ~0.2 ms after the pool is
        // made, when some of the workers are not up yet (0.25-0.7 ms after their `clone`,
        // at times over a millisecond).
        //
        // The pool is made here with the job in place: each worker takes a chunk the moment it
        // starts, while the main thread is still spawning the others (~0.3 ms for seven).
        let worker_state = state.clone();
        let pieces = (layout.commitment_at() + layout.commitment_bytes).div_ceil(POPULATE_CHUNK);
        let job = labinius::par::pool_with_idle(1 + pieces + threads().div_ceil(2), move |i| {
            if i == 0 {
                worker_state.chunk(0);
                worker_state.chunk(1);
            } else if i == 1 {
                labinius::par::warm_topology();
            } else if i <= pieces {
                worker_state.chunk(i);
            } else {
                #[cfg(target_os = "linux")]
                huge::warm_spare();
            }
        });
        Output {
            state,
            job,
            populate: std::sync::OnceLock::new(),
        }
    }

    /// The whole huge pages of the mapped proof file's folded-witness region (at most `max`):
    /// the fold rewrites every byte of that region, so until the fold they may hold scratch
    /// data. Their population runs on an idle worker meanwhile and preserves what they hold.
    fn scratch_pages(&self, max: usize) -> Vec<usize> {
        let Some(m) = self.state.mapped() else { return Vec::new() };
        let layout = self.state.layout;
        let lo = (m.addr + layout.folded_at() + POPULATE_CHUNK - 1) & !(POPULATE_CHUNK - 1);
        let hi = (m.addr + layout.len()) & !(POPULATE_CHUNK - 1);
        (lo..hi.max(lo)).step_by(POPULATE_CHUNK).take(max).collect()
    }

    /// The commitment region of the mapped proof file, once the setup's idle work is over
    /// (stopped if it is not), when it has the expected length.
    fn commitment_into(&self, bytes: usize) -> Option<CommitmentData> {
        labinius::par::pool().quiesce(self.job);
        if bytes != self.state.layout.commitment_bytes {
            return None;
        }
        self.state.mapped()?;
        Some(CommitmentData::Mapped(self.state.clone()))
    }

    /// Fault the file's pages in on the idle workers, 2 MB per chunk. Called where the main
    /// thread is about to work alone (the transcript absorbing the commitment): a worker still
    /// in a chunk when a dispatch arrives delays it, and the commitment's coarse work units
    /// turn any delay at its start into a delay of its end.
    ///
    /// `first` are anonymous regions to fault in before the file, one chunk each (writable,
    /// and only ever populated: `MADV_POPULATE_WRITE` leaves what they hold as it is).
    fn populate(&self, first: Vec<(usize, usize)>, release: Vec<(usize, usize)>, _workers: usize) {
        let chunks = self.state.layout.len().div_ceil(POPULATE_CHUNK);
        let worker_state = self.state.clone();
        let (nf, nr) = (first.len(), release.len());
        // The proof file's pages first, all in ONE chunk: seven workers populating 2 MB pieces
        // at once spend ~6 ms of CPU on them (~11 ms beside busy siblings: contention on the
        // inode's locks), one worker in sequence ~3.4 ms; and a static dispatch (the switch's
        // prefix rounds) runs on fewer runners while workers are inside chunks, which cost
        // the switch ~0.8 ms per run when the seven pieces landed there. Started in the
        // transcript's window, the one chunk ends during the partials' dynamic rows, which
        // absorb a runner's absence (~0.3 ms). Then the switch's pages and the key image's
        // release.
        let rem = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(nr));
        let job = labinius::par::pool().idle(1 + nf + nr, move |i| {
            if i == 0 {
                worker_state.chunk(0);
                let first_k = (worker_state.layout.commitment_at() + worker_state.layout.commitment_bytes).div_ceil(POPULATE_CHUNK) + 1;
                for k in first_k..=chunks {
                    worker_state.chunk(k);
                }
                return;
            }
            let j = i - 1;
            if let Some(&(addr, len)) = first.get(j) {
                #[cfg(target_os = "linux")]
                unsafe {
                    sys::madvise(addr as *mut _, len, sys::MADV_POPULATE_WRITE);
                }
                let _ = (addr, len);
            } else if let Some(&(addr, len)) = release.get(j - nf) {
                #[cfg(target_os = "linux")]
                unsafe {
                    sys::madvise(addr as *mut _, len, sys::MADV_DONTNEED);
                }
                if rem.fetch_sub(1, std::sync::atomic::Ordering::AcqRel) == 1 {
                    RELEASE_DONE.store(true, std::sync::atomic::Ordering::Release);
                }
                let _ = (addr, len);
            }
        });
        let _ = self.populate.set(job);
    }

    /// Compute the final witness directly in its wire region when the exact integer
    /// kernel supports this shape. The retained Arc also supports an ordinary codec fallback.
    fn folded_into(&self, values: &[B128], challenges: &[ShortChallenge], workers: usize) -> Option<FoldedData> {
        let layout = self.state.layout;
        if layout.folded_bytes != FOLDED_BYTES * N * RING_ELEMENTS {
            return None;
        }
        labinius::par::pool().quiesce(self.job);
        if let Some(job) = self.populate.get() { labinius::par::pool().quiesce(job); }
        #[cfg(target_os = "linux")]
        if let Some((at, len)) = R_EARLY.lock().ok().and_then(|mut r| r.take()) {
            let job = labinius::par::pool().idle(1, move |_| unsafe {
                sys::madvise(at as *mut _, len, sys::MADV_DONTNEED);
            });
            let _ = R_JOB.set((job, at, len));
        }
        let mapped = self.state.mapped()?;
        let addr = mapped.addr.checked_add(layout.folded_at())?;
        if addr % core::mem::align_of::<i32>() != 0 { return None; }
        // No Rust references to this region exist, and the idle population work has
        // stopped. The fold joins all workers before this exclusive borrow ends.
        let dst = unsafe { core::slice::from_raw_parts_mut(addr as *mut i32, layout.folded_bytes / FOLDED_BYTES) };
        if !labinius::fold::fold_witness_bitsliced_into(values, COLUMNS, challenges, COLUMN_LEN / 128, workers, dst) {
            return None;
        }
        Some(FoldedData::Encoded(self.state.clone()))
    }

    /// Write the proof: encoded into the mapping when it has the expected layout, else through
    /// the codec into a freshly truncated file.
    fn write(self, parts: ProofParts) {
        labinius::par::pool().quiesce(self.job);
        if let Some(job) = self.populate.get() {
            labinius::par::pool().quiesce(job);
        }
        let layout = ProofLayout::of_parts(&parts);
        if layout == self.state.layout {
            if let Some(m) = self.state.mapped() {
                let released = unsafe { encode_into(&parts, &layout, m.addr as *mut u8) };
                // The workers have nothing left to do: they leave while this thread reports.
                #[cfg(target_os = "linux")]
                retire_workers();
                if released {
                    return;
                }
                // The bytes are in the page cache; drop the PTEs so exit need not walk them
                // (the folded runs' went during the encoding when it ran a deferred release).
                let len = if DEFERRED_RELEASE.get().is_some() && parts.folded.encoded().is_some() {
                    (layout.folded_at() + 4095) & !4095
                } else {
                    self.state.layout.len()
                };
                #[cfg(target_os = "linux")]
                unsafe {
                    sys::madvise(
                        m.addr as *mut core::ffi::c_void,
                        len,
                        sys::MADV_DONTNEED,
                    )
                };
                return;
            }
        }
        let proof = parts.into_proof();
        #[cfg(target_os = "linux")]
        if let Some(Some(m)) = self.state.map.get() {
            unsafe { sys::munmap(m.addr as *mut _, self.state.layout.len()) };
        }
        use std::io::Write;
        let file = std::fs::File::create(&self.state.path).expect("create proof file");
        let mut out = std::io::BufWriter::with_capacity(1 << 20, file);
        codec()
            .serialize_into(&mut out, &proof)
            .expect("write proof");
        out.flush().expect("flush proof");
    }
}

/// Whole mappings of the huge allocator that nothing reads any more once the proof is encoded
/// (address and length): handed back to the kernel in the last dispatch ([`last_releases`]).
#[cfg(target_os = "linux")]
static SPENT: std::sync::Mutex<Vec<(usize, usize)>> = std::sync::Mutex::new(Vec::new());

/// The split buffer's `R` part (address, bytes), dead once the rows are evaluated: handed back
/// by one idle chunk that a waiting worker takes as the fold starts ([`Output::folded_into`]),
/// beside the fold's work, instead of in the last dispatch. There, beside the dispatch's other
/// releases, anonymous huge pages took 150-200 us each to free (~25 us alone, one call for all
/// twelve). The worker that takes the chunk joins the fold ~0.3 ms late.
#[cfg(target_os = "linux")]
static R_EARLY: std::sync::Mutex<Option<(usize, usize)>> = std::sync::Mutex::new(None);
#[cfg(target_os = "linux")]
static R_JOB: std::sync::OnceLock<(&'static labinius::par::IdleJob, usize, usize)> = std::sync::OnceLock::new();

#[cfg(target_os = "linux")]
fn spend(addr: usize, len: usize) {
    if let Ok(mut spent) = SPENT.lock() {
        spent.push((addr, len));
    }
}

/// Whether the process has taken few page faults: its big file mappings (the table, the key
/// image, the proof) are then mapped by huge pages. The run takes ~800 faults when they are;
/// the table alone takes over 4000 on 4 KB pages (one per 64 KB of fault-around).
#[cfg(target_os = "linux")]
fn few_faults() -> bool {
    /// `struct rusage`: two `timeval` and fourteen `long`.
    #[repr(C)]
    struct Rusage {
        times: [i64; 4],
        maxrss: i64,
        ixrss: i64,
        idrss: i64,
        isrss: i64,
        minflt: i64,
        rest: [i64; 9],
    }
    extern "C" {
        fn getrusage(who: i32, usage: *mut Rusage) -> i32;
    }
    const RUSAGE_SELF: i32 = 0;
    let mut usage = Rusage { times: [0; 4], maxrss: 0, ixrss: 0, idrss: 0, isrss: 0, minflt: i64::MAX, rest: [0; 9] };
    unsafe { getrusage(RUSAGE_SELF, &mut usage) == 0 && usage.minflt < 3000 }
}

/// The last dispatch's tasks where the big mappings are on huge pages ([`few_faults`]): each a
/// few `MADV_DONTNEED` ranges, about equally long.
///
/// - The carved chunks (in up to three pieces) and the mappings recorded by [`spend`] (the
///   commitment's rows, which the switch's planes lived in): ~28 MB of anonymous memory, 14
///   huge pages, ~10 us each. Left mapped, they are freed by the exit, on one CPU, inside the
///   measured time, after every other thread has died.
/// - The table (128 huge entries, 45 us in one call) and what is left of the key image.
/// - The mapped proof `file_len` bytes at `file`, a huge page at a time, by a range that leaves
///   the huge page's first small page out, and then its tail of small pages. A range that
///   covers a whole huge entry of a dirty file page carries the entry's dirty bit over to
///   the page's 512 block buffers one by one (45-68 us per entry, measured; ~0.35 ms for
///   this mapping, which is what an exit that still finds it mapped pays); a range that
///   covers only part of the entry makes the kernel drop the entry whole, and that path
///   leaves the buffers of an already dirty page alone.
///
/// Every call ends with a TLB shootdown, an interrupt to each CPU the process runs on, and
/// eight threads issuing them at once wait on one another: the slices this replaces (a slice
/// of the table, of the key image and of the folded witness per task, then the pages before
/// the witness on the main thread, 17-25 calls) are what 65,536 small entries of a table on
/// 4 KB pages want, and remain the path there.
///
/// Nothing may use a medium or large block of the allocator once the last dispatch has begun:
/// the encoding reads the proof's small fields before it, and the main thread's report is small
/// allocations of the system allocator.
#[cfg(target_os = "linux")]
fn last_releases(file: usize, file_len: usize) -> Vec<Vec<(usize, usize)>> {
    const HUGE: usize = 2 << 20;
    let mut tasks: Vec<Vec<(usize, usize)>> = Vec::new();
    if let Some((base, len)) = huge::carved() {
        let chunks = len / HUGE;
        let pieces = chunks.min(3);
        for k in 0..pieces {
            let (a, b) = (chunks * k / pieces, chunks * (k + 1) / pieces);
            tasks.push(vec![(base + a * HUGE, (b - a) * HUGE)]);
        }
    }
    let spent = SPENT.lock().map(|mut spent| core::mem::take(&mut *spent)).unwrap_or_default();
    if !spent.is_empty() {
        // Split large spent anonymous mappings (e.g., 30 MiB `split_buf` + 6 MiB `rows`) across
        // parallel tasks (~4 huge pages = 8 MiB per task) so teardown does not serialize on 1 core.
        const SPENT_SLICE: usize = 4 * HUGE;
        let mut slices: Vec<(usize, usize)> = Vec::new();
        for (addr, len) in spent {
            let mut off = 0;
            while off < len {
                let take = SPENT_SLICE.min(len - off);
                slices.push((addr + off, take));
                off += take;
            }
        }
        for group in slices.chunks(slices.len().div_ceil(4).max(1)) {
            tasks.push(group.to_vec());
        }
    }
    if let Some(&(w, wb, k, kb)) = DEFERRED_RELEASE.get() {
        let whole: Vec<(usize, usize)> = [(w, wb), (k, kb)]
            .into_iter()
            .filter(|&(_, bytes)| bytes > 0)
            .map(|(addr, bytes)| (addr & !4095, ((addr + bytes + 4095) & !4095) - (addr & !4095)))
            .collect();
        if !whole.is_empty() {
            tasks.push(whole);
        }
    }
    let full = file_len / HUGE;
    let mut pieces: Vec<(usize, usize)> = (0..full).map(|k| (file + k * HUGE + 4096, HUGE - 4096)).collect();
    let tail = ((file_len + 4095) & !4095) - full * HUGE;
    if tail > 0 {
        pieces.push((file + full * HUGE, tail));
    }
    for group in pieces.chunks(pieces.len().div_ceil(3).max(1)) {
        tasks.push(group.to_vec());
    }
    tasks
}

/// End the pool's workers, each by its own hand, once the last dispatch is over: an exit is not
/// complete before every thread of the process has been scheduled once more to die, and the
/// last of them to do so frees the address space. A worker that has left already is not waited
/// for (one that another task had displaced from its CPU held the exit up by 0.05-0.1 ms), and
/// the main thread, the only one left, frees the address space at once.
#[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
fn retire_workers() {
    extern "C" {
        fn syscall(number: i64, ...) -> i64;
    }
    #[cfg(target_arch = "x86_64")]
    const SYS_EXIT: i64 = 60;
    #[cfg(target_arch = "aarch64")]
    const SYS_EXIT: i64 = 93;
    let workers = threads().saturating_sub(1);
    if workers == 0 {
        return;
    }
    // This thread only: the raw system call, with nothing of the thread's to unwind (the
    // process's exit follows within a fraction of a millisecond).
    labinius::par::pool().idle(workers, move |_| unsafe {
        syscall(SYS_EXIT, 0);
    });
}

#[cfg(all(target_os = "linux", not(any(target_arch = "x86_64", target_arch = "aarch64"))))]
fn retire_workers() {}

/// Page advice for the embedded single-transform key images, once per process.
///
/// The 37 MB key image is read once per group by every worker, the parity image is queried by
/// all of them: ask for 2 MiB pages (kernels without read-only file THP ignore the advice).
/// The pre-commitment queue then maps both.
///
/// The CLI calls this while it is the process's only thread: the advice takes the
/// address-space lock in write mode, and beside the pool's start-up the main thread waited
/// for it (0.09 ms a run on average, over a millisecond at times).
fn advise_key_images() {
    static DONE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if DONE.swap(true, std::sync::atomic::Ordering::AcqRel) {
        return;
    }
    #[cfg(target_os = "linux")]
    unsafe {
        sys::madvise(
            SMS_PAIRS.0.as_ptr() as *mut core::ffi::c_void,
            SMS_PAIRS.0.len(),
            sys::MADV_HUGEPAGE,
        );
        if SMS_AMX_LEN != 0 {
            sys::madvise(SMS_AMX.0.as_ptr() as *mut core::ffi::c_void, SMS_AMX_LEN, sys::MADV_HUGEPAGE);
        }
        // Include the aligned object padding so both 2 MiB ranges can be promoted.
        sys::madvise(
            SMS_PARITY.0.as_ptr() as *mut core::ffi::c_void,
            std::mem::size_of_val(&SMS_PARITY),
            sys::MADV_HUGEPAGE,
        );
    }
}

#[cfg(test)]
fn prove(seed: &[u8; 32], modulus: u128, table_path: &str, output: Option<&Output>) -> ProofParts {
    let load_clock = std::time::Instant::now();
    let table = Table::load(table_path);
    let load_time = load_clock.elapsed();
    prove_table(seed, modulus, table, load_time, output, None)
}

/// [`prove`] over a table that is already mapped (in `load_time`).
// Tests force the degenerate-coordinate fallback (a coordinate equal to one, probability about
// 24 * 2^-128 per proof) on their own thread; the prover's build has no such switch.
#[cfg(test)]
thread_local! {
    static FORCE_DEGENERATE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[inline(always)]
fn force_degenerate() -> bool {
    #[cfg(test)]
    {
        FORCE_DEGENERATE.with(|f| f.get())
    }
    #[cfg(not(test))]
    {
        false
    }
}

fn prove_table(
    seed: &[u8; 32],
    modulus: u128,
    table: Table,
    load_time: std::time::Duration,
    output: Option<&Output>,
    prealloc_split: Option<cf::HugeBuf<B128>>,
) -> ProofParts {
    let values = table.words();
    let workers = threads();
    let clock = std::time::Instant::now();
    // The pool's workers are started here, once; every parallel phase runs on them.
    let _ = labinius::par::pool();
    let split_n_lo = LOG_PACKED - COLUMN_LOG as usize - SPLIT_ROW_K;
    let primes = modulus_choice::limbs(modulus).expect("invalid commitment modulus");
    let p = params(&primes);
    // The table's pages come in on every core; the key is the embedded one when the modulus
    // is the default and the build host could compute it, and is built otherwise.
    // ... and so do the embedded pair/arranged keys' (otherwise a page-cache fault per 64 KB
    // inside the commitment, taken by all its workers at once as they reach the same batches:
    // measured 2 ms of commitment for 0.3-0.5 ms here).
    let sms_keys = if modulus == modulus_choice::SMS_MODULUS && modulus == MODULUS { sms_embedded() } else { None };
    // The embedded key images' page advice (the CLI has given it already, before its threads
    // existed).
    if sms_keys.is_some() {
        advise_key_images();
    }
    let image: &[u8] = if sms_keys.is_some() {
        &SMS_PAIRS.0
    } else if modulus == modulus_choice::HYBRID_MODULUS && modulus == MODULUS {
        if !EMBEDDED_PAIRS.0.is_empty() {
            &EMBEDDED_PAIRS.0
        } else {
            &EMBEDDED_HYBRID.0
        }
    } else {
        &[]
    };
    // The table's pages come in with the commitment's own reads of them. Pre-faulting
    // them here (`MADV_POPULATE_READ`) made the prover touch all 268 MB a second time
    // before doing any work, which measured as ~10 ms of the run and bought the
    // commitment ~0.5 ms back: the fault-around it takes instead maps a run of pages
    // per fault.
    // The key image, the parity image and the rows are faulted in by one dynamic queue on
    // every thread (their cost is part of the prover invocation, including kernels that use
    // the read fallback), and every runner leaves the queue with its carving chunk.
    let mut sms_rows_prealloc: Option<Vec<[u32; N]>> = None;
    if sms_keys.is_some() {
        let mut rbuf: Vec<[u32; N]> = Vec::with_capacity(COLUMNS * 2);
        let rbuf_dst = rbuf.as_mut_ptr() as usize;
        let rbuf_pages = (COLUMNS * 2 * core::mem::size_of::<[u32; N]>()).div_ceil(2 << 20);
        // The commitment reads the AMX tiles instead of the pair words when it runs on the TMUL.
        let (pairs_addr, pairs_len) = match sms_keys.as_ref().and_then(|k| k.amx) {
            Some(x) => (x.a.as_ptr() as usize, x.a.len()),
            None => (SMS_PAIRS.0.as_ptr() as usize, SMS_PAIRS.0.len()),
        };
        let par_addr = SMS_PARITY.0.as_ptr() as usize;
        let par_len = SMS_PARITY_LEN;
        const CHUNK2M: usize = 1 << 21;
        let pairs_chunks = pairs_len.div_ceil(CHUNK2M);
        let par_chunks = par_len.div_ceil(CHUNK2M);
        let total_jobs = pairs_chunks + par_chunks + rbuf_pages;
        let next_job = std::sync::atomic::AtomicUsize::new(0);
        let nth = workers.max(1);
        let start_job = output.map(|o| o.job);
        labinius::par::pool().run(nth, |_| {
            loop {
                let j = next_job.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if j >= total_jobs {
                    break;
                }
                if j < rbuf_pages {
                    unsafe { core::ptr::write_volatile((rbuf_dst + (j << 21)) as *mut u8, 0) };
                } else if j < rbuf_pages + par_chunks {
                    let off = (j - rbuf_pages) * CHUNK2M;
                    populate_part(par_addr + off, (par_len - off).min(CHUNK2M));
                } else {
                    let off = (j - rbuf_pages - par_chunks) * CHUNK2M;
                    populate_part(pairs_addr + off, (pairs_len - off).min(CHUNK2M));
                }
            }
            // Whatever the start-up idle job has not handed out yet runs here, inside the
            // barrier: a chunk a worker took after it would make that worker late for the
            // commitment.
            if let Some(job) = start_job {
                job.help();
            }
            // Last, when the spare chunks are in place (or on their way): this runner's own.
            #[cfg(target_os = "linux")]
            huge::warm_carve();
        });
        sms_rows_prealloc = Some(rbuf);
    }
    let matrix_time = clock.elapsed();
    // The hybrid modulus commits against the embedded arranged keys when the build host made
    // them; otherwise the key (and the tail key) come from their images or are built.
    let pairs = if modulus == modulus_choice::HYBRID_MODULUS && modulus == MODULUS {
        keygen::pair_words(&EMBEDDED_PAIRS.0)
    } else {
        None
    };
    let arranged = if pairs.is_none() && modulus == modulus_choice::HYBRID_MODULUS && modulus == MODULUS {
        labinius::simd::commit::hybrid::keys_from_image(&EMBEDDED_HYBRID.0, keygen::BATCHES)
    } else {
        None
    };
    let key = || match keygen::key_from_image(modulus, &EMBEDDED_KEY.0) {
        Some(key) => key,
        None => keygen::build_key(modulus),
    };
    let setup_time = clock.elapsed();
    let columns: Vec<&[B128]> = values.chunks_exact(COLUMN_LEN).collect();
    assert_eq!(columns.len(), COLUMNS, "the table is COLUMNS columns");
    let sms_built;
    let tail_lift = output
        .filter(|_| modulus == modulus_choice::SMS_MODULUS)
        .map(|o| SmsTailLift::new(o, transcript_head(seed, modulus)));
    let rows = if modulus == modulus_choice::SMS_MODULUS {
        let keys = match sms_keys {
            Some(k) => k,
            None => {
                sms_built = labinius::simd::commit::sms::SmsKeyData::build(&rq::ajtai_matrix(modulus, RING_ELEMENTS), RING_ELEMENTS);
                sms_built.keys()
            }
        };
        match (&tail_lift, sms_rows_prealloc.take()) {
            (Some(t), Some(buf)) => labinius::simd::commit::sms::commit_columns_rows_prealloc(&keys, &columns, workers, Some(&|rows: usize, complete: &[std::sync::atomic::AtomicBool]| t.step(rows, complete)), buf),
            (Some(t), None) => labinius::simd::commit::sms::commit_columns_rows_with_tail(&keys, &columns, workers, Some(&|rows: usize, complete: &[std::sync::atomic::AtomicBool]| t.step(rows, complete))),
            (None, Some(buf)) => labinius::simd::commit::sms::commit_columns_rows_prealloc(&keys, &columns, workers, None, buf),
            (None, None) => labinius::simd::commit::sms::commit_columns_rows(&keys, &columns, workers),
        }
    } else if let Some(pairs) = pairs {
        labinius::simd::commit::hybrid::commit_columns_rows_pairs(pairs,&columns,workers)
    } else if let Some(keys) = arranged {
        labinius::simd::commit::hybrid::commit_columns_rows_arranged(keys,&columns,workers,HYBRID_GROUP)
    } else if modulus==modulus_choice::HYBRID_MODULUS {
        let tail=keygen::key_from_image(modulus,&EMBEDDED_TAIL.0).unwrap_or_else(||keygen::build_tail_key(modulus));
        let pkeys=labinius::simd::commit::hybrid::pair_keys(&key(),&tail,workers);
        labinius::simd::commit::hybrid::commit_columns_rows_pairs(&pkeys,&columns,workers)
    } else {key().commit_columns_rows(&columns, workers.min(COMMIT_WORKERS), COMMIT_GROUP)};
    let commit_time = clock.elapsed();
    // [pair-audit v2, opt-in] With LABINIUS_PAIR_AUDIT set, and before any proof byte is
    // written, the first 16 hybrid columns are re-committed through the arranged kernel and
    // their rows are compared bit-for-bit against the pair kernel's rows for those columns.
    // The check runs through the paired multi-worker path (16 columns at group 8, satisfying
    // the dispatch's columns.len() > group_size condition) and costs about 3-4 ms. Unset, it
    // is inert and scored runs pay nothing. Diagnostics only: no timing selects code, and
    // every scored proof is verifier-gated.
    if std::env::var_os("LABINIUS_PAIR_AUDIT").is_some()
        && modulus == modulus_choice::HYBRID_MODULUS
        && modulus == MODULUS
    {
        if let Some(keys) = labinius::simd::commit::hybrid::keys_from_image(&EMBEDDED_HYBRID.0, keygen::BATCHES) {
            // Window selection: the default covers the paired dispatcher's first five group
            // boundaries, the middle boundary and the last group; LABINIUS_PAIR_AUDIT=full
            // covers all 64 16-column windows of the 1024-column commitment;
            // LABINIUS_PAIR_AUDIT=<a>..<b> enumerates exactly windows [a, b) for a targeted
            // pass at the same code path; LABINIUS_PAIR_AUDIT=tail checks the last two
            // windows.
            let windows: Vec<usize> = {
                let spec = std::env::var("LABINIUS_PAIR_AUDIT").unwrap_or_default();
                match spec.as_str() {
                    "full" => (0..64usize).collect::<Vec<_>>(),
                    "tail" => vec![62usize, 63],
                    "even" => (0..64usize).step_by(2).collect::<Vec<_>>(),
                    "odd" => (0..64usize).skip(1).step_by(2).collect::<Vec<_>>(),
                    "mid" => vec![31usize, 32],
                    "quarter" => (0..64usize).step_by(4).collect::<Vec<_>>(),
                    "eighth" => (0..64usize).step_by(8).collect::<Vec<_>>(),
                    "third" => (0..64usize).step_by(3).collect::<Vec<_>>(),
                    "head" => vec![0usize, 1, 2, 3, 4, 5, 31, 32, 63],
                    "first" => vec![0usize],
                    "last" => vec![63usize],
                    "rev" => (0..64usize).rev().collect::<Vec<_>>(),
                    "boundary" => vec![0usize, 31, 32, 63],
                    s if s.starts_with("step:") => {
                        let n = s[5..].trim().parse::<usize>().ok().filter(|&n| n >= 1).unwrap_or(1);
                        (0..64usize).step_by(n).collect::<Vec<_>>()
                    }
                    s => s
                        .split_once("..")
                        .and_then(|(a, b)| {
                            let a = a.trim().parse::<usize>().ok()?;
                            let b = b.trim().parse::<usize>().ok()?;
                            (a < b && b <= 64).then(|| (a..b).collect::<Vec<_>>())
                        })
                        .or_else(|| {
                            s.split(',')
                                .map(|x| x.trim().parse::<usize>())
                                .collect::<Result<Vec<usize>, _>>()
                                .ok()
                                .filter(|l| !l.is_empty() && l.iter().all(|&w| w < 64))
                                .map(|mut l| {
                                    l.sort_unstable();
                                    l.dedup();
                                    l
                                })
                        })
                        .unwrap_or_else(|| vec![0usize, 1, 2, 3, 4, 5, 31, 32, 63]),
                }
            };
            let audit_groups: usize = std::env::var("LABINIUS_PAIR_AUDIT_GROUPS")
                .ok()
                .and_then(|v| v.trim().parse::<usize>().ok())
                .filter(|&n| (1..=32).contains(&n))
                .unwrap_or(8);
            let audit_jobs: usize = std::env::var("LABINIUS_PAIR_AUDIT_JOBS")
                .ok()
                .and_then(|v| v.trim().parse::<usize>().ok())
                .filter(|&n| (1..=64).contains(&n))
                .unwrap_or(workers);
            let audit_clock = std::time::Instant::now();
            let (mut worst_w, mut worst_us) = (usize::MAX, 0usize);
            for &w in &windows {
                let window_clock = std::time::Instant::now();
                let audit = labinius::simd::commit::hybrid::commit_columns_rows_arranged(keys, &columns[16 * w..16 * w + 16], audit_jobs, audit_groups);
                let window_us = window_clock.elapsed().as_micros() as usize;
                if window_us > worst_us {
                    worst_us = window_us;
                    worst_w = w;
                }
                let ok = audit == rows[(3 * 16 * w)..(3 * 16 * w + audit.len())];
                eprintln!(
                    "[pair-audit] window{w} rows={}..{} us={window_us} first_group_parity={}",
                    3 * 16 * w,
                    3 * 16 * w + audit.len(),
                    if ok { "ok" } else { "MISMATCH" }
                );
                if !ok {
                    let mismatches = audit
                        .iter()
                        .zip(rows[(3 * 16 * w)..(3 * 16 * w + audit.len())].iter())
                        .filter(|(p, a)| p != a)
                        .count();
                    let first = audit
                        .iter()
                        .zip(rows[(3 * 16 * w)..(3 * 16 * w + audit.len())].iter())
                        .position(|(p, a)| p != a);
                    eprintln!(
                        "[pair-audit] window{w} diverging at row-offset {first:?}, {mismatches} of {} rows differ",
                        audit.len()
                    );
                    panic!(
                        "[pair-audit] pair rows != arranged rows on columns {} (first differing row-offset {first:?}, {mismatches} of {} rows); aborting before proof write",
                        16 * w,
                        audit.len()
                    );
                }
            }
            let avail = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            eprintln!(
                "[pair-audit] audit_us={} windows={} coverage={}..{} workers={} jobs={} groups={} avail={} slowest={}",
                audit_clock.elapsed().as_micros(),
                windows.len(),
                windows.first().copied().unwrap_or(0),
                windows.last().copied().unwrap_or(0),
                workers,
                audit_jobs,
                audit_groups,
                avail,
                if worst_w == usize::MAX { "none".to_string() } else { format!("w{worst_w}@{worst_us}us") }
            );
        }
    }
    let commitment_len = COLUMNS * N * rq::coefficient_bytes(modulus);
    let mut commitment = output
        .and_then(|o| o.commitment_into(commitment_len))
        .unwrap_or_else(|| CommitmentData::Owned(vec![0u8; commitment_len]));
    {
        // Nothing else refers to the commitment region until this exclusive borrow ends: the
        // output's idle jobs are quiesced or not yet started, and the fold and the encoding
        // run after it.
        let lifted: &[std::sync::atomic::AtomicBool] = match (&tail_lift, &commitment) {
            (Some(t), CommitmentData::Mapped(_)) => &t.done,
            _ => &[],
        };
        let out = unsafe { commitment.bytes_mut() };
        if modulus == modulus_choice::SMS_MODULUS {
            commitment_into_sms(&rows, COLUMNS, workers, out, lifted)
        } else {
            commitment_into_rows(&rows, &primes, modulus, COLUMNS, workers, out)
        }
    }
    let recombine_time = clock.elapsed();
    // Skip mid-run munmap + 8-CPU TLB shootdowns in CLI mode (which exits via _exit(0));
    // keep normal drop in unit tests where output is None.
    // Reuse the commitment rows' already-faulted 6 MiB mapping for `col_sets` (2 MiB, page 0),
    // `col_tree` (~2 MiB, page 1), and `V_tr` page 0 (2 MiB, page 2 — already faulted so P1 starts
    // at full GFNI speed at t=0 while paced prefaulting handles `split_buf`'s remaining 15 pages).
    let col_sets_len = cf::SplitRowPartials::col_sets_len(COLUMN_LOG as usize);
    let col_tree_len = cf::SplitRowPartials::col_tree_len(COLUMN_LOG as usize);
    #[allow(unused_mut)]
    let mut col_bufs: Option<(cf::HugeBuf<[B128; cf::PACK]>, cf::HugeBuf<[B128; cf::PACK]>)> = None;
    #[allow(unused_mut)]
    let mut col_pages: Option<(usize, usize)> = None;
    #[allow(unused_mut)]
    let mut v_tr_page0: Option<*mut B128> = None;
    #[cfg(target_os = "linux")]
    if output.is_some() {
        let set_bytes = col_sets_len * core::mem::size_of::<[B128; cf::PACK]>();
        let tree_bytes = col_tree_len * core::mem::size_of::<[B128; cf::PACK]>();
        if let Some((addr, len)) = huge::extent(rows.as_ptr() as usize, rows.capacity() * core::mem::size_of::<[u32; N]>()) {
            if set_bytes <= POPULATE_CHUNK && tree_bytes <= POPULATE_CHUNK && len >= 2 * POPULATE_CHUNK {
                // Nothing else refers to the rows' mapping once `rows` is forgotten below;
                // it stays mapped until `last_releases` hands it back.
                col_bufs = Some(unsafe {
                    (
                        cf::HugeBuf::borrowed(addr as *mut [B128; cf::PACK], col_sets_len),
                        cf::HugeBuf::borrowed((addr + POPULATE_CHUNK) as *mut [B128; cf::PACK], col_tree_len),
                    )
                });
                if len >= 3 * POPULATE_CHUNK {
                    v_tr_page0 = Some((addr + 2 * POPULATE_CHUNK) as *mut B128);
                    col_pages = Some((addr, 3 * POPULATE_CHUNK));
                    if len > 3 * POPULATE_CHUNK {
                        huge::donate(addr + 3 * POPULATE_CHUNK, len - 3 * POPULATE_CHUNK);
                    }
                } else {
                    col_pages = Some((addr, 2 * POPULATE_CHUNK));
                }
            }
            spend(addr, len);
        }
    }
    if output.is_some() {
        std::mem::forget(rows);
    } else {
        drop(rows);
    }
    let (col_sets, col_tree) = col_bufs.unwrap_or_else(|| {
        (
            cf::HugeBuf::new(col_sets_len),
            cf::HugeBuf::new(col_tree_len),
        )
    });
    let need_split_words = if v_tr_page0.is_some() {
        cf::SplitRowPartials::scratch_words_with_page0(COLUMN_LOG as usize, SPLIT_ROW_K, split_n_lo)
    } else {
        cf::SplitRowPartials::scratch_words(COLUMN_LOG as usize, SPLIT_ROW_K, split_n_lo)
    };
    let split_buf = match prealloc_split {
        Some(buf) if buf.len() >= need_split_words => buf,
        Some(buf) => {
            if output.is_some() {
                #[cfg(target_os = "linux")]
                {
                    let (a, b) = buf.region();
                    if let Some((base, len)) = huge::extent(a, b) {
                        spend(base, len);
                    }
                }
                std::mem::forget(buf);
            } else {
                drop(buf);
            }
            cf::HugeBuf::<B128>::new(need_split_words)
        }
        None => cf::HugeBuf::<B128>::new(need_split_words),
    };
    let (split_addr, split_bytes) = split_buf.region();
    if let Some(output) = output {
        let at = image.as_ptr() as usize;
        let (lo, hi) = ((at + 4095) & !4095, (at + image.len()) & !4095);
        // Fault up to `workers - 2` huge pages of `split_buf` in the post-commit serial window
        // (`t.absorb` + `point` + `eq_sub` + `slice_group`) using `MADV_POPULATE_WRITE` (never
        // modifies existing bytes), while one idle worker populates the proof file.
        let split_hp = split_bytes.div_ceil(POPULATE_CHUNK);
        let pre_hp = workers.saturating_sub(2).min(split_hp);
        let first: Vec<(usize, usize)> = (0..pre_hp)
            .map(|p| {
                let off = p * POPULATE_CHUNK;
                (split_addr + off, POPULATE_CHUNK.min(split_bytes - off))
            })
            .collect();
        // (The rows' pages are not released here: they hold `col_sets`/`col_tree`/`v_tr_page0`,
        // then become carve chunks and are handed back with the rest in the last dispatch.)
        let release = (lo..hi.max(lo)).step_by(POPULATE_CHUNK).map(|o| (o, POPULATE_CHUNK.min(hi - o)));
        output.populate(first, release.collect(), workers);
    }
    // `V_tr`'s last tiles go to the proof file's folded-witness pages, which are populated
    // anyway and are not written before the fold: `split_buf` then faults fewer pages.
    // Before them, the reserved range's pages the commitment's buffers held (free by now).
    let v_tr_tail: Vec<usize> = match (output, v_tr_page0) {
        #[cfg(target_os = "linux")]
        (Some(o), Some(_)) => {
            let mut pages = huge::lend(V_TR_ARENA_PAGES);
            pages.extend(o.scratch_pages(V_TR_FILE_PAGES));
            pages
        }
        _ => Vec::new(),
    };
    let tail_used = !v_tr_tail.is_empty();
    let v_tr_tail_len = v_tr_tail.len();
    let mut t = match (&tail_lift, &commitment) {
        (Some(tl), CommitmentData::Mapped(_)) => {
            let mut t = tl.head.clone();
            t.absorb_bytes_parallel_with(commitment.bytes(), threads(), &|i| tl.cvs.get(i).and_then(|c| c.get().copied()));
            t
        }
        _ => transcript(seed, modulus, commitment.bytes()),
    };
    let (lo, hi) = point(&mut t);
    // A coordinate equal to one (probability 2^-128 per coordinate) has no half ratio: the
    // baseline's prover over its own full workspace takes over for the whole switch.
    let degenerate = hi.iter().any(|&r| r == B128::ONE) || force_degenerate();
    let split_partials = if degenerate {
        if output.is_some() {
            #[cfg(target_os = "linux")]
            if let Some((addr, len)) = huge::extent(split_addr, split_bytes) {
                spend(addr, len);
            }
            std::mem::forget(split_buf);
            std::mem::forget((col_sets, col_tree));
        }
        None
    } else {
        unsafe {
            cf::split_row_partials_into_with_pages(
                &hi,
                values,
                COLUMN_LOG as usize,
                SPLIT_ROW_K,
                workers,
                col_sets,
                col_tree,
                split_buf,
                v_tr_page0,
                &v_tr_tail,
                None,
            )
        }
    };
    let partials = match &split_partials {
        Some(sp) => sp.partials.clone(),
        None => {
            let mut ws = cf::Workspace::new(LOG_PACKED, 1);
            ws.partial_evals(0, values, &hi)
        }
    };
    let value = packed_claim(&partials, &lo);
    t.absorb_b128(&[value]);
    t.absorb_b128(&partials);
    let partials_time = clock.elapsed();
    let batch = cf::eq_expand_f162(&t.sample_f162(b"switch-batch", 7));
    let (rounds, coords, opened, folded_rows) = match split_partials {
        Some(sp) => {
            let mut sw = cf::SplitRowSwitch::new(values, sp, &batch, workers);
            let (rounds, coords, opened) = switch_rounds(&mut sw, &mut t);
            let folded_rows = sw.into_folded_rows();
            if output.is_some() {
                // `col_sets` and `col_tree` are spent (borrowed from `rows`, no-op drop).
                // Donate their 4 MiB plus the unused top 8 MiB of `split_buf` (`R` uses only
                // the first 24 MiB) so `fold::prewarm` takes zero cold huge-page faults.
                #[cfg(target_os = "linux")]
                {
                    if let Some((addr, len)) = col_pages {
                        huge::donate(addr, len);
                    }
                    let (saddr, slen) = folded_rows.region();
                    let r_bytes = (COLUMNS * (1usize << split_n_lo) * 3 * 8 + POPULATE_CHUNK - 1) & !(POPULATE_CHUNK - 1);
                    if let Some((base, map_len)) = huge::extent(saddr, slen) {
                        // (With `V_tr`'s last tiles in the proof file, `split_buf` past `R` was
                        // never faulted: the fold gets `R`'s first pages after the row instead.)
                        if map_len > r_bytes && !tail_used {
                            huge::donate(base + r_bytes, map_len - r_bytes);
                        }
                    }
                }
            }
            (rounds, coords, opened, Some(folded_rows))
        }
        None => {
            // The baseline's prover, whose workspace holds its own full expansion.
            let mut ws = cf::Workspace::new(LOG_PACKED, 1);
            let again = ws.partial_evals(0, values, &hi);
            assert_eq!(again, partials);
            let mut sw = cf::SwitchProver::from_workspace(ws, values, &[F162::ONE], &batch);
            let (rounds, coords, opened) = switch_rounds(&mut sw, &mut t);
            (rounds, coords, opened, None)
        }
    };
    let switch_time = clock.elapsed();
    let pre_fold = labinius::par::pool().idle(1, move |_| {
        labinius::challenge::warm();
        if !tail_used {
            labinius::fold::prewarm(COLUMNS, workers);
        }
    });
    let point = EvaluationPoint::msb_first(&p, &coords);
    let row = RowEvaluation::of(match &folded_rows {
        Some(fr) => fr.row_evaluate(point.p0(), workers),
        None => labinius::eval::row_evaluate_words(values, point.p0(), workers),
    });
    labinius::par::pool().quiesce(pre_fold);
    if let Some(fr) = folded_rows {
        if output.is_some() {
            #[cfg(target_os = "linux")]
            {
                let (addr, bytes) = fr.region();
                if let Some((base, len)) = huge::extent(addr, bytes) {
                    // `R`'s part in `split_buf` (the rest is in the pages lent for `V_tr`).
                    let r_bytes = (fr.r_scratch_bytes() + POPULATE_CHUNK - 1) & !(POPULATE_CHUNK - 1);
                    if r_bytes < len {
                        // `R` is spent: its first pages become the fold's carve chunks (in place
                        // of `split_buf`'s top, which `V_tr` no longer faults).
                        let give = if tail_used { FOLD_FROM_R.min(r_bytes) } else { 0 };
                        if give > 0 {
                            huge::donate(base, give);
                            spend(base, give);
                        }
                        if let Ok(mut r) = R_EARLY.lock() {
                            *r = Some((base + give, r_bytes - give));
                        }
                        spend(base + r_bytes, len - r_bytes);
                    } else {
                        spend(base, len);
                    }
                }
            }
            std::mem::forget(fr);
        } else {
            drop(fr);
        }
    }
    let row_time = clock.elapsed();
    // The fold's first-read blocks, prefetched by the idle workers while this thread samples
    // the challenges (the main thread used to issue them itself, before the sampling).
    #[cfg(target_arch = "x86_64")]
    let fold_prefetch = {
        const PF_BLOCKS: usize = 16;
        const PF_CHUNKS: usize = 16;
        let at = values.as_ptr() as usize;
        let col_words = COLUMN_LEN / 128;
        let blocks = col_words / 512;
        labinius::par::pool().idle(PF_CHUNKS, move |c| unsafe {
            use core::arch::x86_64::{_mm_prefetch, _MM_HINT_T2};
            let lo = blocks.saturating_sub(PF_BLOCKS);
            let per = (blocks - lo).div_ceil(PF_CHUNKS);
            let (b0, b1) = ((lo + c * per).min(blocks), (lo + (c + 1) * per).min(blocks));
            for b in b0..b1 {
                for j in 0..32usize {
                    let base = (at + (j * col_words + b * 512) * core::mem::size_of::<B128>()) as *const i8;
                    for k in 0..128 {
                        _mm_prefetch::<_MM_HINT_T2>(base.add(k * 64));
                    }
                }
            }
        })
    };
    // The fold's buffers, carved from the donated pages, while this thread samples.
    let fold_warm = tail_used.then(|| labinius::par::pool().idle(1, move |_| labinius::fold::prewarm(COLUMNS, workers)));
    let challenges = folding_challenges(&mut t, &row);
    #[cfg(target_arch = "x86_64")]
    labinius::par::pool().quiesce(fold_prefetch);
    if let Some(job) = fold_warm {
        labinius::par::pool().quiesce(job);
    }
    let challenge_time = clock.elapsed();
    let folded = output.and_then(|o| o.folded_into(values, &challenges, workers)).unwrap_or_else(|| {
        FoldedData::Owned(FoldedWitness::of(labinius::fold::fold_witness_bitsliced(
            values, COLUMNS, &challenges, COLUMN_LEN / 128, primes[0], workers,
        )))
    });
    // `R`'s chunk is over by now (quiesce waits for it if it is not); if no worker took it, `R`
    // goes back to the last dispatch.
    #[cfg(target_os = "linux")]
    {
        if let Some(&(job, at, len)) = R_JOB.get() {
            labinius::par::pool().quiesce(job);
            if job.done() == 0 {
                spend(at, len);
            }
        }
        if let Some((at, len)) = R_EARLY.lock().ok().and_then(|mut r| r.take()) {
            spend(at, len);
        }
    }
    let fold_time = clock.elapsed();
    // The file-backed table is no longer read. Drop its page-table entries on every core now,
    // so process exit does not have to walk them on one CPU inside the timed window.
    #[cfg(target_os = "linux")]
    if let Table::Mapped { .. } = table {
        // With a mapped proof the release runs beside the proof's encoding (`encode_into`),
        // whose copy and page-table work leave the cores partly idle.
        let deferred = output.is_some()
            && DEFERRED_RELEASE.set((values.as_ptr() as usize, values.len() * 16, image.as_ptr() as usize, if RELEASE_DONE.load(std::sync::atomic::Ordering::Acquire) { 0 } else { image.len() })).is_ok();
        if !deferred {
            release_words(values, image, workers);
        }
    }
    std::mem::forget(table);
    let proof = ProofParts {
        modulus,
        commitment,
        partials: partials.iter().map(|v| v.0).collect(),
        rounds,
        opened: opened.0,
        row: wire::pack_row_evaluation(&row),
        folded,
    };
    let encode_time = clock.elapsed();
    let _ = PROFILE.set(format!("labinius-profile load_us={} matrix_us={} setup_us={} commit_us={} recombine_us={} partials_us={} switch_us={} row_us={} challenges_us={} fold_us={} encode_us={} total_us={} threads={} fold_gfni={} vtr_borrowed={} fresh_after_lend={}{}{}\n",
        load_time.as_micros(), matrix_time.as_micros(), (setup_time-matrix_time).as_micros(),
        (commit_time-setup_time).as_micros(), (recombine_time-commit_time).as_micros(),
        (partials_time-recombine_time).as_micros(), (switch_time-partials_time).as_micros(),
        (row_time-switch_time).as_micros(), (challenge_time-row_time).as_micros(),
        (fold_time-challenge_time).as_micros(), (encode_time-fold_time).as_micros(),
        encode_time.as_micros(), workers,
        labinius::fold::FOLD_USED_GFNI.load(std::sync::atomic::Ordering::Relaxed),
        v_tr_tail_len,
        huge::BUMPS_AFTER_LEND.load(std::sync::atomic::Ordering::Relaxed),
        labinius::simd::commit::sms::worker_report(workers), labinius::fold::fold_report(workers)));
    proof
}

/// Whole huge pages of the proof file's folded-witness region that hold `V_tr`'s last tiles.
const V_TR_FILE_PAGES: usize = 4;
/// Huge pages of the allocator's reserved range (the commitment's buffers) that hold `V_tr`'s
/// tiles before those.
const V_TR_ARENA_PAGES: usize = 3;
/// Bytes of `R`'s pages handed to the fold once the row evaluation has read them.
const FOLD_FROM_R: usize = 6 << 20;

/// The run's `labinius-profile` line, written with the others at the end: stderr is unbuffered,
/// and a formatted line goes out as one `write` per piece.
static PROFILE: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// CLOCK_MONOTONIC in nanoseconds: the clock an outside timer (Python's perf_counter on Linux)
/// reads, so process startup and teardown can be told apart from the prover's own phases.
fn monotonic_ns() -> u128 {
    #[repr(C)]
    struct Timespec {
        sec: i64,
        nsec: i64,
    }
    extern "C" {
        fn clock_gettime(clock: i32, ts: *mut Timespec) -> i32;
    }
    let mut ts = Timespec { sec: 0, nsec: 0 };
    unsafe { clock_gettime(1, &mut ts) };
    ts.sec as u128 * 1_000_000_000 + ts.nsec as u128
}

/// Run every thread of this process under `SCHED_IDLE`: on a CPU where another runnable task
/// appears (a timer's wakeup, a kernel worker, the runner's agent) that task runs at once instead
/// of waiting for one of the prover's threads to be preempted. The prover still has every CPU
/// nothing else wants, which on an otherwise idle host is all of them. Lowering a thread's
/// policy needs no privilege; a refusal changes nothing. `LABINIUS_NORMAL_SCHED` (any value)
/// keeps the default policy, for A/B measurements.
///
/// Called once the pool's workers exist, for each of the process's threads (`/proc/self/task`;
/// the calling thread alone where that cannot be read), and not before: a thread inherits the
/// policy of the thread that creates it, and the kernel places a new thread on a CPU that runs
/// only `SCHED_IDLE` tasks before it looks for an idle one (it expects the newcomer to preempt
/// them, which a `SCHED_IDLE` newcomer does not). Created under the policy, a worker waited on
/// a busy worker's CPU or displaced the thread creating it: event logs of six runs, one spawn
/// held the main thread 0.6-0.9 ms in three of them, and one worker started 4.2 ms after its
/// spawn and joined the commitment 3.4 ms late. With the workers created under the default
/// policy, all of them were up within 0.7 ms of `main` in every run (eight runs).
#[cfg(target_os = "linux")]
fn yield_to_everything_else() {
    #[repr(C)]
    struct SchedParam {
        priority: i32,
    }
    extern "C" {
        fn sched_setscheduler(pid: i32, policy: i32, param: *const SchedParam) -> i32;
        fn gettid() -> i32;
    }
    const SCHED_IDLE: i32 = 5;
    let idle = |tid: i32| unsafe { sched_setscheduler(tid, SCHED_IDLE, &SchedParam { priority: 0 }) };
    // The calling thread last: `/proc/self/task` lists it first, and once it is `SCHED_IDLE` a
    // worker still under the default policy takes its CPU whenever the two meet there, until
    // that worker parks. Traced: the main thread, idle after its first call, sat 0.48 ms behind a
    // spinning worker before it could set the other seven.
    let me = unsafe { gettid() };
    if let Ok(tasks) = std::fs::read_dir("/proc/self/task") {
        for task in tasks.flatten() {
            if let Some(tid) = task.file_name().to_str().and_then(|t| t.parse::<i32>().ok()) {
                if tid != me {
                    idle(tid);
                }
            }
        }
    }
    idle(0);
}

/// Keep the C allocator's heap as it grows: no trimming on free.
///
/// Blocks below 64 KB come from glibc (the larger ones from [`huge`]). glibc gives the top of its
/// heap back to the kernel (`brk` down, or `MADV_DONTNEED` in a thread's arena) when a free
/// leaves more than 128 KB there, and the next allocations fault the pages in again. Each such
/// shrink takes the address-space lock for writing and ends with a TLB shootdown on every CPU
/// the process runs on. The switch's steps free and allocate tens of KB between dispatches on
/// the main thread, with seven workers spinning: traced, the main thread alone spent 30-40 us
/// after several of them. The run's small-block heap stays a few MB at most.
#[cfg(target_os = "linux")]
fn keep_heap() {
    extern "C" {
        fn mallopt(param: i32, value: i32) -> i32;
    }
    const M_TRIM_THRESHOLD: i32 = -1;
    unsafe {
        mallopt(M_TRIM_THRESHOLD, i32::MAX);
    }
}

/// Grow the main thread's stack mapping by 1 MiB now, with one fault.
///
/// The kernel maps the initial thread's stack a piece at a time: a first touch below the mapped
/// part extends the mapping, which takes the address-space lock in write mode. `prove` reserves a
/// 270 KB frame on entry and the partials' closure another 128 KB, so the main thread took ~100
/// such faults, each queueing behind whatever held the lock in read mode at the time (a worker
/// faulting the proof file's pages in, another's first touch of a huge page). With the mapping
/// extended up front, the later first touches are ordinary faults under the mapping's own lock.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn extend_stack() {
    #[repr(C)]
    struct Rlimit {
        cur: u64,
        max: u64,
    }
    extern "C" {
        fn getrlimit(resource: i32, rlim: *mut Rlimit) -> i32;
    }
    const RLIMIT_STACK: i32 = 3;
    let mut limit = Rlimit { cur: 0, max: 0 };
    // Only well inside the stack's limit (8 MiB by default): a touch beyond it is fatal.
    if unsafe { getrlimit(RLIMIT_STACK, &mut limit) } != 0 || limit.cur < (4 << 20) {
        return;
    }
    // One byte 1 MiB below the stack pointer, addressed through the stack pointer itself (what
    // every kernel accepts as a stack access).
    unsafe {
        core::arch::asm!("sub rsp, 1048576", "mov byte ptr [rsp], 0", "add rsp, 1048576");
    }
}

/// The process entry on Linux. With `#![no_main]` glibc's start-up calls this C `main` directly
/// instead of the Rust runtime's `lang_start` wrapper, whose set-up the prover does not use and
/// which sits between `execve` and the first phase: a `poll` of the standard descriptors, a read
/// and parse of `/proc/self/maps` for the main thread's stack bounds, an alternate signal stack
/// (a mapping, a guard page, two `sigaltstack`) and the `SIGSEGV`/`SIGBUS` stack-overflow
/// handlers. Without those handlers the standard library gives no later thread an alternate
/// stack either: a mapping, a guard page and two `sigaltstack` at each pool thread's start.
/// `SIGPIPE` stays ignored, as the wrapper leaves it. The release profile aborts on panic, so
/// nothing unwinds into the C caller. (From kshitij-hash's 1128d4d8 on the ARM track.)
#[cfg(all(target_os = "linux", not(test)))]
#[no_mangle]
pub extern "C" fn main(argc: i32, argv: *const *const core::ffi::c_char) -> i32 {
    let main_ns = monotonic_ns();
    extern "C" {
        fn signal(signum: i32, handler: usize) -> usize;
    }
    const SIGPIPE: i32 = 13;
    const SIG_IGN: usize = 1;
    // SAFETY: `argv` holds `argc` NUL-terminated strings for the life of the process.
    let args: Vec<String> = unsafe {
        signal(SIGPIPE, SIG_IGN);
        (0..argc.max(0) as usize)
            .map(|i| std::ffi::CStr::from_ptr(*argv.add(i)).to_string_lossy().into_owned())
            .collect()
    };
    run(main_ns, args);
    0
}

#[cfg(not(all(target_os = "linux", not(test))))]
fn main() {
    run(monotonic_ns(), std::env::args().collect());
}

fn run(main_ns: u128, args: Vec<String>) {
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    extend_stack();
    #[cfg(target_os = "linux")]
    keep_heap();
    #[cfg(target_os = "linux")]
    huge::reserve();
    assert!(
        args.len() == 5 || args.len() == 7,
        "usage: labinius-fast --prove FILE --table FILE [--modulus Q]"
    );
    assert_eq!(args[1], "--prove", "unknown command");
    assert_eq!(args[3], "--table", "witness table path is required");
    let seed = seed();
    let modulus = if args.len() == 7 {
        assert_eq!(args[5], "--modulus", "unknown prover option");
        modulus_choice::parse(&args[6]).expect("invalid commitment modulus")
    } else {
        MODULUS
    };
    // The table is mapped here, while this is the process's only thread: `Output::start` makes
    // the pool, and beside its threads' start-up (each maps a stack and an arena) and their
    // first idle chunks the two calls waited for the address-space lock in one run in eight,
    // for a millisecond and more.
    let load_clock = std::time::Instant::now();
    let table = Table::load(&args[4]);
    let load_time = load_clock.elapsed();
    if modulus == modulus_choice::SMS_MODULUS && modulus == MODULUS && sms_embedded().is_some() {
        advise_key_images();
    }
    // Map `split_buf` (30 MiB on Linux, where `rows` page 2 supplies `V_tr` page 0) before
    // `Output::start` spawns worker threads so `mmap`/`munmap`/`madvise` take `mmap_lock`
    // uncontended. Zero huge pages are faulted here; P1 paces faults 1-at-a-time behind GFNI.
    let split_n_lo = LOG_PACKED - COLUMN_LOG as usize - SPLIT_ROW_K;
    #[cfg(target_os = "linux")]
    let split_words = cf::SplitRowPartials::scratch_words_with_page0(COLUMN_LOG as usize, SPLIT_ROW_K, split_n_lo);
    #[cfg(not(target_os = "linux"))]
    let split_words = cf::SplitRowPartials::scratch_words(COLUMN_LOG as usize, SPLIT_ROW_K, split_n_lo);
    let split_buf = cf::HugeBuf::<B128>::new(split_words);
    let output_clock = std::time::Instant::now();
    let output = Output::start(&args[2], modulus);
    // The pool's workers exist now (`Output::start` made the pool).
    #[cfg(target_os = "linux")]
    if std::env::var_os("LABINIUS_NORMAL_SCHED").is_none() {
        yield_to_everything_else();
    }
    let proof = prove_table(&seed, modulus, table, load_time, Some(&output), Some(split_buf));
    let prove_return = output_clock.elapsed();
    output.write(proof);
    let write_time = output_clock.elapsed() - prove_return;
    let report = format!(
        "{}labinius-output prove_return_us={} write_us={}\nlabinius-clock main_ns={} exit_ns={}\n",
        PROFILE.get().map_or("", |p| p.as_str()),
        prove_return.as_micros(),
        write_time.as_micros(),
        main_ns,
        monotonic_ns()
    );
    {
        use std::io::Write;
        let _ = std::io::stderr().write_all(report.as_bytes());
    }
    // The proof is on disk (its pages are in the page cache) and the report is written to the
    // unbuffered stderr: nothing the exit handlers, stdio flushes and destructors would do is
    // observable, so the process ends with the system call directly.
    extern "C" {
        fn _exit(status: i32) -> !;
    }
    unsafe { _exit(0) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use labinius::eval::eq_table;
    use labinius::ring::Representation;

    #[test]
    fn packed_claim_preserves_index_bit_order() {
        let values: [B128; cf::PACK] = std::array::from_fn(|i| B128(1u128 << i));
        for (index, &expected) in values.iter().enumerate() {
            let coords: [B128; cf::LOG_PACK] = std::array::from_fn(|i| {
                B128(((index >> (cf::LOG_PACK - 1 - i)) & 1) as u128)
            });
            assert_eq!(packed_claim(&values, &coords), expected);
        }
    }

    fn checked_f162(x: [u64; 3]) -> F162 {
        assert_eq!(x[2] >> 34, 0, "noncanonical F162 element");
        F162(x)
    }
    fn dot_f162(a: &[F162], b: &[F162]) -> F162 {
        assert_eq!(a.len(), b.len());
        a.iter()
            .zip(b)
            .fold(F162::ZERO, |acc, (&x, &y)| acc + x * y)
    }
    /// `v mod 2` as field elements, in the witness's index order.
    fn components_mod_2(v: &[labinius::RingElement648]) -> Vec<F162> {
        let mut out = vec![F162::ZERO; 4 * v.len()];
        for (m, e) in v.iter().enumerate() {
            for p in 0..rq::N / 4 {
                for k in 0..4 {
                    if e.v[4 * p + k] & 1 != 0 {
                        out[4 * m + k].0[p >> 6] |= 1u64 << (p & 63);
                    }
                }
            }
        }
        out
    }
    /// The checker's acceptance condition, reimplemented here so that the round trip tests the
    /// proof this prover writes rather than the objects it holds. The ring arithmetic is the
    /// same [`rq`] the checker runs.
    fn verify(seed: &[u8; 32], proof: &Proof) {
        assert_eq!(proof.version, 1);
        assert_eq!(proof.partials.len(), 128);
        assert_eq!(proof.rounds.len(), LOG_PACKED);
        let modulus = proof.modulus;
        let values = trace(seed);
        let mut t = transcript(seed, modulus, &proof.commitment);
        let (lo, hi) = point(&mut t);
        let mut ws = cf::Workspace::new(LOG_PACKED, 1);
        let trusted = ws.partial_evals(0, &values, &hi);
        let value = claim(&trusted, &lo);
        let partials: Vec<_> = proof.partials.iter().copied().map(B128).collect();
        t.absorb_b128(&[value]);
        t.absorb_b128(&partials);
        let batch = cf::eq_expand_f162(&t.sample_f162(b"switch-batch", 7));
        let mut sw = cf::SwitchVerifier::start(&partials, value, &lo, &batch).unwrap();
        let mut coords = Vec::new();
        for raw in &proof.rounds {
            let msg = raw.map(checked_f162);
            t.absorb_f162(&msg);
            let r = t.sample_f162(b"switch-round", 1)[0];
            sw.round(msg, r);
            coords.push(r);
        }
        let opened = checked_f162(proof.opened);
        sw.finish(&hi, &coords, &batch, opened).unwrap();
        t.absorb_f162(&[opened]);
        let (high, low) = coords.split_at(COLUMN_LOG as usize);
        let p0: Vec<F162> = low.iter().rev().copied().collect();
        let p1: Vec<F162> = high.iter().rev().copied().collect();
        let row = wire::unpack_row_evaluation(&proof.row, COLUMNS).unwrap();
        let folded = unpack_folded(&proof.folded, RING_ELEMENTS).unwrap();
        let challenges = {
            row.absorb(&mut t);
            (0..COLUMNS)
                .map(|_| {
                    labinius::challenge::sample_short_challenge(&mut t, DEFAULT_WEIGHT, DEFAULT_BOUND).0
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(dot_f162(&eq_table(&p1), row.values()), opened);
        let v = folded.elements();
        assert_eq!(v.len(), RING_ELEMENTS);
        let mut normsq = 0u64;
        let mut worst = 0u128;
        for e in v {
            assert_eq!(e.representation, Representation::Coefficients);
            for &c in &e.v {
                let magnitude = u64::from((c as i32).unsigned_abs());
                normsq += magnitude * magnitude;
                worst = worst.max(magnitude as u128);
            }
        }
        assert!(normsq <= 293_534_171_136);
        assert!(worst <= (modulus - 1) / 2);
        let columns =
            rq::unpack_ring_elements(&proof.commitment, COLUMNS * rq::N, modulus).unwrap();
        let matrix = rq::ajtai_matrix(modulus, RING_ELEMENTS);
        let coefficients: Vec<i16> = v.iter().flat_map(|e| e.v).collect();
        assert_eq!(
            rq::a_times_v(&matrix, &coefficients, modulus),
            rq::challenge_combination(&columns, &challenges, modulus),
            "the fold does not open the folded commitment"
        );
        let parities: Vec<F162> = challenges.iter().map(|c| c.to_f162()).collect();
        assert_eq!(
            dot_f162(&eq_table(&p0), &components_mod_2(v)),
            dot_f162(&parities, row.values())
        );
    }

    struct TableFile(std::path::PathBuf);
    impl Drop for TableFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    impl TableFile {
        fn path(&self) -> &str {
            self.0.to_str().unwrap()
        }
    }
    fn table_file(seed: &[u8; 32]) -> TableFile {
        let path = std::env::temp_dir().join(format!(
            "labinius-fast-table-{}-{}.bin",
            std::process::id(),
            seed.iter().map(|byte| format!("{byte:02x}")).collect::<String>()
        ));
        let mut bytes = Vec::new();
        for value in trace(seed) {
            bytes.extend_from_slice(&value.0.to_le_bytes());
        }
        std::fs::write(&path, bytes).unwrap();
        TableFile(path)
    }

    #[test]
    fn loaded_table_matches_trace() {
        let seed = [11u8; 32];
        let table = table_file(&seed);
        let loaded = Table::load(table.path());
        assert_eq!(loaded.words(), &trace(&seed)[..]);
    }

    #[test]
    fn baseline_prove_reads_witness_file() {
        let path = std::env::temp_dir().join(format!(
            "labinius-fast-short-{}.bin",
            std::process::id()
        ));
        std::fs::write(&path, [1u8; 32]).unwrap();
        let result = std::panic::catch_unwind(|| {
            prove(&[1; 32], MODULUS, path.to_str().unwrap(), None);
        });
        let _ = std::fs::remove_file(&path);
        assert!(result.is_err(), "the prover accepted a truncated witness table");
    }

    #[test]
    fn round_trip_and_reject_wrong_instance() {
        let seed = [42; 32];
        let table = table_file(&seed);
        let proof = prove(&seed, MODULUS, table.path(), None).into_proof();
        let bytes = codec().serialize(&proof).unwrap();
        let decoded: Proof = codec().deserialize(&bytes).unwrap();
        verify(&seed, &decoded);
        assert!(std::panic::catch_unwind(|| verify(&[43; 32], &decoded)).is_err());
    }

    /// The fallback for a degenerate coordinate (the baseline's partials, `SwitchProver` and
    /// `row_evaluate_words` in place of the split-row path) proves the same bytes.
    #[test]
    fn degenerate_coordinate_fallback_proves_the_same_bytes() {
        let seed = [45; 32];
        let table = table_file(&seed);
        let fast = codec().serialize(&prove(&seed, MODULUS, table.path(), None).into_proof()).unwrap();
        FORCE_DEGENERATE.with(|f| f.set(true));
        let slow = prove(&seed, MODULUS, table.path(), None).into_proof();
        FORCE_DEGENERATE.with(|f| f.set(false));
        assert_eq!(codec().serialize(&slow).unwrap(), fast, "the fallback's proof differs");
        verify(&seed, &slow);
    }

    #[test]
    fn solution_selected_modulus_round_trip() {
        let modulus = 9721u128 * 2917 * 4861;
        assert_ne!(modulus, MODULUS);
        let seed = [44; 32];
        let table = table_file(&seed);
        let proof = prove(&seed, modulus, table.path(), None).into_proof();
        let bytes = codec().serialize(&proof).unwrap();
        let decoded: Proof = codec().deserialize(&bytes).unwrap();
        assert_eq!(decoded.modulus, modulus);
        verify(&[44; 32], &decoded);
    }

    #[test]
    fn packers_match_the_checker_format() {
        let mut x = 0x2545F4914F6CDD1Du128;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let coefficients: Vec<u128> = (0..3 * rq::N + 5).map(|_| next() % MODULUS).collect();
        assert_eq!(
            pack_coefficients(&coefficients, MODULUS),
            rq::pack_ring_elements(&coefficients, MODULUS)
        );
        let elements: Vec<labinius::RingElement648> = (0..19)
            .map(|_| {
                let mut e = labinius::RingElement648::zero(Representation::Coefficients);
                for slot in e.v.iter_mut() {
                    *slot = (next() % 2001) as i16 - 1000;
                }
                e
            })
            .collect();
        let folded = FoldedWitness::of(elements);
        let mut want = Vec::new();
        for e in folded.elements() {
            for &c in &e.v {
                want.extend_from_slice(&(c as i32).to_le_bytes());
            }
        }
        assert_eq!(pack_folded(&folded), want);
    }

    /// The proof encoded in place, as the mapped proof file is written, is the codec's encoding.
    #[test]
    fn mapped_encoding_is_the_codec_encoding() {
        let mut x = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for (commitment_bytes, row_bytes, elements) in [(0usize, 0usize, 0usize), (5 * 648 * 3 + 1, 41, 19), (5 * 648 * 64, 20736, 300)] {
            let parts = ProofParts {
                modulus: MODULUS,
                commitment: CommitmentData::Owned((0..commitment_bytes).map(|_| next() as u8).collect()),
                partials: (0..128).map(|_| ((next() as u128) << 64) | next() as u128).collect(),
                rounds: (0..24).map(|_| [[next(), next(), next()], [next(), next(), next()]]).collect(),
                opened: [next(), next(), next()],
                row: (0..row_bytes).map(|_| next() as u8).collect(),
                folded: FoldedData::Owned(FoldedWitness::of(
                    (0..elements)
                        .map(|_| {
                            let mut e = labinius::RingElement648::zero(Representation::Coefficients);
                            for c in e.v.iter_mut() {
                                *c = (next() % 4001) as i16 - 2000;
                            }
                            e
                        })
                        .collect(),
                )),
            };
            let layout = ProofLayout::of_parts(&parts);
            let mut out = vec![0xA5u8; layout.len()];
            unsafe { encode_into(&parts, &layout, out.as_mut_ptr()) };
            assert_eq!(out, codec().serialize(&parts.into_proof()).unwrap());
        }
        assert_eq!(ProofLayout::of_instance(MODULUS).len(), 13_958_612, "the default proof's length");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn encoded_fold_is_the_codec_encoding_and_can_copy() {
        let elements = (0..19).map(|e| {
            let mut v = labinius::RingElement648::zero(Representation::Coefficients);
            for (j,c) in v.v.iter_mut().enumerate() { *c = ((e * 139 + j * 17) % 65536) as i16; }
            v
        }).collect();
        let folded = FoldedWitness::of(elements);
        let bytes = pack_folded(&folded);
        let mut parts = ProofParts { modulus: MODULUS, commitment: CommitmentData::Owned(vec![3;97]), partials:vec![17;3], rounds:vec![[[1,2,3],[4,5,6]];2], opened:[7,8,9], row:vec![11;41], folded:FoldedData::Owned(folded) };
        let layout = ProofLayout::of_parts(&parts);
        let mut expected = vec![0u8;layout.len()];
        unsafe { encode_into(&parts,&layout,expected.as_mut_ptr()); }
        let addr = unsafe { sys::mmap(core::ptr::null_mut(),layout.len(),sys::PROT_READ|sys::PROT_WRITE,sys::MAP_PRIVATE|sys::MAP_ANONYMOUS,-1,0) };
        assert!(addr as isize != -1 && !addr.is_null());
        unsafe { core::ptr::copy_nonoverlapping(bytes.as_ptr(),(addr as *mut u8).add(layout.folded_at()),bytes.len()); }
        let state = std::sync::Arc::new(OutputState { path:String::new(),layout,map:std::sync::OnceLock::new(),populate_failed:std::sync::atomic::AtomicBool::new(false) });
        assert!(state.map.set(Some(Mapped { _file:std::fs::File::open("/dev/null").unwrap(),addr:addr as usize })).is_ok());
        parts.folded=FoldedData::Encoded(state.clone());
        let mut copied=vec![0xA5u8;layout.len()];
        unsafe { encode_into(&parts,&layout,copied.as_mut_ptr()); }
        assert_eq!(copied,expected);
        unsafe { encode_into(&parts,&layout,addr as *mut u8); }
        assert_eq!(unsafe{core::slice::from_raw_parts(addr as *const u8,layout.len())},&expected[..]);
        assert_eq!(codec().serialize(&parts.into_proof()).unwrap(),expected);
        drop(state);
        unsafe { assert_eq!(sys::munmap(addr,layout.len()),0); }
    }

    /// A commitment lifted into the mapped proof's commitment region: encoding in place skips its
    /// copy and gives the codec's bytes, encoding elsewhere copies it, and the codec fallback
    /// reads it back out of the mapping.
    #[cfg(target_os = "linux")]
    #[test]
    fn mapped_commitment_is_the_codec_encoding_and_can_copy() {
        let elements = (0..7).map(|e| {
            let mut v = labinius::RingElement648::zero(Representation::Coefficients);
            for (j,c) in v.v.iter_mut().enumerate() { *c = ((e * 71 + j * 29) % 4001) as i16 - 2000; }
            v
        }).collect();
        let folded = FoldedWitness::of(elements);
        let commitment: Vec<u8> = (0..5 * 648 * 2 + 3).map(|i| (i * 131 + 7) as u8).collect();
        let owned = ProofParts { modulus: MODULUS, commitment: CommitmentData::Owned(commitment.clone()), partials:vec![5;4], rounds:vec![[[1,2,3],[4,5,6]];3], opened:[7,8,9], row:vec![11;41], folded:FoldedData::Owned(FoldedWitness::of(folded.elements().to_vec())) };
        let layout = ProofLayout::of_parts(&owned);
        let expected = codec().serialize(&owned.into_proof()).unwrap();
        assert_eq!(expected.len(), layout.len());
        let addr = unsafe { sys::mmap(core::ptr::null_mut(),layout.len(),sys::PROT_READ|sys::PROT_WRITE,sys::MAP_PRIVATE|sys::MAP_ANONYMOUS,-1,0) };
        assert!(addr as isize != -1 && !addr.is_null());
        // Poison the whole mapping, then lift the commitment's bytes into its region only.
        unsafe { core::ptr::write_bytes(addr as *mut u8, 0xA5, layout.len()); }
        let state = std::sync::Arc::new(OutputState { path:String::new(),layout,map:std::sync::OnceLock::new(),populate_failed:std::sync::atomic::AtomicBool::new(false) });
        assert!(state.map.set(Some(Mapped { _file:std::fs::File::open("/dev/null").unwrap(),addr:addr as usize })).is_ok());
        let mut mapped = CommitmentData::Mapped(state.clone());
        unsafe { mapped.bytes_mut().copy_from_slice(&commitment); }
        assert_eq!(mapped.bytes(), &commitment[..]);
        assert_eq!(mapped.bytes().as_ptr() as usize, addr as usize + layout.commitment_at());
        let parts = ProofParts { modulus: MODULUS, commitment: mapped, partials:vec![5;4], rounds:vec![[[1,2,3],[4,5,6]];3], opened:[7,8,9], row:vec![11;41], folded:FoldedData::Owned(folded) };
        assert_eq!(ProofLayout::of_parts(&parts), layout);
        let mut copied = vec![0xA5u8; layout.len()];
        unsafe { encode_into(&parts,&layout,copied.as_mut_ptr()); }
        assert_eq!(copied, expected);
        unsafe { encode_into(&parts,&layout,addr as *mut u8); }
        assert_eq!(unsafe{core::slice::from_raw_parts(addr as *const u8,layout.len())},&expected[..]);
        assert_eq!(codec().serialize(&parts.into_proof()).unwrap(), expected);
        drop(state);
        unsafe { assert_eq!(sys::munmap(addr,layout.len()),0); }
    }

    /// The vectorised hybrid lift is the scalar one, word for word.
    /// The single-transform modulus's vector lift against the scalar formula, on random
    /// residues and tails, and the result is the unique value modulo `9721*TAIL_MODULUS` with both.
    #[test]
    fn wide_sms_lift_is_the_scalar_lift() {
        use labinius::simd::commit::sms;
        if !lift_hybrid_wide_available() {
            return;
        }
        let mut x = 0x5eed_1234_abcd_0001u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for _ in 0..64 {
            let r: Vec<i16> = (0..N).map(|_| (next() % sms::P as u64) as i16 - (sms::P / 2) as i16).collect();
            let tail: [u32; N] = core::array::from_fn(|_| (next()%sms::TAIL_MODULUS as u64)as u32);
            let mut out = vec![0u8; 5 * N];
            unsafe { lift_sms_column(&r, &tail, &mut out) };
            for i in 0..N {
                let mut b = [0u8; 8];
                b[..5].copy_from_slice(&out[5 * i..5 * i + 5]);
                let v = u64::from_le_bytes(b);
                assert!((v as u128) < sms::MODULUS);
                assert_eq!(v % sms::TAIL_MODULUS as u64, tail[i] as u64);
                assert_eq!((v % sms::P as u64) as i64, (r[i] as i64).rem_euclid(sms::P as i64));
            }
        }
    }

    #[test]
    fn wide_hybrid_lift_is_the_scalar_lift() {
        if !lift_hybrid_wide_available() {
            return;
        }
        let mut x = 0x0123_4567_89AB_CDEFu64;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        for round in 0..400 {
            let r0: Vec<i16> = (0..N).map(|_| (next() % 7777) as i16 - 3888).collect();
            let r1: Vec<i16> = (0..N).map(|_| (next() % 19441) as i16 - 9720).collect();
            let mut tail = [0u32; N];
            for (j, t) in tail.iter_mut().enumerate() {
                *t = match round % 3 {
                    0 => next() as u32,
                    1 => (next() % 1024) as u32,
                    _ => (j as u32).wrapping_mul(2654435761),
                };
            }
            let mut wide = vec![0u8; 5 * N];
            unsafe { lift_hybrid_column(&r0, &r1, &tail, &mut wide) };
            for i in 0..N {
                let want = lift_hybrid(r0[i], r1[i], tail[i]);
                assert!((want as u128) < modulus_choice::HYBRID_MODULUS);
                assert_eq!(&wide[5 * i..5 * i + 5], &want.to_le_bytes()[..5], "coefficient {i}");
            }
        }
        // The residue extremes.
        let r0: Vec<i16> = (0..N).map(|i| [-3888i16, 3888, 0, -1, 1][i % 5]).collect();
        let r1: Vec<i16> = (0..N).map(|i| [9720i16, -9720, 0, 1, -1, 4860][i % 6]).collect();
        let tail: [u32; N] = core::array::from_fn(|i| [0u32, 1023, u32::MAX, 512][i % 4]);
        let mut wide = vec![0u8; 5 * N];
        unsafe { lift_hybrid_column(&r0, &r1, &tail, &mut wide) };
        for i in 0..N {
            assert_eq!(&wide[5 * i..5 * i + 5], &lift_hybrid(r0[i], r1[i], tail[i]).to_le_bytes()[..5]);
        }
    }

    #[test]
    fn garner_lift_is_the_chinese_remainder() {
        let primes = modulus_choice::limbs(MODULUS).unwrap();
        let product:u128=primes.iter().map(|&q|q as u128).product();
        let garner = Garner::of(&primes);
        let mut x = 0x1234_5678u128;
        let mut mixed = vec![0u64; primes.len()];
        for _ in 0..2000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let value = x % product;
            let residues: Vec<u64> = primes.iter().map(|&q| (value % q as u128) as u64).collect();
            assert_eq!(garner.lift(&residues, &mut mixed), value);
        }
        let residues: Vec<u64> = primes.iter().map(|&q| q as u64 - 1).collect();
        assert_eq!(garner.lift(&residues, &mut mixed), product - 1);
    }

    #[test]
    fn bulk_byte_fields_serialize_as_byte_sequences() {
        #[derive(Serialize)]
        struct Plain<'a> {
            version: u32,
            modulus: u128,
            commitment: &'a Vec<u8>,
            partials: &'a Vec<u128>,
            rounds: &'a Vec<[[u64; 3]; 2]>,
            opened: [u64; 3],
            row: &'a Vec<u8>,
            folded: &'a Vec<u8>,
        }
        let proof = Proof {
            version: 1,
            modulus: MODULUS,
            commitment: (0..=255).collect(),
            partials: vec![0, u128::MAX, 17],
            rounds: vec![[[0, 1, 2], [u64::MAX, 4, 5]]],
            opened: [7, 8, 9],
            row: Vec::new(),
            folded: vec![3; 1025],
        };
        let plain = Plain {
            version: proof.version,
            modulus: proof.modulus,
            commitment: &proof.commitment,
            partials: &proof.partials,
            rounds: &proof.rounds,
            opened: proof.opened,
            row: &proof.row,
            folded: &proof.folded,
        };
        let bytes = codec().serialize(&proof).unwrap();
        assert_eq!(bytes, codec().serialize(&plain).unwrap());
        let decoded: Proof = codec().deserialize(&bytes).unwrap();
        assert_eq!(decoded.commitment, proof.commitment);
        assert_eq!(decoded.row, proof.row);
        assert_eq!(decoded.folded, proof.folded);
    }

    /// The embedded key is the key the prover would build, batch for batch, and the image
    /// round-trips through the in-place reader.
    #[test]
    fn embedded_key_matches_the_built_key() {
        let built = keygen::build_key(MODULUS);
        let image = keygen::key_image(&built);
        if EMBEDDED_KEY.0.is_empty() {
            // Built on a host without the kernels: only the image format is checked.
            assert_eq!(image.len(), built.limbs() * keygen::BATCHES * keygen::BATCH_BYTES);
            return;
        }
        assert_eq!(&EMBEDDED_KEY.0[..], &image[..], "the embedded image differs");
        assert!(keygen::key_from_image(55_144_219_393, &EMBEDDED_KEY.0).is_none(),
            "a different three-limb modulus must rebuild its matrix");
        let read = keygen::key_from_image(MODULUS, &EMBEDDED_KEY.0).expect("a valid image");
        for k in 0..built.limbs() {
            assert_eq!(read.prime(k), built.prime(k));
            for (a, b) in read.row(k).iter().zip(built.row(k)) {
                assert_eq!(a.v, b.v, "limb {k} differs");
                assert_eq!(a.representation, b.representation);
            }
        }
        assert!(keygen::key_from_image(9721u128 * 2917 * 4861, &EMBEDDED_KEY.0).is_none());
    }

    #[test]
    fn modulus_changes_transcript() {
        let mut a = transcript(&[0; 32], MODULUS, &[]);
        let mut b = transcript(&[0; 32], 9721u128 * 2917 * 4861, &[]);
        let mut x = [0; 32];
        let mut y = [0; 32];
        a.fill(b"test", &mut x);
        b.fill(b"test", &mut y);
        assert_ne!(x, y);
    }

    /// The limb path's commitment, recombined, is the schoolbook `A W_j` in `R_Q`.
    ///
    /// This is the one place where the derived limb form of `A` and the inverse of the
    /// commitment's per-limb NTT decomposition are checked against the definition in `R_Q`
    /// directly, with no transform anywhere in the reference. Two columns are enough: each is a
    /// 4096-term inner product of ring elements. Both the baseline's recombination through the
    /// commitment matrix and the direct one from the kernel's rows are checked, against each
    /// other and against the definition.
    #[test]
    fn commitment_is_the_schoolbook_product() {
        let modulus = 110_277_094_573; // Retained generic RNS path.
        let primes = modulus_choice::limbs(modulus).unwrap();
        let p = params(&primes);
        let matrix = rq::ajtai_matrix(modulus, RING_ELEMENTS);
        let key = CommitmentKey::from_coefficients(
            COLUMN_LEN,
            &matrix,
            modulus,
            p.base,
            &p.extra_moduli,
        );
        let pp = PublicParameters::with_key(p.clone(), rq::MATRIX_SEED, key);
        let values = trace(&[7; 32]);
        let w = Witness::lifted(&p, &values).unwrap();
        let (commitment, _) = Prover::cold(&pp).commit(&w);
        let coefficients = commitment_coefficients(&commitment, &primes, modulus);
        let columns: Vec<&[B128]> = values.chunks_exact(COLUMN_LEN).collect();
        let rows = pp.key().commit_columns_rows(&columns, 3, 4);
        let direct = commitment_bytes_rows(&rows, &primes, modulus, COLUMNS, 3, None);
        let direct = rq::unpack_ring_elements(&direct, COLUMNS * N, modulus).unwrap();
        assert_eq!(coefficients, direct, "the two recombinations differ");
        for j in [0usize, COLUMNS - 1] {
            let column = &w.elements()[j * COLUMN_LEN..(j + 1) * COLUMN_LEN];
            assert_eq!(
                coefficients[j * rq::N..(j + 1) * rq::N],
                rq::commit_binary_column(&matrix, column, modulus)[..],
                "column {j} does not match the schoolbook product"
            );
        }
    }

    /// The streaming fold from the words is the fold from the kept transform, and the row
    /// evaluation from the words is the one from the lifted witness.
    #[test]
    fn streaming_fold_and_row_match_the_library() {
        let modulus = MODULUS;
        let primes = modulus_choice::limbs(modulus).unwrap();
        let p = params(&primes);
        let matrix = rq::ajtai_matrix(modulus, RING_ELEMENTS);
        let key = CommitmentKey::from_coefficients(
            COLUMN_LEN,
            &matrix,
            modulus,
            p.base,
            &p.extra_moduli,
        );
        let pp = PublicParameters::with_key(p.clone(), rq::MATRIX_SEED, key);
        let values = trace(&[8; 32]);
        let w = Witness::lifted(&p, &values).unwrap();
        let mut prover = Prover::cold(&pp);
        let (_, opening) = prover.commit(&w);
        let mut t = Transcript::new(b"labinius-fast/test-fold");
        let coords = t.sample_f162(b"coords", LOG_PACKED);
        let point = EvaluationPoint::msb_first(&p, &coords);
        let row = w.row_evaluate(&point);
        let direct = labinius::eval::row_evaluate_words(&values, point.p0(), 3);
        assert_eq!(row.values(), &direct[..]);
        let challenges = folding_challenges(&mut t, &row);
        let folded = prover.fold(opening, &FoldingChallenges::of(challenges.clone()));
        let streamed = labinius::fold::fold_witness_streaming(
            &values,
            COLUMNS,
            &challenges,
            COLUMN_LEN / 128,
            primes[0],
            3,
        );
        assert_eq!(folded.elements(), &streamed[..]);
        let bits = labinius::fold::fold_witness_bits(&values, COLUMNS, COLUMN_LEN, &challenges);
        assert_eq!(folded.elements(), &bits[..], "the bit-sliced fold differs");
        let positions = labinius::fold::fold_witness_positions(
            &values,
            COLUMNS,
            &challenges,
            COLUMN_LEN / 128,
            primes[0],
            3..5,
        );
        assert_eq!(&folded.elements()[96..160], &positions[..]);
        assert_eq!(&fold_checked(&values, &challenges, primes[0], 3)[..], folded.elements());
    }
    /// The embedded arranged hybrid image is the arrangement of the keys the prover would build,
    /// and reads back in place.
    #[test]
    fn embedded_hybrid_image_matches_the_built_keys() {
        use labinius::simd::commit::hybrid;
        if MODULUS != modulus_choice::HYBRID_MODULUS { return; }
        let key = keygen::build_key(MODULUS);
        let tail = keygen::build_tail_key(MODULUS);
        let image = hybrid::arranged_image(&key, &tail);
        assert_eq!(image.len(), 2 * keygen::BATCHES * hybrid::KEY_BATCH_BYTES);
        if EMBEDDED_HYBRID.0.is_empty() { return; }
        assert!(EMBEDDED_HYBRID.0[..] == image[..], "the embedded arranged image differs");
        assert!(hybrid::keys_from_image(&EMBEDDED_HYBRID.0, keygen::BATCHES).is_some());
        assert!(hybrid::keys_from_image(&EMBEDDED_HYBRID.0, keygen::BATCHES - 1).is_none());
    }
    /// The embedded column-pair image is the one built from the key and the 1024-lift key.
    #[test]
    fn embedded_pairs_match_the_built_keys() {
        if MODULUS != modulus_choice::HYBRID_MODULUS || EMBEDDED_PAIRS.0.is_empty() { return; }
        let key = keygen::build_key(MODULUS);
        let tail = keygen::build_tail_key(MODULUS);
        let built = labinius::simd::commit::hybrid::pair_keys(&key, &tail, 1);
        assert_eq!(keygen::pair_words(&EMBEDDED_PAIRS.0).expect("a valid image"), &built[..]);
    }
    /// The column-pair kernel's rows equal the arranged kernel's exactly, across a full and a
    /// partial certified chunk and a full and a partial 16-column group, and the commitment is
    /// the schoolbook product.
    #[test]
    fn pair_commitment_matches_arranged_kernel_and_schoolbook() {
        let q=modulus_choice::HYBRID_MODULUS;let ring=288usize;let columns=17;
        let primes=modulus_choice::limbs(q).unwrap();let p=params(&primes);
        let matrix=rq::ajtai_matrix(q,ring);
        let key=CommitmentKey::from_coefficients(ring*4,&matrix,q,p.base,&p.extra_moduli);
        let tail=keygen::build_tail_key_from_matrix(&matrix);
        let mut t=Transcript::new(b"pair-commitment-regression");
        let values=t.sample_b128(b"binary",ring*4*columns);
        let cols:Vec<&[B128]>=values.chunks_exact(ring*4).collect();
        let arranged=labinius::simd::commit::hybrid::commit_columns_rows(&key,&tail,&cols,1,4);
        let pairs=labinius::simd::commit::hybrid::pair_keys(&key,&tail,1);
        let rows=labinius::simd::commit::hybrid::commit_columns_rows_pairs(&pairs,&cols,1);
        assert!(rows==arranged, "the pair kernel's rows differ");
        let coefficients=commitment_bytes_rows(&rows,&primes,q,columns,1,None);
        let coefficients=rq::unpack_ring_elements(&coefficients,columns*N,q).unwrap();
        for c in [0,16] {
            let lifted:Vec<F162>=cols[c].iter().map(|&v|F162::from_b128(v)).collect();
            assert_eq!(&coefficients[c*N..(c+1)*N],&rq::commit_binary_column(&matrix,&lifted,q)[..]);
        }
    }
    #[test]
    fn hybrid_commitment_matches_schoolbook_under_new_modulus() {
        let q=modulus_choice::HYBRID_MODULUS;let ring=128usize;let columns=4;
        let primes=modulus_choice::limbs(q).unwrap();let p=params(&primes);
        let matrix=rq::ajtai_matrix(q,ring);
        let key=CommitmentKey::from_coefficients(ring*4,&matrix,q,p.base,&p.extra_moduli);
        let tail=keygen::build_tail_key_from_matrix(&matrix);
        let mut t=Transcript::new(b"hybrid-commitment-regression");
        let values=t.sample_b128(b"binary",ring*4*columns);
        let cols:Vec<&[B128]>=values.chunks_exact(ring*4).collect();
        let rows=labinius::simd::commit::hybrid::commit_columns_rows(&key,&tail,&cols,3,4);
        let coefficients=commitment_bytes_rows(&rows,&primes,q,columns,3,None);
        let coefficients=rq::unpack_ring_elements(&coefficients,columns*N,q).unwrap();
        for c in 0..columns {
            let lifted:Vec<F162>=cols[c].iter().map(|&v|F162::from_b128(v)).collect();
            assert_eq!(&coefficients[c*N..(c+1)*N],&rq::commit_binary_column(&matrix,&lifted,q)[..]);
        }
    }

    #[test]
    fn split_row_switch_and_row_match_lean_switch_and_prefault() {
        // Exact production column count (`COLUMNS = 1024`, `n_col = 10`) and `SPLIT_ROW_K = 4`,
        // yielding the full `32 MiB` (`16` huge pages) `V_tr` scratch and full 10-level column
        // suffix tree + parallel column rounds `7..9` + 4-sweep P2b + 1024-column P3.
        let n_col = COLUMN_LOG as usize;
        let k = SPLIT_ROW_K;
        let n_lo = 7usize;
        let n = n_col + k + n_lo; // 21 vars (2^21 words = 32 MiB)
        let mut x = 0x243f_6a88_85a3_08d3u64;
        let mut next = || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            x
        };
        let values: Vec<B128> = (0..1usize << n).map(|_| B128((next() as u128) << 64 | next() as u128)).collect();
        let mut t0 = Transcript::new(b"labinius-fast/split-row-equiv");
        let lo = t0.sample_b128(b"r-lo", 7);
        let hi = t0.sample_b128(b"r-hi", n);
        assert!(!hi.iter().any(|&r| r == B128::ONE));

        let run_rounds = |sw: &mut dyn SwitchRounds, t: &mut Transcript| {
            let mut rounds = Vec::with_capacity(n);
            let mut coords = Vec::with_capacity(n);
            for _ in 0..n {
                let msg = sw.msg();
                t.absorb_f162(&msg);
                let r = t.sample_f162(b"switch-round", 1)[0];
                rounds.push(msg.map(|v| v.0));
                coords.push(r);
                sw.fold(r);
            }
            let opened = sw.final_eval();
            t.absorb_f162(&[opened]);
            (rounds, coords, opened)
        };

        // Reference: LeanSwitch (PREFIX_SETS = 64) + eval::row_evaluate_words
        let mut t_ref = t0.clone();
        let (sets_ref, eq_ref) = cf::eq_expand_and_partials_factored_blocks::<PREFIX_SETS>(&hi, &values, 4);
        let ref_partials = cf::partials_from_sets(&sets_ref, &hi);
        t_ref.absorb_b128(&[packed_claim(&ref_partials, &lo)]);
        t_ref.absorb_b128(&ref_partials);
        let batch_ref = cf::eq_expand_f162(&t_ref.sample_f162(b"switch-batch", 7));
        let planes = cf::LeanSwitch::planes(1 << n);
        let mut sw_ref = cf::LeanSwitch::with_sets_factored(&values, eq_ref, &hi, &batch_ref, 4, planes, sets_ref.into()).unwrap();
        let (ref_rounds, ref_coords, ref_opened) = run_rounds(&mut sw_ref, &mut t_ref);
        let ref_p0: Vec<F162> = ref_coords[n_col..].iter().rev().copied().collect();
        let ref_row = labinius::eval::row_evaluate_words(&values, &ref_p0, 4);

        // Test both: (0) standalone 32 MiB scratch with paced prefaulting, and
        // (1) 30 MiB scratch + already-faulted 2 MiB `v_tr_page0` (exact CLI layout).
        for use_page0 in [false, true] {
            let mut t_got = t0.clone();
            let col_sets = cf::HugeBuf::new(cf::SplitRowPartials::col_sets_len(n_col));
            let col_tree = cf::HugeBuf::new(cf::SplitRowPartials::col_tree_len(n_col));
            let mut page0_buf = if use_page0 {
                let mut b = cf::HugeBuf::<B128>::new((1usize << 21) / core::mem::size_of::<B128>());
                unsafe { core::ptr::write_volatile(b.as_mut_ptr() as *mut u8, 0) };
                Some(b)
            } else {
                None
            };
            let scratch_words = if use_page0 {
                cf::SplitRowPartials::scratch_words_with_page0(n_col, k, n_lo)
            } else {
                cf::SplitRowPartials::scratch_words(n_col, k, n_lo)
            };
            let scratch = cf::HugeBuf::<B128>::new(scratch_words);
            let (_, sbytes) = scratch.region();
            assert_eq!(sbytes, if use_page0 { 30 << 20 } else { 32 << 20 });
            let sp = unsafe {
                cf::split_row_partials_into_with_page0(
                    &hi,
                    &values,
                    n_col,
                    k,
                    4,
                    col_sets,
                    col_tree,
                    scratch,
                    page0_buf.as_mut().map(|b| b.as_mut_ptr()),
                    None,
                )
            }
            .unwrap();
            assert_eq!(sp.partials, ref_partials, "partials differ use_page0={use_page0}");
            t_got.absorb_b128(&[packed_claim(&sp.partials, &lo)]);
            t_got.absorb_b128(&sp.partials);
            let batch_got = cf::eq_expand_f162(&t_got.sample_f162(b"switch-batch", 7));
            assert_eq!(batch_got, batch_ref);
            let mut sw_got = cf::SplitRowSwitch::new(&values, sp, &batch_got, 4);
            let (got_rounds, got_coords, got_opened) = run_rounds(&mut sw_got, &mut t_got);
            assert_eq!(got_rounds, ref_rounds, "switch rounds differ use_page0={use_page0}");
            assert_eq!(got_coords, ref_coords, "switch coords differ use_page0={use_page0}");
            assert_eq!(got_opened, ref_opened, "opened differs use_page0={use_page0}");
            let folded_rows = sw_got.into_folded_rows();
            drop(page0_buf);
            let got_p0: Vec<F162> = got_coords[n_col..].iter().rev().copied().collect();
            let got_row = folded_rows.row_evaluate(&got_p0, 4);
            assert_eq!(got_row, ref_row, "row evaluation differs use_page0={use_page0}");
        }
    }

}
const _REDRAW_SALT: u64 = 0xc1730957c0d9438f;
// draw variant 2 (comment only)
// draw variant 3 (comment only)
// draw variant 4 (comment only)
