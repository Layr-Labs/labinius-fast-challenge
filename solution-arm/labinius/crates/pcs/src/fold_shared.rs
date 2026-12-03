//! Sum equal-sign column intersections once for two challenge exponents. Each bit
//! in a vector counts one coefficient of a 128-bit witness word. The schedule is
//! derived after the row enters the transcript and reused for every witness word.

use super::{Challenge, N, Q162, ROWS, WORD_BITS};

const MAX_COLUMNS: usize = 1024;
const MAP_WORDS: usize = MAX_COLUMNS / 64;
const TILE: usize = 8;
const _: () = assert!(TILE % 4 == 0 && ROWS == Q162 + WORD_BITS - 1);

type Support = [[u64; MAP_WORDS]; 2];
type Block = [bits::V; TILE];

#[derive(Clone, Copy)]
enum Op {
    Half,
    Full,
    Seven,
    Fifteen,
    Shift(u8),
}

impl Op {
    fn arity(self) -> (usize, usize) {
        match self {
            Self::Half => (2, 2),
            Self::Full => (3, 2),
            Self::Seven => (7, 3),
            Self::Fifteen => (15, 4),
            Self::Shift(_) => (1, 2),
        }
    }
}

// A virtual result has a unique ID. Once all uses are known, assign worker
// scratch slots and return a slot to the free list after its last read.
struct Builder {
    ops: Vec<Op>,
    inputs: Vec<usize>,
    roots: usize,
    next: usize,
}

impl Builder {
    fn new(columns: usize) -> Self {
        // Slot zero is zero. Then come each column's word and its complement.
        let roots = 1 + 2 * columns;
        Self {
            ops: Vec::new(),
            inputs: Vec::new(),
            roots,
            next: roots,
        }
    }

    fn emit(&mut self, op: Op, inputs: &[usize]) -> usize {
        debug_assert_eq!(op.arity().0, inputs.len());
        self.ops.push(op);
        self.inputs.extend_from_slice(inputs);
        let start = self.next;
        self.next += op.arity().1;
        start
    }

    // Count an ordinary or weighted pile of bit planes. A seven-input tree
    // yields one plane at each of weights 1, 2 and 4. A fifteen-input tree also
    // yields a weight-8 plane. The individual full adders stay in registers.
    fn sum(&mut self, mut levels: Vec<Vec<usize>>) -> Vec<usize> {
        let mut out = Vec::new();
        let mut w = 0;
        while w < levels.len() {
            let mut pending = core::mem::take(&mut levels[w]);
            while pending.len() >= 2 {
                let op = match pending.len() {
                    2 => Op::Half,
                    3..=6 => Op::Full,
                    7..=14 => Op::Seven,
                    _ => Op::Fifteen,
                };
                let (n, width) = op.arity();
                let start = pending.len() - n;
                let first = self.emit(op, &pending[start..]);
                pending.truncate(start);
                pending.push(first);
                for bit in 1..width {
                    push_plane(&mut levels, w + bit, first + bit);
                }
            }
            out.push(pending.pop().unwrap_or(0));
            w += 1;
        }
        out
    }

    fn finish(self, limbs: [Vec<usize>; 3], bias: [i32; ROWS]) -> Plan {
        let mut uses = vec![0usize; self.next];
        for &id in self.inputs.iter().chain(limbs.iter().flatten()) {
            uses[id] += 1;
        }
        let mut location = vec![0u16; self.next];
        for (i, slot) in location[..self.roots].iter_mut().enumerate() {
            *slot = i as u16;
        }
        let mut slots = self.roots;
        let mut free = Vec::new();
        let mut arguments = Vec::new();
        let mut rest = self.inputs.as_slice();
        let mut new_id = self.roots;
        for &op in &self.ops {
            let (n, m) = op.arity();
            let (args, tail) = rest.split_at(n);
            rest = tail;
            arguments.extend(args.iter().map(|&id| location[id]));
            for id in new_id..new_id + m {
                let slot = free.pop().unwrap_or_else(|| {
                    let s = u16::try_from(slots).expect("fold schedule exceeds u16 scratch index");
                    slots += 1;
                    s
                });
                location[id] = slot;
                arguments.push(slot);
            }
            new_id += m;
            for &id in args {
                uses[id] -= 1;
                if id >= self.roots && uses[id] == 0 {
                    free.push(location[id]);
                }
            }
        }
        let limbs = limbs.map(|ids| ids.into_iter().map(|id| location[id]).collect());
        Plan {
            ops: self.ops,
            arguments,
            slots,
            limbs,
            bias,
        }
    }
}

fn push_plane(levels: &mut Vec<Vec<usize>>, w: usize, id: usize) {
    if levels.len() <= w {
        levels.resize_with(w + 1, Vec::new);
    }
    levels[w].push(id);
}

fn columns(mask: &Support, count: usize) -> Vec<usize> {
    let mut ids = Vec::new();
    for (negative, bitmap) in mask.iter().enumerate() {
        for (block, &word) in bitmap.iter().enumerate() {
            let mut remaining = word;
            while remaining != 0 {
                let col = block * 64 + remaining.trailing_zeros() as usize;
                ids.push(1 + negative * count + col);
                remaining &= remaining - 1;
            }
        }
    }
    ids
}

fn overlap(a: &Support, b: &Support) -> u16 {
    a.iter()
        .flatten()
        .zip(b.iter().flatten())
        .map(|(x, y)| (x & y).count_ones() as u16)
        .sum()
}

struct Plan {
    ops: Vec<Op>,
    arguments: Vec<u16>,
    slots: usize,
    limbs: [Vec<u16>; 3],
    bias: [i32; ROWS],
}

impl Plan {
    fn new(challenges: &[Challenge]) -> Option<Self> {
        let count = challenges.len();
        assert!(count <= MAX_COLUMNS);
        let mut support = vec![[[0u64; MAP_WORDS]; 2]; Q162];
        let mut bias = [0i32; ROWS];
        for (col, challenge) in challenges.iter().enumerate() {
            for (term, &pos) in challenge
                .positions
                .get(..challenge.weight)?
                .iter()
                .enumerate()
            {
                let p = pos as usize;
                let row = support.get_mut(p)?;
                let bit = 1 << (col % 64);
                let block = col / 64;
                if (row[0][block] | row[1][block]) & bit != 0 {
                    return None;
                }
                let negative = (challenge.signs >> term) as usize & 1 ^ (p & 1);
                row[negative][block] |= bit;
            }
        }
        for (p, signs) in support.iter().enumerate() {
            let negatives = signs[1].iter().map(|w| w.count_ones() as i32).sum::<i32>();
            // Counting !W for -W adds 1 at each of these 128 coefficients.
            for x in &mut bias[p..p + WORD_BITS] {
                *x += negatives;
            }
        }
        reduce(&mut bias);

        let mut pairs = Vec::with_capacity(Q162 * (Q162 - 1) / 2);
        for a in 0..Q162 {
            for b in a + 1..Q162 {
                let n = overlap(&support[a], &support[b]);
                if n >= 5 {
                    pairs.push((core::cmp::Reverse(n), a as u8, b as u8));
                }
            }
        }
        pairs.sort_unstable();
        let mut buckets = vec![Vec::new(); Q162];
        for (_, a, b) in pairs {
            let (a, b) = (a as usize, b as usize);
            if overlap(&support[a], &support[b]) < 5 {
                continue;
            }
            let mut common = [[0; MAP_WORDS]; 2];
            for sign in 0..2 {
                for k in 0..MAP_WORDS {
                    let mask = support[a][sign][k] & support[b][sign][k];
                    common[sign][k] = mask;
                    support[a][sign][k] ^= mask;
                    support[b][sign][k] ^= mask;
                }
            }
            buckets[a].push((b, columns(&common, count)));
        }

        let mut builder = Builder::new(count);
        let mut shared: Vec<Vec<Vec<usize>>> = vec![Vec::new(); Q162];
        let mut diagonal: [Vec<Vec<usize>>; 3] = Default::default();
        for p in 0..Q162 {
            let mut weighted = core::mem::take(&mut shared[p]);
            for (later, members) in core::mem::take(&mut buckets[p]) {
                let planes = builder.sum(vec![members]);
                for (w, id) in planes.into_iter().enumerate() {
                    push_plane(&mut weighted, w, id);
                    push_plane(&mut shared[later], w, id);
                }
            }
            if weighted.is_empty() {
                weighted.push(Vec::new());
            }
            weighted[0].extend(columns(&support[p], count));
            for (w, id) in builder.sum(weighted).into_iter().enumerate() {
                let limb = p / WORD_BITS;
                let offset = (p % WORD_BITS) as u8;
                if id == 0 {
                    continue;
                }
                if offset == 0 {
                    push_plane(&mut diagonal[limb], w, id);
                } else {
                    let split = builder.emit(Op::Shift(offset), &[id]);
                    push_plane(&mut diagonal[limb], w, split);
                    push_plane(&mut diagonal[limb + 1], w, split + 1);
                }
            }
        }
        let limbs = diagonal.map(|heap| builder.sum(heap));
        Some(builder.finish(limbs, bias))
    }
}

// Polynomial reduction modulo Y^162 - Y^81 + 1. Descending order also
// reduces terms of degree 243..288 after their first fold to degree 162..207.
fn reduce(raw: &mut [i32; ROWS]) {
    for i in (Q162..ROWS).rev() {
        raw[i - Q162 / 2] += raw[i];
        raw[i - Q162] -= raw[i];
    }
}

#[cfg(target_arch = "aarch64")]
mod bits {
    use core::arch::aarch64::*;

    pub type V = uint64x2_t;
    #[inline(always)]
    pub fn from_word(x: u128) -> V {
        unsafe { core::mem::transmute(x) }
    }
    #[inline(always)]
    pub fn word(x: V) -> u128 {
        unsafe { core::mem::transmute(x) }
    }
    #[inline(always)]
    pub fn half([a, b]: [V; 2]) -> [V; 2] {
        unsafe { [veorq_u64(a, b), vandq_u64(a, b)] }
    }
    #[inline(always)]
    pub fn full([a, b, c]: [V; 3]) -> [V; 2] {
        unsafe {
            let ab = veorq_u64(a, b);
            #[cfg(target_feature = "sha3")]
            let sum = veor3q_u64(a, b, c);
            #[cfg(not(target_feature = "sha3"))]
            let sum = veorq_u64(ab, c);
            [sum, vbslq_u64(ab, c, a)]
        }
    }
    #[inline(always)]
    pub fn split<const UPPER: bool>(x: V, n: u8) -> [V; 2] {
        unsafe {
            let d = i64::from(n & 63);
            let left = vshlq_u64(x, vdupq_n_s64(d));
            let carry = vshlq_u64(x, vdupq_n_s64(d - 64));
            let z = vdupq_n_u64(0);
            if UPPER {
                [
                    vextq_u64::<1>(z, left),
                    vorrq_u64(carry, vextq_u64::<1>(left, z)),
                ]
            } else {
                [
                    vorrq_u64(left, vextq_u64::<1>(z, carry)),
                    vextq_u64::<1>(carry, z),
                ]
            }
        }
    }
}

#[cfg(not(target_arch = "aarch64"))]
mod bits {
    pub type V = u128;
    #[inline(always)]
    pub fn from_word(x: u128) -> V {
        x
    }
    #[inline(always)]
    pub fn word(x: V) -> u128 {
        x
    }
    #[inline(always)]
    pub fn half([a, b]: [V; 2]) -> [V; 2] {
        [a ^ b, a & b]
    }
    #[inline(always)]
    pub fn full([a, b, c]: [V; 3]) -> [V; 2] {
        [a ^ b ^ c, (a & b) | ((a ^ b) & c)]
    }
    #[inline(always)]
    pub fn split<const UPPER: bool>(x: V, n: u8) -> [V; 2] {
        [x << n, x >> (128 - n)]
    }
}

#[inline(always)]
fn seven([a, b, c, d, e, f, g]: [bits::V; 7]) -> [bits::V; 3] {
    let [s1, c1] = bits::full([a, b, c]);
    let [s2, c2] = bits::full([d, e, f]);
    let [low, c3] = bits::full([s1, s2, g]);
    let [middle, high] = bits::full([c1, c2, c3]);
    [low, middle, high]
}

#[inline(always)]
fn fifteen([a, b, c, d, e, f, g, h, i, j, k, l, m, n, o]: [bits::V; 15]) -> [bits::V; 4] {
    let [x, y, z] = seven([a, b, c, d, e, f, g]);
    let [u, v, w] = seven([h, i, j, k, l, m, n]);
    let [low, c1] = bits::full([x, u, o]);
    let [two, c2] = bits::full([y, v, c1]);
    let [four, eight] = bits::full([z, w, c2]);
    [low, two, four, eight]
}

// All arguments name initialized, disjoint input/output rows of the arena.
// A worker owns the entire arena for the duration of a tile. Each indirect
// row address is shared by TILE independent vector operations.
#[inline(always)]
unsafe fn apply<const IN: usize, const OUT: usize>(
    arena: *mut Block,
    ids: *const u16,
    f: impl Fn([bits::V; IN]) -> [bits::V; OUT],
) -> usize {
    let src: [_; IN] = core::array::from_fn(|i| arena.add(*ids.add(i) as usize).cast::<bits::V>());
    let dst: [_; OUT] =
        core::array::from_fn(|i| arena.add(*ids.add(IN + i) as usize).cast::<bits::V>());
    for lane in 0..TILE {
        let result = f(core::array::from_fn(|i| *src[i].add(lane)));
        for i in 0..OUT {
            dst[i].add(lane).write(result[i]);
        }
    }
    IN + OUT
}

impl Plan {
    fn run(&self, arena: &mut [Block]) {
        let ptr = arena.as_mut_ptr();
        let mut ids = self.arguments.as_ptr();
        for &op in &self.ops {
            // The allocator in Builder::finish emits exactly the arity's input
            // and output indices for each operation and allocates every slot.
            unsafe {
                let used = match op {
                    Op::Half => apply(ptr, ids, bits::half),
                    Op::Full => apply(ptr, ids, bits::full),
                    Op::Seven => apply(ptr, ids, seven),
                    Op::Fifteen => apply(ptr, ids, fifteen),
                    Op::Shift(n) if n < 64 => apply(ptr, ids, |[x]| bits::split::<false>(x, n)),
                    Op::Shift(n) => apply(ptr, ids, |[x]| bits::split::<true>(x, n)),
                };
                ids = ids.add(used);
            }
        }
    }

    unsafe fn tile(
        &self,
        words: &[u128],
        column_words: usize,
        first: usize,
        arena: &mut [Block],
        out: *mut i32,
    ) {
        let count = words.len() / column_words;
        for (j, column) in words.chunks_exact(column_words).enumerate() {
            let tile = &column[first..first + TILE];
            for (k, &word) in tile.iter().enumerate() {
                arena[1 + j][k] = bits::from_word(word);
                arena[1 + count + j][k] = bits::from_word(!word);
            }
        }
        self.run(arena);
        for lane in 0..TILE {
            let mut raw = [0i32; ROWS];
            for (ids, limb) in self.limbs.iter().zip(raw.chunks_mut(WORD_BITS)) {
                unpack(ids, arena, lane, limb);
            }
            reduce(&mut raw);
            let component = (first + lane) % 4;
            let elem = out.add((first + lane) / 4 * N + component);
            for p in 0..Q162 {
                elem.add(4 * p).write(raw[p] - self.bias[p]);
            }
        }
    }
}

// Transpose eight bit planes within each byte. Output plane r contains the
// eight-bit counts of input bits 8*j+r, one count per byte j.
fn transpose8(x: &mut [u128; 8]) {
    for (step, pattern) in [(1, 0x55u8), (2, 0x33), (4, 0x0f)] {
        let mask = u128::from_le_bytes([pattern; 16]);
        for base in (0..8).step_by(2 * step) {
            for i in base..base + step {
                let t = ((x[i] >> step) ^ x[i + step]) & mask;
                x[i] ^= t << step;
                x[i + step] ^= t;
            }
        }
    }
}

fn unpack(ids: &[u16], arena: &[Block], lane: usize, out: &mut [i32]) {
    let mut groups = [[0u128; 8]; 2];
    // Each unsigned raw coefficient counts at most the total challenge weight
    // (< 2^15 at dispatch), even when a circuit has redundant upper planes.
    for (bit, &id) in ids.iter().take(15).enumerate() {
        groups[bit / 8][bit % 8] = bits::word(arena[id as usize][lane]);
    }
    for group in &mut groups {
        transpose8(group);
    }
    for r in 0..8 {
        let lo = groups[0][r].to_le_bytes();
        let hi = groups[1][r].to_le_bytes();
        for (j, x) in out.iter_mut().skip(r).step_by(8).enumerate() {
            *x = i32::from(lo[j]) | (i32::from(hi[j]) << 8);
        }
    }
}

// The caller supplies contiguous, writable storage for all interleaved i32
// coefficients and has checked the shape and total challenge weight.
pub(super) unsafe fn fold_into_i32(
    words: &[u128],
    column_words: usize,
    challenges: &[Challenge],
    threads: usize,
    out: *mut i32,
) -> bool {
    let Some(plan) = Plan::new(challenges) else {
        return false;
    };
    let tiles = column_words / TILE;
    let workers = threads.clamp(1, tiles);
    let output = out as usize;
    crate::par::pool().run(workers, |worker| {
        let mut arena = vec![[bits::from_word(0); TILE]; plan.slots];
        // Tile boundaries are whole ring elements, and static partitions give
        // each worker an equally sized piece of every column and of the output.
        for tile in tiles * worker / workers..tiles * (worker + 1) / workers {
            plan.tile(
                words,
                column_words,
                tile * TILE,
                &mut arena,
                output as *mut i32,
            );
        }
    });
    true
}

#[cfg(test)]
mod tests {
    use super::super::{reference_element, tests_support::next};
    use super::*;

    #[test]
    fn shared_signed_positions_match_ring_reference() {
        let count = 48;
        let mut rng = 0x0123_4567_89ab_cdefu128;
        let challenges: Vec<_> = (0..count)
            .map(|j| {
                let mut positions = [0; 32];
                // Deliberate overlaps include opposite signs, both word boundaries,
                // and the high degrees that undergo two rounds of ring reduction.
                positions[..10].copy_from_slice(&[0, 1, 63, 64, 65, 81, 127, 128, 160, 161]);
                Challenge {
                    positions,
                    weight: 10,
                    signs: if j < count / 2 {
                        0x155
                    } else {
                        next(&mut rng) as u32
                    },
                }
            })
            .collect();
        let column_words = 2 * TILE;
        let mut words = Vec::new();
        for j in 0..count {
            words.extend((0..column_words).map(|k| match k % TILE {
                0 => 0,
                1 => u128::MAX,
                2 => u128::from(j == count - 1) << 127,
                3 => 1 << (j % 128),
                _ => next(&mut rng),
            }));
        }
        let mut got = vec![i32::MIN; column_words / 4 * N];
        assert!(unsafe { fold_into_i32(&words, column_words, &challenges, 2, got.as_mut_ptr()) });
        for (m, actual) in got.chunks_exact(N).enumerate() {
            assert_eq!(
                actual,
                reference_element(&words, count, column_words, &challenges, m).map(i32::from)
            );
        }
    }
}
