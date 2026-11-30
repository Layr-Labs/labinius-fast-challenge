//! The commitment modulo `Q = 9721 * M`, `M = 55 * 2^16`, with one witness transform per element
//! (the x86 track's "SMS" commitment, after mpjunior92's submission 85c24ce6).
//!
//! `t mod 9721` comes from the transform exactly as in [`super::commit`] ("base" row).
//!
//! Four signed digit rows reconstruct the same public matrix modulo `M`.
//! Full-size keys also vanish at two evaluations modulo 487 for each class
//! of coefficient indices modulo four. The digit inverse gives centered
//! residues modulo 9721. The side checks recover sparse additions of 9721.
//! A class that fails the recovery check uses the exact integer repair.
//! The build enables statistical recovery only for the certified key image.
use super::*;
use crate::ntt::{centered, for_blocks};

#[path = "sms_lattice4.rs"]
#[allow(dead_code)]
mod lattice;
#[path = "sms_zero.rs"]
mod zero;

/// The transform prime, by index into [`PRIMES`].
const PB: usize = 1;
const P1: u32 = PRIMES[PB];
const PHASE_EXACT_K: u16 = 29623;
const _: () = assert!((PHASE_EXACT_K as u32 * P1) & 0xffff == 0xffff);

/// For an input in [-16384, 16384], this phase makes signed high
/// multiplication by -9721 return the exact centered residue.
fn phase_word(mean: i16) -> i16 {
    (65536 * i32::from(mean) - 16384).div_euclid(P1 as i32) as i16
}
/// The digit-encoded factor of the modulus.
pub const TAIL: u32 = lattice::M as u32;
/// The commitment modulus.
pub const MODULUS: u128 = P1 as u128 * TAIL as u128;
const _: () = assert!(MODULUS == 35_039_150_080);
const _: () = assert!(MODULUS >= 34_816_965_049, "the module-BKZ floor");
/// Digit rows per element.
pub const DIGITS: usize = lattice::DIGITS;
/// Rows per element: `A mod 9721`, then the four digit rows, all transformed modulo 9721.
pub const ROWS: usize = 1 + DIGITS;
/// Elements per statistically recombined digit chunk.
pub const CHUNK: usize = 104;
const _: () = assert!(CHUNK % LOCK == 0);
// This digest identifies the natural-order digit image used for the C104 hex
// certificate. The mean images are built from those exact digits below.
const CERTIFIED_DIGITS: &str = "665cc58bf2998fa9399c3b4e9c51f4c7a05de2322400a9a79c27f56e572f8dd7";
/// Unit terms of one reduced product coefficient: a witness coefficient `i < 512` times a
/// coefficient `x < 648` folds onto coefficient `i + x` and, for `i + x >= 648`, two more.
const TERMS: i64 = 836;
// Partial matrices can use the encoder's nearest-plane result. Its largest
// coordinate bound is below 62. For exact repair, at most two coefficients
// contribute to any one weight, so even this wider digit fits the byte dot.
const REPAIR_DIGIT_MAX: i16 = 63;
const _: () = assert!(2 * REPAIR_DIGIT_MAX <= i8::MAX as i16);
const _: () = assert!(2 * crate::RING_ELEMENTS as i64 * TERMS * (REPAIR_DIGIT_MAX as i64) < i32::MAX as i64);

/// The SMS matrix: in the transform domain, slot `j` of row `r` of element `m` is
/// `data[(((m / 8) N + j) ROWS + r) 8 + m % 8]`, centered residues, so that one vector holds the
/// eight elements of a tile, each residue negated because the forward kernel transforms `-s` and
/// multiplied by [`KEY_SCALE`] `= 324^-1` so that the inverses need no `1 / r`; per chunk and digit
/// the centered residue
/// of the mean modulo 9721; and the weighted sum of all means modulo `M`.
pub struct SmsMatrix {
    pub elements: usize,
    pub data: std::borrow::Cow<'static, [i16]>,
    /// The prime-domain digit means, followed by the base accumulator seed.
    pub mean_residues: std::borrow::Cow<'static, [i16]>,
    /// Present only for the certified image whose digit rows carry -65536.
    phase: Option<&'static [i16]>,
    /// True when the transformed key carries the rotated forward-diagonal reciprocal scale.
    gauged: bool,
    /// True when `data` is stored chunk-slot-sequentially `[chunk][slot][g_in_chunk][row][lane]`.
    seq_keys: bool,
    /// `sum_{d, c} W_d mean_{d,c} mod M`, by coefficient.
    pub mu: std::borrow::Cow<'static, [u32]>,
    /// The digit rows in the coefficient domain, `digits[(m DIGITS + d) N + coefficient]`
    /// (`|digit| <= 42`), read only by [`repair`].
    pub digits: std::borrow::Cow<'static, [i8]>,
    /// The exact integer mean `floor(S1 / 2)` of each chunk's digit sums,
    /// `mean_int[(c DIGITS + d) N + coefficient]`.
    pub mean_int: std::borrow::Cow<'static, [i32]>,
    /// Two evaluations of each floor mean in each coefficient class.
    pub mean_side: std::borrow::Cow<'static, [zero::MeanSide]>,
    pub certified: bool,
}

/// `len` little-endian `T` at `image`, if it is exactly that long and aligned.
fn view<T>(image: &'static [u8], len: usize) -> Option<&'static [T]> {
    if image.len() != len * core::mem::size_of::<T>()
        || image.as_ptr() as usize % core::mem::align_of::<T>() != 0
        || cfg!(target_endian = "big")
    {
        return None;
    }
    // SAFETY: in bounds, aligned, and every bit pattern is a valid i16 / u32.
    Some(unsafe { core::slice::from_raw_parts(image.as_ptr() as *const T, len) })
}

/// The key image mapped a second time, straight from the executable file, so that it is read on
/// 2 MiB pages without being copied. The ELF loader maps the image on 4 KiB pages (the file offset
/// and the address of a load segment agree modulo 64 KiB only); the page cache, however, holds the
/// linker's output in 2 MiB folios, and a mapping whose address agrees with its file offset modulo
/// 2 MiB, advised `MADV_HUGEPAGE`, gets them as single entries: about 19 TLB entries for the 37 MB
/// stream instead of 9,000, and prefetch across page boundaries. The record copied the image into
/// anonymous huge pages for this (eight threads, about 1.3 ms before the commit could start).
/// The source image (its address), the mapping of it and its length.
static KEY: std::sync::OnceLock<(usize, usize, usize)> = std::sync::OnceLock::new();

/// Maps the key image for [`SmsMatrix::from_images`]. With `LABINIUS_KEY_IN_PLACE` set, or when
/// the executable cannot be mapped that way, the loader's mapping is read instead.
pub fn map_key(image: &'static [u8]) {
    if image.is_empty() || std::env::var_os("LABINIUS_KEY_IN_PLACE").is_some() {
        return;
    }
    if let Some(at) = map_image(image) {
        let _ = KEY.set((image.as_ptr() as usize, at, image.len()));
    }
}

/// `image` (bytes of this executable's file) mapped from `/proc/self/exe` at an address congruent
/// to its file offset modulo 2 MiB, with `MADV_HUGEPAGE`; `None` if anything is not as expected.
#[cfg(target_os = "linux")]
fn map_image(image: &'static [u8]) -> Option<usize> {
    use std::os::fd::AsRawFd;
    extern "C" {
        fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
        fn munmap(addr: *mut u8, len: usize) -> i32;
        fn madvise(addr: *mut u8, len: usize, advice: i32) -> i32;
    }
    const HUGE: usize = 2 << 20;
    let (at, len) = (image.as_ptr() as usize, image.len());
    // the image's file offset, from the line of /proc/self/maps that holds it
    let maps = std::fs::read_to_string("/proc/self/maps").ok()?;
    let offset = maps.lines().find_map(|line| {
        let mut fields = line.split_ascii_whitespace();
        let (start, end) = fields.next()?.split_once('-')?;
        let (start, end) = (usize::from_str_radix(start, 16).ok()?, usize::from_str_radix(end, 16).ok()?);
        let _perms = fields.next()?;
        let offset = usize::from_str_radix(fields.next()?, 16).ok()?;
        (start <= at && at + len <= end).then(|| offset + (at - start))
    })?;
    let file = std::fs::File::open("/proc/self/exe").ok()?;
    let size = file.metadata().ok()?.len() as usize;
    if offset + len > size {
        return None;
    }
    // whole 2 MiB units of the file around the image, as far as the file goes
    let lo = offset / HUGE * HUGE;
    let span = (offset + len).next_multiple_of(HUGE).min(size) - lo;
    // SAFETY: a fresh reservation, then the file over its 2 MiB-aligned part; both checked.
    unsafe {
        let reserve = mmap(core::ptr::null_mut(), span + HUGE, 0, 2 | 0x20 | 0x4000, -1, 0);
        if reserve as isize == -1 {
            return None;
        }
        let base = (reserve as usize).next_multiple_of(HUGE);
        let map = mmap(base as *mut u8, span, 1, 2 | 0x10, file.as_raw_fd(), lo as i64);
        if map as isize == -1 {
            munmap(reserve, span + HUGE);
            return None;
        }
        madvise(map, span, 14);
        let mapped = core::slice::from_raw_parts((base + offset - lo) as *const u8, len);
        // the same bytes at both ends, and the same alignment as the loader's mapping
        let edge = len.min(4096);
        if mapped[..edge] != image[..edge] || mapped[len - edge..] != image[len - edge..] || (base + offset - lo) % 4096 != at % 4096 {
            munmap(reserve, span + HUGE);
            return None;
        }
        Some(base + offset - lo)
    }
}
#[cfg(not(target_os = "linux"))]
fn map_image(_: &'static [u8]) -> Option<usize> { None }

/// [`map_key`]'s mapping of `image`, if there is one.
pub fn key_mapping() -> Option<(usize, usize)> {
    KEY.get().map(|&(_, at, len)| (at, len))
}
fn key_copy(image: &'static [u8]) -> Option<&'static [u8]> {
    // SAFETY: the mapping holds `len` bytes of the read-only executable and is never unmapped.
    KEY.get().filter(|(src, _, len)| *src == image.as_ptr() as usize && *len == image.len())
        .map(|&(_, at, len)| unsafe { core::slice::from_raw_parts(at as *const u8, len) })
}

/// Work a commit thread does between two of its batch pairs: called with the thread's index and
/// the number of pairs it has finished. The prover's output uses it to pre-fault the proof file a
/// piece at a time ([`commit`] keeps every core busy from its first microsecond to its last, so
/// there is no idle core to do that on).
pub static BETWEEN: std::sync::OnceLock<Box<dyn Fn(usize, usize) + Send + Sync>> = std::sync::OnceLock::new();
pub static DIAG_AVG_FWD_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_AVG_SINK_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_AVG_INV_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_AVG_ZERO_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_AVG_FLUSH_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_AVG_END_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_MAX_W_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_MIN_W_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(u64::MAX);
pub static DIAG_FWD_IDX_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_FWD_LUT_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_FWD_DIAG_TICKS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);
pub static DIAG_COMMIT_WORKERS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(1);
pub static DIAG_FWD_REPLAYS: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

#[inline(always)]
unsafe fn diag_cntvct() -> u64 {
    let t: u64;
    core::arch::asm!("mrs {t}, cntvct_el0", t = out(reg) t, options(nostack, nomem, preserves_flags));
    t
}

pub fn diag_cntfrq() -> u64 {
    let f: u64;
    unsafe { core::arch::asm!("mrs {f}, cntfrq_el0", f = out(reg) f, options(nostack, nomem, preserves_flags)); }
    f
}

impl SmsMatrix {
    /// The matrix from build-time images of [`matrix`]`(elements)`: `data`, `mean_residues`
    /// (i16) and `mu` (u32), little-endian, and `meta` = margin and column failure bound (f64).
    /// All images must come from one call to `images` in the build script.
    pub unsafe fn from_images(data: &'static [u8], means: &'static [u8], mu: &'static [u8], meta: &'static [u8], digits: &'static [u8], mean_int: &'static [u8], mean_side: &'static [u8], phases: &'static [u8], elements: usize) -> Option<SmsMatrix> {
        let chunks = elements.div_ceil(CHUNK);
        let data = key_copy(data).unwrap_or(data);
        let data = view::<i16>(data, ROWS * elements.div_ceil(LOCK) * LOCK * N)?;
        let mean_residues = view::<i16>(means, (chunks * DIGITS + 1) * N)?;
        let mu = view::<u32>(mu, N)?;
        let digits = view::<i8>(digits, elements * DIGITS * N)?;
        let mean_int = view::<i32>(mean_int, chunks * DIGITS * N)?;
        let mean_side = view::<zero::MeanSide>(mean_side, chunks * DIGITS)?;
        let (certified, gauged, seq_keys, phase) = match meta {
            [0] if phases.is_empty() => (false, false, false, None),
            [1] if phases.is_empty() && elements == crate::RING_ELEMENTS => (true, false, false, None),
            [5] if phases.is_empty() && elements == crate::RING_ELEMENTS => (true, true, false, None),
            [2] | [6] if elements == crate::RING_ELEMENTS => (true, meta == [6], false, Some(view::<i16>(phases, chunks * DIGITS * N)?)),
            [7] if elements == crate::RING_ELEMENTS => (true, true, true, Some(view::<i16>(phases, chunks * DIGITS * N)?)),
            _ => return None,
        };
        use std::borrow::Cow::Borrowed;
        Some(SmsMatrix { elements, data: Borrowed(data), mean_residues: Borrowed(mean_residues), mu: Borrowed(mu), digits: Borrowed(digits), mean_int: Borrowed(mean_int), mean_side: Borrowed(mean_side), phase, gauged, seq_keys, certified })
    }

    /// The images [`SmsMatrix::from_images`] reads. The phase image retains the
    /// original means and scales only the transformed digit rows after compensation.
    pub fn images(&self, use_phase: bool, gauge: bool) -> [Vec<u8>; 8] {
        let use_phase = use_phase && self.certified;
        let gauge = gauge && self.certified && self.elements == crate::RING_ELEMENTS;
        let seq_keys = use_phase && gauge;
        let scaled: Vec<i16> = self.data.iter().enumerate().map(|(i, &v)| {
            let row_slot = i / LOCK;
            let slot = (row_slot / ROWS) % N;
            let mut word = i64::from(v);
            if use_phase && row_slot % ROWS != 0 {
                word *= -65536;
            }
            // The means and base seed already include the original forward bias.
            // Only the transformed key rows need the reciprocal diagonal.
            // For `seq_keys` (production SVE2), leave digit rows ungauged so `inv_l654_diag_nofpsr`
            // cancels `forward_diagonal`'s `diag(KEY_RECIPROCAL)^-1` algebraically for free.
            if gauge {
                let node_k = (slot / 27) % 6;
                if node_k == 2 || node_k == 3 {
                    word *= super::forward_diagonal::NODE_SCALE_RECIPROCAL;
                }
                if !seq_keys || row_slot % ROWS == 0 {
                    word *= super::forward_diagonal::KEY_RECIPROCAL[slot % 9];
                }
            }
            if word == i64::from(v) { v } else { centered(word, P1) }
        }).collect();
        let data: Vec<u8> = if seq_keys {
            let total_groups = self.elements.div_ceil(LOCK);
            let tile = ROWS * LOCK;
            let mut out = vec![0i16; scaled.len()];
            let mut g0 = 0usize;
            while g0 < total_groups {
                let g_count = (CHUNK / LOCK).min(total_groups - g0);
                let chunk_base = g0 * N * tile;
                for s in 0..N {
                    for g in 0..g_count {
                        let src = chunk_base + (g * N + s) * tile;
                        let dst = chunk_base + (s * g_count + g) * tile;
                        out[dst..dst + tile].copy_from_slice(&scaled[src..src + tile]);
                    }
                }
                g0 += g_count;
            }
            out.iter().flat_map(|v| v.to_le_bytes()).collect()
        } else {
            scaled.iter().flat_map(|v| v.to_le_bytes()).collect()
        };
        let phase = if use_phase {
            self.mean_residues[..self.mean_residues.len() - N].iter()
                .flat_map(|&v| phase_word(v).to_le_bytes()).collect()
        } else {
            Vec::new()
        };
        let meta_byte = if seq_keys { 7 } else if gauge { 5 + u8::from(use_phase) } else if use_phase { 2 } else { u8::from(self.certified) };
        [
            data,
            self.mean_residues.iter().flat_map(|v| v.to_le_bytes()).collect(),
            self.mu.iter().flat_map(|v| v.to_le_bytes()).collect(),
            vec![meta_byte],
            self.digits.iter().map(|&v| v as u8).collect(),
            self.mean_int.iter().flat_map(|v| v.to_le_bytes()).collect(),
            self.mean_side.iter().flatten().flatten().flat_map(|v| v.to_le_bytes()).collect(),
            phase,
        ]
    }

    #[inline]
    fn mean_residues(&self, c: usize, d: usize) -> &[i16] {
        &self.mean_residues[(c * DIGITS + d) * N..][..N]
    }

    #[inline]
    fn phase_residues(&self, c: usize, d: usize) -> Option<&[i16]> {
        self.phase.map(|p| &p[(c * DIGITS + d) * N..][..N])
    }
}

/// The digit rows of one element (coefficients modulo [`MODULUS`]): `out[d N + j]`.
#[cfg(test)]
fn element_digits(coefficients: &[u128], out: &mut [i16]) {
    lattice::Encoder::new().element_digits(coefficients, out, true);
}

/// `sum_i M(L)[m][i]^k` over the 512 witness coefficients `i` for `k = 1, 2`, added into `s1`,
/// `s2`, where `M(L)[m][i]` is coefficient `m` of `X^i L mod X^648 - X^324 + 1`: for `m >= 324`
/// `L[m - i] + L[m + 324 - i]`, for `m < 324` `L[m - i] - L[m + 648 - i] - L[m + 972 - i]` (`L`
/// zero outside `0..648`), a function of `x = m - i`, so both sums are prefix-sum windows.
fn moment_rows(l: &[i16], s1: &mut [i64], s2: &mut [i64]) {
    let at = |x: i64| -> i64 { if (0..N as i64).contains(&x) { l[x as usize] as i64 } else { 0 } };
    const W: usize = 512 + N - 1;
    let mut fh = [0i64; W + 1];
    let mut fh2 = [0i64; W + 1];
    let mut fl = [0i64; W + 1];
    let mut fl2 = [0i64; W + 1];
    for k in 0..W {
        let x = k as i64 - 511;
        let h = at(x) + at(x + 324);
        let g = at(x) - at(x + 648) - at(x + 972);
        fh[k + 1] = fh[k] + h;
        fh2[k + 1] = fh2[k] + h * h;
        fl[k + 1] = fl[k] + g;
        fl2[k + 1] = fl2[k] + g * g;
    }
    for m in 0..N {
        let (a, b) = (m, m + 512);
        if m >= N / 2 {
            s1[m] += fh[b] - fh[a];
            s2[m] += fh2[b] - fh2[a];
        } else {
            s1[m] += fl[b] - fl[a];
            s2[m] += fl2[b] - fl2[a];
        }
    }
}

/// `acc += W_d e` in `R`, `acc` and `e` by coefficient.
fn add_weighted(acc: &mut [i64], d: usize, e: &[i64]) {
    let (u, v) = lattice::WEIGHTS[d];
    let (u, v) = (u as i64, v as i64);
    for m in 0..N / 2 {
        acc[m] += u * e[m];
        acc[m + N / 2] += v * e[m];
    }
    for m in N / 2..N {
        acc[m - N / 2] -= v * e[m];
        acc[m] += (u + v) * e[m];
    }
}

/// The SMS matrix over `elements` elements, built on `workers` threads.
pub fn matrix(elements: usize, workers: usize) -> SmsMatrix {
    let p = P1;
    // coefficient rows: A mod p centered, then the four digit rows
    let mut raw = vec![0i16; ROWS * N * elements];
    let encoder = lattice::Encoder::new();
    let full_shape = elements == crate::RING_ELEMENTS;
    for_blocks(&mut raw, ROWS * N, 1, workers, |first, block| {
        let mut c = vec![0u128; N];
        for (e, rows) in block.chunks_exact_mut(ROWS * N).enumerate() {
            crate::rq::ajtai_element(MODULUS, elements, first + e, &mut c);
            for (o, &v) in rows[..N].iter_mut().zip(&c) {
                *o = centered((v % p as u128) as i64, p);
            }
            encoder.element_digits(&c, &mut rows[N..], full_shape);
        }
    });
    // chunk moments
    let chunks = elements.div_ceil(CHUNK);
    let mut moments = vec![0i64; chunks * DIGITS * 2 * N];
    for_blocks(&mut moments, 2 * N, 1, workers, |first, block| {
        for (i, out) in block.chunks_exact_mut(2 * N).enumerate() {
            let (c, d) = ((first + i) / DIGITS, (first + i) % DIGITS);
            let (s1, s2) = out.split_at_mut(N);
            for m in c * CHUNK..((c + 1) * CHUNK).min(elements) {
                moment_rows(&raw[(ROWS * m + 1 + d) * N..][..N], s1, s2);
            }
        }
    });
    let mut mean_residues = vec![0i16; (chunks * DIGITS + 1) * N];
    let mut mean_int = vec![0i32; chunks * DIGITS * N];
    let mut mean_side = vec![[[0i16; 2]; 4]; chunks * DIGITS];
    let mut mu = vec![0i64; N];
    for row in 0..chunks * DIGITS {
        let s1 = &moments[row * 2 * N..][..N];
        let mean: [i64; N] = std::array::from_fn(|k| s1[k].div_euclid(2));
        for k in 0..N {
            mean_residues[row * N + k] = centered(mean[k], p);
            mean_int[row * N + k] = i32::try_from(mean[k]).expect("a chunk mean fits i32");
        }
        mean_side[row] = zero::mean_side(&mean);
        add_weighted(&mut mu, row % DIGITS, &mean);
    }
    let digits: Vec<i8> = (0..elements * DIGITS * N)
        .map(|i| {
            let (m, rest) = (i / (DIGITS * N), i % (DIGITS * N));
            let digit = raw[(ROWS * m + 1) * N + rest];
            assert!(digit.abs() <= REPAIR_DIGIT_MAX);
            digit as i8
        })
        .collect();
    let digit_bytes = unsafe { core::slice::from_raw_parts(digits.as_ptr().cast(), digits.len()) };
    let certified = full_shape && blake3::hash(digit_bytes).to_hex().as_str() == CERTIFIED_DIGITS;
    let mu = mu.into_iter().map(|v| v.rem_euclid(TAIL as i64) as u32).collect();
    // the transformed rows, eight elements per vector
    let mut data = vec![0i16; elements.div_ceil(LOCK) * N * ROWS * LOCK];
    let raw = &raw;
    for_blocks(&mut data, N * ROWS * LOCK, 1, workers, |first, block| {
        let mut lanes = vec![[0i16; 8]; N];
        let lanes: &mut [[i16; 8]; N] = (&mut lanes[..]).try_into().unwrap();
        for (g, batch) in block.chunks_exact_mut(N * ROWS * LOCK).enumerate() {
            let base = (first + g) * LOCK;
            let here = (elements - base).min(LOCK);
            for r in 0..ROWS {
                for (j, slot) in lanes.iter_mut().enumerate() {
                    for (e, s) in slot.iter_mut().enumerate() {
                        *s = if e < here { raw[(ROWS * (base + e) + r) * N + j] } else { 0 };
                    }
                }
                super::transform_general(PB, lanes);
                for (j, l) in lanes.iter().enumerate() {
                    // The weighted witness front multiplies this quarter by its
                    // public scale. Cancel it on all transformed key rows.
                    let scale = KEY_SCALE * super::weighted::QUARTER_INVERSE[j / (N / 4)];
                    for e in 0..here {
                        batch[(j * ROWS + r) * LOCK + e] = -centered(l[e] as i64 * scale, p);
                    }
                }
            }
        }
    });
    compensate_forward(&data, &mut mean_residues);
    use std::borrow::Cow::Owned;
    SmsMatrix { elements, data: Owned(data), mean_residues: Owned(mean_residues), mu: Owned(mu), digits: Owned(digits), mean_int: Owned(mean_int), mean_side: Owned(mean_side), phase: None, gauged: false, seq_keys: false, certified }
}

/// Correct only the prime-domain means and seed for the affine lookup.
/// Integer means and the independent F487 reconstruction stay unchanged.
fn compensate_forward(data: &[i16], means: &mut [i16]) {
    let bias = &super::weighted::FORWARD_BIAS;
    let (rows, seed) = means.split_at_mut(means.len() - N);
    let tiles = N * ROWS * LOCK;
    let mut base = [0i64; N];
    for (chunk, means) in data.chunks(CHUNK / LOCK * tiles).zip(rows.chunks_exact_mut(DIGITS * N)) {
        let mut sum = [[0i64; N]; ROWS];
        for tile in chunk.chunks_exact(tiles) {
            for (s, slot) in tile.chunks_exact(ROWS * LOCK).enumerate() {
                for (r, keys) in slot.chunks_exact(LOCK).enumerate() {
                    // The unused elements of the final key tile are zero.
                    sum[r][s] += keys.iter().map(|&v| i64::from(v)).sum::<i64>();
                }
            }
        }
        for (out, &v) in base.iter_mut().zip(&sum[0]) {
            *out += v;
        }
        for (row, slots) in means.chunks_exact_mut(N).zip(&sum[1..]) {
            unsafe {
                let mut x = core::array::from_fn(|s| vdupq_n_s16(centered(slots[s] * i64::from(bias[s]), P1)));
                super::inverse_folded::<PB>(&mut x);
                for (v, correction) in row.iter_mut().zip(x) {
                    *v = centered(i64::from(*v) + i64::from(vgetq_lane_s16::<0>(correction)), P1);
                }
            }
        }
    }
    for (s, v) in seed.iter_mut().enumerate() {
        *v = centered(-base[s] * i64::from(bias[s]), P1);
    }
}

/// `324^-1 mod p` (`324 = 2^2 3^4`, [`super::FOLD`], the product of the radices), carried by every
/// transformed key row: the slot sums then carry it too, and [`super::inverse_folded`] (no `1 / r`)
/// inverts them to the same coefficients as [`super::inverse`] of the unscaled sums. The
/// certificate's moments, the means and `mu` are of the coefficient rows and do not change; only
/// the key image does.
const KEY_SCALE: i64 = crate::ntt::pow_mod(super::FOLD as u64, P1 as u64 - 2, P1 as u64) as i64;
const _: () = assert!(KEY_SCALE * super::FOLD as i64 % P1 as i64 == 1 && KEY_SCALE == 9691);

/// Elements per vector of the key image, and of a tile of the slot-wise products.
const LOCK: usize = 8;
/// Elements transformed per pass over the accumulators: two tiles, so that each accumulator is
/// read and written once per two tiles.
/// The accumulators of slot `s`, row `r`: `acc[idx..idx + 4]`, two columns per `i64` pair.
#[inline(always)]
const fn idx(s: usize, r: usize) -> usize {
    (s * ROWS + r) * 4
}

/// `acc[q] += ` the four-term dot product per `i64` lane of `a[q]` with the low half of `key`, and
/// of `b[q]` with the high half: SVE's indexed halfword `sdot`, eight products an instruction.
/// With SVE the sums go through [`sink`]; this is the reference for its operand order.
#[cfg(target_feature = "sve")]
#[allow(dead_code)]
#[inline(always)]
unsafe fn dot(acc: *mut int64x2_t, a: &[int16x8_t; 4], b: &[int16x8_t; 4], key: int16x8_t) {
    let (mut s0, mut s1, mut s2, mut s3) = (*acc, *acc.add(1), *acc.add(2), *acc.add(3));
    core::arch::asm!(
        "sdot z0.d, z4.h, z12.h[0]", "sdot z1.d, z5.h, z12.h[0]",
        "sdot z2.d, z6.h, z12.h[0]", "sdot z3.d, z7.h, z12.h[0]",
        "sdot z0.d, z8.h, z12.h[1]", "sdot z1.d, z9.h, z12.h[1]",
        "sdot z2.d, z10.h, z12.h[1]", "sdot z3.d, z11.h, z12.h[1]",
        inout("v0") s0, inout("v1") s1, inout("v2") s2, inout("v3") s3,
        in("v4") a[0], in("v5") a[1], in("v6") a[2], in("v7") a[3],
        in("v8") b[0], in("v9") b[1], in("v10") b[2], in("v11") b[3],
        in("v12") key,
        options(pure, nomem, nostack, preserves_flags)
    );
    (*acc, *acc.add(1), *acc.add(2), *acc.add(3)) = (s0, s1, s2, s3);
}

/// The same sums without SVE, for development on other AArch64 hosts.
#[cfg(not(target_feature = "sve"))]
#[inline(always)]
unsafe fn dot(acc: *mut int64x2_t, a: &[int16x8_t; 4], b: &[int16x8_t; 4], key: int16x8_t) {
    let (k0, k1) = (vget_low_s16(key), vget_high_s16(key));
    for q in 0..4 {
        let pair = |v: int16x8_t, k: int16x4_t| {
            let (lo, hi) = (vmull_s16(vget_low_s16(v), k), vmull_s16(vget_high_s16(v), k));
            vcombine_s64(vdup_n_s64(vaddlvq_s32(lo)), vdup_n_s64(vaddlvq_s32(hi)))
        };
        *acc.add(q) = vaddq_s64(vaddq_s64(*acc.add(q), pair(a[q], k0)), pair(b[q], k1));
    }
}

/// Key groups (tiles of [`LOCK`] elements) per sweep of [`sink`] over the accumulators.
const SINK: usize = CHUNK / LOCK;
/// Elements transformed per sweep: up to thirteen tiles, each accumulator read and written once.
const SWEEP: usize = SINK * LOCK;
const _: () = assert!(CHUNK % SWEEP == 0 && SWEEP % LOCK == 0);

type NarrowedDigits = [[int16x8_t; N]; DIGITS];

#[cfg(any(target_feature = "sve", test))]
#[repr(C, align(16))]
struct AlignedI32x4([i32; 4]);
#[cfg(any(target_feature = "sve", test))]
static NARROW_COEFFICIENTS: AlignedI32x4 = AlignedI32x4([C16 - (1 << 16), V31, P1 as i32, 0]);

/// The two four-lane halves of [`narrow_digit`]. v0 holds its three constants.
/// The caller supplies four consecutive accumulator vectors in column order.
#[cfg(any(target_feature = "sve", test))]
macro_rules! narrow_terminal_row {
    ($a:literal, $b:literal, $c:literal, $d:literal, $offset:literal) => {
        concat!(
            "rshrn v1.2s, v", $a, ".2d, #16\n",
            "rshrn2 v1.4s, v", $b, ".2d, #16\n",
            "uzp1 v2.4s, v", $a, ".4s, v", $b, ".4s\n",
            "mla v2.4s, v1.4s, v0.s[0]\n",
            "sqrdmulh v4.4s, v2.4s, v0.s[1]\n",
            "mls v2.4s, v4.4s, v0.s[2]\n",
            "rshrn v1.2s, v", $c, ".2d, #16\n",
            "rshrn2 v1.4s, v", $d, ".2d, #16\n",
            "uzp1 v3.4s, v", $c, ".4s, v", $d, ".4s\n",
            "mla v3.4s, v1.4s, v0.s[0]\n",
            "sqrdmulh v4.4s, v3.4s, v0.s[1]\n",
            "mls v3.4s, v4.4s, v0.s[2]\n",
            "uzp1 v3.8h, v2.8h, v3.8h\n",
            "str q3, [{compact}, #", $offset, "]"
        )
    };
}

/// Interleaved 4-row saturated narrowing: `v5` holds `NARROW_COEFFICIENTS` hoisted outside the
/// 648-slot loop; pipelines `sqxtn`/`sqxtn2` (S-pipe) with `sqrdmulh`/`mls` (M-pipe) across all
/// four digit rows (`v12..v27`) using free scratch registers `v0..v4, v6, v7, v28..v31`.
#[cfg(target_feature = "sve")]
macro_rules! narrow_saturated_all {
    () => {
        concat!(
            "sqxtn v0.2s, v12.2d\n",
            "sqxtn2 v0.4s, v13.2d\n",
            "sqxtn v1.2s, v14.2d\n",
            "sqxtn2 v1.4s, v15.2d\n",
            "sqxtn v2.2s, v16.2d\n",
            "sqxtn2 v2.4s, v17.2d\n",
            "sqrdmulh v29.4s, v0.4s, v5.s[1]\n",
            "sqrdmulh v30.4s, v1.4s, v5.s[1]\n",
            "sqxtn v3.2s, v18.2d\n",
            "sqxtn2 v3.4s, v19.2d\n",
            "sqxtn v4.2s, v20.2d\n",
            "sqxtn2 v4.4s, v21.2d\n",
            "sqrdmulh v31.4s, v2.4s, v5.s[1]\n",
            "mls v0.4s, v29.4s, v5.s[2]\n",
            "sqrdmulh v12.4s, v3.4s, v5.s[1]\n",
            "mls v1.4s, v30.4s, v5.s[2]\n",
            "sqxtn v6.2s, v22.2d\n",
            "sqxtn2 v6.4s, v23.2d\n",
            "sqxtn v7.2s, v24.2d\n",
            "sqxtn2 v7.4s, v25.2d\n",
            "sqrdmulh v13.4s, v4.4s, v5.s[1]\n",
            "mls v2.4s, v31.4s, v5.s[2]\n",
            "uzp1 v0.8h, v0.8h, v1.8h\n",
            "sqrdmulh v14.4s, v6.4s, v5.s[1]\n",
            "mls v3.4s, v12.4s, v5.s[2]\n",
            "str q0, [{compact}, #0]\n",
            "sqxtn v28.2s, v26.2d\n",
            "sqxtn2 v28.4s, v27.2d\n",
            "mls v4.4s, v13.4s, v5.s[2]\n",
            "uzp1 v2.8h, v2.8h, v3.8h\n",
            "sqrdmulh v15.4s, v7.4s, v5.s[1]\n",
            "mls v6.4s, v14.4s, v5.s[2]\n",
            "str q2, [{compact}, #{row1}]\n",
            "sqrdmulh v16.4s, v28.4s, v5.s[1]\n",
            "mls v7.4s, v15.4s, v5.s[2]\n",
            "uzp1 v4.8h, v4.8h, v6.8h\n",
            "mls v28.4s, v16.4s, v5.s[2]\n",
            "str q4, [{compact}, #{row2}]\n",
            "uzp1 v7.8h, v7.8h, v28.8h\n",
            "str q7, [{compact}, #{row3}]"
        )
    };
}

/// Accumulate all five rows of each slot together. Registers z8-z27 hold the
/// four column pairs of each row. z0-z4 hold the five indexed key operands.
/// Load each witness once and use it for all five rows before loading the next.
/// Keep the slot loop inside the assembler so the callee saves occur once per sweep.
/// When `COMPACT` is true, `acc` stores only the base row (64-byte stride per slot).
#[cfg(target_feature = "sve")]
#[inline(never)]
unsafe fn sink_sve<const FRESH: bool, const TERMINAL: bool, const REPLAY: bool, const COMPACT: bool>(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    compact: *mut int16x8_t,
) -> bool {
    const { assert!(!REPLAY || (FRESH && TERMINAL)) };
    const { assert!(!COMPACT || (FRESH && TERMINAL)) };
    const XS: usize = N * 16;
    const KS: usize = N * ROWS * LOCK * 2;
    const _: () = assert!(ROWS == 5 && LOCK == 8);
    debug_assert!((!COMPACT && acc.len() == ROWS * 4 * N || COMPACT && acc.len() == 4 * N) && (1..=SINK).contains(&groups));
    macro_rules! run {
        ([$($init:literal),* $(,)?], [$($post:expr),* $(,)?], [$($before:literal),*], [$($after:literal),*], $($extra:tt)*) => {
            core::arch::asm!(
                $($before,)*
                "2:",
                ".if {keep_base}",
                "ldp q8, q9, [{a}, #0]",
                "ldp q10, q11, [{a}, #32]",
                ".endif",
                $( $init, )*
                "mov {zp}, {z}",
                "mov {kp}, {k}",
                "mov {n}, {groups}",
                "3:",
                "ldp q0, q1, [{kp}]",
                "ldp q2, q3, [{kp}, #32]",
                "ldr q4, [{kp}, #64]",
                "ldr q6, [{zp}]",
                "ldr q7, [{zp}, #{xs1}]",
                ".if {keep_base}",
                "sdot z8.d, z6.h, z0.h[0]",
                "sdot z9.d, z7.h, z0.h[0]",
                ".endif",
                "sdot z12.d, z6.h, z1.h[0]",
                "sdot z13.d, z7.h, z1.h[0]",
                "sdot z16.d, z6.h, z2.h[0]",
                "sdot z17.d, z7.h, z2.h[0]",
                "sdot z20.d, z6.h, z3.h[0]",
                "sdot z21.d, z7.h, z3.h[0]",
                "sdot z24.d, z6.h, z4.h[0]",
                "sdot z25.d, z7.h, z4.h[0]",
                "ldr q6, [{zp}, #{xs2}]",
                "ldr q7, [{zp}, #{xs3}]",
                "add {zp}, {zp}, {xs4}",
                ".if {keep_base}",
                "sdot z10.d, z6.h, z0.h[0]",
                "sdot z11.d, z7.h, z0.h[0]",
                ".endif",
                "sdot z14.d, z6.h, z1.h[0]",
                "sdot z15.d, z7.h, z1.h[0]",
                "sdot z18.d, z6.h, z2.h[0]",
                "sdot z19.d, z7.h, z2.h[0]",
                "sdot z22.d, z6.h, z3.h[0]",
                "sdot z23.d, z7.h, z3.h[0]",
                "sdot z26.d, z6.h, z4.h[0]",
                "sdot z27.d, z7.h, z4.h[0]",
                "ldr q6, [{zp}]",
                "ldr q7, [{zp}, #{xs1}]",
                ".if {keep_base}",
                "sdot z8.d, z6.h, z0.h[1]",
                "sdot z9.d, z7.h, z0.h[1]",
                ".endif",
                "sdot z12.d, z6.h, z1.h[1]",
                "sdot z13.d, z7.h, z1.h[1]",
                "sdot z16.d, z6.h, z2.h[1]",
                "sdot z17.d, z7.h, z2.h[1]",
                "sdot z20.d, z6.h, z3.h[1]",
                "sdot z21.d, z7.h, z3.h[1]",
                "sdot z24.d, z6.h, z4.h[1]",
                "sdot z25.d, z7.h, z4.h[1]",
                "ldr q6, [{zp}, #{xs2}]",
                "ldr q7, [{zp}, #{xs3}]",
                "add {zp}, {zp}, {xs4}",
                "add {kp}, {kp}, {ks}",
                ".if {keep_base}",
                "sdot z10.d, z6.h, z0.h[1]",
                "sdot z11.d, z7.h, z0.h[1]",
                ".endif",
                "sdot z14.d, z6.h, z1.h[1]",
                "sdot z15.d, z7.h, z1.h[1]",
                "sdot z18.d, z6.h, z2.h[1]",
                "sdot z19.d, z7.h, z2.h[1]",
                "sdot z22.d, z6.h, z3.h[1]",
                "sdot z23.d, z7.h, z3.h[1]",
                "sdot z26.d, z6.h, z4.h[1]",
                "sdot z27.d, z7.h, z4.h[1]",
                "subs {n}, {n}, #1",
                "b.ne 3b",
                ".if {keep_base}",
                "stp q8, q9, [{a}, #0]",
                "stp q10, q11, [{a}, #32]",
                ".endif",
                $($post,)*
                "add {a}, {a}, #{acc_stride}",
                "add {z}, {z}, #16",
                "add {k}, {k}, #80",
                "subs {slots}, {slots}, #1",
                "b.ne 2b",
                $($after,)*
                keep_base = const !REPLAY as usize,
                acc_stride = const { if COMPACT { 64usize } else { 320usize } },
                a = inout(reg) acc.as_mut_ptr() => _,
                z = inout(reg) xs.as_ptr() => _,
                k = inout(reg) keys => _,
                slots = inout(reg) N => _,
                groups = in(reg) groups,
                xs4 = in(reg) 4 * XS,
                ks = in(reg) KS,
                xs1 = const XS,
                xs2 = const 2 * XS,
                xs3 = const 3 * XS,
                zp = out(reg) _,
                kp = out(reg) _,
                n = out(reg) _,
                $($extra)*
                out("v0") _, out("v1") _, out("v2") _, out("v3") _,
                out("v4") _, out("v5") _, out("v6") _, out("v7") _,
                out("v8") _, out("v9") _, out("v10") _, out("v11") _,
                out("v12") _, out("v13") _, out("v14") _, out("v15") _,
                out("v16") _, out("v17") _, out("v18") _, out("v19") _,
                out("v20") _, out("v21") _, out("v22") _, out("v23") _,
                out("v24") _, out("v25") _, out("v26") _, out("v27") _,
                out("v28") _, out("v29") _, out("v30") _, out("v31") _,
                options(nostack)
            )
        };
    }
    macro_rules! run_with_init {
        ([$($post:expr),* $(,)?], [$($before:literal),*], [$($after:literal),*], $($extra:tt)*) => {{
            if FRESH {
                run!([
                    "movi v12.16b, #0", "movi v13.16b, #0",
                    "movi v14.16b, #0", "movi v15.16b, #0",
                    "movi v16.16b, #0", "movi v17.16b, #0",
                    "movi v18.16b, #0", "movi v19.16b, #0",
                    "movi v20.16b, #0", "movi v21.16b, #0",
                    "movi v22.16b, #0", "movi v23.16b, #0",
                    "movi v24.16b, #0", "movi v25.16b, #0",
                    "movi v26.16b, #0", "movi v27.16b, #0",
                ], [$($post),*], [$($before),*], [$($after),*], $($extra)*);
            } else {
                run!([
                    "ldp q12, q13, [{a}, #64]", "ldp q14, q15, [{a}, #96]",
                    "ldp q16, q17, [{a}, #128]", "ldp q18, q19, [{a}, #160]",
                    "ldp q20, q21, [{a}, #192]", "ldp q22, q23, [{a}, #224]",
                    "ldp q24, q25, [{a}, #256]", "ldp q26, q27, [{a}, #288]",
                ], [$($post),*], [$($before),*], [$($after),*], $($extra)*);
            }
        }};
    }
    if TERMINAL && FRESH && !REPLAY {
        // V31 * P1 - 2^31 bounds the reciprocal error after multiplying by any i32.
        // The inverse accepts |x| <= P1, and the remainder below has |x| <= 6764.
        const { assert!((P1 as i64 / 2) + (V31 as i64 * P1 as i64 - (1i64 << 31)).abs() <= P1 as i64) };
        let status: u64;
        run_with_init!([
            narrow_saturated_all!(),
            "add {compact}, {compact}, #16",
        ], ["mrs {saved}, fpsr", "msr fpsr, xzr", "ldr q5, [{coefficients}]"], ["mrs {status}, fpsr", "msr fpsr, {saved}"],
            saved = out(reg) _,
            status = lateout(reg) status,
            coefficients = in(reg) NARROW_COEFFICIENTS.0.as_ptr(),
            compact = inout(reg) compact => _,
            row1 = const 16 * N, row2 = const 32 * N, row3 = const 48 * N,
        );
        return status & (1 << 27) != 0;
    } else if TERMINAL {
        run_with_init!([
            "ldr q0, [{coefficients}]",
            narrow_terminal_row!(12, 13, 14, 15, "0"),
            narrow_terminal_row!(16, 17, 18, 19, "{row1}"),
            narrow_terminal_row!(20, 21, 22, 23, "{row2}"),
            narrow_terminal_row!(24, 25, 26, 27, "{row3}"),
            "add {compact}, {compact}, #16",
        ], [], [],
            coefficients = in(reg) NARROW_COEFFICIENTS.0.as_ptr(),
            compact = inout(reg) compact => _,
            row1 = const 16 * N, row2 = const 32 * N, row3 = const 48 * N,
        );
    } else {
        run_with_init!([
            "stp q12, q13, [{a}, #64]",
            "stp q14, q15, [{a}, #96]",
            "stp q16, q17, [{a}, #128]",
            "stp q18, q19, [{a}, #160]",
            "stp q20, q21, [{a}, #192]",
            "stp q22, q23, [{a}, #224]",
            "stp q24, q25, [{a}, #256]",
            "stp q26, q27, [{a}, #288]",
        ], [], [],);
    }
    false
}

#[cfg(target_feature = "sve")]
#[inline(always)]
#[cfg_attr(not(test), allow(dead_code))]
unsafe fn sink<const FRESH: bool>(xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize) {
    sink_sve::<FRESH, false, false, false>(xs, keys, acc, groups, core::ptr::null_mut());
}

#[cfg(target_feature = "sve")]
#[inline(always)]
#[cfg_attr(not(test), allow(dead_code))]
unsafe fn sink_terminal<const FRESH: bool>(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    narrowed: &mut NarrowedDigits,
) {
    let compact = narrowed.as_mut_ptr().cast();
    if sink_sve::<FRESH, true, false, false>(xs, keys, acc, groups, compact) {
        replay_terminal::<false>(xs, keys, acc, groups, compact);
    }
}

#[cfg(target_feature = "sve")]
#[inline(always)]
unsafe fn sink_terminal_compact(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, base_acc: &mut [int64x2_t], groups: usize,
    narrowed: &mut NarrowedDigits,
) {
    let compact = narrowed.as_mut_ptr().cast();
    if sink_sve::<true, true, false, true>(xs, keys, base_acc, groups, compact) {
        replay_terminal::<true>(xs, keys, base_acc, groups, compact);
    }
}

#[cfg(target_feature = "sve")]
#[cold]
#[inline(never)]
unsafe fn replay_terminal<const COMPACT: bool>(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    compact: *mut int16x8_t,
) {
    // The first pass has committed the base row. Replace only the four digit outputs.
    sink_sve::<true, true, true, COMPACT>(xs, keys, acc, groups, compact);
}
/// Sequential chunk-slot key layout `[chunk][slot][g_in_chunk][row][lane]` with peeled-last-group
/// narrowing: `kp` walks monotonically (`kp += 80`) across the entire chunk (1 contiguous stream
/// instead of 13 × 51.8 KiB strided streams), and peeling the final group `g = groups - 1`
/// overlaps all 16 `sqxtn`/`sqxtn2` instructions on idle `V1/V3` pipes with the final `sdot`s on `V0/V2`.
#[cfg(target_feature = "sve")]
#[inline(never)]
unsafe fn sink_sve_seq_peel<const REPLAY: bool>(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    compact: *mut int16x8_t,
) -> bool {
    const XS: usize = N * 16;
    const _: () = assert!(ROWS == 5 && LOCK == 8);
    debug_assert!(acc.len() == 4 * N && (1..=SINK).contains(&groups));
    if REPLAY {
        core::arch::asm!(
            "2:",
            "movi v12.16b, #0", "movi v13.16b, #0",
            "movi v14.16b, #0", "movi v15.16b, #0",
            "movi v16.16b, #0", "movi v17.16b, #0",
            "movi v18.16b, #0", "movi v19.16b, #0",
            "movi v20.16b, #0", "movi v21.16b, #0",
            "movi v22.16b, #0", "movi v23.16b, #0",
            "movi v24.16b, #0", "movi v25.16b, #0",
            "movi v26.16b, #0", "movi v27.16b, #0",
            "mov {zp}, {z}",
            "mov {n}, {groups}",
            "3:",
            "ldp q0, q1, [{kp}]",
            "ldp q2, q3, [{kp}, #32]",
            "ldr q4, [{kp}, #64]",
            "ldr q6, [{zp}]",
            "ldr q7, [{zp}, #{xs1}]",
            "sdot z12.d, z6.h, z1.h[0]", "sdot z13.d, z7.h, z1.h[0]",
            "sdot z16.d, z6.h, z2.h[0]", "sdot z17.d, z7.h, z2.h[0]",
            "sdot z20.d, z6.h, z3.h[0]", "sdot z21.d, z7.h, z3.h[0]",
            "sdot z24.d, z6.h, z4.h[0]", "sdot z25.d, z7.h, z4.h[0]",
            "ldr q6, [{zp}, #{xs2}]",
            "ldr q7, [{zp}, #{xs3}]",
            "add {zp}, {zp}, {xs4}",
            "sdot z14.d, z6.h, z1.h[0]", "sdot z15.d, z7.h, z1.h[0]",
            "sdot z18.d, z6.h, z2.h[0]", "sdot z19.d, z7.h, z2.h[0]",
            "sdot z22.d, z6.h, z3.h[0]", "sdot z23.d, z7.h, z3.h[0]",
            "sdot z26.d, z6.h, z4.h[0]", "sdot z27.d, z7.h, z4.h[0]",
            "ldr q6, [{zp}]",
            "ldr q7, [{zp}, #{xs1}]",
            "sdot z12.d, z6.h, z1.h[1]", "sdot z13.d, z7.h, z1.h[1]",
            "sdot z16.d, z6.h, z2.h[1]", "sdot z17.d, z7.h, z2.h[1]",
            "sdot z20.d, z6.h, z3.h[1]", "sdot z21.d, z7.h, z3.h[1]",
            "sdot z24.d, z6.h, z4.h[1]", "sdot z25.d, z7.h, z4.h[1]",
            "ldr q6, [{zp}, #{xs2}]",
            "ldr q7, [{zp}, #{xs3}]",
            "add {zp}, {zp}, {xs4}",
            "add {kp}, {kp}, #80",
            "sdot z14.d, z6.h, z1.h[1]", "sdot z15.d, z7.h, z1.h[1]",
            "sdot z18.d, z6.h, z2.h[1]", "sdot z19.d, z7.h, z2.h[1]",
            "sdot z22.d, z6.h, z3.h[1]", "sdot z23.d, z7.h, z3.h[1]",
            "sdot z26.d, z6.h, z4.h[1]", "sdot z27.d, z7.h, z4.h[1]",
            "subs {n}, {n}, #1",
            "b.ne 3b",
            "ldr q0, [{coefficients}]",
            narrow_terminal_row!(12, 13, 14, 15, "0"),
            narrow_terminal_row!(16, 17, 18, 19, "{row1}"),
            narrow_terminal_row!(20, 21, 22, 23, "{row2}"),
            narrow_terminal_row!(24, 25, 26, 27, "{row3}"),
            "add {compact}, {compact}, #16",
            "add {z}, {z}, #16",
            "subs {slots}, {slots}, #1",
            "b.ne 2b",
            z = inout(reg) xs.as_ptr() => _,
            kp = inout(reg) keys => _,
            slots = inout(reg) N => _,
            groups = in(reg) groups,
            xs4 = in(reg) 4 * XS,
            xs1 = const XS,
            xs2 = const 2 * XS,
            xs3 = const 3 * XS,
            zp = out(reg) _,
            n = out(reg) _,
            coefficients = in(reg) NARROW_COEFFICIENTS.0.as_ptr(),
            compact = inout(reg) compact => _,
            row1 = const 16 * N, row2 = const 32 * N, row3 = const 48 * N,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _,
            out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _,
            options(nostack),
        );
        return false;
    }

    let status: u64;
    core::arch::asm!(
        "mrs {saved}, fpsr",
        "msr fpsr, xzr",
        "ldr q5, [{coefficients}]",
        "ldp q0, q1, [{kp}]",
        "ldp q2, q3, [{kp}, #32]",
        "ldr q4, [{kp}, #64]",
        "ldp q8, q9, [{a}, #0]",
        "ldp q10, q11, [{a}, #32]",
        "mov {zp}, {z}",
        "ldr q6, [{zp}]",
        "ldr q7, [{zp}, #{xs1}]",
        "ldr q28, [{zp}, #{xs2}]",
        "ldr q29, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "movi v12.16b, #0", "movi v13.16b, #0",
        "movi v14.16b, #0", "movi v15.16b, #0",
        "movi v16.16b, #0", "movi v17.16b, #0",
        "movi v18.16b, #0", "movi v19.16b, #0",
        "movi v20.16b, #0", "movi v21.16b, #0",
        "movi v22.16b, #0", "movi v23.16b, #0",
        "movi v24.16b, #0", "movi v25.16b, #0",
        "movi v26.16b, #0", "movi v27.16b, #0",
        "2:",
        "subs {n}, {groups}, #4",
        "b.mi 5f",
        "3:",
        // Group 0: Cyc-11 ultra-early ldp q0,q1 (9 cyc cover) + Cyc-17 ldp q2,q3
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z8.d, z6.h, z0.h[0]",  "sdot z9.d, z7.h, z0.h[0]",
        "sdot z12.d, z6.h, z1.h[0]", "sdot z13.d, z7.h, z1.h[0]",
        "sdot z16.d, z6.h, z2.h[0]", "sdot z17.d, z7.h, z2.h[0]",
        "sdot z20.d, z6.h, z3.h[0]", "sdot z21.d, z7.h, z3.h[0]",
        "sdot z24.d, z6.h, z4.h[0]", "sdot z25.d, z7.h, z4.h[0]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z10.d, z28.h, z0.h[0]", "sdot z11.d, z29.h, z0.h[0]",
        "sdot z14.d, z28.h, z1.h[0]", "sdot z15.d, z29.h, z1.h[0]",
        "sdot z8.d, z30.h, z0.h[1]",  "sdot z9.d, z31.h, z0.h[1]",
        "sdot z12.d, z30.h, z1.h[1]", "sdot z13.d, z31.h, z1.h[1]",
        "sdot z10.d, z6.h, z0.h[1]", "sdot z11.d, z7.h, z0.h[1]",
        "sdot z14.d, z6.h, z1.h[1]", "sdot z15.d, z7.h, z1.h[1]",
        "ldp q0, q1, [{kp}, #80]",
        "sdot z18.d, z28.h, z2.h[0]", "sdot z19.d, z29.h, z2.h[0]",
        "sdot z22.d, z28.h, z3.h[0]", "sdot z23.d, z29.h, z3.h[0]",
        "sdot z26.d, z28.h, z4.h[0]", "sdot z27.d, z29.h, z4.h[0]",
        "ldr q28, [{zp}]",
        "ldr q29, [{zp}, #{xs1}]",
        "sdot z16.d, z30.h, z2.h[1]", "sdot z17.d, z31.h, z2.h[1]",
        "sdot z20.d, z30.h, z3.h[1]", "sdot z21.d, z31.h, z3.h[1]",
        "sdot z18.d, z6.h, z2.h[1]", "sdot z19.d, z7.h, z2.h[1]",
        "sdot z22.d, z6.h, z3.h[1]", "sdot z23.d, z7.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #112]",
        "sdot z24.d, z30.h, z4.h[1]", "sdot z25.d, z31.h, z4.h[1]",
        "ldr q30, [{zp}, #{xs2}]",
        "ldr q31, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z26.d, z6.h, z4.h[1]", "sdot z27.d, z7.h, z4.h[1]",
        "ldr q4, [{kp}, #144]",
        // Group 1: Cyc-11 ultra-early ldp q0,q1 + Cyc-17 ldp q2,q3
        "ldr q6, [{zp}]",
        "ldr q7, [{zp}, #{xs1}]",
        "sdot z8.d, z28.h, z0.h[0]",  "sdot z9.d, z29.h, z0.h[0]",
        "sdot z12.d, z28.h, z1.h[0]", "sdot z13.d, z29.h, z1.h[0]",
        "sdot z16.d, z28.h, z2.h[0]", "sdot z17.d, z29.h, z2.h[0]",
        "sdot z20.d, z28.h, z3.h[0]", "sdot z21.d, z29.h, z3.h[0]",
        "sdot z24.d, z28.h, z4.h[0]", "sdot z25.d, z29.h, z4.h[0]",
        "ldr q28, [{zp}, #{xs2}]",
        "ldr q29, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z10.d, z30.h, z0.h[0]", "sdot z11.d, z31.h, z0.h[0]",
        "sdot z14.d, z30.h, z1.h[0]", "sdot z15.d, z31.h, z1.h[0]",
        "sdot z8.d, z6.h, z0.h[1]",  "sdot z9.d, z7.h, z0.h[1]",
        "sdot z12.d, z6.h, z1.h[1]", "sdot z13.d, z7.h, z1.h[1]",
        "sdot z10.d, z28.h, z0.h[1]", "sdot z11.d, z29.h, z0.h[1]",
        "sdot z14.d, z28.h, z1.h[1]", "sdot z15.d, z29.h, z1.h[1]",
        "ldp q0, q1, [{kp}, #160]",
        "sdot z18.d, z30.h, z2.h[0]", "sdot z19.d, z31.h, z2.h[0]",
        "sdot z22.d, z30.h, z3.h[0]", "sdot z23.d, z31.h, z3.h[0]",
        "sdot z26.d, z30.h, z4.h[0]", "sdot z27.d, z31.h, z4.h[0]",
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z16.d, z6.h, z2.h[1]", "sdot z17.d, z7.h, z2.h[1]",
        "sdot z20.d, z6.h, z3.h[1]", "sdot z21.d, z7.h, z3.h[1]",
        "sdot z18.d, z28.h, z2.h[1]", "sdot z19.d, z29.h, z2.h[1]",
        "sdot z22.d, z28.h, z3.h[1]", "sdot z23.d, z29.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #192]",
        "sdot z24.d, z6.h, z4.h[1]", "sdot z25.d, z7.h, z4.h[1]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z26.d, z28.h, z4.h[1]", "sdot z27.d, z29.h, z4.h[1]",
        "ldr q4, [{kp}, #224]",
        // Group 2: single kp+=240 + Cyc-11 ultra-early ldp q0,q1 + Cyc-17 ldp q2,q3
        "ldr q28, [{zp}]",
        "ldr q29, [{zp}, #{xs1}]",
        "sdot z8.d, z30.h, z0.h[0]",  "sdot z9.d, z31.h, z0.h[0]",
        "sdot z12.d, z30.h, z1.h[0]", "sdot z13.d, z31.h, z1.h[0]",
        "sdot z16.d, z30.h, z2.h[0]", "sdot z17.d, z31.h, z2.h[0]",
        "sdot z20.d, z30.h, z3.h[0]", "sdot z21.d, z31.h, z3.h[0]",
        "sdot z24.d, z30.h, z4.h[0]", "sdot z25.d, z31.h, z4.h[0]",
        "ldr q30, [{zp}, #{xs2}]",
        "ldr q31, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "add {kp}, {kp}, #240",
        "sdot z10.d, z6.h, z0.h[0]", "sdot z11.d, z7.h, z0.h[0]",
        "sdot z14.d, z6.h, z1.h[0]", "sdot z15.d, z7.h, z1.h[0]",
        "sdot z8.d, z28.h, z0.h[1]",  "sdot z9.d, z29.h, z0.h[1]",
        "sdot z12.d, z28.h, z1.h[1]", "sdot z13.d, z29.h, z1.h[1]",
        "sdot z10.d, z30.h, z0.h[1]", "sdot z11.d, z31.h, z0.h[1]",
        "sdot z14.d, z30.h, z1.h[1]", "sdot z15.d, z31.h, z1.h[1]",
        "ldp q0, q1, [{kp}]",
        "sdot z18.d, z6.h, z2.h[0]", "sdot z19.d, z7.h, z2.h[0]",
        "sdot z22.d, z6.h, z3.h[0]", "sdot z23.d, z7.h, z3.h[0]",
        "sdot z26.d, z6.h, z4.h[0]", "sdot z27.d, z7.h, z4.h[0]",
        "ldr q6, [{zp}]",
        "ldr q7, [{zp}, #{xs1}]",
        "sdot z16.d, z28.h, z2.h[1]", "sdot z17.d, z29.h, z2.h[1]",
        "sdot z20.d, z28.h, z3.h[1]", "sdot z21.d, z29.h, z3.h[1]",
        "sdot z18.d, z30.h, z2.h[1]", "sdot z19.d, z31.h, z2.h[1]",
        "sdot z22.d, z30.h, z3.h[1]", "sdot z23.d, z31.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #32]",
        "sdot z24.d, z28.h, z4.h[1]", "sdot z25.d, z29.h, z4.h[1]",
        "ldr q28, [{zp}, #{xs2}]",
        "ldr q29, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z26.d, z30.h, z4.h[1]", "sdot z27.d, z31.h, z4.h[1]",
        "ldr q4, [{kp}, #64]",
        "subs {n}, {n}, #3",
        "b.pl 3b",
        "cmn {n}, #3",
        "b.ne 5f",
        // Peeled final group: A=(q6,q7) and B=(q28,q29) are loaded, zp points at xs[4].
        // Narrow in-place into even registers v12,v14,...,v26 (quotients in odd v13,v15,...,v27)
        // so ALL 11 slot s+1 preloads (q6,q7,q28,q29, q0..q4, q8..q11) launch immediately at the
        // start of the Barrett epilogue with zero csel guards (slot N-1 peeled to 6:).
        "4:",
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z8.d, z6.h, z0.h[0]",  "sdot z9.d, z7.h, z0.h[0]",
        "sdot z12.d, z6.h, z1.h[0]", "sdot z13.d, z7.h, z1.h[0]",
        "sdot z16.d, z6.h, z2.h[0]", "sdot z17.d, z7.h, z2.h[0]",
        "sdot z20.d, z6.h, z3.h[0]", "sdot z21.d, z7.h, z3.h[0]",
        "sdot z24.d, z6.h, z4.h[0]", "sdot z25.d, z7.h, z4.h[0]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "sdot z10.d, z28.h, z0.h[0]", "sdot z11.d, z29.h, z0.h[0]",
        "sdot z14.d, z28.h, z1.h[0]", "sdot z15.d, z29.h, z1.h[0]",
        "sdot z18.d, z28.h, z2.h[0]", "sdot z19.d, z29.h, z2.h[0]",
        "sdot z22.d, z28.h, z3.h[0]", "sdot z23.d, z29.h, z3.h[0]",
        "sdot z26.d, z28.h, z4.h[0]", "sdot z27.d, z29.h, z4.h[0]",
        "add {kp}, {kp}, #80",
        "sdot z8.d, z30.h, z0.h[1]",  "sdot z9.d, z31.h, z0.h[1]",
        "sdot z12.d, z30.h, z1.h[1]", "sdot z13.d, z31.h, z1.h[1]",
        "sdot z16.d, z30.h, z2.h[1]", "sdot z17.d, z31.h, z2.h[1]",
        "sdot z20.d, z30.h, z3.h[1]", "sdot z21.d, z31.h, z3.h[1]",
        "sdot z24.d, z30.h, z4.h[1]", "sdot z25.d, z31.h, z4.h[1]",
        "sdot z10.d, z6.h, z0.h[1]", "sdot z11.d, z7.h, z0.h[1]",
        "sqxtn v12.2s, v12.2d",      "sqxtn2 v12.4s, v13.2d",
        "sdot z14.d, z6.h, z1.h[1]", "sdot z15.d, z7.h, z1.h[1]",
        "sqxtn v16.2s, v16.2d",      "sqxtn2 v16.4s, v17.2d",
        "sdot z18.d, z6.h, z2.h[1]", "sdot z19.d, z7.h, z2.h[1]",
        "sqxtn v20.2s, v20.2d",      "sqxtn2 v20.4s, v21.2d",
        "sqxtn v14.2s, v14.2d",      "sqxtn2 v14.4s, v15.2d",
        "sdot z22.d, z6.h, z3.h[1]", "sdot z23.d, z7.h, z3.h[1]",
        "sqxtn v24.2s, v24.2d",      "sqxtn2 v24.4s, v25.2d",
        "sqxtn v18.2s, v18.2d",      "sqxtn2 v18.4s, v19.2d",
        "sdot z26.d, z6.h, z4.h[1]", "sdot z27.d, z7.h, z4.h[1]",
        "sqxtn v22.2s, v22.2d",      "sqxtn2 v22.4s, v23.2d",
        "stp q8, q9, [{a}, #0]",
        "stp q10, q11, [{a}, #32]",
        "sqxtn v26.2s, v26.2d",      "sqxtn2 v26.4s, v27.2d",
        "subs {slots}, {slots}, #1",
        "b.eq 6f",
        "add {z}, {z}, #16",
        "add {a}, {a}, #64",
        "ldp q0, q1, [{kp}]",
        "ldp q8, q9, [{a}, #0]",
        "ldr q6, [{z}]",
        "ldr q7, [{z}, #{xs1}]",
        "ldp q2, q3, [{kp}, #32]",
        "ldp q10, q11, [{a}, #32]",
        "ldr q28, [{z}, #{xs2}]",
        "ldr q29, [{z}, #{xs3}]",
        "ldr q4, [{kp}, #64]",
        "add {zp}, {z}, {xs4}",
        "sqrdmulh v13.4s, v12.4s, v5.s[1]", "sqrdmulh v15.4s, v14.4s, v5.s[1]",
        "sqrdmulh v17.4s, v16.4s, v5.s[1]", "sqrdmulh v19.4s, v18.4s, v5.s[1]",
        "sqrdmulh v21.4s, v20.4s, v5.s[1]", "sqrdmulh v23.4s, v22.4s, v5.s[1]",
        "sqrdmulh v25.4s, v24.4s, v5.s[1]", "sqrdmulh v27.4s, v26.4s, v5.s[1]",
        "mls v12.4s, v13.4s, v5.s[2]",      "mls v14.4s, v15.4s, v5.s[2]",
        "movi v13.16b, #0",                 "movi v15.16b, #0",
        "mls v16.4s, v17.4s, v5.s[2]",      "mls v18.4s, v19.4s, v5.s[2]",
        "movi v17.16b, #0",                 "movi v19.16b, #0",
        "uzp1 v30.8h, v12.8h, v14.8h",
        "str q30, [{compact}, #0]",
        "movi v12.16b, #0",                 "movi v14.16b, #0",
        "mls v20.4s, v21.4s, v5.s[2]",      "mls v22.4s, v23.4s, v5.s[2]",
        "movi v21.16b, #0",                 "movi v23.16b, #0",
        "uzp1 v31.8h, v16.8h, v18.8h",
        "str q31, [{compact}, #{row1}]",
        "movi v16.16b, #0",                 "movi v18.16b, #0",
        "mls v24.4s, v25.4s, v5.s[2]",      "mls v26.4s, v27.4s, v5.s[2]",
        "movi v25.16b, #0",                 "movi v27.16b, #0",
        "uzp1 v30.8h, v20.8h, v22.8h",
        "str q30, [{compact}, #{row2}]",
        "movi v20.16b, #0",                 "movi v22.16b, #0",
        "uzp1 v31.8h, v24.8h, v26.8h",
        "str q31, [{compact}, #{row3}]",
        "movi v24.16b, #0",                 "movi v26.16b, #0",
        "add {compact}, {compact}, #16",
        "b 2b",
        // Out-of-line 1-group remainder loop for groups % 3 != 1 (chunk 39 has groups=5).
        "5:",
        "adds {n}, {n}, #3",
        "b.eq 4b",
        "7:",
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z8.d, z6.h, z0.h[0]",  "sdot z9.d, z7.h, z0.h[0]",
        "sdot z12.d, z6.h, z1.h[0]", "sdot z13.d, z7.h, z1.h[0]",
        "sdot z16.d, z6.h, z2.h[0]", "sdot z17.d, z7.h, z2.h[0]",
        "sdot z20.d, z6.h, z3.h[0]", "sdot z21.d, z7.h, z3.h[0]",
        "sdot z24.d, z6.h, z4.h[0]", "sdot z25.d, z7.h, z4.h[0]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z10.d, z28.h, z0.h[0]", "sdot z11.d, z29.h, z0.h[0]",
        "sdot z14.d, z28.h, z1.h[0]", "sdot z15.d, z29.h, z1.h[0]",
        "sdot z18.d, z28.h, z2.h[0]", "sdot z19.d, z29.h, z2.h[0]",
        "sdot z22.d, z28.h, z3.h[0]", "sdot z23.d, z29.h, z3.h[0]",
        "sdot z26.d, z28.h, z4.h[0]", "sdot z27.d, z29.h, z4.h[0]",
        "ldr q28, [{zp}]",
        "ldr q29, [{zp}, #{xs1}]",
        "sdot z8.d, z30.h, z0.h[1]",  "sdot z9.d, z31.h, z0.h[1]",
        "sdot z12.d, z30.h, z1.h[1]", "sdot z13.d, z31.h, z1.h[1]",
        "sdot z16.d, z30.h, z2.h[1]", "sdot z17.d, z31.h, z2.h[1]",
        "sdot z20.d, z30.h, z3.h[1]", "sdot z21.d, z31.h, z3.h[1]",
        "sdot z24.d, z30.h, z4.h[1]", "sdot z25.d, z31.h, z4.h[1]",
        "ldr q30, [{zp}, #{xs2}]",
        "ldr q31, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "add {kp}, {kp}, #80",
        "sdot z10.d, z6.h, z0.h[1]", "sdot z11.d, z7.h, z0.h[1]",
        "sdot z14.d, z6.h, z1.h[1]", "sdot z15.d, z7.h, z1.h[1]",
        "ldp q0, q1, [{kp}]",
        "sdot z18.d, z6.h, z2.h[1]", "sdot z19.d, z7.h, z2.h[1]",
        "sdot z22.d, z6.h, z3.h[1]", "sdot z23.d, z7.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #32]",
        "sdot z26.d, z6.h, z4.h[1]", "sdot z27.d, z7.h, z4.h[1]",
        "ldr q4, [{kp}, #64]",
        "mov v6.16b, v28.16b",
        "mov v7.16b, v29.16b",
        "mov v28.16b, v30.16b",
        "mov v29.16b, v31.16b",
        "subs {n}, {n}, #1",
        "b.ne 7b",
        "b 4b",
        // Peeled final-slot (s = N - 1) epilogue: zero OOB preloads.
        "6:",
        "sqrdmulh v13.4s, v12.4s, v5.s[1]", "sqrdmulh v15.4s, v14.4s, v5.s[1]",
        "sqrdmulh v17.4s, v16.4s, v5.s[1]", "sqrdmulh v19.4s, v18.4s, v5.s[1]",
        "sqrdmulh v21.4s, v20.4s, v5.s[1]", "sqrdmulh v23.4s, v22.4s, v5.s[1]",
        "sqrdmulh v25.4s, v24.4s, v5.s[1]", "sqrdmulh v27.4s, v26.4s, v5.s[1]",
        "mls v12.4s, v13.4s, v5.s[2]",      "mls v14.4s, v15.4s, v5.s[2]",
        "mls v16.4s, v17.4s, v5.s[2]",      "mls v18.4s, v19.4s, v5.s[2]",
        "uzp1 v30.8h, v12.8h, v14.8h",
        "str q30, [{compact}, #0]",
        "mls v20.4s, v21.4s, v5.s[2]",      "mls v22.4s, v23.4s, v5.s[2]",
        "uzp1 v31.8h, v16.8h, v18.8h",
        "str q31, [{compact}, #{row1}]",
        "mls v24.4s, v25.4s, v5.s[2]",      "mls v26.4s, v27.4s, v5.s[2]",
        "uzp1 v30.8h, v20.8h, v22.8h",
        "str q30, [{compact}, #{row2}]",
        "uzp1 v31.8h, v24.8h, v26.8h",
        "str q31, [{compact}, #{row3}]",
        "mrs {status}, fpsr",
        "msr fpsr, {saved}",
        a = inout(reg) acc.as_mut_ptr() => _,
        z = inout(reg) xs.as_ptr() => _,
        kp = inout(reg) keys => _,
        slots = inout(reg) N => _,
        groups = in(reg) groups,
        xs4 = in(reg) 4 * XS,
        xs1 = const XS,
        xs2 = const 2 * XS,
        xs3 = const 3 * XS,
        zp = out(reg) _,
        n = out(reg) _,
        saved = out(reg) _,
        status = lateout(reg) status,
        coefficients = in(reg) NARROW_COEFFICIENTS.0.as_ptr(),
        compact = inout(reg) compact => _,
        row1 = const 16 * N, row2 = const 32 * N, row3 = const 48 * N,
        out("v0") _, out("v1") _, out("v2") _, out("v3") _,
        out("v4") _, out("v5") _, out("v6") _, out("v7") _,
        out("v8") _, out("v9") _, out("v10") _, out("v11") _,
        out("v12") _, out("v13") _, out("v14") _, out("v15") _,
        out("v16") _, out("v17") _, out("v18") _, out("v19") _,
        out("v20") _, out("v21") _, out("v22") _, out("v23") _,
        out("v24") _, out("v25") _, out("v26") _, out("v27") _,
        out("v28") _, out("v29") _, out("v30") _, out("v31") _,
        options(nostack),
    );
    status & (1 << 27) != 0
}

#[cfg(target_feature = "sve")]
#[cold]
#[inline(never)]
unsafe fn replay_terminal_seq(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    compact: *mut int16x8_t,
) {
    sink_sve_seq_peel::<true>(xs, keys, acc, groups, compact);
}

#[cfg(target_feature = "sve")]
#[inline(never)]
unsafe fn sink_sve_seq_peel_v3<const REPLAY: bool>(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    compact: *mut int16x8_t,
) -> bool {
    const XS: usize = N * 16;
    const _: () = assert!(ROWS == 5 && LOCK == 8);
    debug_assert!(acc.len() == 4 * N && (1..=SINK).contains(&groups));
    if REPLAY {
        core::arch::asm!(
            "2:",
            "movi v12.16b, #0", "movi v13.16b, #0",
            "movi v14.16b, #0", "movi v15.16b, #0",
            "movi v16.16b, #0", "movi v17.16b, #0",
            "movi v18.16b, #0", "movi v19.16b, #0",
            "movi v20.16b, #0", "movi v21.16b, #0",
            "movi v22.16b, #0", "movi v23.16b, #0",
            "movi v24.16b, #0", "movi v25.16b, #0",
            "movi v26.16b, #0", "movi v27.16b, #0",
            "mov {zp}, {z}",
            "mov {n}, {groups}",
            "3:",
            "ldp q0, q1, [{kp}]",
            "ldp q2, q3, [{kp}, #32]",
            "ldr q4, [{kp}, #64]",
            "ldr q6, [{zp}]",
            "ldr q7, [{zp}, #{xs1}]",
            "sdot z12.d, z6.h, z1.h[0]", "sdot z13.d, z7.h, z1.h[0]",
            "sdot z16.d, z6.h, z2.h[0]", "sdot z17.d, z7.h, z2.h[0]",
            "sdot z20.d, z6.h, z3.h[0]", "sdot z21.d, z7.h, z3.h[0]",
            "sdot z24.d, z6.h, z4.h[0]", "sdot z25.d, z7.h, z4.h[0]",
            "ldr q6, [{zp}, #{xs2}]",
            "ldr q7, [{zp}, #{xs3}]",
            "add {zp}, {zp}, {xs4}",
            "sdot z14.d, z6.h, z1.h[0]", "sdot z15.d, z7.h, z1.h[0]",
            "sdot z18.d, z6.h, z2.h[0]", "sdot z19.d, z7.h, z2.h[0]",
            "sdot z22.d, z6.h, z3.h[0]", "sdot z23.d, z7.h, z3.h[0]",
            "sdot z26.d, z6.h, z4.h[0]", "sdot z27.d, z7.h, z4.h[0]",
            "ldr q6, [{zp}]",
            "ldr q7, [{zp}, #{xs1}]",
            "sdot z12.d, z6.h, z1.h[1]", "sdot z13.d, z7.h, z1.h[1]",
            "sdot z16.d, z6.h, z2.h[1]", "sdot z17.d, z7.h, z2.h[1]",
            "sdot z20.d, z6.h, z3.h[1]", "sdot z21.d, z7.h, z3.h[1]",
            "sdot z24.d, z6.h, z4.h[1]", "sdot z25.d, z7.h, z4.h[1]",
            "ldr q6, [{zp}, #{xs2}]",
            "ldr q7, [{zp}, #{xs3}]",
            "add {zp}, {zp}, {xs4}",
            "add {kp}, {kp}, #80",
            "sdot z14.d, z6.h, z1.h[1]", "sdot z15.d, z7.h, z1.h[1]",
            "sdot z18.d, z6.h, z2.h[1]", "sdot z19.d, z7.h, z2.h[1]",
            "sdot z22.d, z6.h, z3.h[1]", "sdot z23.d, z7.h, z3.h[1]",
            "sdot z26.d, z6.h, z4.h[1]", "sdot z27.d, z7.h, z4.h[1]",
            "subs {n}, {n}, #1",
            "b.ne 3b",
            "ldr q0, [{coefficients}]",
            narrow_terminal_row!(12, 13, 14, 15, "0"),
            narrow_terminal_row!(16, 17, 18, 19, "{row1}"),
            narrow_terminal_row!(20, 21, 22, 23, "{row2}"),
            narrow_terminal_row!(24, 25, 26, 27, "{row3}"),
            "add {compact}, {compact}, #16",
            "add {z}, {z}, #16",
            "subs {slots}, {slots}, #1",
            "b.ne 2b",
            z = inout(reg) xs.as_ptr() => _,
            kp = inout(reg) keys => _,
            slots = inout(reg) N => _,
            groups = in(reg) groups,
            xs4 = in(reg) 4 * XS,
            xs1 = const XS,
            xs2 = const 2 * XS,
            xs3 = const 3 * XS,
            zp = out(reg) _,
            n = out(reg) _,
            coefficients = in(reg) NARROW_COEFFICIENTS.0.as_ptr(),
            compact = inout(reg) compact => _,
            row1 = const 16 * N, row2 = const 32 * N, row3 = const 48 * N,
            out("v0") _, out("v1") _, out("v2") _, out("v3") _,
            out("v4") _, out("v5") _, out("v6") _, out("v7") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _,
            options(nostack),
        );
        return false;
    }

    let status: u64;
    core::arch::asm!(
        "mrs {saved}, fpsr",
        "msr fpsr, xzr",
        "ldp q0, q1, [{kp}]",
        "ldp q2, q3, [{kp}, #32]",
        "ldr q4, [{kp}, #64]",
        "ldp q8, q9, [{a}, #0]",
        "ldp q10, q11, [{a}, #32]",
        "mov {zp}, {z}",
        "ldr q6, [{zp}]",
        "ldr q7, [{zp}, #{xs1}]",
        "ldr q28, [{zp}, #{xs2}]",
        "ldr q29, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "movi v12.16b, #0", "movi v13.16b, #0",
        "movi v14.16b, #0", "movi v15.16b, #0",
        "movi v16.16b, #0", "movi v17.16b, #0",
        "movi v18.16b, #0", "movi v19.16b, #0",
        "movi v20.16b, #0", "movi v21.16b, #0",
        "movi v22.16b, #0", "movi v23.16b, #0",
        "movi v24.16b, #0", "movi v25.16b, #0",
        "movi v26.16b, #0", "movi v27.16b, #0",
        "2:",
        "subs {n}, {groups}, #7",
        "b.mi 5f",
        "3:",
        // Group 0
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z8.d, z6.h, z0.h[0]",  "sdot z9.d, z7.h, z0.h[0]",
        "sdot z12.d, z6.h, z1.h[0]", "sdot z13.d, z7.h, z1.h[0]",
        "sdot z24.d, z6.h, z4.h[0]", "sdot z25.d, z7.h, z4.h[0]",
        "sdot z16.d, z6.h, z2.h[0]", "sdot z17.d, z7.h, z2.h[0]",
        "sdot z20.d, z6.h, z3.h[0]", "sdot z21.d, z7.h, z3.h[0]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "ldr q5, [{kp}, #144]",
        "sdot z10.d, z28.h, z0.h[0]", "sdot z11.d, z29.h, z0.h[0]",
        "sdot z14.d, z28.h, z1.h[0]", "sdot z15.d, z29.h, z1.h[0]",
        "sdot z8.d, z30.h, z0.h[1]",  "sdot z9.d, z31.h, z0.h[1]",
        "sdot z12.d, z30.h, z1.h[1]", "sdot z13.d, z31.h, z1.h[1]",
        "sdot z10.d, z6.h, z0.h[1]", "sdot z11.d, z7.h, z0.h[1]",
        "sdot z14.d, z6.h, z1.h[1]", "sdot z15.d, z7.h, z1.h[1]",
        "ldp q0, q1, [{kp}, #80]",
        "sdot z18.d, z28.h, z2.h[0]", "sdot z19.d, z29.h, z2.h[0]",
        "sdot z22.d, z28.h, z3.h[0]", "sdot z23.d, z29.h, z3.h[0]",
        "sdot z16.d, z30.h, z2.h[1]", "sdot z17.d, z31.h, z2.h[1]",
        "sdot z20.d, z30.h, z3.h[1]", "sdot z21.d, z31.h, z3.h[1]",
        "sdot z18.d, z6.h, z2.h[1]", "sdot z19.d, z7.h, z2.h[1]",
        "sdot z22.d, z6.h, z3.h[1]", "sdot z23.d, z7.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #112]",
        "sdot z26.d, z28.h, z4.h[0]", "sdot z27.d, z29.h, z4.h[0]",
        "ldr q28, [{zp}]",
        "ldr q29, [{zp}, #{xs1}]",
        "sdot z24.d, z30.h, z4.h[1]", "sdot z25.d, z31.h, z4.h[1]",
        "ldr q30, [{zp}, #{xs2}]",
        "ldr q31, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z26.d, z6.h, z4.h[1]", "sdot z27.d, z7.h, z4.h[1]",
        // Group 1
        "ldr q6, [{zp}]",
        "ldr q7, [{zp}, #{xs1}]",
        "sdot z8.d, z28.h, z0.h[0]",  "sdot z9.d, z29.h, z0.h[0]",
        "sdot z12.d, z28.h, z1.h[0]", "sdot z13.d, z29.h, z1.h[0]",
        "sdot z24.d, z28.h, z5.h[0]", "sdot z25.d, z29.h, z5.h[0]",
        "sdot z16.d, z28.h, z2.h[0]", "sdot z17.d, z29.h, z2.h[0]",
        "sdot z20.d, z28.h, z3.h[0]", "sdot z21.d, z29.h, z3.h[0]",
        "ldr q28, [{zp}, #{xs2}]",
        "ldr q29, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "ldr q4, [{kp}, #224]",
        "sdot z10.d, z30.h, z0.h[0]", "sdot z11.d, z31.h, z0.h[0]",
        "sdot z14.d, z30.h, z1.h[0]", "sdot z15.d, z31.h, z1.h[0]",
        "sdot z8.d, z6.h, z0.h[1]",  "sdot z9.d, z7.h, z0.h[1]",
        "sdot z12.d, z6.h, z1.h[1]", "sdot z13.d, z7.h, z1.h[1]",
        "sdot z10.d, z28.h, z0.h[1]", "sdot z11.d, z29.h, z0.h[1]",
        "sdot z14.d, z28.h, z1.h[1]", "sdot z15.d, z29.h, z1.h[1]",
        "ldp q0, q1, [{kp}, #160]",
        "sdot z18.d, z30.h, z2.h[0]", "sdot z19.d, z31.h, z2.h[0]",
        "sdot z22.d, z30.h, z3.h[0]", "sdot z23.d, z31.h, z3.h[0]",
        "sdot z16.d, z6.h, z2.h[1]", "sdot z17.d, z7.h, z2.h[1]",
        "sdot z20.d, z6.h, z3.h[1]", "sdot z21.d, z7.h, z3.h[1]",
        "sdot z18.d, z28.h, z2.h[1]", "sdot z19.d, z29.h, z2.h[1]",
        "sdot z22.d, z28.h, z3.h[1]", "sdot z23.d, z29.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #192]",
        "sdot z26.d, z30.h, z5.h[0]", "sdot z27.d, z31.h, z5.h[0]",
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z24.d, z6.h, z5.h[1]", "sdot z25.d, z7.h, z5.h[1]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z26.d, z28.h, z5.h[1]", "sdot z27.d, z29.h, z5.h[1]",
        // Group 2
        "ldr q28, [{zp}]",
        "ldr q29, [{zp}, #{xs1}]",
        "sdot z8.d, z30.h, z0.h[0]",  "sdot z9.d, z31.h, z0.h[0]",
        "sdot z12.d, z30.h, z1.h[0]", "sdot z13.d, z31.h, z1.h[0]",
        "sdot z24.d, z30.h, z4.h[0]", "sdot z25.d, z31.h, z4.h[0]",
        "sdot z16.d, z30.h, z2.h[0]", "sdot z17.d, z31.h, z2.h[0]",
        "sdot z20.d, z30.h, z3.h[0]", "sdot z21.d, z31.h, z3.h[0]",
        "ldr q30, [{zp}, #{xs2}]",
        "ldr q31, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "ldr q5, [{kp}, #304]",
        "sdot z10.d, z6.h, z0.h[0]", "sdot z11.d, z7.h, z0.h[0]",
        "sdot z14.d, z6.h, z1.h[0]", "sdot z15.d, z7.h, z1.h[0]",
        "sdot z8.d, z28.h, z0.h[1]",  "sdot z9.d, z29.h, z0.h[1]",
        "sdot z12.d, z28.h, z1.h[1]", "sdot z13.d, z29.h, z1.h[1]",
        "sdot z10.d, z30.h, z0.h[1]", "sdot z11.d, z31.h, z0.h[1]",
        "sdot z14.d, z30.h, z1.h[1]", "sdot z15.d, z31.h, z1.h[1]",
        "ldp q0, q1, [{kp}, #240]",
        "sdot z18.d, z6.h, z2.h[0]", "sdot z19.d, z7.h, z2.h[0]",
        "sdot z22.d, z6.h, z3.h[0]", "sdot z23.d, z7.h, z3.h[0]",
        "sdot z16.d, z28.h, z2.h[1]", "sdot z17.d, z29.h, z2.h[1]",
        "sdot z20.d, z28.h, z3.h[1]", "sdot z21.d, z29.h, z3.h[1]",
        "sdot z18.d, z30.h, z2.h[1]", "sdot z19.d, z31.h, z2.h[1]",
        "sdot z22.d, z30.h, z3.h[1]", "sdot z23.d, z31.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #272]",
        "sdot z26.d, z6.h, z4.h[0]", "sdot z27.d, z7.h, z4.h[0]",
        "ldr q6, [{zp}]",
        "ldr q7, [{zp}, #{xs1}]",
        "sdot z24.d, z28.h, z4.h[1]", "sdot z25.d, z29.h, z4.h[1]",
        "ldr q28, [{zp}, #{xs2}]",
        "ldr q29, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z26.d, z30.h, z4.h[1]", "sdot z27.d, z31.h, z4.h[1]",
        // Group 3
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z8.d, z6.h, z0.h[0]",  "sdot z9.d, z7.h, z0.h[0]",
        "sdot z12.d, z6.h, z1.h[0]", "sdot z13.d, z7.h, z1.h[0]",
        "sdot z24.d, z6.h, z5.h[0]", "sdot z25.d, z7.h, z5.h[0]",
        "sdot z16.d, z6.h, z2.h[0]", "sdot z17.d, z7.h, z2.h[0]",
        "sdot z20.d, z6.h, z3.h[0]", "sdot z21.d, z7.h, z3.h[0]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "ldr q4, [{kp}, #384]",
        "sdot z10.d, z28.h, z0.h[0]", "sdot z11.d, z29.h, z0.h[0]",
        "sdot z14.d, z28.h, z1.h[0]", "sdot z15.d, z29.h, z1.h[0]",
        "sdot z8.d, z30.h, z0.h[1]",  "sdot z9.d, z31.h, z0.h[1]",
        "sdot z12.d, z30.h, z1.h[1]", "sdot z13.d, z31.h, z1.h[1]",
        "sdot z10.d, z6.h, z0.h[1]", "sdot z11.d, z7.h, z0.h[1]",
        "sdot z14.d, z6.h, z1.h[1]", "sdot z15.d, z7.h, z1.h[1]",
        "ldp q0, q1, [{kp}, #320]",
        "sdot z18.d, z28.h, z2.h[0]", "sdot z19.d, z29.h, z2.h[0]",
        "sdot z22.d, z28.h, z3.h[0]", "sdot z23.d, z29.h, z3.h[0]",
        "sdot z16.d, z30.h, z2.h[1]", "sdot z17.d, z31.h, z2.h[1]",
        "sdot z20.d, z30.h, z3.h[1]", "sdot z21.d, z31.h, z3.h[1]",
        "sdot z18.d, z6.h, z2.h[1]", "sdot z19.d, z7.h, z2.h[1]",
        "sdot z22.d, z6.h, z3.h[1]", "sdot z23.d, z7.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #352]",
        "sdot z26.d, z28.h, z5.h[0]", "sdot z27.d, z29.h, z5.h[0]",
        "ldr q28, [{zp}]",
        "ldr q29, [{zp}, #{xs1}]",
        "sdot z24.d, z30.h, z5.h[1]", "sdot z25.d, z31.h, z5.h[1]",
        "ldr q30, [{zp}, #{xs2}]",
        "ldr q31, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z26.d, z6.h, z5.h[1]", "sdot z27.d, z7.h, z5.h[1]",
        // Group 4
        "ldr q6, [{zp}]",
        "ldr q7, [{zp}, #{xs1}]",
        "sdot z8.d, z28.h, z0.h[0]",  "sdot z9.d, z29.h, z0.h[0]",
        "sdot z12.d, z28.h, z1.h[0]", "sdot z13.d, z29.h, z1.h[0]",
        "sdot z24.d, z28.h, z4.h[0]", "sdot z25.d, z29.h, z4.h[0]",
        "sdot z16.d, z28.h, z2.h[0]", "sdot z17.d, z29.h, z2.h[0]",
        "sdot z20.d, z28.h, z3.h[0]", "sdot z21.d, z29.h, z3.h[0]",
        "ldr q28, [{zp}, #{xs2}]",
        "ldr q29, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "ldr q5, [{kp}, #464]",
        "sdot z10.d, z30.h, z0.h[0]", "sdot z11.d, z31.h, z0.h[0]",
        "sdot z14.d, z30.h, z1.h[0]", "sdot z15.d, z31.h, z1.h[0]",
        "sdot z8.d, z6.h, z0.h[1]",  "sdot z9.d, z7.h, z0.h[1]",
        "sdot z12.d, z6.h, z1.h[1]", "sdot z13.d, z7.h, z1.h[1]",
        "sdot z10.d, z28.h, z0.h[1]", "sdot z11.d, z29.h, z0.h[1]",
        "sdot z14.d, z28.h, z1.h[1]", "sdot z15.d, z29.h, z1.h[1]",
        "ldp q0, q1, [{kp}, #400]",
        "sdot z18.d, z30.h, z2.h[0]", "sdot z19.d, z31.h, z2.h[0]",
        "sdot z22.d, z30.h, z3.h[0]", "sdot z23.d, z31.h, z3.h[0]",
        "sdot z16.d, z6.h, z2.h[1]", "sdot z17.d, z7.h, z2.h[1]",
        "sdot z20.d, z6.h, z3.h[1]", "sdot z21.d, z7.h, z3.h[1]",
        "sdot z18.d, z28.h, z2.h[1]", "sdot z19.d, z29.h, z2.h[1]",
        "sdot z22.d, z28.h, z3.h[1]", "sdot z23.d, z29.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #432]",
        "sdot z26.d, z30.h, z4.h[0]", "sdot z27.d, z31.h, z4.h[0]",
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z24.d, z6.h, z4.h[1]", "sdot z25.d, z7.h, z4.h[1]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z26.d, z28.h, z4.h[1]", "sdot z27.d, z29.h, z4.h[1]",
        // Group 5
        "ldr q28, [{zp}]",
        "ldr q29, [{zp}, #{xs1}]",
        "sdot z8.d, z30.h, z0.h[0]",  "sdot z9.d, z31.h, z0.h[0]",
        "sdot z12.d, z30.h, z1.h[0]", "sdot z13.d, z31.h, z1.h[0]",
        "sdot z24.d, z30.h, z5.h[0]", "sdot z25.d, z31.h, z5.h[0]",
        "sdot z16.d, z30.h, z2.h[0]", "sdot z17.d, z31.h, z2.h[0]",
        "sdot z20.d, z30.h, z3.h[0]", "sdot z21.d, z31.h, z3.h[0]",
        "ldr q30, [{zp}, #{xs2}]",
        "ldr q31, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "add {kp}, {kp}, #480",
        "ldr q4, [{kp}, #64]",
        "sdot z10.d, z6.h, z0.h[0]", "sdot z11.d, z7.h, z0.h[0]",
        "sdot z14.d, z6.h, z1.h[0]", "sdot z15.d, z7.h, z1.h[0]",
        "sdot z8.d, z28.h, z0.h[1]",  "sdot z9.d, z29.h, z0.h[1]",
        "sdot z12.d, z28.h, z1.h[1]", "sdot z13.d, z29.h, z1.h[1]",
        "sdot z10.d, z30.h, z0.h[1]", "sdot z11.d, z31.h, z0.h[1]",
        "sdot z14.d, z30.h, z1.h[1]", "sdot z15.d, z31.h, z1.h[1]",
        "ldp q0, q1, [{kp}]",
        "sdot z18.d, z6.h, z2.h[0]", "sdot z19.d, z7.h, z2.h[0]",
        "sdot z22.d, z6.h, z3.h[0]", "sdot z23.d, z7.h, z3.h[0]",
        "sdot z16.d, z28.h, z2.h[1]", "sdot z17.d, z29.h, z2.h[1]",
        "sdot z20.d, z28.h, z3.h[1]", "sdot z21.d, z29.h, z3.h[1]",
        "sdot z18.d, z30.h, z2.h[1]", "sdot z19.d, z31.h, z2.h[1]",
        "sdot z22.d, z30.h, z3.h[1]", "sdot z23.d, z31.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #32]",
        "sdot z26.d, z6.h, z5.h[0]", "sdot z27.d, z7.h, z5.h[0]",
        "ldr q6, [{zp}]",
        "ldr q7, [{zp}, #{xs1}]",
        "sdot z24.d, z28.h, z5.h[1]", "sdot z25.d, z29.h, z5.h[1]",
        "ldr q28, [{zp}, #{xs2}]",
        "ldr q29, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z26.d, z30.h, z5.h[1]", "sdot z27.d, z31.h, z5.h[1]",
        "subs {n}, {n}, #6",
        "b.pl 3b",
        "cmn {n}, #6",
        "b.ne 5f",
        // Peeled final group: A=(q6,q7) and B=(q28,q29) are loaded, zp points at xs[4].
        // Narrow in-place into even registers v12,v14,...,v26 (quotients in odd v13,v15,...,v27)
        // so ALL 11 slot s+1 preloads (q6,q7,q28,q29, q0..q4, q8..q11) launch immediately at the
        // start of the Barrett epilogue with zero csel guards (slot N-1 peeled to 6:).
        "4:",
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z8.d, z6.h, z0.h[0]",  "sdot z9.d, z7.h, z0.h[0]",
        "sdot z12.d, z6.h, z1.h[0]", "sdot z13.d, z7.h, z1.h[0]",
        "sdot z16.d, z6.h, z2.h[0]", "sdot z17.d, z7.h, z2.h[0]",
        "sdot z20.d, z6.h, z3.h[0]", "sdot z21.d, z7.h, z3.h[0]",
        "sdot z24.d, z6.h, z4.h[0]", "sdot z25.d, z7.h, z4.h[0]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "sdot z10.d, z28.h, z0.h[0]", "sdot z11.d, z29.h, z0.h[0]",
        "sdot z14.d, z28.h, z1.h[0]", "sdot z15.d, z29.h, z1.h[0]",
        "sdot z18.d, z28.h, z2.h[0]", "sdot z19.d, z29.h, z2.h[0]",
        "sdot z22.d, z28.h, z3.h[0]", "sdot z23.d, z29.h, z3.h[0]",
        "sdot z26.d, z28.h, z4.h[0]", "sdot z27.d, z29.h, z4.h[0]",
        "add {kp}, {kp}, #80",
        "sdot z8.d, z30.h, z0.h[1]",  "sdot z9.d, z31.h, z0.h[1]",
        "sdot z12.d, z30.h, z1.h[1]", "sdot z13.d, z31.h, z1.h[1]",
        "sdot z16.d, z30.h, z2.h[1]", "sdot z17.d, z31.h, z2.h[1]",
        "sdot z20.d, z30.h, z3.h[1]", "sdot z21.d, z31.h, z3.h[1]",
        "sdot z24.d, z30.h, z4.h[1]", "sdot z25.d, z31.h, z4.h[1]",
        "sdot z10.d, z6.h, z0.h[1]", "sdot z11.d, z7.h, z0.h[1]",
        "sqxtn v12.2s, v12.2d",      "sqxtn2 v12.4s, v13.2d",
        "sdot z14.d, z6.h, z1.h[1]", "sdot z15.d, z7.h, z1.h[1]",
        "sqxtn v16.2s, v16.2d",      "sqxtn2 v16.4s, v17.2d",
        "sdot z18.d, z6.h, z2.h[1]", "sdot z19.d, z7.h, z2.h[1]",
        "sqxtn v20.2s, v20.2d",      "sqxtn2 v20.4s, v21.2d",
        "sqxtn v14.2s, v14.2d",      "sqxtn2 v14.4s, v15.2d",
        "sdot z22.d, z6.h, z3.h[1]", "sdot z23.d, z7.h, z3.h[1]",
        "sqxtn v24.2s, v24.2d",      "sqxtn2 v24.4s, v25.2d",
        "sqxtn v18.2s, v18.2d",      "sqxtn2 v18.4s, v19.2d",
        "sdot z26.d, z6.h, z4.h[1]", "sdot z27.d, z7.h, z4.h[1]",
        "sqxtn v22.2s, v22.2d",      "sqxtn2 v22.4s, v23.2d",
        "stp q8, q9, [{a}, #0]",
        "stp q10, q11, [{a}, #32]",
        "ldr q5, [{coefficients}]",
        "sqxtn v26.2s, v26.2d",      "sqxtn2 v26.4s, v27.2d",
        "subs {slots}, {slots}, #1",
        "b.eq 6f",
        "add {z}, {z}, #16",
        "add {a}, {a}, #64",
        "ldp q0, q1, [{kp}]",
        "ldp q8, q9, [{a}, #0]",
        "ldr q6, [{z}]",
        "ldr q7, [{z}, #{xs1}]",
        "ldp q2, q3, [{kp}, #32]",
        "ldp q10, q11, [{a}, #32]",
        "ldr q28, [{z}, #{xs2}]",
        "ldr q29, [{z}, #{xs3}]",
        "ldr q4, [{kp}, #64]",
        "add {zp}, {z}, {xs4}",
        "sqrdmulh v13.4s, v12.4s, v5.s[1]", "sqrdmulh v15.4s, v14.4s, v5.s[1]",
        "sqrdmulh v17.4s, v16.4s, v5.s[1]", "sqrdmulh v19.4s, v18.4s, v5.s[1]",
        "sqrdmulh v21.4s, v20.4s, v5.s[1]", "sqrdmulh v23.4s, v22.4s, v5.s[1]",
        "sqrdmulh v25.4s, v24.4s, v5.s[1]", "sqrdmulh v27.4s, v26.4s, v5.s[1]",
        "mls v12.4s, v13.4s, v5.s[2]",      "mls v14.4s, v15.4s, v5.s[2]",
        "movi v13.16b, #0",                 "movi v15.16b, #0",
        "mls v16.4s, v17.4s, v5.s[2]",      "mls v18.4s, v19.4s, v5.s[2]",
        "movi v17.16b, #0",                 "movi v19.16b, #0",
        "uzp1 v30.8h, v12.8h, v14.8h",
        "str q30, [{compact}, #0]",
        "movi v12.16b, #0",                 "movi v14.16b, #0",
        "mls v20.4s, v21.4s, v5.s[2]",      "mls v22.4s, v23.4s, v5.s[2]",
        "movi v21.16b, #0",                 "movi v23.16b, #0",
        "uzp1 v31.8h, v16.8h, v18.8h",
        "str q31, [{compact}, #{row1}]",
        "movi v16.16b, #0",                 "movi v18.16b, #0",
        "mls v24.4s, v25.4s, v5.s[2]",      "mls v26.4s, v27.4s, v5.s[2]",
        "movi v25.16b, #0",                 "movi v27.16b, #0",
        "uzp1 v30.8h, v20.8h, v22.8h",
        "str q30, [{compact}, #{row2}]",
        "movi v20.16b, #0",                 "movi v22.16b, #0",
        "uzp1 v31.8h, v24.8h, v26.8h",
        "str q31, [{compact}, #{row3}]",
        "movi v24.16b, #0",                 "movi v26.16b, #0",
        "add {compact}, {compact}, #16",
        "b 2b",
        // Out-of-line 1-group remainder loop for groups % 3 != 1 (chunk 39 has groups=5).
        "5:",
        "adds {n}, {n}, #6",
        "b.eq 4b",
        "7:",
        "ldr q30, [{zp}]",
        "ldr q31, [{zp}, #{xs1}]",
        "sdot z8.d, z6.h, z0.h[0]",  "sdot z9.d, z7.h, z0.h[0]",
        "sdot z12.d, z6.h, z1.h[0]", "sdot z13.d, z7.h, z1.h[0]",
        "sdot z16.d, z6.h, z2.h[0]", "sdot z17.d, z7.h, z2.h[0]",
        "sdot z20.d, z6.h, z3.h[0]", "sdot z21.d, z7.h, z3.h[0]",
        "sdot z24.d, z6.h, z4.h[0]", "sdot z25.d, z7.h, z4.h[0]",
        "ldr q6, [{zp}, #{xs2}]",
        "ldr q7, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "sdot z10.d, z28.h, z0.h[0]", "sdot z11.d, z29.h, z0.h[0]",
        "sdot z14.d, z28.h, z1.h[0]", "sdot z15.d, z29.h, z1.h[0]",
        "sdot z18.d, z28.h, z2.h[0]", "sdot z19.d, z29.h, z2.h[0]",
        "sdot z22.d, z28.h, z3.h[0]", "sdot z23.d, z29.h, z3.h[0]",
        "sdot z26.d, z28.h, z4.h[0]", "sdot z27.d, z29.h, z4.h[0]",
        "ldr q28, [{zp}]",
        "ldr q29, [{zp}, #{xs1}]",
        "sdot z8.d, z30.h, z0.h[1]",  "sdot z9.d, z31.h, z0.h[1]",
        "sdot z12.d, z30.h, z1.h[1]", "sdot z13.d, z31.h, z1.h[1]",
        "sdot z16.d, z30.h, z2.h[1]", "sdot z17.d, z31.h, z2.h[1]",
        "sdot z20.d, z30.h, z3.h[1]", "sdot z21.d, z31.h, z3.h[1]",
        "sdot z24.d, z30.h, z4.h[1]", "sdot z25.d, z31.h, z4.h[1]",
        "ldr q30, [{zp}, #{xs2}]",
        "ldr q31, [{zp}, #{xs3}]",
        "add {zp}, {zp}, {xs4}",
        "add {kp}, {kp}, #80",
        "sdot z10.d, z6.h, z0.h[1]", "sdot z11.d, z7.h, z0.h[1]",
        "sdot z14.d, z6.h, z1.h[1]", "sdot z15.d, z7.h, z1.h[1]",
        "ldp q0, q1, [{kp}]",
        "sdot z18.d, z6.h, z2.h[1]", "sdot z19.d, z7.h, z2.h[1]",
        "sdot z22.d, z6.h, z3.h[1]", "sdot z23.d, z7.h, z3.h[1]",
        "ldp q2, q3, [{kp}, #32]",
        "sdot z26.d, z6.h, z4.h[1]", "sdot z27.d, z7.h, z4.h[1]",
        "ldr q4, [{kp}, #64]",
        "mov v6.16b, v28.16b",
        "mov v7.16b, v29.16b",
        "mov v28.16b, v30.16b",
        "mov v29.16b, v31.16b",
        "subs {n}, {n}, #1",
        "b.ne 7b",
        "b 4b",
        // Peeled final-slot (s = N - 1) epilogue: zero OOB preloads.
        "6:",
        "sqrdmulh v13.4s, v12.4s, v5.s[1]", "sqrdmulh v15.4s, v14.4s, v5.s[1]",
        "sqrdmulh v17.4s, v16.4s, v5.s[1]", "sqrdmulh v19.4s, v18.4s, v5.s[1]",
        "sqrdmulh v21.4s, v20.4s, v5.s[1]", "sqrdmulh v23.4s, v22.4s, v5.s[1]",
        "sqrdmulh v25.4s, v24.4s, v5.s[1]", "sqrdmulh v27.4s, v26.4s, v5.s[1]",
        "mls v12.4s, v13.4s, v5.s[2]",      "mls v14.4s, v15.4s, v5.s[2]",
        "mls v16.4s, v17.4s, v5.s[2]",      "mls v18.4s, v19.4s, v5.s[2]",
        "uzp1 v30.8h, v12.8h, v14.8h",
        "str q30, [{compact}, #0]",
        "mls v20.4s, v21.4s, v5.s[2]",      "mls v22.4s, v23.4s, v5.s[2]",
        "uzp1 v31.8h, v16.8h, v18.8h",
        "str q31, [{compact}, #{row1}]",
        "mls v24.4s, v25.4s, v5.s[2]",      "mls v26.4s, v27.4s, v5.s[2]",
        "uzp1 v30.8h, v20.8h, v22.8h",
        "str q30, [{compact}, #{row2}]",
        "uzp1 v31.8h, v24.8h, v26.8h",
        "str q31, [{compact}, #{row3}]",
        "mrs {status}, fpsr",
        "msr fpsr, {saved}",
        a = inout(reg) acc.as_mut_ptr() => _,
        z = inout(reg) xs.as_ptr() => _,
        kp = inout(reg) keys => _,
        slots = inout(reg) N => _,
        groups = in(reg) groups,
        xs4 = in(reg) 4 * XS,
        xs1 = const XS,
        xs2 = const 2 * XS,
        xs3 = const 3 * XS,
        zp = out(reg) _,
        n = out(reg) _,
        saved = out(reg) _,
        status = lateout(reg) status,
        coefficients = in(reg) NARROW_COEFFICIENTS.0.as_ptr(),
        compact = inout(reg) compact => _,
        row1 = const 16 * N, row2 = const 32 * N, row3 = const 48 * N,
        out("v0") _, out("v1") _, out("v2") _, out("v3") _,
        out("v4") _, out("v5") _, out("v6") _, out("v7") _,
        out("v8") _, out("v9") _, out("v10") _, out("v11") _,
        out("v12") _, out("v13") _, out("v14") _, out("v15") _,
        out("v16") _, out("v17") _, out("v18") _, out("v19") _,
        out("v20") _, out("v21") _, out("v22") _, out("v23") _,
        out("v24") _, out("v25") _, out("v26") _, out("v27") _,
        out("v28") _, out("v29") _, out("v30") _, out("v31") _,
        options(nostack),
    );
    status & (1 << 27) != 0
}

#[cfg(target_feature = "sve")]
#[inline(always)]
unsafe fn sink_terminal_compact_seq(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, base_acc: &mut [int64x2_t], groups: usize,
    narrowed: &mut NarrowedDigits,
) {
    static SK_MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    let sk = *SK_MODE.get_or_init(|| std::env::var("LABINIUS_DIAG_SK").ok().and_then(|v| v.parse().ok()).unwrap_or(0));
    let compact = narrowed.as_mut_ptr().cast();
    let ov = if sk == 1 {
        sink_sve_seq_peel_v3::<false>(xs, keys, base_acc, groups, compact)
    } else {
        sink_sve_seq_peel::<false>(xs, keys, base_acc, groups, compact)
    };
    if ov {
        replay_terminal_seq(xs, keys, base_acc, groups, compact);
    }
}

#[cfg(not(target_feature = "sve"))]
#[inline(never)]
unsafe fn sink_terminal_compact_seq(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, base_acc: &mut [int64x2_t], groups: usize,
    narrowed: &mut NarrowedDigits,
) {
    debug_assert!(base_acc.len() == 4 * N && (1..=SINK).contains(&groups));
    let basep = base_acc.as_mut_ptr();
    for s in 0..N {
        let mut digits = [[vdupq_n_s64(0); 4]; DIGITS];
        for g in 0..groups {
            let tile = keys.add((s * groups + g) * ROWS * LOCK);
            let y: [int16x8_t; LOCK] = core::array::from_fn(|i| *xs[LOCK * g + i].get_unchecked(s));
            let (a, b): (&[int16x8_t; 4], &[int16x8_t; 4]) = (&*(y.as_ptr() as *const _), &*(y.as_ptr().add(4) as *const _));
            dot(basep.add(4 * s), a, b, vld1q_s16(tile));
            for d in 0..DIGITS {
                dot(digits[d].as_mut_ptr(), a, b, vld1q_s16(tile.add((d + 1) * LOCK)));
            }
        }
        for d in 0..DIGITS {
            narrowed[d][s] = narrow_digit_slice(&digits[d]);
        }
    }
}


#[cfg(not(target_feature = "sve"))]
#[inline(never)]
#[cfg_attr(not(test), allow(dead_code))]
unsafe fn sink_terminal<const FRESH: bool>(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize,
    narrowed: &mut NarrowedDigits,
) {
    sink::<FRESH>(xs, keys, acc, groups);
    for (d, row) in narrowed.iter_mut().enumerate() {
        narrow_digits(acc, d + 1, row);
    }
}

#[cfg(not(target_feature = "sve"))]
#[inline(never)]
unsafe fn sink_terminal_compact(
    xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, base_acc: &mut [int64x2_t], groups: usize,
    narrowed: &mut NarrowedDigits,
) {
    debug_assert!(base_acc.len() == 4 * N && (1..=SINK).contains(&groups));
    let basep = base_acc.as_mut_ptr();
    for s in 0..N {
        let mut digits = [[vdupq_n_s64(0); 4]; DIGITS];
        for g in 0..groups {
            let tile = keys.add(g * N * ROWS * LOCK + s * ROWS * LOCK);
            let y: [int16x8_t; LOCK] = core::array::from_fn(|i| *xs[LOCK * g + i].get_unchecked(s));
            let (a, b): (&[int16x8_t; 4], &[int16x8_t; 4]) = (&*(y.as_ptr() as *const _), &*(y.as_ptr().add(4) as *const _));
            dot(basep.add(4 * s), a, b, vld1q_s16(tile));
            for d in 0..DIGITS {
                dot(digits[d].as_mut_ptr(), a, b, vld1q_s16(tile.add((d + 1) * LOCK)));
            }
        }
        for d in 0..DIGITS {
            narrowed[d][s] = narrow_digit_slice(&digits[d]);
        }
    }
}

/// Keep the base row in wide storage across chunks. Convert the digit rows
/// at the terminal sweep. A later chunk initializes those rows afresh.
/// The same products for development on AArch64 hosts without SVE.
#[cfg(not(target_feature = "sve"))]
#[inline(never)]
unsafe fn sink<const FRESH: bool>(xs: &[[int16x8_t; N]; SWEEP], keys: *const i16, acc: &mut [int64x2_t], groups: usize) {
    debug_assert!(acc.len() == ROWS * 4 * N && (1..=SINK).contains(&groups));
    let accp = acc.as_mut_ptr();
    for g in 0..groups {
        let tile = keys.add(g * N * ROWS * LOCK);
        for s in 0..N {
            let y: [int16x8_t; LOCK] = core::array::from_fn(|i| *xs[LOCK * g + i].get_unchecked(s));
            let (a, b): (&[int16x8_t; 4], &[int16x8_t; 4]) = (&*(y.as_ptr() as *const _), &*(y.as_ptr().add(4) as *const _));
            for r in 0..ROWS {
                if FRESH && g == 0 && r > 0 {
                    for q in 0..4 {
                        *accp.add(idx(s, r) + q) = vdupq_n_s64(0);
                    }
                }
                dot(accp.add(idx(s, r)), a, b, vld1q_s16(tile.add((s * ROWS + r) * LOCK)));
            }
        }
    }
}

/// The eight witness pointers of transform `t` of a pass starting at element `e`, in dot-product
/// lane order: lane `4 l + k` of transform `4 h + q` is column `2 q + l` of element `e + 4 h + k`.
/// Each lane is an independent transform, so a 64-bit lane then holds one column's four elements
/// and `sdot` reads it directly, with no transpose. Elements past the column read as zero.
#[inline(always)]
unsafe fn pass_words(words: &[(*const u8, usize); LANES], elements: usize, e: usize, t: usize) -> [*const u8; LANES] {
    let (h, q) = (t / 4, t % 4);
    core::array::from_fn(|lane| {
        let (l, k) = (lane / 4, lane % 4);
        let element = e + 4 * h + k;
        let (w, stride) = words[2 * q + l];
        if element < elements { w.add(element * stride) } else { ZERO_WORDS.as_ptr() as *const u8 }
    })
}

/// Transforms ahead whose input words [`prefetch_words`] requests (into L2): four transforms span one
/// element group, so this is `PF_T / 4` element groups (of four elements, eight columns) ahead,
/// running into the next sweep's first elements at a sweep's end.
const PF_T: usize = 12;

/// Prefetches the input words of transform `t` of a pass starting at element `e` (the lines
/// [`pass_words`] would address: four consecutive 64-byte elements of two columns). The table
/// streams are eight (sixteen with paired batches) 64-byte-per-element column walks; this keeps
/// them ahead of the transforms instead of relying on the hardware stream prefetcher. A hint:
/// addresses past a column's end are never dereferenced. Official Graviton4 runs show the same
/// commit lap with and without it (234-235 ms against 233-234): the table stream does not stall
/// there, so this is neutral, kept as the measured variant.
#[inline(always)]
unsafe fn prefetch_words_l1(words: &[(*const u8, usize); LANES], e: usize, t: usize) {
    let (h, q) = (t / 4, t % 4);
    for l in 0..2 {
        let (w, stride) = words[2 * q + l];
        let p = w.wrapping_add((e + 4 * h) * stride);
        core::arch::asm!(
            "prfm pldl1keep, [{p}]", "prfm pldl1keep, [{p}, #64]",
            "prfm pldl1keep, [{p}, #128]", "prfm pldl1keep, [{p}, #192]",
            p = in(reg) p, options(nostack, preserves_flags, readonly)
        );
    }
}

/// Transforms ahead whose input words are also requested into L1, in addition to the L2 request
/// [`PF_T`] ahead; 1 transform (~4,000 cyc) keeps `wt` hot in 64 KiB L1D without `xs` writeback eviction.
const PF_L1: usize = 1;
/// Whether the forward batches issue those L1 requests at all. Off: the official Graviton4 runs
/// quoted at [`prefetch_words_l1`] put the commit lap at 234-235 ms with them and 233-234 ms
/// without, and the words already arrive in L2 [`PF_T`] transforms ahead; the L1D's own prefetcher
/// covers the last level. Eight fewer `prfm` per transform in the commit's hottest loops.
const PF_L1_ON: bool = false;

#[inline(always)]
unsafe fn prefetch_words(words: &[(*const u8, usize); LANES], e: usize, t: usize) {
    let (h, q) = (t / 4, t % 4);
    for l in 0..2 {
        let (w, stride) = words[2 * q + l];
        let p = w.wrapping_add((e + 4 * h) * stride);
        core::arch::asm!(
            "prfm pldl2keep, [{p}]", "prfm pldl2keep, [{p}, #64]",
            "prfm pldl2keep, [{p}, #128]", "prfm pldl2keep, [{p}, #192]",
            p = in(reg) p, options(nostack, preserves_flags, readonly)
        );
    }
}

/// The centered residue of a sum below `2^42` in magnitude. Binary64 holds such a sum exactly and
/// its quotient by 9721 to far better than half a unit, so the rounded quotient is off by at most
/// one half step: `|result| <= 4861`.
#[inline(always)]
unsafe fn narrow_sum(v: int64x2_t) -> int32x2_t {
    const _: () = assert!(P1 == 9721);
    let q = vcvtnq_s64_f64(vmulq_n_f64(vcvtq_f64_s64(v), 1.0 / P1 as f64));
    vmovn_s64(vsubq_s64(v, vmull_n_s32(vmovn_s64(q), P1 as i32)))
}

/// Row `r`'s sums as residues, one `i16` vector per slot, lane = column.
#[inline(always)]
#[cfg_attr(not(test), allow(dead_code))]
unsafe fn narrow(acc: &[int64x2_t], r: usize, out: &mut [int16x8_t; N]) {
    for (s, o) in out.iter_mut().enumerate() {
        let at = idx(s, r);
        let lo = vcombine_s32(narrow_sum(acc[at]), narrow_sum(acc[at + 1]));
        let hi = vcombine_s32(narrow_sum(acc[at + 2]), narrow_sum(acc[at + 3]));
        *o = vcombine_s16(vmovn_s32(lo), vmovn_s32(hi));
    }
}

/// Compact 64-byte-stride base accumulator narrowing (`base_acc[4*s .. 4*s+4]`).
#[inline(always)]
unsafe fn narrow_base_compact(base_acc: &[int64x2_t], out: &mut [int16x8_t; N]) {
    for (s, o) in out.iter_mut().enumerate() {
        let at = 4 * s;
        let lo = vcombine_s32(narrow_sum(*base_acc.get_unchecked(at)), narrow_sum(*base_acc.get_unchecked(at + 1)));
        let hi = vcombine_s32(narrow_sum(*base_acc.get_unchecked(at + 2)), narrow_sum(*base_acc.get_unchecked(at + 3)));
        *o = vcombine_s16(vmovn_s32(lo), vmovn_s32(hi));
    }
}

/// A key slot is centered. The guarded tail can return any signed halfword.
const PRODUCT: u64 = (P1 as u64 - 1) / 2 * i16::MIN.unsigned_abs() as u64;
const _: () = assert!(PRODUCT * (crate::RING_ELEMENTS as u64) + (P1 as u64 / 2) < 1 << 42);
// Preserve the previous base reduction's certified element counts.
const _: () = assert!(PRODUCT < (P1 as u64 - 1) * crate::ntt::lut_transform_bound(P1, SCHEDULES[PB]) as u64);
/// `2^16 mod p`, centered.
const C16: i32 = centered(1 << 16, P1) as i32;
/// `round(2^31 / p)`.
const V31: i32 = ((1u64 << 32) / P1 as u64).div_ceil(2) as i32;
// a chunk's digit sums `v` (|v| <= CHUNK PRODUCT): `(v >> 16) C16 + (v mod 2^16)` fits i32
const _: () = {
    let fold = ((CHUNK as u64 * PRODUCT >> 16) + 1) * C16.unsigned_abs() as u64 + 65535;
    let error = (P1 as i64 * V31 as i64 - (1i64 << 31)).unsigned_abs();
    assert!(fold < i32::MAX as u64);
    assert!(P1 as u64 * (1 << 30) + fold * error <= P1 as u64 * (1 << 31));
};

/// [`narrow`] for a chunk's digit rows, in integers: `v = h 2^16 + l`, `l = v mod 2^16`, so
/// `v = h (2^16 mod p) + l (mod p)` within `i32`, then a 32-bit Barrett reduction to
/// `|r| <= 0.65 p` (the inverse takes `|x| <= p`). After the k6 chunk end (dadon line).
#[inline(always)]
unsafe fn narrow_digits(acc: &[int64x2_t], r: usize, out: &mut [int16x8_t; N]) {
    for (s, o) in out.iter_mut().enumerate() {
        *o = narrow_digit(acc, s, r);
    }
}

/// Slot `s` of [`narrow_digits`].
#[inline(always)]
#[cfg_attr(not(test), allow(dead_code))]
unsafe fn narrow_digit(acc: &[int64x2_t], s: usize, r: usize) -> int16x8_t {
    let at = idx(s, r);
    narrow_digit_slice(&[*acc.get_unchecked(at), *acc.get_unchecked(at + 1), *acc.get_unchecked(at + 2), *acc.get_unchecked(at + 3)])
}

#[inline(always)]
#[cfg_attr(target_feature = "sve", allow(dead_code))]
unsafe fn narrow_digit_slice(v: &[int64x2_t; 4]) -> int16x8_t {
    let c = vdupq_n_s32(C16 - (1 << 16));
    let half = |a: int64x2_t, b: int64x2_t| -> int32x4_t {
        let h = vrshrn_high_n_s64::<16>(vrshrn_n_s64::<16>(a), b);
        let l = vmovn_high_s64(vmovn_s64(a), b);
        let t = vmlaq_s32(l, h, c);
        vmlsq_n_s32(t, vqrdmulhq_n_s32(t, V31), P1 as i32)
    };
    let lo = half(v[0], v[1]);
    let hi = half(v[2], v[3]);
    vmovn_high_s32(vmovn_s32(lo), hi)
}

/// One digit row's chunk end in one go: the sums narrowed in [`super::inverse_lazy_io`]'s first
/// pass, and the deviations `S - mean` (centered) summed into `dev` (the row's `2 N` lanes) in its
/// last pass, instead of three passes over the slots.
#[inline(always)]
#[cfg_attr(not(test), allow(dead_code))]
unsafe fn chunk_row(acc: &[int64x2_t], r: usize, mr: &[i16], dev: &mut [int32x4_t], y: &mut [int16x8_t; N]) {
    let dv = dev.as_mut_ptr();
    super::inverse_lazy_io_mode::<true>(y, |s| narrow_digit(acc, s, r), |s, x| {
        let v = canonical(vsubq_s16(x, vld1q_dup_s16(mr.as_ptr().add(s))));
        *dv.add(2 * s) = vaddw_s16(*dv.add(2 * s), vget_low_s16(v));
        *dv.add(2 * s + 1) = vaddw_high_s16(*dv.add(2 * s + 1), v);
    });
}

// Each degree-324 coefficient pair represents one point of the Eisenstein lattice.
// Every coordinate of its nearest representative has magnitude at most 6480.
const FLUSH: usize = 5;
const _: () = assert!(FLUSH * 6480 <= i16::MAX as usize);

/// Out-of-line fallback for uncertified/non-phase chunk_row2 so `sums_k` keeps zero vector spills.
#[cold]
#[inline(never)]
unsafe fn chunk_row2_fallback(
    narrowed: [&[int16x8_t; N]; 2], d: usize, dev: [*mut int32x4_t; 2],
    dev16: [*mut int16x8_t; 2], y: [&mut [int16x8_t; N]; 2], ctx: &Repair,
) {
    let [y0, y1] = y;
    super::inverse_lazy_io2_blocks::<true>([&mut *y0, &mut *y1], ctx.a.phase.is_some(), ctx.a.phase.is_some().then_some(narrowed),
        |h, s| *narrowed[h].get_unchecked(s),
        |_, j, vals, dst| {
            for (i, value) in vals.into_iter().enumerate() {
                dst.add(j + 81 * i).write(value);
            }
        });
    for (h, raw) in [y0, y1].into_iter().enumerate() {
        let row = d + h;
        let means = ctx.a.mean_residues(ctx.c, row);
        let side = ctx.a.certified.then(|| &ctx.a.mean_side[ctx.c * DIGITS + row]);
        zero::linear_row(raw, means, dev16[h], side, row, ctx, dev[h], zero::ROW_ACC);
    }
}

/// Run two digit inverses together, then normalize and scan each row by class.
#[inline(always)]
unsafe fn chunk_row2(
    narrowed: [&[int16x8_t; N]; 2], d: usize, dev: [*mut int32x4_t; 2],
    dev16: [*mut int16x8_t; 2], y: [&mut [int16x8_t; N]; 2], ctx: &Repair,
    inv: &super::LazyInverse, mode: u8, t_inv: &mut u64, t_zero: &mut u64,
) {
    if ctx.a.phase.is_some() {
        let [y0, y1] = y;
        let t0 = diag_cntvct();
        if ctx.a.seq_keys {
            super::inverse_lazy_digit_phase_pair_diag(narrowed, [&mut *y0, &mut *y1], inv);
        } else {
            super::inverse_lazy_digit_phase_pair(narrowed, [&mut *y0, &mut *y1], inv);
        }
        let t1 = diag_cntvct();
        *t_inv += t1 - t0;
        for (h, raw) in [y0, y1].into_iter().enumerate() {
            let row = d + h;
            let means = ctx.a.mean_residues(ctx.c, row);
            let side = ctx.a.certified.then(|| &ctx.a.mean_side[ctx.c * DIGITS + row]);
            zero::linear_row(raw, means, dev16[h], side, row, ctx, dev[h], mode);
        }
        *t_zero += diag_cntvct() - t1;
    } else {
        chunk_row2_fallback(narrowed, d, dev, dev16, y, ctx);
    }
}

/// `dev += dev16` lane by lane (two 32-bit vectors per 16-bit one), and `dev16 = 0`.
#[inline(never)]
unsafe fn flush16(dev: &mut [int32x4_t], dev16: &mut [int16x8_t]) {
    debug_assert_eq!(dev.len(), 2 * dev16.len());
    for (s, v) in dev16.iter_mut().enumerate() {
        *dev.get_unchecked_mut(2 * s) = vaddw_s16(*dev.get_unchecked(2 * s), vget_low_s16(*v));
        *dev.get_unchecked_mut(2 * s + 1) = vaddw_high_s16(*dev.get_unchecked(2 * s + 1), *v);
        *v = vdupq_n_s16(0);
    }
}

/// `dev += dev16` lane by lane without zeroing `dev16` (the next `c % FLUSH == 0` chunk overwrites it).
/// `dev` was last touched five chunks ago and is no longer cached: each line is prefetched for the
/// store [`FLUSH_AHEAD`] vectors ahead, so the loop does not wait on every load.
#[inline(never)]
unsafe fn flush16_nozero(dev: &mut [int32x4_t], dev16: &[int16x8_t]) {
    debug_assert_eq!(dev.len(), 2 * dev16.len());
    debug_assert_eq!(dev16.len() % 2, 0);
    let dp = dev.as_mut_ptr();
    let sp = dev16.as_ptr();
    let n = dev16.len();
    let ahead = dev.as_ptr().wrapping_add(FLUSH_AHEAD) as *const u8;
    for s in 0..FLUSH_AHEAD.min(dev.len()) / 4 {
        core::arch::asm!("prfm pstl1keep, [{p}]", p = in(reg) (dev.as_ptr() as *const u8).wrapping_add(64 * s), options(nostack, preserves_flags, readonly));
    }
    let mut s = 0usize;
    while s < n {
        core::arch::asm!("prfm pstl1keep, [{p}]", p = in(reg) ahead.wrapping_add(32 * s), options(nostack, preserves_flags, readonly));
        let v0 = *sp.add(s);
        let v1 = *sp.add(s + 1);
        let d0 = dp.add(2 * s);
        *d0 = vaddw_s16(*d0, vget_low_s16(v0));
        *d0.add(1) = vaddw_high_s16(*d0.add(1), v0);
        *d0.add(2) = vaddw_s16(*d0.add(2), vget_low_s16(v1));
        *d0.add(3) = vaddw_high_s16(*d0.add(3), v1);
        s += 2;
    }
}

/// [`flush16_nozero`]'s prefetch distance in `dev` vectors (4 KiB).
const FLUSH_AHEAD: usize = 256;

/// What [`repair`] needs at a chunk end: the batch's column words, the matrix and the chunk.
struct Repair<'a> {
    words: &'a [(*const u8, usize); LANES],
    a: &'a SmsMatrix,
    c: usize,
}

/// Front padding of [`repair`]'s reversed digit row: at least `N` and a multiple of 16.
const REPAIR_PRE: usize = 656;

/// `sum` of the signed byte products of `a` and `b` in four `i32` lanes (`SDOT`).
#[inline(always)]
unsafe fn sdot(mut acc: int32x4_t, a: int8x16_t, b: int8x16_t) -> int32x4_t {
    core::arch::asm!("sdot {acc:v}.4s, {a:v}.16b, {b:v}.16b", acc = inout(vreg) acc, a = in(vreg) a, b = in(vreg) b,
        options(pure, nomem, nostack, preserves_flags));
    acc
}

/// The exact deviation `S - mean` of coefficient `k` of digit `d`'s chunk-`c` sum
/// `S = sum_m (L_{d,m} s_m)[k]` over the chunk's elements `m`, for the column whose element `m`
/// has its four witness words at `col.0 + m col.1` (coefficient `4 q + j` is bit `q` of word `j`).
/// Coefficient `k` of `X^i L` is `L[k - i] - L[k + 648 - i] - L[k + 972 - i]` for `k < 324` and
/// `L[k - i] + L[k + 324 - i]` for `k >= 324` (`L` zero outside `0..648`), so per element the
/// weights of the 512 witness coefficients are windows of the reversed digit row.
#[cold]
#[inline(never)]
pub unsafe fn repair(col: (*const u8, usize), a: &SmsMatrix, c: usize, d: usize, k: usize) -> i64 {
    const PRE: usize = REPAIR_PRE;
    const _: () = assert!(PRE >= N && PRE % 16 == 0);
    // buf[PRE + j] = L[N - 1 - j]; zero elsewhere, so L[x] = buf[PRE + N - 1 - x] for any x the
    // windows reach (x in -511 .. 1158)
    let mut buf = [0i8; PRE + N + 512 + 16];
    let mut mask = [0i8; 512];
    let bits: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
    let bits = vld1q_u8(bits.as_ptr());
    let start = c * CHUNK;
    let end = ((c + 1) * CHUNK).min(a.elements);
    let (o1, o2, o3) = if k < N / 2 {
        (PRE + N - 1 - k, PRE - 1 - k, PRE - (N / 2 + 1) - k)
    } else {
        (PRE + N - 1 - k, PRE + N / 2 - 1 - k, 0)
    };
    let mut acc = vdupq_n_s32(0);
    for m in start..end {
        let w = col.0.add(m * col.1);
        let wv: [uint8x16_t; 4] = core::array::from_fn(|j| vld1q_u8(w.add(16 * j)));
        // mask[4 q + j] = -1 where bit q of word j is set
        for ch in 0..8u8 {
            let idx = vcombine_u8(vdup_n_u8(2 * ch), vdup_n_u8(2 * ch + 1));
            let v = uint8x16x4_t(
                vtstq_u8(vqtbl1q_u8(wv[0], idx), bits),
                vtstq_u8(vqtbl1q_u8(wv[1], idx), bits),
                vtstq_u8(vqtbl1q_u8(wv[2], idx), bits),
                vtstq_u8(vqtbl1q_u8(wv[3], idx), bits),
            );
            vst4q_u8(mask.as_mut_ptr().add(64 * ch as usize) as *mut u8, v);
        }
        let l = a.digits.as_ptr().add((m * DIGITS + d) * N);
        for t in 0..N / 8 {
            let v = vrev64_s8(vld1_s8(l.add(8 * t)));
            vst1_s8(buf.as_mut_ptr().add(PRE + N - 8 - 8 * t), v);
        }
        let b = buf.as_ptr();
        for v in 0..32 {
            let i = 16 * v;
            let w1 = vld1q_s8(b.add(o1 + i));
            let wt = if k < N / 2 {
                vsubq_s8(vsubq_s8(w1, vld1q_s8(b.add(o2 + i))), vld1q_s8(b.add(o3 + i)))
            } else {
                vaddq_s8(w1, vld1q_s8(b.add(o2 + i)))
            };
            acc = sdot(acc, wt, vld1q_s8(mask.as_ptr().add(i)));
        }
    }
    // the masks are -1: acc holds -S
    -(vaddlvq_s32(acc)) - a.mean_int[(c * DIGITS + d) * N + k] as i64
}

/// Center every signed word modulo 9721 into [-4860, 4860].
#[inline(always)]
unsafe fn canonical(x: int16x8_t) -> int16x8_t {
    const _: () = assert!(P1 == 9721);
    // 13807 * 9721 = 2^27 + 119. The quotient approximation has error at most
    // 119 * 32768 / (9721 * 2^27) < 1 / (2 * 9721), the distance to a half-integer.
    // Multiply-high and rounding shift together round x * 13807 / 2^27.
    let q = vrshrq_n_s16::<12>(vqdmulhq_n_s16(x, 13_807));
    vmlsq_n_s16(x, q, P1 as i16)
}

/// Levels 0 to 3 of the transform from the nibble tables: the SVE2 `tbl` kernel on a host
/// built with SVE (the official Neoverse V2 target), the equivalent NEON `pass_lut` otherwise,
/// so that the portable path builds and runs on AArch64 hosts without SVE.
#[cfg(target_feature = "sve")]
#[inline(always)]
unsafe fn lut_pass(nib: &[uint8x16_t; N / 4], x: &mut [int16x8_t; N], _kern: &Kernel) {
    super::weighted::pass_lut_weighted(nib, x);
}

#[cfg(target_feature = "sve")]
#[inline(always)]
unsafe fn lut_pass2(nib: &[uint8x16_t; N / 4], x: &mut [int16x8_t; N], _kern: &Kernel) {
    super::weighted::pass_lut_weighted(nib, x)
}

#[cfg(not(target_feature = "sve"))]
#[inline(always)]
unsafe fn lut_pass2(nib: &[uint8x16_t; N / 4], x: &mut [int16x8_t; N], kern: &Kernel) {
    lut_pass(nib, x, kern)
}

#[cfg(not(target_feature = "sve"))]
#[inline(always)]
unsafe fn lut_pass(nib: &[uint8x16_t; N / 4], x: &mut [int16x8_t; N], _kern: &Kernel) {
    super::weighted::pass_lut_weighted_neon(nib, x);
}

#[cfg(target_feature = "sve")]
#[inline(always)]
unsafe fn lut_pass_inline(nib: &[uint8x16_t; N / 4], x: &mut [int16x8_t; N], _kern: &Kernel) {
    super::weighted::pass_lut_weighted_inline(nib, x);
}

#[cfg(not(target_feature = "sve"))]
#[inline(always)]
unsafe fn lut_pass_inline(nib: &[uint8x16_t; N / 4], x: &mut [int16x8_t; N], kern: &Kernel) {
    lut_pass(nib, x, kern);
}

#[cfg(target_feature = "sve")]
#[inline(always)]
unsafe fn lut_pass_packed_inline(nib: &[uint8x16_t; N / 4], x: &mut [int16x8_t; N], _kern: &Kernel) {
    super::weighted::pass_lut_weighted_packed_inline(nib, x);
}

#[cfg(not(target_feature = "sve"))]
#[inline(always)]
unsafe fn lut_pass_packed_inline(nib: &[uint8x16_t; N / 4], x: &mut [int16x8_t; N], kern: &Kernel) {
    lut_pass(nib, x, kern);
}

/// The batch's pass: each chunk's digit sums inverted to canonical coefficients, handed to
/// `chunk(c, d, coefficients)`; on return `y` holds the base row's coefficients.
/// Levels 4 to 6 of one transform, from the scratch `sc` into the sweep buffer slot `x`:
/// `V = 0` the two passes [`pass_c_asm`] and [`pass_d_out`]; otherwise the fused per-node kernel
/// ([`pass_tail`] straight-line for `V = 1`, [`pass_tail_calls`] for `V = 2`, its other schedules
/// [`pass_tail_calls_b`] for `V = 3` and [`pass_tail_calls_c`] for `V = 4`). The same values.
#[inline(always)]
unsafe fn tail<const V: u8>(sc: &mut [int16x8_t; N], x: &mut [int16x8_t; N], kern: &Kernel) {
    match V {
        0 => {
            pass_c_asm(sc, kern);
            pass_d_out(sc, x, kern);
        }
        1 => pass_tail(sc, x, kern),
        2 => pass_tail_calls(sc, x, kern),
        3 => pass_tail_calls_b(sc, x, kern),
        17 => { guarded_tail_once(sc, x, kern); }
        18 => {
            if pass_tail_guarded_diagonal_nomsr(sc, x, kern) & (1 << 27) != 0 {
                replay_tail_diagonal(sc, x, kern);
            }
        }
        _ => pass_tail_band_exact(sc, x, kern),
    }
}

// The guarded body only reads sc. Consume the captured QC before this transform
// overwrites sc or either sink reads x.
#[inline(always)]
unsafe fn guarded_tail_once(sc: &[int16x8_t; N], x: &mut [int16x8_t; N], kern: &Kernel) -> bool {
    let status = pass_tail_guarded(sc, x, kern);
    let clipped = status & (1 << 27) != 0;
    if clipped {
        replay_tail(sc, x, kern);
    }
    clipped
}

#[cold]
#[inline(never)]
unsafe fn replay_tail(sc: &[int16x8_t; N], x: &mut [int16x8_t; N], kern: &Kernel) {
    pass_tail_band_exact(sc, x, kern);
}

#[cold]
#[inline(never)]
unsafe fn replay_tail_diagonal(sc: &[int16x8_t; N], x: &mut [int16x8_t; N], kern: &Kernel) {
    DIAG_FWD_REPLAYS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
    pass_tail_band_exact_diagonal(sc, x, kern);
    core::arch::asm!("msr fpsr, xzr", options(nostack));
}

/// Batches sharing a single sweep over the SMS key matrix (16 batches = all 128 columns of one
/// worker at 8 threads, so the 26.5 MiB key matrix is streamed exactly once per worker).
const K: usize = 16;

/// Single-sweep commitment over `k <= K` batches using compact 64-byte-stride base accumulators
/// and immediate L1-hot per-batch chunk-end inversion.
/// Fused forward-transform batch loop for `V == 18`: inlines `indices_asm_inline`,
/// `pass_lut_weighted_inline`, and `pass_tail_guarded_diagonal_nomsr_inline` into one
/// ABI frame so callee-saved `d8..d15` and `x30` are preserved once per 104-transform
/// batch instead of 312 times, while keeping exact per-transform FPSR.QC checking.
#[inline(always)]
unsafe fn prefetch_words_l1_s64(ptrs: &[*const u8; LANES], e: usize, t: usize) {
    let off = (e + 4 * (t / 4)) * 64;
    let q = 2 * (t % 4);
    for l in 0..2 {
        let p = ptrs[q + l].wrapping_add(off);
        core::arch::asm!(
            "prfm pldl1keep, [{p}]",
            "prfm pldl1keep, [{p}, #64]",
            "prfm pldl1keep, [{p}, #128]",
            "prfm pldl1keep, [{p}, #192]",
            p = in(reg) p,
            options(nostack, preserves_flags, readonly)
        );
    }
}

#[inline(always)]
unsafe fn prefetch_words_s64(ptrs: &[*const u8; LANES], e: usize, t: usize) {
    let off = (e + 4 * (t / 4)) * 64;
    let q = 2 * (t % 4);
    for l in 0..2 {
        let p = ptrs[q + l].wrapping_add(off);
        core::arch::asm!(
            "prfm pldl2keep, [{p}]",
            "prfm pldl2keep, [{p}, #64]",
            "prfm pldl2keep, [{p}, #128]",
            "prfm pldl2keep, [{p}, #192]",
            p = in(reg) p,
            options(nostack, preserves_flags, readonly)
        );
    }
}

/// Dedicated zero-bounds-check, stride-64, 2-base fused forward batch loop.
/// Hoisted completely out of the generic `pass_words` path so LLVM emits zero bounds-check
/// overhead and replaces all `madd` prefetch address calculations with `lsl #6`.
#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn forward_batch_diagonal_full<const YPF: u8, const PFT: usize, const SAMPLE: bool>(
    wt: &[*const u8; LANES],
    next_wt: &[*const u8; LANES],
    e: usize,
    count: usize,
    next_e: usize,
    nib: &mut [uint8x16_t; N / 4],
    xs: &mut [[int16x8_t; N]; SWEEP],
    sc: &mut [int16x8_t; N],
    kern: &Kernel,
    fwd_sub: &mut [u64; 3],
) {
    core::arch::asm!("msr fpsr, xzr", options(nostack));
    if PF_L1_ON && count > 0 {
        prefetch_words_l1_s64(wt, e, 0);
    }
    for i in 0..count {
        if PF_L1_ON && i + PF_L1 < count {
            prefetch_words_l1_s64(wt, e, i + PF_L1);
        }
        let ahead = i + PFT;
        if ahead < count {
            prefetch_words_s64(wt, e, ahead);
        } else {
            prefetch_words_s64(next_wt, next_e, ahead - count);
        }
        let t0 = if SAMPLE { diag_cntvct() } else { 0 };
        let off = (e + 4 * (i / 4)) * 64;
        let q = 2 * (i % 4);
        indices_contiguous_inline(wt[q].add(off), wt[q + 1].add(off), nib);
        let status: u64;
        core::arch::asm!(
            "mrs {status}, fpsr",
            status = lateout(reg) status,
            options(nostack, preserves_flags)
        );
        if status & (1 << 27) != 0 {
            replay_tail_diagonal(sc, xs.get_unchecked_mut(i.wrapping_sub(1)), kern);
        }
        let t1 = if SAMPLE { diag_cntvct() } else { 0 };
        let x = xs.get_unchecked_mut(i);
        lut_pass_packed_inline(nib, sc, kern);
        let t2 = if SAMPLE { diag_cntvct() } else { 0 };
        match YPF {
            1 => pass_tail_guarded_diagonal_loop6_ov40_nomrs_ypf1_inline(sc, x, kern),
            2 => pass_tail_guarded_diagonal_loop6_ov40_nomrs_ypf2_inline(sc, x, kern),
            3 => pass_tail_guarded_diagonal_loop6_ov40_nomrs_dczva_inline(sc, x, kern),
            _ => pass_tail_guarded_diagonal_loop6_ov40_nomrs_inline(sc, x, kern),
        }
        if SAMPLE {
            let t3 = diag_cntvct();
            fwd_sub[0] += t1 - t0;
            fwd_sub[1] += t2 - t1;
            fwd_sub[2] += t3 - t2;
        }
    }
    if count > 0 {
        let status: u64;
        core::arch::asm!(
            "mrs {status}, fpsr",
            status = lateout(reg) status,
            options(nostack, preserves_flags)
        );
        if status & (1 << 27) != 0 {
            replay_tail_diagonal(sc, xs.get_unchecked_mut(count - 1), kern);
        }
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn forward_batch_diagonal(
    words: &[[(*const u8, usize); LANES]; K],
    wt: &[(*const u8, usize); LANES],
    elements: usize,
    e: usize,
    count: usize,
    next_t: usize,
    next_e: usize,
    nib: &mut [uint8x16_t; N / 4],
    xs: &mut [[int16x8_t; N]; SWEEP],
    sc: &mut [int16x8_t; N],
    kern: &Kernel,
) {
    core::arch::asm!("msr fpsr, xzr", options(nostack));
    if PF_L1_ON && count > 0 {
        prefetch_words_l1(wt, e, 0);
    }
    for i in 0..count {
        if PF_L1_ON && i + PF_L1 < count {
            prefetch_words_l1(wt, e, i + PF_L1);
        }
        let ahead = i + PF_T;
        if ahead < count {
            prefetch_words(wt, e, ahead);
        } else {
            prefetch_words(&words[next_t], next_e, ahead - count);
        }
        let at = pass_words(wt, elements, e, i);
        indices_asm_inline(&at, nib);
        let x = &mut xs[i];
        lut_pass_inline(nib, sc, kern);
        if pass_tail_guarded_diagonal_loop6_ov40_inline(sc, x, kern) & (1 << 27) != 0 {
            replay_tail_diagonal(sc, x, kern);
        }
    }
}

#[inline(never)]
#[allow(clippy::too_many_arguments)]
unsafe fn sums_k<const V: u8>(
    words: &[[(*const u8, usize); LANES]; K],
    k: usize,
    a: &SmsMatrix,
    worker: usize,
    hook: bool,
    ypf_mode: u8,
    pft_mode: u8,
    nib: &mut [uint8x16_t; N / 4],
    xs: &mut [[int16x8_t; N]; SWEEP],
    sc: &mut [int16x8_t; N],
    base_accs: &mut [[int64x2_t; 4 * N]; K],
    narrowed: &mut NarrowedDigits,
    devs: &mut [[int32x4_t; DIGITS * 2 * N]; K],
    dev16: &mut [[int16x8_t; DIGITS * N]; K],
    t_acc: &mut [u64; 6],
    fwd_sub: &mut [u64; 3],
) {
    let kern = kernel(PB);
    let inv = lazy_inverse(PB);
    let skip_dev16 = a.phase.is_some();
    if !skip_dev16 {
        for sums in &mut dev16[..k] {
            sums.fill(vdupq_n_s16(0));
        }
    }
    let all_s64 = words[..k].iter().all(|w| w.iter().all(|&(_, s)| s == 64));
    let mut ptr_table = [[core::ptr::null::<u8>(); LANES]; K];
    if all_s64 {
        for t in 0..k {
            ptr_table[t] = core::array::from_fn(|c| words[t][c].0);
        }
    }
    let mut e = 0usize;
    while e < a.elements {
        let end = ((e / CHUNK + 1) * CHUNK).min(a.elements);
        let l = end - e;
        let groups = l.div_ceil(LOCK);
        let count = groups * LOCK;
        let keys = a.data.as_ptr().add(e / LOCK * N * ROWS * LOCK);
        let c = (end - 1) / CHUNK;
        let do_flush = (c + 1) % FLUSH == 0 || end == a.elements;
        for t in 0..k {
            let wt = &words[t];
            let next_t = if t + 1 < k { t + 1 } else { 0 };
            let next_e = if t + 1 < k { e } else { e + l };
            let t0 = diag_cntvct();
            if V == 18 {
                if all_s64 && e + count <= a.elements {
                    if t == 0 {
                        match (ypf_mode, pft_mode) {
                            (1, 0) => forward_batch_diagonal_full::<1, 12, true>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, fwd_sub),
                            (2, 0) => forward_batch_diagonal_full::<2, 12, true>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, fwd_sub),
                            (3, 0) => forward_batch_diagonal_full::<3, 12, true>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, fwd_sub),
                            (0, 1) => forward_batch_diagonal_full::<0, 8,  true>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, fwd_sub),
                            (0, 2) => forward_batch_diagonal_full::<0, 16, true>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, fwd_sub),
                            _      => forward_batch_diagonal_full::<0, 12, true>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, fwd_sub),
                        }
                    } else {
                        let mut dummy = [0u64; 3];
                        match (ypf_mode, pft_mode) {
                            (1, 0) => forward_batch_diagonal_full::<1, 12, false>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, &mut dummy),
                            (2, 0) => forward_batch_diagonal_full::<2, 12, false>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, &mut dummy),
                            (3, 0) => forward_batch_diagonal_full::<3, 12, false>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, &mut dummy),
                            (0, 1) => forward_batch_diagonal_full::<0, 8,  false>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, &mut dummy),
                            (0, 2) => forward_batch_diagonal_full::<0, 16, false>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, &mut dummy),
                            _      => forward_batch_diagonal_full::<0, 12, false>(&ptr_table[t], &ptr_table[next_t], e, count, next_e, nib, xs, sc, kern, &mut dummy),
                        }
                    }
                } else {
                    forward_batch_diagonal(words, wt, a.elements, e, count, next_t, next_e, nib, xs, sc, kern);
                }
            } else {
                for i in 0..count {
                    if PF_L1_ON && i + PF_L1 < count {
                        prefetch_words_l1(wt, e, i + PF_L1);
                    }
                    let ahead = i + PF_T;
                    if ahead < count {
                        prefetch_words(wt, e, ahead);
                    } else {
                        prefetch_words(&words[next_t], next_e, ahead - count);
                    }
                    let at = pass_words(wt, a.elements, e, i);
                    indices_asm(&at, nib);
                    let x = &mut xs[i];
                    lut_pass2(nib, sc, kern);
                    tail::<V>(sc, x, kern);
                }
            }
            let t1 = diag_cntvct();
            t_acc[0] += t1 - t0;
            if a.seq_keys {
                sink_terminal_compact_seq(xs, keys, &mut base_accs[t], groups, narrowed);
            } else {
                sink_terminal_compact(xs, keys, &mut base_accs[t], groups, narrowed);
            }
            let t2 = diag_cntvct();
            t_acc[1] += t2 - t1;
            let ctx = Repair { words: wt, a, c };
            let dv = devs[t].as_mut_ptr();
            let dv16 = dev16[t].as_mut_ptr();
            let first = skip_dev16 && (c % FLUSH == 0);
            let fused_flush = skip_dev16 && a.certified && do_flush && !first;
            let mode = if first {
                zero::ROW_FIRST
            } else if fused_flush {
                zero::ROW_FLUSH
            } else {
                zero::ROW_ACC
            };
            let mut ti = 0u64;
            let mut tz = 0u64;
            for d in (0..DIGITS).step_by(2) {
                chunk_row2(
                    [&narrowed[d], &narrowed[d + 1]],
                    d,
                    [dv.add(d * 2 * N), dv.add((d + 1) * 2 * N)],
                    [dv16.add(d * N), dv16.add((d + 1) * N)],
                    [&mut *sc, &mut xs[0]],
                    &ctx,
                    inv,
                    mode,
                    &mut ti,
                    &mut tz,
                );
            }
            t_acc[2] += ti;
            t_acc[3] += tz;
            if do_flush && !fused_flush {
                let t3 = diag_cntvct();
                if skip_dev16 {
                    flush16_nozero(&mut devs[t], &dev16[t]);
                } else {
                    flush16(&mut devs[t], &mut dev16[t]);
                }
                t_acc[4] += diag_cntvct() - t3;
            }
        }
        if hook && (c + 1) % 4 == 0 {
            let step = (c + 1) / 4;
            if step <= 8 {
                if let Some(between) = BETWEEN.get() {
                    between(worker, step);
                }
            }
        }
        e = end;
    }
}

#[cfg(test)]
#[inline]
fn crt(r: u32, t: i64) -> u64 {
    const INV: u64 = {
        // 9721^-1 mod M by the extended Euclidean algorithm
        let (mut a, mut b) = (P1 as i64, TAIL as i64);
        let (mut x0, mut x1) = (1i64, 0i64);
        while b != 0 {
            let q = a / b;
            (a, b) = (b, a - q * b);
            (x0, x1) = (x1, x0 - q * x1);
        }
        assert!(a == 1);
        x0.rem_euclid(TAIL as i64) as u64
    };
    const _: () = assert!(P1 as u64 * INV % TAIL as u64 == 1);
    const _: () = assert!(P1 < TAIL && MODULUS < 1 << 63);
    let k = (t - r as i64).rem_euclid(TAIL as i64) as u64 * INV % TAIL as u64;
    r as u64 + P1 as u64 * k
}

/// 8-lane NEON CRT mod `P1 * TAIL` (`P1 = 9721`, `TAIL = 55 * 2^16`), exact for all `|t| <= 2^62`:
/// computes `k_lo = ((t - r) * INV) mod 2^16` directly in `u16` and `h = k >> 16 in [0, 54]` via a
/// single `i32` NEON Barrett reduction mod 55 on the 16-bit limb sum `x0 + 31*x1 + 26*x2 - 19*x3`.
#[inline(always)]
unsafe fn crt8_neon(y_vec: int16x8_t, t: [int64x2_t; 4], pv: int16x8_t) -> [u64; LANES] {
    const _: () = assert!(P1 == 9721 && TAIL == 55 * 65536);
    const INV_LO: u16 = 35_913;
    const _: () = assert!((P1 as u64 * 1_543_241) % (TAIL as u64) == 1 && (1_543_241 & 0xFFFF) == INV_LO as u64);
    let r_s16 = vaddq_s16(y_vec, vandq_s16(vreinterpretq_s16_u16(vcltzq_s16(y_vec)), pv));
    let r_u16 = vreinterpretq_u16_s16(r_s16);
    let r_u32_lo = vmovl_u16(vget_low_u16(r_u16));
    let r_u32_hi = vmovl_high_u16(r_u16);
    let r_u64 = [
        vmovl_u32(vget_low_u32(r_u32_lo)),
        vmovl_high_u32(r_u32_lo),
        vmovl_u32(vget_low_u32(r_u32_hi)),
        vmovl_high_u32(r_u32_hi),
    ];
    let d0 = vreinterpretq_u16_s64(vsubq_s64(t[0], vreinterpretq_s64_u64(r_u64[0])));
    let d1 = vreinterpretq_u16_s64(vsubq_s64(t[1], vreinterpretq_s64_u64(r_u64[1])));
    let d2 = vreinterpretq_u16_s64(vsubq_s64(t[2], vreinterpretq_s64_u64(r_u64[2])));
    let d3 = vreinterpretq_u16_s64(vsubq_s64(t[3], vreinterpretq_s64_u64(r_u64[3])));
    let a0 = vuzp1q_u16(d0, d1);
    let a1 = vuzp2q_u16(d0, d1);
    let b0 = vuzp1q_u16(d2, d3);
    let b1 = vuzp2q_u16(d2, d3);
    let x0 = vuzp1q_u16(a0, b0);
    let x2 = vuzp2q_u16(a0, b0);
    let x1 = vuzp1q_u16(a1, b1);
    let x3 = vreinterpretq_s16_u16(vuzp2q_u16(a1, b1));
    let k_lo = vmulq_n_u16(x0, INV_LO);
    let s_lo = vmlsl_n_s16(
        vreinterpretq_s32_u32(vmlal_n_u16(vmlal_n_u16(vmovl_u16(vget_low_u16(x0)), vget_low_u16(x1), 31), vget_low_u16(x2), 26)),
        vget_low_s16(x3), 19,
    );
    let s_hi = vmlsl_high_n_s16(
        vreinterpretq_s32_u32(vmlal_high_n_u16(vmlal_high_n_u16(vmovl_high_u16(x0), x1, 31), x2, 26)),
        x3, 19,
    );
    let k0_lo = vmovl_u16(vget_low_u16(k_lo));
    let k0_hi = vmovl_high_u16(k_lo);
    let num_lo = vsubq_s32(vmulq_n_s32(s_lo, -9), vreinterpretq_s32_u32(vshlq_n_u32::<4>(k0_lo)));
    let num_hi = vsubq_s32(vmulq_n_s32(s_hi, -9), vreinterpretq_s32_u32(vshlq_n_u32::<4>(k0_hi)));
    let c55 = vdupq_n_s32(55);
    let h_lo = vmlsq_n_s32(num_lo, vqrdmulhq_n_s32(num_lo, 39_045_157), 55);
    let h_hi = vmlsq_n_s32(num_hi, vqrdmulhq_n_s32(num_hi, 39_045_157), 55);
    let h_lo = vreinterpretq_u32_s32(vaddq_s32(h_lo, vandq_s32(vreinterpretq_s32_u32(vcltzq_s32(h_lo)), c55)));
    let h_hi = vreinterpretq_u32_s32(vaddq_s32(h_hi, vandq_s32(vreinterpretq_s32_u32(vcltzq_s32(h_hi)), c55)));
    let k_03 = vsliq_n_u32::<16>(k0_lo, h_lo);
    let k_47 = vsliq_n_u32::<16>(k0_hi, h_hi);
    let v01 = vmlal_n_u32(r_u64[0], vget_low_u32(k_03), P1);
    let v23 = vmlal_high_n_u32(r_u64[1], k_03, P1);
    let v45 = vmlal_n_u32(r_u64[2], vget_low_u32(k_47), P1);
    let v67 = vmlal_high_n_u32(r_u64[3], k_47, P1);
    core::mem::transmute([v01, v23, v45, v67])
}

#[repr(C, align(64))]
struct Scratch {
    xs: [[int16x8_t; N]; SWEEP],
    /// The transform scratch: L1-resident, reused for every transform and chunk-end inverse.
    sc: [int16x8_t; N],
    /// Compact 64-byte-stride base accumulators for up to `K = 16` concurrent batches.
    base_accs: [[int64x2_t; 4 * N]; K],
    devs: [[int32x4_t; DIGITS * 2 * N]; K],
    dev16: [[int16x8_t; DIGITS * N]; K],
    narrowed: NarrowedDigits,
    nib: [uint8x16_t; N / 4],
    y: [int16x8_t; N],
    #[allow(dead_code)]
    tail: [[i64; LANES]; N],
}

const ARENA: usize = 4 << 20;
const _: () = assert!(core::mem::size_of::<Scratch>() <= ARENA, "the scratch fits the arena");

struct Arena(*mut Scratch);

impl Arena {
    fn layout() -> std::alloc::Layout {
        std::alloc::Layout::from_size_align(ARENA.max(core::mem::size_of::<Scratch>()), core::mem::align_of::<Scratch>())
            .expect("the scratch layout")
    }

    fn new() -> Self {
        let layout = Self::layout();
        let p = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Scratch;
        if p.is_null() {
            std::alloc::handle_alloc_error(layout);
        }
        Arena(p)
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        unsafe { std::alloc::dealloc(self.0 as *mut u8, Self::layout()) }
    }
}

/// The commitment of every column of `values` (columns of `4 a.elements` words) modulo `q`,
/// written straight into `out` as the wire encoding (`rq::coefficient_bytes(q)` little-endian
/// bytes per coefficient, column after column), so the separate packing pass over a `u128`
/// buffer is not needed.
/// Pins the calling commit worker to the `w`-th CPU it may run on, so the scheduler does not move it,
/// and its L1/L2 working set, to another core mid-commit. A hint: on any error it changes nothing.
fn pin_worker(w: usize) {
    #[cfg(target_os = "linux")]
    unsafe {
        extern "C" {
            fn sched_getaffinity(pid: i32, size: usize, mask: *mut u64) -> i32;
            fn sched_setaffinity(pid: i32, size: usize, mask: *const u64) -> i32;
        }
        let mut set = [0u64; 16];
        if sched_getaffinity(0, core::mem::size_of_val(&set), set.as_mut_ptr()) != 0 {
            return;
        }
        let cpus: Vec<usize> = (0..1024).filter(|&c| set[c / 64] >> (c % 64) & 1 == 1).collect();
        if cpus.is_empty() {
            return;
        }
        let c = cpus[w % cpus.len()];
        let mut one = [0u64; 16];
        one[c / 64] = 1 << (c % 64);
        let _ = sched_setaffinity(0, core::mem::size_of_val(&one), one.as_ptr());
    }
    #[cfg(not(target_os = "linux"))]
    let _ = w;
}

#[inline]
unsafe fn seed_base_compact(base_acc: &mut [int64x2_t; 4 * N], seed: &[i64; N]) {
    for (s, &v) in seed.iter().enumerate() {
        base_acc[4 * s..][..4].fill(vdupq_n_s64(v));
    }
}

/// Commit with the weighted forward transform and four C64 digit rows.
pub fn commit(values: &[B128], a: &SmsMatrix, workers: usize, q: u128, out: &mut [u8]) {
    if a.gauged {
        commit_v::<18>(values, a, workers, q, out, true)
    } else {
        commit_v::<17>(values, a, workers, q, out, true)
    }
}

/// [`commit`] with levels 4 to 6 by [`tail`]`::<V>` (the same output for every `V`); `hook`
/// runs [`BETWEEN`] on a staggered schedule across key chunks.
pub fn commit_v<const V: u8>(values: &[B128], a: &SmsMatrix, workers: usize, q: u128, out: &mut [u8], hook: bool) {
    assert_eq!(a.gauged, V == 18, "key image and forward tail must have the same scale");
    let len = 4 * a.elements;
    assert_eq!(values.len() % len, 0);
    let columns = values.len() / len;
    // `MODULUS < 2^40`: five wire bytes per coefficient, a constant so the stores are fixed-size.
    const W: usize = 5;
    const _: () = assert!(MODULUS < 1 << (8 * W) && MODULUS >= 1 << (8 * (W - 1)));
    assert_eq!(crate::rq::coefficient_bytes(q), W);
    let width = W;
    assert_eq!(out.len(), columns * N * width);
    let seed_at = a.elements.div_ceil(CHUNK) * DIGITS * N;
    let base_seed = core::array::from_fn(|s| i64::from(a.mean_residues[seed_at + s]));
    struct Slab { ptr: *mut u8, layout: std::alloc::Layout }
    impl Drop for Slab {
        fn drop(&mut self) { unsafe { std::alloc::dealloc(self.ptr, self.layout); } }
    }
    let stride = ARENA.max(core::mem::size_of::<Scratch>());
    let slab_layout = std::alloc::Layout::from_size_align(stride * workers.max(1), core::mem::align_of::<Scratch>()).expect("slab layout");
    let slab_ptr = unsafe { std::alloc::alloc_zeroed(slab_layout) };
    if slab_ptr.is_null() { std::alloc::handle_alloc_error(slab_layout); }
    let slab = Slab { ptr: slab_ptr, layout: slab_layout };
    let slab_base = slab.ptr as usize;
    static YPF_MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    static PFT_MODE: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    let ypf_mode = *YPF_MODE.get_or_init(|| std::env::var("LABINIUS_DIAG_YPF").ok().and_then(|v| v.parse().ok()).unwrap_or(0));
    let pft_mode = *PFT_MODE.get_or_init(|| std::env::var("LABINIUS_DIAG_PFT").ok().and_then(|v| v.parse().ok()).unwrap_or(0));
    DIAG_AVG_FWD_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_AVG_SINK_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_AVG_INV_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_AVG_ZERO_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_AVG_FLUSH_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_AVG_END_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_MAX_W_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_MIN_W_TICKS.store(u64::MAX, core::sync::atomic::Ordering::Relaxed);
    DIAG_FWD_IDX_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_FWD_LUT_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_FWD_DIAG_TICKS.store(0, core::sync::atomic::Ordering::Relaxed);
    DIAG_FWD_REPLAYS.store(0, core::sync::atomic::Ordering::Relaxed);
    let workers_eff = workers.clamp(1, columns.div_ceil(LANES).max(1));
    DIAG_COMMIT_WORKERS.store(workers_eff as u64, core::sync::atomic::Ordering::Relaxed);
    for_blocks(out, N * width, LANES, workers, |first, block| unsafe {
        let t_w_start = diag_cntvct();
        let mut t_acc = [0u64; 6];
        let mut fwd_sub = [0u64; 3];
        let worker = first * workers / columns;
        pin_worker(worker);
        let Scratch { xs, sc, base_accs, devs, dev16, narrowed, nib, y, .. } = &mut *(slab_base.wrapping_add(worker * stride) as *mut Scratch);
        let p = P1 as i16;
        let count = block.len() / (N * width);
        let batch_words = |b: usize| -> [(*const u8, usize); LANES] {
            let col0 = first + LANES * b;
            let here = (count - LANES * b).min(LANES);
            core::array::from_fn(|c| {
                if c < here {
                    (values[(col0 + c) * len..].as_ptr() as *const u8, 64)
                } else {
                    (ZERO_WORDS.as_ptr() as *const u8, 0)
                }
            })
        };
        let batches = count.div_ceil(LANES);
        let mut targets: Vec<&mut [u8]> = block.chunks_mut(LANES * N * width).collect();
        let mut words = [[(ZERO_WORDS.as_ptr() as *const u8, 0usize); LANES]; K];
        for b0 in (0..batches).step_by(K) {
            let k = K.min(batches - b0);
            for t in 0..k {
                words[t] = batch_words(b0 + t);
                // The worker slab is allocated with `alloc_zeroed`, so `devs` is zero on `b0 == 0`.
                if b0 != 0 {
                    devs[t].fill(vdupq_n_s32(0));
                }
                seed_base_compact(&mut base_accs[t], &base_seed);
            }
            sums_k::<V>(
                &words, k, a, worker, hook && b0 == 0, ypf_mode, pft_mode,
                nib, xs, sc, base_accs, narrowed, devs, dev16, &mut t_acc, &mut fwd_sub,
            );
            let pv = vdupq_n_s16(p);
            assert!(a.mu.len() >= N);
            let mu_ptr = a.mu.as_ptr();
            #[inline(always)]
            unsafe fn store_5b(p: *mut u8, v: u64) {
                (p as *mut u32).write_unaligned((v as u32).to_le());
                *p.add(4) = (v >> 32) as u8;
            }
            #[inline(always)]
            unsafe fn finalize_batch<const FULL: bool>(
                y_ptr: *const int16x8_t,
                dev_ptr: *const int32x4_t,
                mu_ptr: *const u32,
                base_ptr: *mut u8,
                cols: usize,
                pv: int16x8_t,
            ) {
                const COL_STRIDE: usize = N * W;
                const HALF_OFF: usize = (N / 2) * W;
                let n_cols = if FULL { LANES } else { cols };
                // Overlapping 8-byte unaligned u64 wire stores on kk=0..N/2-1 stay strictly inside
                // [0, COL_STRIDE) (at kk=322: off_hi+8 = 3238 <= 3240) and upper 3 bytes are overwritten
                // by kk+1 (and exact 5-byte store_5b on kk=323).
                for kk in 0..N / 2 - 1 {
                    let h = kk + N / 2;
                    let mut lo = [vdupq_n_s64(*mu_ptr.add(kk) as i64); 4];
                    let mut hi = [vdupq_n_s64(*mu_ptr.add(h) as i64); 4];
                    for d in 0..DIGITS {
                        let (u, v) = lattice::WEIGHTS[d];
                        let (u, v) = (u as i32, v as i32);
                        let w = u + v;
                        for half in 0..2 {
                            let x = *dev_ptr.add(d * 2 * N + 2 * kk + half);
                            let yv = *dev_ptr.add(d * 2 * N + 2 * h + half);
                            let (xl, yl) = (vget_low_s32(x), vget_low_s32(yv));
                            let (i, j) = (2 * half, 2 * half + 1);
                            lo[i] = vmlal_n_s32(lo[i], xl, u);
                            lo[j] = vmlal_high_n_s32(lo[j], x, u);
                            lo[i] = vmlsl_n_s32(lo[i], yl, v);
                            lo[j] = vmlsl_high_n_s32(lo[j], yv, v);
                            hi[i] = vmlal_n_s32(hi[i], xl, v);
                            hi[j] = vmlal_high_n_s32(hi[j], x, v);
                            hi[i] = vmlal_n_s32(hi[i], yl, w);
                            hi[j] = vmlal_high_n_s32(hi[j], yv, w);
                        }
                    }
                    let out_lo = crt8_neon(*y_ptr.add(kk), lo, pv);
                    let out_hi = crt8_neon(*y_ptr.add(h), hi, pv);
                    let off_lo = kk * W;
                    let off_hi = off_lo + HALF_OFF;
                    for c in 0..n_cols {
                        let col = base_ptr.add(c * COL_STRIDE);
                        (col.add(off_lo) as *mut u64).write_unaligned(out_lo[c].to_le());
                        (col.add(off_hi) as *mut u64).write_unaligned(out_hi[c].to_le());
                    }
                }
                {
                    let kk = N / 2 - 1;
                    let h = kk + N / 2;
                    let mut lo = [vdupq_n_s64(*mu_ptr.add(kk) as i64); 4];
                    let mut hi = [vdupq_n_s64(*mu_ptr.add(h) as i64); 4];
                    for d in 0..DIGITS {
                        let (u, v) = lattice::WEIGHTS[d];
                        let (u, v) = (u as i32, v as i32);
                        let w = u + v;
                        for half in 0..2 {
                            let x = *dev_ptr.add(d * 2 * N + 2 * kk + half);
                            let yv = *dev_ptr.add(d * 2 * N + 2 * h + half);
                            let (xl, yl) = (vget_low_s32(x), vget_low_s32(yv));
                            let (i, j) = (2 * half, 2 * half + 1);
                            lo[i] = vmlal_n_s32(lo[i], xl, u);
                            lo[j] = vmlal_high_n_s32(lo[j], x, u);
                            lo[i] = vmlsl_n_s32(lo[i], yl, v);
                            lo[j] = vmlsl_high_n_s32(lo[j], yv, v);
                            hi[i] = vmlal_n_s32(hi[i], xl, v);
                            hi[j] = vmlal_high_n_s32(hi[j], x, v);
                            hi[i] = vmlal_n_s32(hi[i], yl, w);
                            hi[j] = vmlal_high_n_s32(hi[j], yv, w);
                        }
                    }
                    let out_lo = crt8_neon(*y_ptr.add(kk), lo, pv);
                    let out_hi = crt8_neon(*y_ptr.add(h), hi, pv);
                    let off_lo = kk * W;
                    let off_hi = off_lo + HALF_OFF;
                    for c in 0..n_cols {
                        let col = base_ptr.add(c * COL_STRIDE);
                        store_5b(col.add(off_lo), out_lo[c]);
                        store_5b(col.add(off_hi), out_hi[c]);
                    }
                }
            }
            let t_end0 = diag_cntvct();
            for t in 0..k {
                narrow_base_compact(&base_accs[t], y);
                super::inverse_folded::<PB>(y);
                let dev = &devs[t];
                let target = &mut *targets[b0 + t];
                let cols = target.len() / (N * width);
                if cols == LANES {
                    finalize_batch::<true>(y.as_ptr(), dev.as_ptr(), mu_ptr, target.as_mut_ptr(), LANES, pv);
                } else {
                    finalize_batch::<false>(y.as_ptr(), dev.as_ptr(), mu_ptr, target.as_mut_ptr(), cols, pv);
                }
            }
            t_acc[5] += diag_cntvct() - t_end0;
        }
        let t_w = diag_cntvct() - t_w_start;
        DIAG_AVG_FWD_TICKS.fetch_add(t_acc[0], core::sync::atomic::Ordering::Relaxed);
        DIAG_AVG_SINK_TICKS.fetch_add(t_acc[1], core::sync::atomic::Ordering::Relaxed);
        DIAG_AVG_INV_TICKS.fetch_add(t_acc[2], core::sync::atomic::Ordering::Relaxed);
        DIAG_AVG_ZERO_TICKS.fetch_add(t_acc[3], core::sync::atomic::Ordering::Relaxed);
        DIAG_AVG_FLUSH_TICKS.fetch_add(t_acc[4], core::sync::atomic::Ordering::Relaxed);
        DIAG_AVG_END_TICKS.fetch_add(t_acc[5], core::sync::atomic::Ordering::Relaxed);
        DIAG_FWD_IDX_TICKS.fetch_add(fwd_sub[0] * (K as u64), core::sync::atomic::Ordering::Relaxed);
        DIAG_FWD_LUT_TICKS.fetch_add(fwd_sub[1] * (K as u64), core::sync::atomic::Ordering::Relaxed);
        DIAG_FWD_DIAG_TICKS.fetch_add(fwd_sub[2] * (K as u64), core::sync::atomic::Ordering::Relaxed);
        DIAG_MAX_W_TICKS.fetch_max(t_w, core::sync::atomic::Ordering::Relaxed);
        DIAG_MIN_W_TICKS.fetch_min(t_w, core::sync::atomic::Ordering::Relaxed);
    });
}

#[cfg(test)]
mod chunk_bench {
    use super::*;

    /// One digit row's chunk end, the record's three passes against [`chunk_row`]: `cargo test
    /// --release chunk_end_timing -- --ignored --nocapture` (on the board's core).
    #[test]
    #[ignore]
    fn chunk_end_timing() {
        let mut st = 7u64;
        let bound = 1i64 << 34;
        let acc: Vec<int64x2_t> = (0..ROWS * 4 * N).map(|_| unsafe { vcombine_s64(vdup_n_s64((crate::ntt::tests::xorshift(&mut st) % (2 * bound as u64)) as i64 - bound), vdup_n_s64((crate::ntt::tests::xorshift(&mut st) % (2 * bound as u64)) as i64 - bound)) }).collect();
        let mr: Vec<i16> = (0..N).map(|i| (i as i16 * 37) % 4860).collect();
        let mut dev = vec![unsafe { vdupq_n_s32(0) }; 2 * N];
        let mut dev2 = dev.clone();
        let mut y = Box::new([unsafe { vdupq_n_s16(0) }; N]);
        // same deviations both ways
        unsafe {
            narrow_digits(&acc, 1, &mut y);
            super::super::inverse_folded::<PB>(&mut y);
            for s in 0..N {
                let v = canonical(vsubq_s16(y[s], vdupq_n_s16(mr[s])));
                dev[2 * s] = vaddw_s16(dev[2 * s], vget_low_s16(v));
                dev[2 * s + 1] = vaddw_high_s16(dev[2 * s + 1], v);
            }
            chunk_row(&acc, 1, &mr, &mut dev2, &mut y);
        }
        let a: &[[i32; 4]] = unsafe { core::slice::from_raw_parts(dev.as_ptr() as *const [i32; 4], dev.len()) };
        let b: &[[i32; 4]] = unsafe { core::slice::from_raw_parts(dev2.as_ptr() as *const [i32; 4], dev2.len()) };
        assert_eq!(a, b, "the fused chunk end gives the same deviations");
        let reps = 20000;
        for _ in 0..3 {
            let t = std::time::Instant::now();
            for _ in 0..reps {
                unsafe {
                    narrow_digits(&acc, 1, &mut y);
                    super::super::inverse_folded::<PB>(&mut y);
                    for s in 0..N {
                        let v = canonical(vsubq_s16(y[s], vdupq_n_s16(mr[s])));
                        dev[2 * s] = vaddw_s16(dev[2 * s], vget_low_s16(v));
                        dev[2 * s + 1] = vaddw_high_s16(dev[2 * s + 1], v);
                    }
                }
                core::hint::black_box(&mut dev);
            }
            let old = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for _ in 0..reps {
                unsafe { chunk_row(&acc, 1, &mr, &mut dev2, &mut y) };
                core::hint::black_box(&mut dev2);
            }
            let new = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for _ in 0..reps {
                unsafe { super::super::inverse_folded::<PB>(&mut y) };
                core::hint::black_box(&mut *y);
            }
            let f = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for _ in 0..reps {
                unsafe { super::super::inverse_lazy(&mut y); for v in y.iter_mut() { *v = vandq_s16(*v, vdupq_n_s16(0x0fff)); } };
                core::hint::black_box(&mut *y);
            }
            let l = t.elapsed().as_nanos() as f64 / reps as f64;
            println!("chunk-end row: record {old:.0} ns, fused {new:.0} ns ({:+.1}%); inverse_folded {f:.0} ns, inverse_lazy {l:.0} ns", 100.0 * (new / old - 1.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_matches_centered_for_all_words() {
        for first in (i16::MIN as i32..=i16::MAX as i32).step_by(8) {
            let words: [i16; 8] = core::array::from_fn(|lane| (first + lane as i32) as i16);
            unsafe {
                let actual: [i16; 8] = core::mem::transmute(canonical(vld1q_s16(words.as_ptr())));
                assert_eq!(actual, words.map(|word| centered(word as i64, P1)), "{words:?}");
            }
        }
    }

    /// [`narrow_digits`] is congruent to the sum and within `p`, on the extremes of a chunk's sums
    /// (`+-CHUNK PRODUCT`), small and boundary values, and random values in range.
    #[test]
    fn digit_narrowing_is_exact() {
        let bound = (CHUNK as u64 * PRODUCT) as i64;
        let mut state = 5u64;
        let edge = [bound, -bound, bound - 1, -bound + 1, 0, 1, -1, 65535, -65536, 65536, 4860, -4861];
        let mut want = vec![0i64; ROWS * 8 * N];
        for (i, w) in want.iter_mut().enumerate() {
            *w = if i < edge.len() { edge[i] } else { (crate::ntt::tests::xorshift(&mut state) % (2 * bound as u64 + 1)) as i64 - bound };
        }
        let mut acc = vec![unsafe { vdupq_n_s64(0) }; ROWS * 4 * N];
        unsafe {
            core::ptr::copy_nonoverlapping(want.as_ptr() as *const int64x2_t, acc.as_mut_ptr(), acc.len());
            for r in 0..ROWS {
                let mut out = [vdupq_n_s16(0); N];
                narrow_digits(&acc, r, &mut out);
                for s in 0..N {
                    let o: [i16; 8] = core::mem::transmute(out[s]);
                    for c in 0..8 {
                        let v = want[2 * idx(s, r) + c];
                        assert_eq!((o[c] as i64 - v).rem_euclid(P1 as i64), 0, "{v}");
                        assert!((o[c] as i64).abs() <= P1 as i64);
                    }
                }
            }
        }
    }

    /// The actual terminal instruction sequence returns the same signed
    /// representative as the intrinsics for each of the eight lanes.
    #[test]
    fn terminal_narrowing_matches_intrinsics() {
        let mut seed = 7u64;
        let limit = CHUNK as i64 * PRODUCT as i64;
        let mut acc = vec![unsafe { vdupq_n_s64(0) }; ROWS * 4 * N];
        for case in 0..2054 {
            let raw: [i64; 8] = core::array::from_fn(|lane| {
                if case < 6 {
                    let edge = [-limit, limit, -32768, 32767, -65536, 65536][case];
                    return (edge + lane as i64 - 3).clamp(-limit, limit);
                }
                (crate::ntt::tests::xorshift(&mut seed) % (2 * limit as u64 + 1)) as i64 - limit
            });
            let begin = idx(0, 1);
            let mut got = unsafe { vdupq_n_s16(0) };
            unsafe {
                for q in 0..4 {
                    acc[begin + q] = vld1q_s64(raw.as_ptr().add(2 * q));
                }
                core::arch::asm!(
                    "ldp q12, q13, [{raw}]",
                    "ldp q14, q15, [{raw}, #32]",
                    "ldr q0, [{coefficients}]",
                    narrow_terminal_row!(12, 13, 14, 15, "0"),
                    raw = in(reg) raw.as_ptr(),
                    coefficients = in(reg) NARROW_COEFFICIENTS.0.as_ptr(),
                    compact = in(reg) &mut got,
                    out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _,
                    out("v12") _, out("v13") _, out("v14") _, out("v15") _,
                    options(nostack, preserves_flags)
                );
                assert_eq!(core::mem::transmute::<_, [i16; 8]>(got),
                           core::mem::transmute::<_, [i16; 8]>(narrow_digit(&acc, 0, 1)));
            }
        }
    }


    /// Verify sequential chunk-slot key layout + peeled-last-group SVE sink matches strided sink
    /// across all group counts 1..=SINK and i16::MIN/MAX saturation replay.
    #[test]
    fn terminal_sink_seq_peel_matches_compact() {
        let mut state = 0x9e3779b97f4a7c15u64;
        let mut next = || crate::ntt::tests::xorshift(&mut state);
        let mut xs = Box::new([[unsafe { vdupq_n_s16(0) }; N]; SWEEP]);
        for x in xs.iter_mut().flatten() {
            let lanes: [i16; 8] = core::array::from_fn(|_| next() as i16 % 28000);
            *x = unsafe { vld1q_s16(lanes.as_ptr()) };
        }
        let initial: Vec<_> = (0..4 * N).map(|_| {
            let lanes: [i64; 2] = core::array::from_fn(|_| next() as i64 >> 33);
            unsafe { vld1q_s64(lanes.as_ptr()) }
        }).collect();
        let check_one = |xs: &[[int16x8_t; N]; SWEEP], keys: &[i16], groups: usize| {
            let mut seq_keys = vec![0i16; keys.len()];
            for s in 0..N {
                for g in 0..groups {
                    let src = (g * N + s) * ROWS * LOCK;
                    let dst = (s * groups + g) * ROWS * LOCK;
                    seq_keys[dst..dst + ROWS * LOCK].copy_from_slice(&keys[src..src + ROWS * LOCK]);
                }
            }
            let mut base_want = initial.clone();
            let mut base_got = initial.clone();
            let mut nar_want = Box::new([[unsafe { vdupq_n_s16(0) }; N]; DIGITS]);
            let mut nar_got = Box::new([[unsafe { vdupq_n_s16(0) }; N]; DIGITS]);
            unsafe {
                sink_terminal_compact(xs, keys.as_ptr(), &mut base_want, groups, &mut nar_want);
                sink_terminal_compact_seq(xs, seq_keys.as_ptr(), &mut base_got, groups, &mut nar_got);
                for q in 0..4 * N {
                    assert_eq!(core::mem::transmute::<_, [i64; 2]>(base_got[q]),
                               core::mem::transmute::<_, [i64; 2]>(base_want[q]), "base q={q} groups={groups}");
                }
                for d in 0..DIGITS {
                    for s in 0..N {
                        assert_eq!(core::mem::transmute::<_, [i16; 8]>(nar_got[d][s]),
                                   core::mem::transmute::<_, [i16; 8]>(nar_want[d][s]), "d={d} s={s} groups={groups}");
                    }
                }
            }
        };
        for groups in 1..=SINK {
            let keys: Vec<i16> = (0..groups * N * ROWS * LOCK).map(|_| (next() % 9721) as i16 - 4860).collect();
            check_one(&xs, &keys, groups);
        }
        let keys = vec![P1 as i16 / 2; SINK * N * ROWS * LOCK];
        for bound in [i16::MIN, i16::MAX] {
            unsafe { xs.fill([vdupq_n_s16(bound); N]); }
            check_one(&xs, &keys, SINK);
        }
    }

    /// Exercise all group counts with fresh and continuing terminal sweeps.
    #[test]
    fn terminal_sink_matches_wide() {
        unsafe fn check<const FRESH: bool>(
            xs: &[[int16x8_t; N]; SWEEP], keys: &[i16], initial: &[int64x2_t], groups: usize,
        ) {
            let mut want = initial.to_vec();
            let mut got = initial.to_vec();
            let mut compact = Box::new([[vdupq_n_s16(0); N]; DIGITS]);
            sink::<FRESH>(xs, keys.as_ptr(), &mut want, groups);
            sink_terminal::<FRESH>(xs, keys.as_ptr(), &mut got, groups, &mut compact);
            for s in 0..N {
                let at = idx(s, 0);
                for q in 0..4 {
                    assert_eq!(core::mem::transmute::<_, [i64; 2]>(got[at + q]),
                               core::mem::transmute::<_, [i64; 2]>(want[at + q]));
                }
                for (d, row) in compact.iter().enumerate() {
                    let actual: [i16; 8] = core::mem::transmute(row[s]);
                    let expected: [i16; 8] = core::mem::transmute(narrow_digit(&want, s, d + 1));
                    for (a, b) in actual.into_iter().zip(expected) {
                        assert!((a as i32).abs() <= P1 as i32);
                        assert_eq!((a as i32 - b as i32).rem_euclid(P1 as i32), 0);
                    }
                }
            }
        }
        let mut state = 17u64;
        let mut next = || crate::ntt::tests::xorshift(&mut state);
        let mut xs = Box::new([[unsafe { vdupq_n_s16(0) }; N]; SWEEP]);
        for x in xs.iter_mut().flatten() {
            let lanes: [i16; 8] = core::array::from_fn(|_| next() as i16 % 28000);
            *x = unsafe { vld1q_s16(lanes.as_ptr()) };
        }
        let initial: Vec<_> = (0..ROWS * 4 * N).map(|_| {
            let lanes: [i64; 2] = core::array::from_fn(|_| next() as i64 >> 33);
            unsafe { vld1q_s64(lanes.as_ptr()) }
        }).collect();
        for groups in 1..=SINK {
            let keys: Vec<i16> = (0..groups * N * ROWS * LOCK).map(|_| (next() % 9721) as i16 - 4860).collect();
            unsafe {
                check::<true>(&xs, &keys, &initial, groups);
                check::<false>(&xs, &keys, &initial, groups);
            }
        }
        // Both extrema exceed i32 in the terminal digit rows and use exact
        // narrowing on the SVE saturation replay.
        let keys = vec![P1 as i16 / 2; SINK * N * ROWS * LOCK];
        for bound in [i16::MIN, i16::MAX] {
            unsafe {
                xs.fill([vdupq_n_s16(bound); N]);
                check::<true>(&xs, &keys, &initial, SINK);
            }
        }
    }

    /// A fresh sweep ([`sink`]`::<true>`) over accumulators holding garbage in the digit rows equals
    /// an accumulating sweep over the same accumulators with those rows zeroed, bit for bit, and the
    /// base row accumulates in both: one to four tiles, random keys and transforms.
    #[test]
    fn fresh_sweep_overwrites_the_digit_rows() {
        use core::arch::aarch64::*;
        let mut state = 23u64;
        let mut next = move || crate::ntt::tests::xorshift(&mut state);
        let mut xs = Box::new([[unsafe { vdupq_n_s16(0) }; N]; SWEEP]);
        for groups in 1..=SINK {
            let keys: Vec<i16> = (0..groups * N * ROWS * LOCK).map(|_| ((next() % 9721) as i64 - 4860) as i16).collect();
            for x in xs.iter_mut().flatten() {
                let v: [i16; 8] = core::array::from_fn(|_| next() as i16);
                *x = unsafe { vld1q_s16(v.as_ptr()) };
            }
            let garbage: Vec<i64> = (0..ROWS * 8 * N).map(|_| (next() >> 24) as i64 - (1 << 39)).collect();
            let mut fresh = vec![unsafe { vdupq_n_s64(0) }; ROWS * 4 * N];
            unsafe { core::ptr::copy_nonoverlapping(garbage.as_ptr() as *const int64x2_t, fresh.as_mut_ptr(), fresh.len()) };
            let mut zeroed = fresh.clone();
            for s in 0..N {
                for r in 1..ROWS {
                    zeroed[idx(s, r)..idx(s, r) + 4].fill(unsafe { vdupq_n_s64(0) });
                }
            }
            unsafe {
                sink::<true>(&xs, keys.as_ptr(), &mut fresh, groups);
                sink::<false>(&xs, keys.as_ptr(), &mut zeroed, groups);
            }
            let words = |v: &[int64x2_t]| -> Vec<[i64; 2]> { v.iter().map(|&x| unsafe { core::mem::transmute(x) }).collect() };
            assert!(words(&fresh) == words(&zeroed), "{groups} tiles");
        }
    }

    /// `sum_d W_d L_d = A (mod M)` on random matrix elements, coefficient by coefficient.
    #[test]
    fn digits_reconstruct_the_element() {
        let mut c = vec![0u128; N];
        let mut digits = vec![0i16; DIGITS * N];
        for index in [0usize, 1, 977, 4095] {
            crate::rq::ajtai_element(MODULUS, 4096, index, &mut c);
            element_digits(&c, &mut digits);
            assert!(digits.iter().all(|v| v.abs() <= lattice::MAX_DIGIT_ABS as i16));
            let mut acc = vec![0i64; N];
            for d in 0..DIGITS {
                let e: Vec<i64> = digits[d * N..][..N].iter().map(|&v| v as i64).collect();
                add_weighted(&mut acc, d, &e);
            }
            for k in 0..N {
                assert_eq!(acc[k].rem_euclid(TAIL as i64) as u128, c[k] % TAIL as u128, "element {index} coefficient {k}");
            }
        }
    }

    /// The folded path (key times [`KEY_SCALE`], [`super::super::inverse_folded`]) against the
    /// unscaled one ([`super::super::inverse`], the path before the fold), bit for bit, on every
    /// row of one chunk: random key vectors (centered residues, and the extremes `+-(p - 1) / 2`),
    /// random transforms over all of `i16`, [`CHUNK`]` / `[`SWEEP`] full sweeps through [`sink`] and
    /// a last one of one to three tiles (on SVE hosts, [`sink`]'s `sdot`), then [`narrow`] and
    /// the inverse.
    #[test]
    fn folded_key_matches_unscaled_path() {
        use core::arch::aarch64::*;
        let h = (P1 as i64 - 1) / 2;
        let mut state = 17u64;
        let mut next = move || crate::ntt::tests::xorshift(&mut state);
        let lanes = |v: &[int16x8_t; N]| -> Vec<[i16; 8]> { v.iter().map(|&x| unsafe { core::mem::transmute(x) }).collect() };
        let mut xs = Box::new([[unsafe { vdupq_n_s16(0) }; N]; SWEEP]);
        for case in 0..3 {
            let mut old_acc = vec![unsafe { vdupq_n_s64(0) }; ROWS * 4 * N];
            let mut new_acc = old_acc.clone();
            for sweep in 0..=CHUNK / SWEEP {
                let groups = if sweep < CHUNK / SWEEP { SINK } else { 1 + case };
                let old: Vec<i16> = (0..groups * N * ROWS * LOCK)
                    .map(|_| match case {
                        1 => if next() & 1 == 0 { h as i16 } else { -h as i16 },
                        _ => ((next() % (2 * h as u64 + 1)) as i64 - h) as i16,
                    })
                    .collect();
                let new: Vec<i16> = old.iter().map(|&k| centered(k as i64 * KEY_SCALE, P1)).collect();
                for x in xs.iter_mut().flatten() {
                    let v: [i16; 8] = core::array::from_fn(|_| match case {
                        2 => if next() & 1 == 0 { i16::MAX } else { i16::MIN },
                        _ => next() as i16,
                    });
                    *x = unsafe { vld1q_s16(v.as_ptr()) };
                }
                unsafe {
                    sink::<false>(&xs, old.as_ptr(), &mut old_acc, groups);
                    sink::<false>(&xs, new.as_ptr(), &mut new_acc, groups);
                }
            }
            let mut y = Box::new([unsafe { vdupq_n_s16(0) }; N]);
            for r in 0..ROWS {
                unsafe {
                    narrow(&old_acc, r, &mut y);
                    super::super::inverse::<PB>(&mut y);
                }
                let want = lanes(&y);
                unsafe {
                    narrow(&new_acc, r, &mut y);
                    super::super::inverse_folded::<PB>(&mut y);
                }
                assert!(lanes(&y) == want, "case {case} row {r}");
                assert!(want.iter().flatten().all(|&v| v as i64 >= -h && v as i64 <= h));
            }
        }
    }

    /// The moments against the ring product of `L` by every unit `X^i`, `i < 512`.
    #[test]
    fn moments_match_the_ring_map() {
        let mut state = 3u64;
        let l: Vec<i16> = (0..N).map(|_| (crate::ntt::tests::xorshift(&mut state) % 65) as i16 - 32).collect();
        let (mut s1, mut s2) = (vec![0i64; N], vec![0i64; N]);
        moment_rows(&l, &mut s1, &mut s2);
        let (mut w1, mut w2) = (vec![0i64; N], vec![0i64; N]);
        for i in 0..512 {
            // X^i L reduced with X^648 = X^324 - 1
            let mut raw = vec![0i64; 2 * N];
            for (x, &v) in l.iter().enumerate() {
                raw[i + x] += v as i64;
            }
            for k in (N..2 * N).rev() {
                let v = raw[k];
                raw[k] = 0;
                raw[k - N / 2] += v;
                raw[k - N] -= v;
            }
            for m in 0..N {
                w1[m] += raw[m];
                w2[m] += raw[m] * raw[m];
            }
        }
        assert_eq!(s1, w1);
        assert_eq!(s2, w2);
    }
}

#[cfg(test)]
mod timing {
    use super::*;

    /// Phase costs of [`matrix`] on one thread: `cargo test --release sms_phase_timing --
    /// --ignored --nocapture`.
    #[test]
    #[ignore]
    fn sms_phase_timing() {
        let n = 256;
        let mut c = vec![0u128; N];
        let mut digits = vec![0i16; DIGITS * N];
        let t = std::time::Instant::now();
        for i in 0..n {
            crate::rq::ajtai_element(MODULUS, 4096, i, &mut c);
        }
        let ajtai = t.elapsed();
        let t = std::time::Instant::now();
        for i in 0..n {
            crate::rq::ajtai_element(MODULUS, 4096, i, &mut c);
            element_digits(&c, &mut digits);
        }
        let both = t.elapsed();
        let t = std::time::Instant::now();
        let (mut s1, mut s2) = (vec![0i64; N], vec![0i64; N]);
        for _ in 0..n * DIGITS {
            moment_rows(&digits[..N], &mut s1, &mut s2);
        }
        let mom = t.elapsed();
        let t = std::time::Instant::now();
        let mut lanes = [[0i16; 8]; N];
        for _ in 0..n * ROWS / 8 {
            super::super::transform_general(PB, &mut lanes);
        }
        let tr = t.elapsed();
        println!("per element: ajtai {:?} digits {:?} moments {:?} transforms {:?}", ajtai / n as u32, (both - ajtai) / n as u32, mom / n as u32, tr / n as u32);
    }
}

#[cfg(test)]
mod leap_bench {
    use super::*;

    #[test]
    fn pass_d_asm_matches() {
        let kern = &kernels()[PB];
        let mut st = 11u64;
        for _ in 0..50 {
            // inputs within pass_c's output bound for 9721 (values up to the lut transform bound)
            let bound = crate::ntt::lut_transform_bound(P1, crate::ntt::SCHEDULES[PB]) as u64;
            let mut a: Box<[int16x8_t; N]> = unsafe { Box::new(core::mem::zeroed()) };
            let raw: Vec<i16> = (0..N * 8).map(|_| ((crate::ntt::tests::xorshift(&mut st) % (2 * bound + 1)) as i64 - bound as i64) as i16).collect();
            for (i, v) in a.iter_mut().enumerate() { *v = unsafe { vld1q_s16(raw.as_ptr().add(8 * i)) }; }
            let mut b = a.clone();
            unsafe { pass_d::<PB, false>(&mut a, kern, &[], &mut []); pass_d_asm(&mut b, kern); }
            let x: &[[i16; 8]] = unsafe { core::slice::from_raw_parts(a.as_ptr() as *const [i16; 8], N) };
            let y: &[[i16; 8]] = unsafe { core::slice::from_raw_parts(b.as_ptr() as *const [i16; 8], N) };
            assert_eq!(x, y);
        }
    }

    #[test]
    #[cfg(target_feature = "sve")]
    fn pass_lut_asm_matches() {
        let kern = &kernels()[PB];
        let mut st = 17u64;
        for case in 0..50 {
            let raw: Vec<u8> = (0..N * 4).map(|_| crate::ntt::tests::xorshift(&mut st) as u8).collect();
            let mut idx = Box::new([unsafe { vdupq_n_u8(0) }; N / 4]);
            // `u16` indices below 256 (the packed form holds a byte); half the cases with
            // in-range table indices only, half with arbitrary bytes (out of range: zero)
            for (i, v) in idx.iter_mut().enumerate() {
                let mut w = unsafe { vld1_u8(raw.as_ptr().add(8 * i)) };
                if case % 2 == 0 { w = unsafe { vand_u8(w, vdup_n_u8(31)) }; }
                *v = unsafe { vreinterpretq_u8_u16(vmovl_u8(w)) };
            }
            let packed = crate::ntt::neon::tests::pack(&idx);
            let mut a: Box<[int16x8_t; N]> = unsafe { Box::new(core::mem::zeroed()) };
            let mut b = a.clone();
            unsafe { pass_lut::<PB>(&idx, &mut a, kern); pass_lut_asm(&packed, &mut b, kern); }
            let x: &[[i16; 8]] = unsafe { core::slice::from_raw_parts(a.as_ptr() as *const [i16; 8], N) };
            let y: &[[i16; 8]] = unsafe { core::slice::from_raw_parts(b.as_ptr() as *const [i16; 8], N) };
            assert_eq!(x, y);
        }
    }

    #[test]
    fn pass_c_asm_matches() {
        let kern = &kernels()[PB];
        let mut st = 13u64;
        for _ in 0..50 {
            let mut a: Box<[int16x8_t; N]> = unsafe { Box::new(core::mem::zeroed()) };
            let raw: Vec<i16> = (0..N * 8).map(|_| crate::ntt::tests::xorshift(&mut st) as i16).collect();
            for (i, v) in a.iter_mut().enumerate() { *v = unsafe { vld1q_s16(raw.as_ptr().add(8 * i)) }; }
            let mut b = a.clone();
            unsafe { pass_c::<4>(&mut a, kern); pass_c_asm(&mut b, kern); }
            let x: &[[i16; 8]] = unsafe { core::slice::from_raw_parts(a.as_ptr() as *const [i16; 8], N) };
            let y: &[[i16; 8]] = unsafe { core::slice::from_raw_parts(b.as_ptr() as *const [i16; 8], N) };
            assert_eq!(x, y);
        }
    }

    /// The unscaled fused tails match the standalone passes on arbitrary halfwords.
    /// The scaled tail is tested on its legal front outputs in `weighted_lut_matches_scalar`.
    #[test]
    fn pass_tail_matches() {
        let kern = &kernels()[PB];
        let mut st = 19u64;
        for case in 0..60 {
            let raw: Vec<i16> = (0..N * 8).map(|_| crate::ntt::tests::xorshift(&mut st) as i16).collect();
            let mut a: Box<[int16x8_t; N]> = unsafe { Box::new(core::mem::zeroed()) };
            for (i, v) in a.iter_mut().enumerate() {
                // half the cases within the table front's output bound, half arbitrary
                let w = unsafe { vld1q_s16(raw.as_ptr().add(8 * i)) };
                *v = if case % 2 == 0 { unsafe { vshrq_n_s16::<1>(w) } } else { w };
            }
            let x0 = a.clone();
            let mut want: Box<[int16x8_t; N]> = unsafe { Box::new(core::mem::zeroed()) };
            unsafe { pass_c_asm(&mut a, kern); pass_d_out(&a, &mut want, kern); }
            for f in [pass_tail as unsafe fn(&[int16x8_t; N], &mut [int16x8_t; N], &Kernel), pass_tail_calls, pass_tail_calls_b] {
                let mut got: Box<[int16x8_t; N]> = unsafe { Box::new(core::mem::zeroed()) };
                unsafe { f(&x0, &mut got, kern); }
                let w: &[[i16; 8]] = unsafe { core::slice::from_raw_parts(want.as_ptr() as *const [i16; 8], N) };
                let g: &[[i16; 8]] = unsafe { core::slice::from_raw_parts(got.as_ptr() as *const [i16; 8], N) };
                assert_eq!(w, g, "case {case}");
            }
        }
    }

    #[test]
    #[ignore]
    #[cfg(target_feature = "sve")]
    fn transform_timing() {
        let kern = &kernels()[PB];
        let mut st = 7u64;
        let mut nib = Box::new([unsafe { vdupq_n_u8(0) }; N / 4]);
        let raw: Vec<u8> = (0..N * 4).map(|_| crate::ntt::tests::xorshift(&mut st) as u8).collect();
        for (i, v) in nib.iter_mut().enumerate() { *v = unsafe { vld1q_u8(raw.as_ptr().add(16 * i)) }; for _ in 0..0 {} }
        for v in nib.iter_mut() { *v = unsafe { vandq_u8(*v, vdupq_n_u8(15)) }; }
        let mut xs: Box<[[int16x8_t; N]; SWEEP]> = unsafe { Box::new(core::mem::zeroed()) };
        let words_buf: Vec<u8> = (0..LANES * 64 * 4096).map(|_| crate::ntt::tests::xorshift(&mut st) as u8).collect();
        let words: [(*const u8, usize); LANES] = core::array::from_fn(|c| (unsafe { words_buf.as_ptr().add(c * 64 * 4096) }, 64));
        let reps = 4096;
        for _ in 0..3 {
            let t = std::time::Instant::now();
            for _ in 0..reps { unsafe { let x = &mut xs[0]; pass_lut::<PB>(&nib, x, kern); pass_c::<4>(x, kern); pass_d::<PB, false>(x, kern, &[], &mut []); } core::hint::black_box(&mut *xs); }
            let l1 = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for r in 0..reps { unsafe { let x = &mut xs[r % SWEEP]; pass_lut::<PB>(&nib, x, kern); pass_c::<4>(x, kern); pass_d::<PB, false>(x, kern, &[], &mut []); } core::hint::black_box(&mut *xs); }
            let l2 = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for r in 0..reps { unsafe { let at = pass_words(&words, 4096 * 8, (r / 8 % 512) * 8, r % 8); indices(&at, &mut nib); } core::hint::black_box(&mut *nib); }
            let ix = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for _ in 0..reps { unsafe { pass_lut::<PB>(&nib, &mut xs[0], kern); } core::hint::black_box(&mut *xs); }
            let lut = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for _ in 0..reps { unsafe { pass_c::<4>(&mut xs[0], kern); } core::hint::black_box(&mut *xs); }
            let pc = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for _ in 0..reps { unsafe { pass_d::<PB, false>(&mut xs[0], kern, &[], &mut []); } core::hint::black_box(&mut *xs); }
            let pd = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for _ in 0..reps { unsafe { pass_d_asm(&mut xs[0], kern); } core::hint::black_box(&mut *xs); }
            let pda = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for _ in 0..reps { unsafe { pass_c_asm(&mut xs[0], kern); } core::hint::black_box(&mut *xs); }
            let pca = t.elapsed().as_nanos() as f64 / reps as f64;
            let t = std::time::Instant::now();
            for _ in 0..reps { unsafe { pass_lut_asm(&nib, &mut xs[0], kern); } core::hint::black_box(&mut *xs); }
            let la = t.elapsed().as_nanos() as f64 / reps as f64;
            println!("pass_d_asm {pda:.0} ns vs pass_d {pd:.0} ns; pass_c_asm {pca:.0} ns vs pass_c {pc:.0} ns; pass_lut_asm {la:.0} vs {lut:.0} ns");
            println!("per transform (648 vectors): L1 {l1:.0} ns ({:.2} cyc/vec), cycling xs {l2:.0} ns; indices {ix:.0}, lut {lut:.0}, pass_c {pc:.0}, pass_d {pd:.0} ns", l1 * 2.99 / N as f64);
        }
    }
}
