//! The fixed proof wire layout, encoded directly into preallocated file pages.
//! The layout and idle-work design follow the x86 track's Output implementation.
use super::{rq, FoldedWitness, COLUMNS, LIMIT, LOG_PACKED, RING_ELEMENTS};
use labinius::par;
use labinius::ring::Representation;
use std::sync::{Arc, Mutex, OnceLock};

pub(super) struct ProofParts {
    pub modulus: u128,
    pub commitment: Vec<u8>,
    pub published_commitment: Option<PublishedCommitment>,
    pub partials: Vec<u128>,
    pub rounds: Vec<[[u64; 3]; 2]>,
    pub opened: [u64; 3],
    pub row: Vec<u8>,
    pub folded: Option<FoldedWitness>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    commitment: usize,
    partials: usize,
    rounds: usize,
    row: usize,
    folded: usize,
}

impl Layout {
    const HEAD: usize = 4 + 16 + 8;
    fn instance(q: u128) -> Self {
        Self {
            commitment: COLUMNS * rq::N * rq::coefficient_bytes(q),
            partials: 128,
            rounds: LOG_PACKED,
            row: labinius::wire::f162_bytes(COLUMNS),
            folded: 4 * rq::N * RING_ELEMENTS,
        }
    }
    fn parts(p: &ProofParts) -> Self {
        Self {
            commitment: if p.commitment.is_empty() {
                p.published_commitment.as_ref().map_or(0, |pc| pc.len)
            } else {
                p.commitment.len()
            },
            partials: p.partials.len(),
            rounds: p.rounds.len(),
            row: p.row.len(),
            folded: match &p.folded { Some(f) => 4 * rq::N * f.elements().len(), None => 4 * rq::N * RING_ELEMENTS },
        }
    }
    fn middle_at(self) -> usize { Self::HEAD + self.commitment }
    fn folded_at(self) -> usize {
        self.middle_at() + 8 + 16 * self.partials + 8 + 48 * self.rounds + 24 + 8 + self.row + 8
    }
    fn len(self) -> usize { self.folded_at() + self.folded }
}

/// Retains the identity and byte length of the file mapping that directly received every commitment byte.
pub(super) struct PublishedCommitment {
    state: std::sync::Weak<State>,
    len: usize,
}

impl PublishedCommitment {
    fn matches(&self, state: &Arc<State>, expected_len: usize) -> bool {
        self.len == expected_len && self.state.as_ptr() == Arc::as_ptr(state)
    }
}

enum CommitmentDest<'a> {
    Mapped {
        slice: &'a mut [u8],
        state: &'a Arc<State>,
    },
    Heap(Vec<u8>),
}

/// Destination slice for the commitment: either directly inside the mapped output file at
/// `Layout::HEAD` (zero intermediate heap allocation or copy), or a fallback heap buffer.
pub(super) struct CommitmentTarget<'a>(CommitmentDest<'a>);

impl CommitmentTarget<'_> {
    pub(super) fn as_slice(&self) -> &[u8] {
        match &self.0 {
            CommitmentDest::Mapped { slice, .. } => slice,
            CommitmentDest::Heap(buf) => buf,
        }
    }
    pub(super) fn as_mut_slice(&mut self) -> &mut [u8] {
        match &mut self.0 {
            CommitmentDest::Mapped { slice, .. } => slice,
            CommitmentDest::Heap(buf) => buf,
        }
    }
    pub(super) fn finish(self) -> (Vec<u8>, Option<PublishedCommitment>) {
        match self.0 {
            CommitmentDest::Mapped { slice, state } => (
                Vec::new(),
                Some(PublishedCommitment { state: Arc::downgrade(state), len: slice.len() }),
            ),
            CommitmentDest::Heap(buf) => (buf, None),
        }
    }
}

/// # Safety
/// `out` is writable for exactly `layout.len()` bytes and does not overlap `p`'s storage.
/// The caller must supply Layout::parts(p). Only disjoint output ranges are sent to workers.
unsafe fn encode_into(p: &ProofParts, layout: Layout, out: *mut u8, commitment_present: bool) {
    assert_eq!(layout, Layout::parts(p));
    assert!(commitment_present || p.commitment.len() == layout.commitment);
    assert!(layout.len() as u64 <= LIMIT, "proof exceeds the size limit");
    let put = |at: &mut usize, bytes: &[u8]| {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), out.add(*at), bytes.len());
        *at += bytes.len();
    };
    let mut at = 0;
    put(&mut at, &1u32.to_le_bytes());
    put(&mut at, &p.modulus.to_le_bytes());
    put(&mut at, &(layout.commitment as u64).to_le_bytes());
    assert_eq!(at, Layout::HEAD);
    let mut at = layout.middle_at();
    put(&mut at, &(p.partials.len() as u64).to_le_bytes());
    for x in &p.partials { put(&mut at, &x.to_le_bytes()); }
    put(&mut at, &(p.rounds.len() as u64).to_le_bytes());
    for x in p.rounds.iter().flatten().flatten() { put(&mut at, &x.to_le_bytes()); }
    for x in &p.opened { put(&mut at, &x.to_le_bytes()); }
    put(&mut at, &(p.row.len() as u64).to_le_bytes());
    put(&mut at, &p.row);
    put(&mut at, &(layout.folded as u64).to_le_bytes());
    assert_eq!(at, layout.folded_at());

    let addr = out as usize;
    let elements: &[_] = match &p.folded {
        Some(f) => {
            let el = f.elements();
            assert!(el.iter().all(|e| e.representation == Representation::Coefficients));
            el
        }
        None => &[],
    };
    let ctasks = if commitment_present || p.commitment.is_empty() { 0 } else { 4 };
    let ftasks = if elements.is_empty() { 0 } else { 4 * par::threads() };
    if ctasks + ftasks > 0 {
        par::pool().run(ctasks + ftasks, |i| {
            let out = addr as *mut u8;
            if i < ctasks {
                let (s, e) = par::block(p.commitment.len(), ctasks, i, 4096);
                core::ptr::copy_nonoverlapping(p.commitment.as_ptr().add(s), out.add(Layout::HEAD + s), e - s);
            } else {
                let (s, e) = par::block(elements.len(), ftasks, i - ctasks, 1);
                let mut dst = out.add(layout.folded_at() + 4 * rq::N * s);
                let mut wide = [0i32; rq::N];
                for element in &elements[s..e] {
                    for (w, &c) in wide.iter_mut().zip(&element.v) { *w = (c as i32).to_le(); }
                    core::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, dst, 4 * rq::N);
                    dst = dst.add(4 * rq::N);
                }
            }
        });
    }
}

#[cfg(target_os = "linux")]
unsafe fn encode_into_and_zap(p: &ProofParts, layout: Layout, out: *mut u8, zap_ranges: &[(usize, usize)], commitment_present: bool) {
    assert_eq!(layout, Layout::parts(p));
    assert!(commitment_present || p.commitment.len() == layout.commitment);
    assert!(layout.len() as u64 <= LIMIT, "proof exceeds the size limit");
    let put = |at: &mut usize, bytes: &[u8]| {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), out.add(*at), bytes.len());
        *at += bytes.len();
    };
    let mut at = 0;
    put(&mut at, &1u32.to_le_bytes());
    put(&mut at, &p.modulus.to_le_bytes());
    put(&mut at, &(layout.commitment as u64).to_le_bytes());
    let mut at = layout.middle_at();
    put(&mut at, &(p.partials.len() as u64).to_le_bytes());
    for x in &p.partials { put(&mut at, &x.to_le_bytes()); }
    put(&mut at, &(p.rounds.len() as u64).to_le_bytes());
    for x in p.rounds.iter().flatten().flatten() { put(&mut at, &x.to_le_bytes()); }
    for x in &p.opened { put(&mut at, &x.to_le_bytes()); }
    put(&mut at, &(p.row.len() as u64).to_le_bytes());
    put(&mut at, &p.row);
    put(&mut at, &(layout.folded as u64).to_le_bytes());
    let addr = out as usize;
    let elements: &[_] = match &p.folded { Some(f) => f.elements(), None => &[] };
    let parts = par::threads();
    let comm_base = p.commitment.as_ptr() as usize;
    let comm_len = p.commitment.len();
    let fold_base = if elements.is_empty() { 0 } else { elements.as_ptr() as usize };
    let fold_bytes = elements.len() * core::mem::size_of::<super::RingElement648>();
    par::pool().run(parts, |part| {
        let out = addr as *mut u8;
        if comm_len > 0 {
            let (s, e) = par::block(comm_len, parts, part, 4096);
            if !commitment_present {
                core::ptr::copy_nonoverlapping(p.commitment.as_ptr().add(s), out.add(Layout::HEAD + s), e - s);
            }
            let lo = (comm_base + s + 4095) & !4095;
            let hi = (comm_base + e) & !4095;
            if hi > lo { sys::madvise(lo as *mut u8, hi - lo, 4); }
        }
        if !elements.is_empty() {
            let (s, e) = par::block(elements.len(), parts, part, 1);
            let mut dst = out.add(layout.folded_at() + 4 * rq::N * s);
            let mut wide = [0i32; rq::N];
            for element in &elements[s..e] {
                for (w, &c) in wide.iter_mut().zip(&element.v) { *w = (c as i32).to_le(); }
                core::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, dst, 4 * rq::N);
                dst = dst.add(4 * rq::N);
            }
            let bs = s * core::mem::size_of::<super::RingElement648>();
            let be = e * core::mem::size_of::<super::RingElement648>();
            let lo = (fold_base + bs + 4095) & !4095;
            let hi = (fold_base + be.min(fold_bytes)) & !4095;
            if hi > lo { sys::madvise(lo as *mut u8, hi - lo, 4); }
        }
        for &(raddr, rbytes) in zap_ranges {
            let lo = raddr & !4095;
            let hi = (raddr + rbytes + 4095) & !4095;
            let pages = (hi - lo) / 4096;
            let a = lo + 4096 * (pages * part / parts);
            let b = lo + 4096 * (pages * (part + 1) / parts);
            if b > a { sys::madvise(a as *mut u8, b - a, 4); }
        }
    });
}

#[cfg(target_os = "linux")]
mod sys {
    unsafe extern "C" {
        pub fn fallocate(fd: i32, mode: i32, offset: i64, len: i64) -> i32;
        pub fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
        pub fn munmap(addr: *mut u8, len: usize) -> i32;
        pub fn madvise(addr: *mut u8, len: usize, advice: i32) -> i32;
    }
}

struct Mapped {
    _file: std::fs::File,
    base: usize,
    span: usize,
    addr: usize,
}
impl Drop for Mapped {
    fn drop(&mut self) {
        #[cfg(target_os = "linux")]
        unsafe { sys::munmap(self.base as *mut u8, self.span); }
    }
}
const CHUNK: usize = 2 << 20;

struct State {
    /// Output mapping (or fallback commitment heap buffer) is ready for commit workers.
    buffer_ready: std::sync::atomic::AtomicBool,
    setup_done: std::sync::atomic::AtomicBool,
    path: String,
    layout: Layout,
    map: OnceLock<Option<Mapped>>,
    /// Per 2 MiB chunk of the mapping: its pre-fault has been taken on by some thread.
    claimed: Vec<std::sync::atomic::AtomicBool>,
    /// Allocated and prefaulted only when `map` could not be created (fallback path).
    fallback_commitment: OnceLock<Mutex<Option<Vec<u8>>>>,
}
impl State {
    #[cfg(target_os = "linux")]
    fn create_and_map(&self) -> Option<Mapped> {
        use std::os::fd::AsRawFd;
        let len = self.layout.len();
        let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(true)
            .open(&self.path).ok()?;
        // Preallocate BEFORE mapping: a sparse, delayed-allocation file can SIGBUS on a fault.
        // Filesystems without fallocate use the ordinary write fallback.
        if unsafe { sys::fallocate(file.as_raw_fd(), 0, 0, len as i64) } != 0 { return None; }
        let span = len.div_ceil(CHUNK) * CHUNK + CHUNK;
        let base = unsafe { sys::mmap(core::ptr::null_mut(), span, 0, 2 | 0x20 | 0x4000, -1, 0) };
        if base as isize == -1 { return None; }
        let addr = (base as usize + CHUNK - 1) & !(CHUNK - 1);
        let ptr = unsafe { sys::mmap(addr as *mut u8, len, 1 | 2, 1 | 0x10, file.as_raw_fd(), 0) };
        if ptr as isize == -1 {
            unsafe { sys::munmap(base, span); }
            return None;
        }
        unsafe { sys::madvise(ptr, len, 14); }
        Some(Mapped { _file: file, base: base as usize, span, addr })
    }
    #[cfg(not(target_os = "linux"))]
    fn create_and_map(&self) -> Option<Mapped> { None }
    fn mapped(&self) -> Option<&Mapped> { self.map.get_or_init(|| self.create_and_map()).as_ref() }
    fn populate(&self, i: usize) {
        let Some(map) = self.mapped() else { return; };
        let at = i * CHUNK;
        let len = CHUNK.min(self.layout.len() - at);
        #[cfg(target_os = "linux")]
        unsafe { sys::madvise((map.addr + at) as *mut u8, len, 23); }
    }
    /// [`State::populate`], unless some thread has already taken chunk `i` on.
    fn populate_once(&self, i: usize) {
        if !self.claimed[i].swap(true, std::sync::atomic::Ordering::Relaxed) { self.populate(i); }
    }
}

pub(super) struct Output {
    state: Arc<State>,
    setup: Mutex<Option<std::thread::JoinHandle<()>>>,
    populate: OnceLock<&'static par::IdleJob>,
}
impl Output {
    /// `extra` runs on the set-up thread once the proof file is mapped (or the fallback buffer is
    /// ready): work the caller needs before the commitment but need not do itself. The caller
    /// arranges to learn that it has finished.
    pub fn start(path: &str, q: u128, extra: impl FnOnce() + Send + 'static) -> Self {
        let layout = Layout::instance(q);
        let claimed = (0..layout.len().div_ceil(CHUNK)).map(|_| std::sync::atomic::AtomicBool::new(false)).collect();
        let state = Arc::new(State {
            buffer_ready: std::sync::atomic::AtomicBool::new(false),
            setup_done: std::sync::atomic::AtomicBool::new(false),
            path: path.to_owned(),
            layout,
            map: OnceLock::new(),
            claimed,
            fallback_commitment: OnceLock::new(),
        });
        let worker = Arc::downgrade(&state);
        // Create and map the proof file while `main` maps the key and witness table so commit
        // workers write directly into the mapped pages at `Layout::HEAD` (eliminating the
        // 3.32 MiB intermediate commitment heap allocation, 810-page startup fault, 3.32 MiB copy,
        // and final commitment madvise). Only when file mapping is unavailable do we allocate and
        // prefault a fallback heap buffer.
        let job = move || {
            if let Some(state) = worker.upgrade() {
                if state.mapped().is_none() {
                    let bytes = state.layout.commitment;
                    let mut commitment = vec![0u8; bytes];
                    for offset in (0..bytes).step_by(4096) {
                        unsafe { core::ptr::write_volatile(commitment.as_mut_ptr().add(offset), 0); }
                    }
                    let _ = state.fallback_commitment.set(Mutex::new(Some(commitment)));
                }
                state.buffer_ready.store(true, std::sync::atomic::Ordering::Release);
                extra();
                state.setup_done.store(true, std::sync::atomic::Ordering::Release);
            } else {
                extra();
            }
        };
        #[cfg(all(target_os = "linux", not(test)))]
        let setup = {
            if spawn_setup_raw(Box::new(job)) {
                None
            } else {
                // Fallback unreachable unless pthread_create fails; state stays safe.
                None
            }
        };
        #[cfg(not(all(target_os = "linux", not(test))))]
        let setup = Some(std::thread::spawn(job));
        Self { state, setup: Mutex::new(setup), populate: OnceLock::new() }
    }
    /// Waits until the output file mapping (or fallback commitment buffer) is ready.
    pub fn wait_setup(&self) {
        while !self.state.buffer_ready.load(std::sync::atomic::Ordering::Acquire) {
            if self.state.setup_done.load(std::sync::atomic::Ordering::Acquire) { break; }
            std::hint::spin_loop();
        }
    }
    fn finish_setup(&self) {
        if let Some(thread) = self.setup.lock().unwrap().take() {
            thread.join().expect("output preparation thread panicked");
        } else {
            while !self.state.setup_done.load(std::sync::atomic::Ordering::Acquire) {
                std::hint::spin_loop();
            }
        }
    }
    /// Returns the commitment destination: directly inside the output mapping at `Layout::HEAD`
    /// when mapped, or the fallback heap buffer otherwise.
    pub fn commitment_target(&self) -> CommitmentTarget<'_> {
        self.wait_setup();
        if let Some(map) = self.state.mapped() {
            let slice = unsafe {
                core::slice::from_raw_parts_mut(
                    (map.addr + Layout::HEAD) as *mut u8,
                    self.state.layout.commitment,
                )
            };
            CommitmentTarget(CommitmentDest::Mapped { slice, state: &self.state })
        } else {
            let buf = self.state.fallback_commitment.get()
                .and_then(|m| m.lock().unwrap().take())
                .unwrap_or_else(|| vec![0u8; self.state.layout.commitment]);
            CommitmentTarget(CommitmentDest::Heap(buf))
        }
    }
    /// Called before transcript absorb, while the caller is about to run alone. Avoid file
    /// population chunks at commitment dispatch: they can delay a coarse commitment task.
    pub fn populate(&self) {
        let worker = Arc::downgrade(&self.state);
        let chunks = self.state.layout.len().div_ceil(CHUNK);
        let job = par::pool().idle(chunks, move |i| {
            if let Some(state) = worker.upgrade() { state.populate(i); }
        });
        assert!(self.populate.set(job).is_ok(), "output populated once");
    }
    /// The commit threads' work between batch pairs ([`crate::ntt::neon::sms::BETWEEN`]): thread
    /// `w` faults chunk `w` of the proof mapping after its step `w + 1`, one chunk at a time,
    /// starting with chunks 0..1 where SMS workers write the commitment directly at `Layout::HEAD`,
    /// followed by chunks 2..6 before `fold` writes into the tail. Thread `chunks` warms the
    /// challenge tables after its first step.
    pub fn between(&self) -> Box<dyn Fn(usize, usize) + Send + Sync> {
        let state = self.state.clone();
        Box::new(move |w, pairs| {
            let chunks = state.claimed.len();
            if w < chunks && pairs == w + 1 { state.populate_once(w); }
            if w == chunks && pairs == 1 { labinius::challenge::warm(); }
        })
    }
    pub fn folded_i32_ptr(&self) -> Option<*mut i32> {
        self.quiesce();
        for i in 0..self.state.claimed.len() { self.state.populate_once(i); }
        let map = self.state.mapped()?;
        let ptr = (map.addr + self.state.layout.folded_at()) as *mut i32;
        ((ptr as usize) % 4 == 0).then_some(ptr)
    }
    #[cfg(target_os = "linux")]
    pub fn write_and_zap(&self, p: &ProofParts, zap_ranges: &[(usize, usize)]) -> bool {
        self.quiesce();
        for i in 0..self.state.claimed.len() { self.state.populate_once(i); }
        let layout = Layout::parts(p);
        if layout == self.state.layout {
            if let Some(map) = self.state.mapped() {
                let commitment_present = p.published_commitment.as_ref()
                    .is_some_and(|publication| publication.matches(&self.state, layout.commitment));
                if commitment_present || p.commitment.len() == layout.commitment {
                    unsafe { encode_into_and_zap(p, layout, map.addr as *mut u8, zap_ranges, commitment_present); }
                    return true;
                }
            }
        }
        self.write(p);
        false
    }
    pub fn write(&self, p: &ProofParts) {
        self.quiesce();
        for i in 0..self.state.claimed.len() { self.state.populate_once(i); }
        let layout = Layout::parts(p);
        if layout == self.state.layout {
            if let Some(map) = self.state.mapped() {
                let commitment_present = p.published_commitment.as_ref()
                    .is_some_and(|publication| publication.matches(&self.state, layout.commitment));
                if commitment_present || p.commitment.len() == layout.commitment {
                    unsafe { encode_into(p, layout, map.addr as *mut u8, commitment_present); }
                    return;
                }
            }
        }
        // A generic modulus/layout or unsupported file mapping still gets exactly the codec.
        // Ordinary write shares the harness's persistence contract: neither path calls fsync.
        std::fs::write(&self.state.path, encode_vec(p)).expect("write proof");
    }
    fn quiesce(&self) {
        self.finish_setup();
        if let Some(job) = self.populate.get() { par::pool().quiesce(job); }
    }
}
impl Drop for Output { fn drop(&mut self) { self.quiesce(); } }

fn encode_vec(p: &ProofParts) -> Vec<u8> {
    let layout = Layout::parts(p);
    let mut bytes = vec![0; layout.len()];
    unsafe { encode_into(p, layout, bytes.as_mut_ptr(), false); }
    bytes
}

/// Pack commitment coefficients into the buffer faulted in by idle workers. The ring math and
/// transcript absorb stay unchanged; chunks cover disjoint, whole coefficient encodings.
pub(super) fn pack_commitment(values: &[u128], q: u128, mut bytes: Vec<u8>) -> Vec<u8> {
    pack_into(values, q, &mut bytes);
    bytes
}

/// [`pack_commitment`] into an existing buffer.
pub(super) fn pack_into(values: &[u128], q: u128, bytes: &mut [u8]) {
    let width = rq::coefficient_bytes(q);
    assert_eq!(bytes.len(), width * values.len());
    let per = values.len().div_ceil(par::threads()).max(1);
    std::thread::scope(|scope| {
        for (dst, values) in bytes.chunks_mut(per * width).zip(values.chunks(per)) {
            scope.spawn(move || {
                match width {
                    5 => pack_fixed::<5>(dst, values, q),
                    6 => pack_fixed::<6>(dst, values, q),
                    7 => pack_fixed::<7>(dst, values, q),
                    8 => pack_fixed::<8>(dst, values, q),
                    _ => {
                        for (slot, &x) in dst.chunks_exact_mut(width).zip(values) {
                            debug_assert!(x < q, "a coefficient is not reduced");
                            slot.copy_from_slice(&x.to_le_bytes()[..width]);
                        }
                    }
                }
            });
        }
    });
}

#[inline(always)]
fn pack_fixed<const W: usize>(dst: &mut [u8], values: &[u128], q: u128) {
    let (slots, _) = dst.as_chunks_mut::<W>();
    for (slot, &x) in slots.iter_mut().zip(values) {
        debug_assert!(x < q, "a coefficient is not reduced");
        let bytes = x.to_le_bytes();
        *slot = core::array::from_fn(|i| bytes[i]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{codec, pack_folded, Proof, RingElement648};
    use bincode::Options;

    fn fixture(n: usize) -> (ProofParts, Vec<u8>) {
        let mut state = 0x123456789abcdef0u64;
        let mut next = || {
            state ^= state << 13; state ^= state >> 7; state ^= state << 17; state
        };
        let mut elements: Vec<_> = (0..n).map(|_| {
            let mut e = RingElement648::zero(Representation::Coefficients);
            for c in &mut e.v { *c = next() as i16; }
            e
        }).collect();
        if let Some(first) = elements.first_mut() {
            first.v[..5].copy_from_slice(&[i16::MIN, -1, 0, 1, i16::MAX]);
        }
        let p = ProofParts {
            modulus: 35039150080,
            published_commitment: None,
            commitment: (0..n * 648 + 3).map(|_| next() as u8).collect(),
            partials: (0..n + 2).map(|_| (next() as u128) << 64 | next() as u128).collect(),
            rounds: (0..n + 1).map(|_| [[next(), next(), next()], [next(), next(), next()]]).collect(),
            opened: [next(), next(), next()],
            row: (0..n * 13 + 1).map(|_| next() as u8).collect(),
            folded: Some(FoldedWitness::of(elements)),
        };
        let reference = Proof {
            version: 1, modulus: p.modulus, commitment: p.commitment.clone(),
            partials: p.partials.clone(), rounds: p.rounds.clone(), opened: p.opened,
            row: p.row.clone(), folded: pack_folded(p.folded.as_ref().unwrap()),
        };
        let bytes = codec().serialize(&reference).unwrap();
        (p, bytes)
    }

    #[test]
    fn parallel_encoder_matches_bincode_and_preserves_guards() {
        for n in [0, 1, 3, 37, 129] {
            let (p, want) = fixture(n);
            let layout = Layout::parts(&p);
            assert_eq!(layout.len(), want.len());
            assert_eq!(encode_vec(&p), want, "elements {n}");
            let mut guarded = vec![0x5a; layout.len() + 34];
            unsafe { encode_into(&p, layout, guarded.as_mut_ptr().add(17), false); }
            assert_eq!(&guarded[..17], &[0x5a; 17]);
            assert_eq!(&guarded[17..17 + want.len()], &want);
            assert_eq!(&guarded[17 + want.len()..], &[0x5a; 17]);
        }
    }

    #[test]
    fn parallel_commitment_pack_matches_existing_wire_for_all_widths() {
        for width in 1..=12 {
            let q = (1u128 << (8 * width - 1)) + 17;
            let values: Vec<_> = (0..1003u128).map(|x| (x * x * 7919 + 1) % q).collect();
            let old = rq::pack_ring_elements(&values, q);
            assert_eq!(pack_commitment(&values, q, vec![0; old.len()]), old, "width {width}");
        }
        assert_eq!(Layout::instance(35039150080).len(), 13958612);
    }

    fn test_output(path: &str, layout: Layout, force_write: bool) -> Output {
        let map = OnceLock::new();
        if force_write { assert!(map.set(None).is_ok()); }
        Output {
            state: Arc::new(State {
                buffer_ready: std::sync::atomic::AtomicBool::new(true),
            setup_done: std::sync::atomic::AtomicBool::new(true),
                path: path.to_owned(),
                claimed: (0..layout.len().div_ceil(CHUNK)).map(|_| std::sync::atomic::AtomicBool::new(false)).collect(),
                layout,
                map,
                fallback_commitment: OnceLock::new(),
            }),
            setup: Mutex::new(None),
            populate: OnceLock::new(),
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn direct_mapped_commitment_and_fallback_match_bincode() {
        let (mut proof, wire) = fixture(2);
        let raw_commitment = proof.commitment.clone();
        let path = std::env::temp_dir().join(format!("labinius-direct-map-{}", std::process::id()));
        let other = path.with_extension("other");
        let layout = Layout::parts(&proof);

        // 1. Direct write into the output file mapping: zero heap commitment Vec, exact wire output.
        let output = test_output(path.to_str().unwrap(), layout, false);
        let mut target = output.commitment_target();
        assert!(matches!(target.0, CommitmentDest::Mapped { .. }));
        target.as_mut_slice().copy_from_slice(&raw_commitment);
        assert_eq!(target.as_slice(), &raw_commitment);
        let (empty_buf, published) = target.finish();
        assert!(empty_buf.is_empty());
        assert!(published.is_some());
        proof.commitment = empty_buf;
        proof.published_commitment = published;
        assert_eq!(Layout::parts(&proof), layout);
        assert!(output.write_and_zap(&proof, &[]));
        assert_eq!(std::fs::read(&path).unwrap(), wire);

        // 2. Fallback heap target when mapping is disabled produces byte-identical output.
        let fallback = test_output(other.to_str().unwrap(), layout, true);
        let mut target = fallback.commitment_target();
        assert!(matches!(target.0, CommitmentDest::Heap(_)));
        target.as_mut_slice().copy_from_slice(&raw_commitment);
        let (heap_buf, published) = target.finish();
        assert_eq!(heap_buf, raw_commitment);
        assert!(published.is_none());
        proof.commitment = heap_buf;
        proof.published_commitment = published;
        assert!(!fallback.write_and_zap(&proof, &[]));
        assert_eq!(std::fs::read(&other).unwrap(), wire);

        drop((output, fallback));
        std::fs::remove_file(path).unwrap();
        std::fs::remove_file(other).unwrap();
    }

    #[test]
    fn file_mapping_and_write_fallback_match_bincode() {
        let path = std::env::temp_dir().join(format!("labinius-tail-output-{}", std::process::id()));
        for n in [0, 1, 37, 1000] {
            let (p, want) = fixture(n);
            for force_write in [false, true] {
                let output = test_output(path.to_str().unwrap(), Layout::parts(&p), force_write);
                output.populate();
                output.write(&p);
                #[cfg(target_os = "linux")]
                if !force_write { assert!(output.state.mapped().is_some(), "test filesystem must support mapping"); }
                assert_eq!(std::fs::read(&path).unwrap(), want, "n {n}, fallback {force_write}");
                drop(output);
            }
            // A different runtime shape must also use the generic write path.
            let output = test_output(path.to_str().unwrap(), Layout::instance(p.modulus), false);
            output.write(&p);
            assert_eq!(std::fs::read(&path).unwrap(), want);
        }
        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(all(target_os = "linux", not(test)))]
fn spawn_setup_raw(f: Box<dyn FnOnce() + Send + 'static>) -> bool {
    use core::ffi::c_void;
    const STACK: usize = 256 << 10;
    const PTHREAD_CREATE_DETACHED: i32 = 1;
    #[repr(C, align(16))]
    struct Stack([u8; STACK]);
    #[repr(C, align(16))]
    struct Attr([u8; 128]);
    static mut SETUP_STACK: Stack = Stack([0; STACK]);
    static USED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    extern "C" {
        fn pthread_attr_init(attr: *mut Attr) -> i32;
        fn pthread_attr_setdetachstate(attr: *mut Attr, state: i32) -> i32;
        fn pthread_attr_setstack(attr: *mut Attr, stack: *mut c_void, size: usize) -> i32;
        fn pthread_attr_destroy(attr: *mut Attr) -> i32;
        fn pthread_create(
            thread: *mut usize,
            attr: *const Attr,
            start: extern "C" fn(*mut c_void) -> *mut c_void,
            arg: *mut c_void,
        ) -> i32;
    }
    extern "C" fn entry(arg: *mut c_void) -> *mut c_void {
        let job: Box<Box<dyn FnOnce() + Send + 'static>> = unsafe { Box::from_raw(arg.cast()) };
        (*job)();
        core::ptr::null_mut()
    }
    if USED.swap(true, std::sync::atomic::Ordering::AcqRel) {
        std::thread::spawn(move || f());
        return true;
    }
    let arg = Box::into_raw(Box::new(f));
    let mut attr = Attr([0; 128]);
    let mut tid = 0usize;
    let ok = unsafe {
        pthread_attr_init(&mut attr) == 0
            && pthread_attr_setdetachstate(&mut attr, PTHREAD_CREATE_DETACHED) == 0
            && pthread_attr_setstack(&mut attr, core::ptr::addr_of_mut!(SETUP_STACK.0).cast::<c_void>(), STACK) == 0
            && pthread_create(&mut tid, &attr, entry, arg.cast::<c_void>()) == 0
    };
    unsafe { pthread_attr_destroy(&mut attr) };
    if !ok {
        let job: Box<Box<dyn FnOnce() + Send + 'static>> = unsafe { Box::from_raw(arg) };
        std::thread::spawn(move || (*job)());
    }
    true
}
