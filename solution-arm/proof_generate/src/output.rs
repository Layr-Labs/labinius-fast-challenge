//! The fixed proof wire layout, encoded directly into preallocated file pages.
//! The layout and idle-work design follow the x86 track's Output implementation.
use super::{rq, FoldedWitness, COLUMNS, LIMIT, LOG_PACKED, RING_ELEMENTS};
use labinius::par;
use labinius::ring::Representation;
use std::sync::{Arc, Mutex, OnceLock};

pub(super) struct ProofParts {
    pub modulus: u128,
    pub commitment: Commitment,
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
            commitment: p.commitment.len(),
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

/// A finalized commitment. Keeping a mapped extent alive lets a later writer
/// still encode the proof into a different destination.
pub(super) struct Commitment(Storage);

enum Storage {
    Heap(Vec<u8>),
    File(Arc<State>),
}

impl Commitment {
    pub fn len(&self) -> usize {
        match &self.0 {
            Storage::Heap(bytes) => bytes.len(),
            Storage::File(owner) => owner.layout.commitment,
        }
    }

    pub fn heap(&self) -> Option<&[u8]> {
        match &self.0 { Storage::Heap(bytes) => Some(bytes), Storage::File(_) => None }
    }

    fn owns_extent(&self, state: &Arc<State>) -> bool {
        matches!(&self.0, Storage::File(owner) if Arc::ptr_eq(owner, state))
    }

    /// Caller provides a disjoint writable destination. File-backed bytes are
    /// finalized, and Output refuses to overwrite that extent with another proof.
    unsafe fn copy_range(&self, start: usize, dst: *mut u8, len: usize) {
        let src = match &self.0 {
            Storage::Heap(bytes) => bytes.as_ptr(),
            Storage::File(owner) => (owner.mapped().unwrap().addr + Layout::HEAD) as *const u8,
        };
        core::ptr::copy_nonoverlapping(src.add(start), dst, len);
    }
}

/// # Safety
/// `out` is writable for exactly `layout.len()` bytes and is disjoint from source bytes being copied. A commitment already in place is skipped.
/// The caller must supply Layout::parts(p). Only disjoint output ranges are sent to workers.
unsafe fn encode_into(p: &ProofParts, layout: Layout, out: *mut u8, commitment_present: bool) {
    assert_eq!(layout, Layout::parts(p));
    assert!(layout.len() as u64 <= LIMIT, "proof exceeds the size limit");
    let put = |at: &mut usize, bytes: &[u8]| {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), out.add(*at), bytes.len());
        *at += bytes.len();
    };
    let mut at = 0;
    put(&mut at, &1u32.to_le_bytes());
    put(&mut at, &p.modulus.to_le_bytes());
    put(&mut at, &(p.commitment.len() as u64).to_le_bytes());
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
    let ctasks = if commitment_present || p.commitment.len() == 0 { 0 } else { 4 };
    let ftasks = if elements.is_empty() { 0 } else { 4 * par::threads() };
    if ctasks + ftasks > 0 {
        par::pool().run(ctasks + ftasks, |i| {
            let out = addr as *mut u8;
            if i < ctasks {
                let (s, e) = par::block(p.commitment.len(), ctasks, i, 4096);
                p.commitment.copy_range(s, out.add(Layout::HEAD + s), e - s);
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
    assert!(layout.len() as u64 <= LIMIT, "proof exceeds the size limit");
    let put = |at: &mut usize, bytes: &[u8]| {
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), out.add(*at), bytes.len());
        *at += bytes.len();
    };
    let mut at = 0;
    put(&mut at, &1u32.to_le_bytes());
    put(&mut at, &p.modulus.to_le_bytes());
    put(&mut at, &(p.commitment.len() as u64).to_le_bytes());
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
    let comm_base = p.commitment.heap().map(|bytes| bytes.as_ptr() as usize);
    let comm_len = p.commitment.len();
    let fold_base = if elements.is_empty() { 0 } else { elements.as_ptr() as usize };
    let fold_bytes = elements.len() * core::mem::size_of::<super::RingElement648>();
    par::pool().run(parts, |part| {
        let out = addr as *mut u8;
        if comm_len > 0 && (!commitment_present || comm_base.is_some()) {
            let (s, e) = par::block(comm_len, parts, part, 4096);
            if !commitment_present {
                p.commitment.copy_range(s, out.add(Layout::HEAD + s), e - s);
            }
            if let Some(base) = comm_base {
                let lo = (base + s + 4095) & !4095;
                let hi = (base + e) & !4095;
                if hi > lo { sys::madvise(lo as *mut u8, hi - lo, 4); }
            }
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
    path: String,
    layout: Layout,
    map: OnceLock<Option<Mapped>>,
    /// Per 2 MiB chunk of the mapping: its pre-fault has been taken on by some thread.
    claimed: Vec<std::sync::atomic::AtomicBool>,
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
    commitment_taken: bool,
}
impl Output {
    pub fn start(path: &str, q: u128) -> Self {
        let layout = Layout::instance(q);
        let claimed = (0..layout.len().div_ceil(CHUNK)).map(|_| std::sync::atomic::AtomicBool::new(false)).collect();
        let state = Arc::new(State { path: path.to_owned(), layout, map: OnceLock::new(), claimed });
        let worker = Arc::downgrade(&state);
        let setup = std::thread::spawn(move || {
            if let Some(state) = worker.upgrade() {
                let _ = state.mapped();
            }
        });
        Self { state, setup: Mutex::new(Some(setup)), populate: OnceLock::new(), commitment_taken: false }
    }
    fn finish_setup(&self) {
        if let Some(thread) = self.setup.lock().unwrap().take() {
            thread.join().expect("output preparation thread panicked");
        }
    }
    /// The producer and transcript helpers share the file extent only within this
    /// call. The pool joins them before the producer returns. Other output tasks
    /// may prefault pages, but never modify commitment bytes during this phase.
    pub fn build_commitment(&mut self, produce: impl FnOnce(&mut [u8])) -> Commitment {
        assert!(!self.commitment_taken, "commitment produced once per output");
        self.commitment_taken = true;
        let len = self.state.layout.commitment;
        if let Some(map) = self.state.mapped() {
            let dst = (map.addr + Layout::HEAD) as *mut u8;
            produce(unsafe { core::slice::from_raw_parts_mut(dst, len) });
            Commitment(Storage::File(Arc::clone(&self.state)))
        } else {
            let mut bytes = vec![0; len];
            produce(&mut bytes);
            Commitment(Storage::Heap(bytes))
        }
    }

    fn commitment_present(&self, p: &ProofParts) -> bool {
        let direct = p.commitment.owns_extent(&self.state);
        assert!(direct || !self.commitment_taken || self.state.mapped().is_none(),
                "output already owns a different finalized commitment");
        direct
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
    /// `w` faults chunk `w` of the proof mapping after its pair `w + 1`, so one chunk at a time
    /// (alone a 2 MiB chunk takes 0.24 ms; seven at once take 0.9 ms each, the file system
    /// serialises them), and the next thread builds the challenge tables after its first pair.
    /// Each thread gives up at most 0.3 ms. Chunks no thread took are faulted before the encode.
    pub fn between(&self) -> Box<dyn Fn(usize, usize) + Send + Sync> {
        let state = self.state.clone();
        Box::new(move |w, pairs| {
            let chunks = state.claimed.len();
            // the last chunk first: the encode faults its own pages from the start of the mapping,
            // so the tail of the file is the part still cold when the commit ends
            let chunk = chunks - 1 - w.min(chunks - 1);
            if w < chunks && pairs == w + 1 { state.populate_once(chunk); }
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
        let commitment_present = self.commitment_present(p);
        let layout = Layout::parts(p);
        if layout == self.state.layout {
            if let Some(map) = self.state.mapped() {
                unsafe { encode_into_and_zap(p, layout, map.addr as *mut u8, zap_ranges, commitment_present); }
                return true;
            }
        }
        self.write(p);
        false
    }
    pub fn write(&self, p: &ProofParts) {
        self.quiesce();
        for i in 0..self.state.claimed.len() { self.state.populate_once(i); }
        let commitment_present = self.commitment_present(p);
        let layout = Layout::parts(p);
        if layout == self.state.layout {
            if let Some(map) = self.state.mapped() {
                unsafe { encode_into(p, layout, map.addr as *mut u8, commitment_present); }
                return;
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
            commitment: Commitment(Storage::Heap((0..n * 648 + 3).map(|_| next() as u8).collect())),
            partials: (0..n + 2).map(|_| (next() as u128) << 64 | next() as u128).collect(),
            rounds: (0..n + 1).map(|_| [[next(), next(), next()], [next(), next(), next()]]).collect(),
            opened: [next(), next(), next()],
            row: (0..n * 13 + 1).map(|_| next() as u8).collect(),
            folded: Some(FoldedWitness::of(elements)),
        };
        let reference = Proof {
            version: 1, modulus: p.modulus, commitment: p.commitment.heap().unwrap().to_vec(),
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
            state: Arc::new(State { path: path.to_owned(), claimed: (0..layout.len().div_ceil(CHUNK)).map(|_| std::sync::atomic::AtomicBool::new(false)).collect(), layout, map }),
            setup: Mutex::new(None),
            populate: OnceLock::new(),
            commitment_taken: false,
        }
    }

    #[test]
    fn produced_commitment_survives_output_and_encodes_to_another_destination() {
        let path = std::env::temp_dir().join(format!("labinius-commit-map-{}", std::process::id()));
        let other = path.with_extension("other");
        let check_wire = |actual: Vec<u8>, expected: &[u8]| {
            assert_eq!(actual.len(), expected.len());
            assert_eq!(actual.iter().zip(expected).position(|(a, b)| a != b), None);
        };
        for (force_write, finish_in_original) in [(true, false), (false, true), (false, false)] {
            let (mut proof, expected) = fixture(37);
            let layout = Layout::parts(&proof);
            let input = proof.commitment.heap().unwrap().to_vec();
            let mut first = test_output(path.to_str().unwrap(), layout, force_write);
            proof.commitment = first.build_commitment(|dst| dst.copy_from_slice(&input));
            #[cfg(target_os = "linux")]
            assert_eq!(proof.commitment.owns_extent(&first.state), !force_write);
            first.write(&proof);
            check_wire(std::fs::read(&path).unwrap(), &expected);
            if finish_in_original {
                #[cfg(target_os = "linux")]
                {
                    assert!(first.write_and_zap(&proof, &[]));
                    check_wire(std::fs::read(&path).unwrap(), &expected);
                }
                // write_and_zap consumes the separate heap-backed folded witness.
                continue;
            }
            drop(first);
            check_wire(encode_vec(&proof), &expected);
            let second = test_output(other.to_str().unwrap(), layout, false);
            second.write(&proof);
            check_wire(std::fs::read(&other).unwrap(), &expected);
            #[cfg(target_os = "linux")]
            if !force_write {
                assert!(second.write_and_zap(&proof, &[]));
                check_wire(std::fs::read(&other).unwrap(), &expected);
            }
        }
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
