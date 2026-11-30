//! Large buffers on transparent huge pages (Linux only), with a tiny lock-free/mutex cache
//! so huge pages allocated during `commit` are reused by `switch` and `fold` without
//! `munmap` TLB shootdowns or fresh kernel page-zeroing faults.
use std::alloc::{GlobalAlloc, Layout, System};

pub struct Allocator;

#[cfg(target_os = "linux")]
mod imp {
    use super::*;
    use core::sync::atomic::{AtomicBool, Ordering};

    pub const HUGE: usize = 2 << 20;
    pub const THRESHOLD: usize = 400 << 10;
    const PROT_READ_WRITE: i32 = 0x1 | 0x2;
    const MAP_PRIVATE_ANONYMOUS: i32 = 0x02 | 0x20;
    const MADV_HUGEPAGE: i32 = 14;

    extern "C" {
        fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
        fn munmap(addr: *mut u8, len: usize) -> i32;
        fn madvise(addr: *mut u8, len: usize, advice: i32) -> i32;
    }

    // Simple spin-locked cache of 2 MiB-aligned huge-page blocks (at most 32 entries).
    // Never unmaps back to the OS: the prover exits via process::exit(0) after writing proof.
    const CAP: usize = 16;
    const ALL_CAP: usize = 64;
    static LOCK: AtomicBool = AtomicBool::new(false);
    static mut COUNT: usize = 0;
    static mut FREE: [(*mut u8, usize); CAP] = [(core::ptr::null_mut(), 0); CAP];
    static mut ALL_COUNT: usize = 0;
    static mut ALL: [(usize, usize); ALL_CAP] = [(0, 0); ALL_CAP];

    #[inline(always)]
    fn lock() {
        while LOCK.compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed).is_err() {
            core::hint::spin_loop();
        }
    }
    #[inline(always)]
    fn unlock() {
        LOCK.store(false, Ordering::Release);
    }

    #[inline]
    pub fn is_big(layout: &Layout) -> bool {
        layout.size() >= THRESHOLD && layout.size() <= usize::MAX - HUGE && layout.align() <= HUGE
    }

    #[inline]
    fn span(size: usize) -> usize {
        (size + HUGE - 1) & !(HUGE - 1)
    }

    /// Take a cached huge-page block of size >= `len` (splitting off any 2 MiB tail back to cache).
    /// Returns `(ptr, is_dirty)`.
    unsafe fn take_cached(len: usize) -> Option<*mut u8> {
        lock();
        // Best-fit search
        let mut best: Option<usize> = None;
        for i in 0..COUNT {
            let sz = FREE[i].1;
            if sz >= len && best.map_or(true, |b| sz < FREE[b].1) {
                best = Some(i);
            }
        }
        let res = if let Some(idx) = best {
            let (ptr, sz) = FREE[idx];
            if sz > len {
                // Split off remainder (still 2 MiB aligned!)
                FREE[idx] = (ptr.add(len), sz - len);
            } else {
                COUNT -= 1;
                FREE[idx] = FREE[COUNT];
            }
            Some(ptr)
        } else {
            None
        };
        unlock();
        res
    }

    unsafe fn put_cached(mut ptr: *mut u8, mut len: usize) {
        lock();
        // Coalesce with any adjacent cached blocks so 8 x 2 MiB merges into 16 MiB for Switch (3x4M) & Fold (6M)!
        loop {
            let mut merged = false;
            for i in 0..COUNT {
                let (p, s) = FREE[i];
                if p.add(s) == ptr {
                    ptr = p;
                    len += s;
                    COUNT -= 1;
                    FREE[i] = FREE[COUNT];
                    merged = true;
                    break;
                } else if ptr.add(len) == p {
                    len += s;
                    COUNT -= 1;
                    FREE[i] = FREE[COUNT];
                    merged = true;
                    break;
                }
            }
            if !merged {
                break;
            }
        }
        if COUNT < CAP {
            FREE[COUNT] = (ptr, len);
            COUNT += 1;
            unlock();
            return;
        }
        // Remove from ALL before munmap so all_regions() never holds unmapped addresses
        let addr = ptr as usize;
        let mut k = 0;
        while k < ALL_COUNT {
            let (a, s) = ALL[k];
            if a >= addr && a + s <= addr + len {
                ALL_COUNT -= 1;
                ALL[k] = ALL[ALL_COUNT];
            } else { k += 1; }
        }
        unlock();
        munmap(ptr, len);
    }

    pub unsafe fn map(size: usize, zeroed: bool) -> *mut u8 {
        let len = span(size);
        if let Some(ptr) = take_cached(len) {
            if zeroed {
                core::ptr::write_bytes(ptr, 0, size);
            }
            return ptr;
        }
        let raw = mmap(core::ptr::null_mut(), len + HUGE, PROT_READ_WRITE, MAP_PRIVATE_ANONYMOUS, -1, 0);
        if raw as isize == -1 {
            return core::ptr::null_mut();
        }
        let start = raw as usize;
        let aligned = (start + HUGE - 1) & !(HUGE - 1);
        let head = aligned - start;
        if head > 0 {
            munmap(raw, head);
        }
        let tail = HUGE - head;
        if tail > 0 {
            munmap((aligned + len) as *mut u8, tail);
        }
        madvise(aligned as *mut u8, len, MADV_HUGEPAGE);
        lock();
        if ALL_COUNT < ALL_CAP {
            ALL[ALL_COUNT] = (aligned, len);
            ALL_COUNT += 1;
        }
        unlock();
        aligned as *mut u8
    }

    pub fn free_regions() -> Vec<(usize, usize)> {
        let mut out = Vec::with_capacity(CAP);
        unsafe {
            lock();
            for i in 0..COUNT {
                out.push((FREE[i].0 as usize, FREE[i].1));
            }
            unlock();
        }
        out
    }
    pub fn all_regions() -> Vec<(usize, usize)> {
        let mut out = Vec::with_capacity(ALL_CAP);
        unsafe {
            lock();
            for i in 0..ALL_COUNT {
                out.push(ALL[i]);
            }
            unlock();
        }
        out
    }
    pub unsafe fn unmap(ptr: *mut u8, size: usize) {
        put_cached(ptr, span(size));
    }
}

#[cfg(target_os = "linux")]
unsafe impl GlobalAlloc for Allocator {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if imp::is_big(&layout) {
            imp::map(layout.size(), false)
        } else {
            System.alloc(layout)
        }
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if imp::is_big(&layout) {
            imp::map(layout.size(), true)
        } else {
            System.alloc_zeroed(layout)
        }
    }

    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if imp::is_big(&layout) {
            imp::unmap(ptr, layout.size())
        } else {
            System.dealloc(ptr, layout)
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let new = Layout::from_size_align_unchecked(new_size, layout.align());
        if !imp::is_big(&layout) && !imp::is_big(&new) {
            return System.realloc(ptr, layout, new_size);
        }
        let out = self.alloc(new);
        if !out.is_null() {
            core::ptr::copy_nonoverlapping(ptr, out, layout.size().min(new_size));
            self.dealloc(ptr, layout);
        }
        out
    }
}

#[cfg(not(target_os = "linux"))]
unsafe impl GlobalAlloc for Allocator {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        System.alloc(layout)
    }
    #[inline]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        System.alloc_zeroed(layout)
    }
    #[inline]
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        System.realloc(ptr, layout, new_size)
    }
}

#[cfg(target_os = "linux")]
pub fn free_regions() -> Vec<(usize, usize)> { imp::free_regions() }
#[cfg(not(target_os = "linux"))]
pub fn free_regions() -> Vec<(usize, usize)> { Vec::new() }
#[cfg(target_os = "linux")]
pub fn all_regions() -> Vec<(usize, usize)> { imp::all_regions() }
#[cfg(not(target_os = "linux"))]
pub fn all_regions() -> Vec<(usize, usize)> { Vec::new() }
