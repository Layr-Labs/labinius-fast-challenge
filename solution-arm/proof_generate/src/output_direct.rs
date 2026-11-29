//! The fixed proof wire layout, encoded directly into preallocated file pages.
//! The layout and idle-work design follow the x86 track's Output implementation.
use super::{rq, FoldedWitness, COLUMNS, LIMIT, LOG_PACKED, RING_ELEMENTS};
use labinius::par;
use labinius::ring::Representation;
use std::sync::{Arc, OnceLock};

pub(super) enum Commitment {
    Owned(Vec<u8>),
    Mapped(MappedCommitment),
}

pub(super) struct MappedCommitment {
    owner: Arc<State>,
}

impl Commitment {
    pub fn comparison_mapped(&self) -> bool { matches!(self, Self::Mapped(_)) }

    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Owned(bytes) => bytes,
            Self::Mapped(payload) => {
                let owner = &payload.owner;
                let map = owner.mapped().expect("a sealed commitment owns its mapping");
                // The Arc keeps the map alive. Only fill_commitment writes this range.
                // The final writer skips it or takes an owned copy before replacing the file.
                unsafe { core::slice::from_raw_parts((map.addr + Layout::HEAD) as *const u8,
                                                     owner.layout.commitment) }
            }
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Owned(bytes) => bytes.len(),
            Self::Mapped(payload) => payload.owner.layout.commitment,
        }
    }

    fn make_owned(&mut self) {
        if matches!(self, Self::Mapped(_)) {
            *self = Self::Owned(self.as_bytes().to_vec());
        }
    }
}

enum CommitTarget {
    Owned(Vec<u8>),
    Mapped,
}

pub(super) struct ProofParts {
    pub modulus: u128,
    pub commitment: Commitment,
    pub partials: Vec<u128>,
    pub rounds: Vec<[[u64; 3]; 2]>,
    pub opened: [u64; 3],
    pub row: Vec<u8>,
    pub folded: FoldedWitness,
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
            folded: 4 * rq::N * p.folded.elements().len(),
        }
    }
    fn middle_at(self) -> usize { Self::HEAD + self.commitment }
    fn folded_at(self) -> usize {
        self.middle_at() + 8 + 16 * self.partials + 8 + 48 * self.rounds + 24 + 8 + self.row + 8
    }
    fn len(self) -> usize { self.folded_at() + self.folded }
}

/// # Safety
/// `out` is writable for `layout.len()` bytes. For a mapped commitment it must
/// be that mapping. The writer skips the mapped commitment range. All other
/// output ranges are disjoint from the source fields in `p`.
/// The caller must supply Layout::parts(p). Only disjoint output ranges are sent to workers.
unsafe fn encode_into(p: &ProofParts, layout: Layout, out: *mut u8) {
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

    let elements = p.folded.elements();
    assert!(elements.iter().all(|e| e.representation == Representation::Coefficients));
    let addr = out as usize;
    let owned: &[u8] = match &p.commitment {
        Commitment::Owned(bytes) => bytes,
        Commitment::Mapped(_) => &[],
    };
    let ctasks = if owned.is_empty() { 0 } else { 4 };
    let ftasks = if elements.is_empty() { 0 } else { 4 * par::threads() };
    par::pool().run(ctasks + ftasks, |i| {
        let out = addr as *mut u8;
        if i < ctasks {
            let (s, e) = par::block(owned.len(), ctasks, i, 4096);
            core::ptr::copy_nonoverlapping(owned.as_ptr().add(s), out.add(Layout::HEAD + s), e - s);
        } else {
            let (s, e) = par::block(elements.len(), ftasks, i - ctasks, 1);
            let mut dst = out.add(layout.folded_at() + 4 * rq::N * s);
            // The widening loop vectorizes on NEON; the temporary gives it aligned i32 stores.
            let mut wide = [0i32; rq::N];
            for element in &elements[s..e] {
                for (w, &c) in wide.iter_mut().zip(&element.v) { *w = (c as i32).to_le(); }
                core::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, dst, 4 * rq::N);
                dst = dst.add(4 * rq::N);
            }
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
    setup: Option<std::thread::JoinHandle<CommitTarget>>,
    populate: OnceLock<&'static par::IdleJob>,
}
impl Output {
    pub fn start(path: &str, q: u128) -> Self {
        let layout = Layout::instance(q);
        let claimed = (0..layout.len().div_ceil(CHUNK)).map(|_| std::sync::atomic::AtomicBool::new(false)).collect();
        let state = Arc::new(State { path: path.to_owned(), layout, map: OnceLock::new(), claimed });
        let worker = state.clone();
        let setup = std::thread::spawn(move || {
            // Set up the file while main maps the key and the input table.
            if worker.mapped().is_some() && q == super::MODULUS {
                let chunks = layout.middle_at().div_ceil(CHUNK);
                for i in 0..chunks { worker.populate_once(i); }
                return CommitTarget::Mapped;
            }
            let mut bytes = vec![0u8; layout.commitment];
            for offset in (0..bytes.len()).step_by(4096) {
                unsafe { core::ptr::write_volatile(bytes.as_mut_ptr().add(offset), 0); }
            }
            CommitTarget::Owned(bytes)
        });
        Self { state, setup: Some(setup), populate: OnceLock::new() }
    }

    fn finish_setup(&mut self) -> Option<CommitTarget> {
        self.setup.take().map(|thread| thread.join().expect("output preparation thread panicked"))
    }

    pub fn fill_commitment(&mut self, fill: impl FnOnce(&mut [u8])) -> Commitment {
        match self.finish_setup().expect("commitment buffer used once") {
            CommitTarget::Owned(mut bytes) => {
                fill(&mut bytes);
                Commitment::Owned(bytes)
            }
            CommitTarget::Mapped => {
                let map = self.state.mapped().expect("a mapped commitment has a prepared mapping");
                // The single-use setup target gives exclusive access to this byte range.
                // The callback must finish writing before the shared payload is returned.
                let dst = unsafe {
                    core::slice::from_raw_parts_mut((map.addr + Layout::HEAD) as *mut u8,
                                                   self.state.layout.commitment)
                };
                fill(dst);
                Commitment::Mapped(MappedCommitment { owner: self.state.clone() })
            }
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
    pub fn comparison_mapped(&self) -> bool { self.state.mapped().is_some() }

    pub fn write(&mut self, p: &mut ProofParts) {
        self.quiesce();
        for i in 0..self.state.claimed.len() { self.state.populate_once(i); }
        let layout = Layout::parts(p);
        if let Commitment::Mapped(payload) = &p.commitment {
            assert!(Arc::ptr_eq(&payload.owner, &self.state), "commitment belongs to a different mapping");
        }
        if layout == self.state.layout {
            if let Some(map) = self.state.mapped() {
                unsafe { encode_into(p, layout, map.addr as *mut u8); }
                return;
            }
        }
        // A generic modulus/layout or unsupported file mapping still gets exactly the codec.
        // Ordinary write shares the harness's persistence contract: neither path calls fsync.
        // Take a copy before a different layout can truncate the mapped file.
        p.commitment.make_owned();
        std::fs::write(&self.state.path, encode_vec(p)).expect("write proof");
    }
    fn quiesce(&mut self) {
        let _ = self.finish_setup();
        if let Some(job) = self.populate.get() { par::pool().quiesce(job); }
    }
}
impl Drop for Output { fn drop(&mut self) { self.quiesce(); } }

fn encode_vec(p: &ProofParts) -> Vec<u8> {
    assert!(matches!(p.commitment, Commitment::Owned(_)));
    let layout = Layout::parts(p);
    let mut bytes = vec![0; layout.len()];
    unsafe { encode_into(p, layout, bytes.as_mut_ptr()); }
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
            commitment: Commitment::Owned((0..n * 648 + 3).map(|_| next() as u8).collect()),
            partials: (0..n + 2).map(|_| (next() as u128) << 64 | next() as u128).collect(),
            rounds: (0..n + 1).map(|_| [[next(), next(), next()], [next(), next(), next()]]).collect(),
            opened: [next(), next(), next()],
            row: (0..n * 13 + 1).map(|_| next() as u8).collect(),
            folded: FoldedWitness::of(elements),
        };
        let reference = Proof {
            version: 1, modulus: p.modulus, commitment: p.commitment.as_bytes().to_vec(),
            partials: p.partials.clone(), rounds: p.rounds.clone(), opened: p.opened,
            row: p.row.clone(), folded: pack_folded(&p.folded),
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
            unsafe { encode_into(&p, layout, guarded.as_mut_ptr().add(17)); }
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
            setup: None,
            populate: OnceLock::new(),
        }
    }

    #[test]
    fn file_mapping_and_write_fallback_match_bincode() {
        let path = std::env::temp_dir().join(format!("labinius-tail-output-{}", std::process::id()));
        for n in [0, 1, 37, 1000] {
            let (mut p, want) = fixture(n);
            for force_write in [false, true] {
                let mut output = test_output(path.to_str().unwrap(), Layout::parts(&p), force_write);
                output.populate();
                output.write(&mut p);
                #[cfg(target_os = "linux")]
                if !force_write { assert!(output.state.mapped().is_some(), "test filesystem must support mapping"); }
                assert_eq!(std::fs::read(&path).unwrap(), want, "n {n}, fallback {force_write}");
                drop(output);
            }
            // A different runtime shape must also use the generic write path.
            let mut output = test_output(path.to_str().unwrap(), Layout::instance(p.modulus), false);
            output.write(&mut p);
            assert_eq!(std::fs::read(&path).unwrap(), want);
        }
        std::fs::remove_file(path).unwrap();
    }
}
