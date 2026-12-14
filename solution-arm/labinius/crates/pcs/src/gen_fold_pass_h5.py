#!/usr/bin/env python3
"""Generates fold_pass_h5.S: `labinius_fold_pass_h5_half`, the bit-sliced fold pass of fold_bits::neon.

Same ABI and the same lo/hi result as the Rust `pass::<5>` (fold_bits.rs): per quad q, every
positive list/tail entry adds its two plane vectors, every negative entry adds their complements
(a negative pad plane is all ones and adds 0), into the 6-bit `lo` and 5-bit `hi` counters.

Counting with chained full adders. A full adder FA(a, b, c) is `sum = a^b^c`, `carry = (a^b) ? c : a`.
Chained through its partial sum, FA_k(p_{k-1}, y_2k, y_2k+1) needs only the running parity
`t_k = t_{k-1} ^ y_2k-1 ^ y_2k` (one EOR3) and one BIT for the carry: 2 vector ops per input,
against 3 for a stand-alone adder (EOR3 + EOR + BIT). EOR3 issues on V0 only, so the chains are
kept short (8 inputs) to hold EOR3 near 20% of the vector ops.

Negative entries reuse the positive code: before the negative region the lo counter is
complemented. With every wire of a full adder complemented, the raw parity is unchanged and the
raw carry is the complement of the true carry, so the same instructions compute the complemented
image. Upper half adders are full adders with a third input `Zp` = the raw form of 0 (zeros or
ones), and the weight-64 carries are normalised with one EOR against `Zp`.

The chained adder is from Yukon d8fc4a7e, as integrated in 49dca4f8.
This version handles the list prefix directly and selects the padded tail only
for the last unit of a residual group.

usage: gen_fold_pass_h5.py [--macho] > fold_pass_h5.S
"""
import sys

MACHO = "--macho" in sys.argv
SYM = ("_" if MACHO else "") + "labinius_fold_pass_h5_half"
out = []


def emit(s):
    out.append("\t" + s if not s.endswith(":") else s)


def lab(name):
    return ("L" if MACHO else ".L") + f"{name}_fp5"


# ---- registers --------------------------------------------------------------------------------
L = [[f"v{i}" for i in range(0, 6)], [f"v{i}" for i in range(6, 12)]]   # lo bits, lane A / B
H = [[f"v{i}" for i in range(12, 15)], [f"v{i}" for i in range(15, 18)]]  # weight-64 count, 3 bits
ZP = "v18"                                                                # raw zero of the region
BASE = ["x0", "x25"]                                                      # lane A / B plane base
OFF = ["x8", "x9", "x10", "x11", "x12", "x13", "x14", "x19"]               # one unit's offsets


class Pool:
    def __init__(self):
        self.free = [f"v{i}" for i in range(19, 32)]
        self.peak = 0

    def get(self):
        assert self.free, "out of vector registers"
        r = self.free.pop(0)
        self.peak = max(self.peak, 13 - len(self.free))
        return r

    def put(self, *rs):
        for r in rs:
            assert r not in self.free and r.startswith("v") and 19 <= int(r[1:]) <= 31, r
            self.free.append(r)

    def empty(self):
        assert len(self.free) == 13, f"leaked {13 - len(self.free)} registers"


P = Pool()
stats = {"eor3": 0, "vec": 0}


def vop(mn, d, *a):
    stats["vec"] += 1
    if mn == "eor3":
        stats["eor3"] += 1
    emit(f"{mn}\t{d}.16b, " + ", ".join(f"{x}.16b" for x in a))


def load(lane, k):
    r = P.get()
    emit(f"ldr\tq{r[1:]}, [{BASE[lane]}, {OFF[k]}]")
    return r


def unit(lane):
    """8 entries (offsets in OFF) of one lane into L0..L2; returns the weight-8 carry."""
    L0, L1, L2 = L[lane][0], L[lane][1], L[lane][2]
    y1 = load(lane, 0)
    y2 = load(lane, 1)
    t = P.get()
    vop("eor", t, y1, y2)                 # t1
    P.put(y2)
    y3 = load(lane, 2)
    vop("bit", y1, y3, t)                 # c1 = t1 ? y3 : y1
    y4 = load(lane, 3)
    vop("eor3", t, t, y3, y4)             # t2
    P.put(y3)
    y5 = load(lane, 4)
    vop("bit", y4, y5, t)                 # c2 = t2 ? y5 : y4
    u = P.get()
    vop("eor", u, y1, y4)                 # level-1 parity u1 = c1 ^ c2
    P.put(y4)
    y6 = load(lane, 5)
    vop("eor3", t, t, y5, y6)             # t3
    P.put(y5)
    y7 = load(lane, 6)
    vop("bit", y6, y7, t)                 # c3 = t3 ? y7 : y6
    vop("bit", y1, y6, u)                 # d1 = u1 ? c3 : c1
    y8 = load(lane, 7)
    vop("eor3", t, t, y7, y8)             # t4
    P.put(y7)
    vop("bit", y8, L0, t)                 # c4 = t4 ? L0 : y8
    vop("eor", L0, L0, t)                 # L0 ^= t4
    P.put(t)
    vop("eor3", u, u, y6, y8)             # u2 = u1 ^ c3 ^ c4
    P.put(y6)
    vop("bit", y8, L1, u)                 # d2 = u2 ? L1 : c4
    vop("eor", L1, L1, u)                 # L1 ^= u2
    vop("eor", u, y1, y8)                 # v = d1 ^ d2
    P.put(y8)
    vop("bit", y1, L2, u)                 # e = v ? L2 : d1
    vop("eor", L2, L2, u)                 # L2 ^= v
    P.put(u)
    return y1


def fa_acc(Lk, a, b):
    """Accumulator Lk += a + b (same weight); returns the carry (in a's register)."""
    t = P.get()
    vop("eor", t, a, b)
    vop("bit", a, Lk, t)
    vop("eor", Lk, Lk, t)
    P.put(t)
    if b != ZP:
        P.put(b)
    return a


def offsets_body(k, base="x15"):
    for i in range(8):
        emit(f"ldrh\tw{OFF[i][1:]}, [{base}, #{2 * (8 * k + i)}]")


def group(nunits, partial):
    """`nunits` (8, 4, 2, 1) units of both lanes, up to the weight-64 carry; then the H update."""
    pend = [[None] * 6 for _ in range(2)]      # pending carry per lane per level (3, 4, 5)
    c64 = [None, None]

    def push(lane, lvl, x):
        if lvl == 6:
            c64[lane] = x
            return
        if pend[lane][lvl] is None:
            pend[lane][lvl] = x
        else:
            a = pend[lane][lvl]
            pend[lane][lvl] = None
            push(lane, lvl + 1, fa_acc(L[lane][lvl], a, x))

    # The residual list consists of 0..7 full units and a padded tail.
    # Only the last unit of a partial group can come from the tail buffer.
    # The preceding cmp leaves Z set for the final group. ADD preserves it.
    # A one-unit group is always final, so use its tail pointer directly.
    if partial and nunits > 1:
        emit(f"add\tx20, x15, #{16 * (nunits - 1)}")
        emit("csel\tx20, x17, x20, eq")
    for k in range(nunits):
        if partial and k == nunits - 1:
            offsets_body(0, "x17" if nunits == 1 else "x20")
        else:
            offsets_body(k)
        for lane in (0, 1):
            push(lane, 3, unit(lane))
    for lane in (0, 1):
        # an unpaired carry at a level is a full adder with the region's raw zero
        for lvl in (3, 4, 5):
            x = pend[lane][lvl]
            if x is not None:
                pend[lane][lvl] = None
                push(lane, lvl + 1, fa_acc(L[lane][lvl], x, ZP))
        assert c64[lane] is not None and all(p is None for p in pend[lane])
    for lane in (0, 1):
        c = c64[lane]
        H0, H1, H2 = H[lane]
        vop("eor", c, c, ZP)                  # true weight-64 carry
        k1 = P.get()
        vop("and", k1, H0, c)
        vop("eor", H0, H0, c)
        vop("and", c, H1, k1)
        vop("eor", H1, H1, k1)
        vop("eor", H2, H2, c)
        P.put(k1, c)
    P.empty()
    emit("subs\tx24, x24, #1")
    emit(f"b.ne\t1f")
    emit(f"bl\t{lab('flush')}")
    emit("mov\tx24, #7")
    emit("1:")


def flush():
    """hi[q] += H (3 bits) for both lanes, H = 0. Clobbers v19..v28."""
    emit(f"{lab('flush')}:")
    for lane in (0, 1):
        o = 80 * lane
        H0, H1, H2 = H[lane]
        emit(f"ldp\tq19, q20, [x6, #{o}]")
        emit(f"ldp\tq21, q22, [x6, #{o + 32}]")
        emit(f"ldr\tq23, [x6, #{o + 64}]")
        vop("and", "v24", "v19", H0)
        vop("eor", "v19", "v19", H0)          # s0
        vop("eor", "v25", "v20", H1)
        vop("eor", "v26", "v25", "v24")       # s1
        vop("bit", "v20", "v24", "v25")       # carry = (hi1 ^ H1) ? c : hi1
        vop("eor", "v25", "v21", H2)
        vop("eor", "v27", "v25", "v20")       # s2
        vop("bit", "v21", "v20", "v25")
        vop("eor", "v28", "v22", "v21")       # s3
        vop("and", "v22", "v22", "v21")
        vop("eor", "v23", "v23", "v22")       # s4
        emit(f"stp\tq19, q26, [x6, #{o}]")
        emit(f"stp\tq27, q28, [x6, #{o + 32}]")
        emit(f"str\tq23, [x6, #{o + 64}]")
    for lane in (0, 1):
        for h in H[lane]:
            emit(f"movi\t{h}.16b, #0")
    emit("ret")


def region():
    """x15 list cursor, x16 list units (8 entries each), x17 tail unit, ZP = raw zero."""
    emit(".p2align 6")
    emit(f"{lab('region')}:")
    emit("mov\tx26, x30")
    emit("cmp\tx16, #8")
    emit(f"b.lo\t{lab('rem')}")
    emit(".p2align 6")
    emit(f"{lab('body')}:")
    group(8, partial=False)
    emit("add\tx15, x15, #128")
    emit("sub\tx16, x16, #8")
    emit("cmp\tx16, #8")
    emit(f"b.hs\t{lab('body')}")
    emit(f"{lab('rem')}:")
    # x22 counts the remaining 0..7 list units plus the final tail unit.
    emit("add\tx22, x16, #1")
    emit(f"{lab('g4')}:")
    emit("cmp\tx22, #4")
    emit(f"b.lo\t{lab('g2')}")
    group(4, partial=True)
    emit("add\tx15, x15, #64")
    emit("sub\tx22, x22, #4")
    emit(f"b\t{lab('g4')}")
    emit(f"{lab('g2')}:")
    emit("cmp\tx22, #2")
    emit(f"b.lo\t{lab('g1')}")
    group(2, partial=True)
    emit("add\tx15, x15, #32")
    emit("sub\tx22, x22, #2")
    emit(f"{lab('g1')}:")
    emit(f"cbz\tx22, {lab('rdone')}")
    group(1, partial=True)
    emit(f"{lab('rdone')}:")
    emit("ret\tx26")


def main_fn():
    emit(".p2align 6")
    emit(f".global\t{SYM}")
    if not MACHO:
        emit(f".type\t{SYM}, %function")
    emit(f"{SYM}:")
    emit("stp\td8, d9, [sp, #-128]!")
    emit("stp\td10, d11, [sp, #16]")
    emit("stp\td12, d13, [sp, #32]")
    emit("stp\td14, d15, [sp, #48]")
    emit("stp\tx19, x20, [sp, #64]")
    emit("stp\tx21, x22, [sp, #80]")
    emit("stp\tx24, x30, [sp, #96]")
    emit("stp\tx25, x26, [sp, #112]")
    emit(f"cbz\tx7, {lab('done')}")
    for lane in (0, 1):
        for h in H[lane]:
            emit(f"movi\t{h}.16b, #0")
    emit(".p2align 6")
    emit(f"{lab('quad')}:")
    emit("ldr\tx21, [x3], #8")               # [pos lo, pos hi, neg lo, neg hi]
    emit("add\tx25, x0, #16")
    for lane in (0, 1):
        for b in range(0, 6, 2):
            emit(f"ldp\tq{L[lane][b][1:]}, q{L[lane][b + 1][1:]}, [x5, #{96 * lane + 16 * b}]")
    emit("mov\tx24, #7")
    emit(f"movi\t{ZP}.16b, #0")
    # positive region
    emit("and\tx15, x21, #0xffff")
    emit("ubfx\tx16, x21, #16, #16")
    emit("sub\tx16, x16, x15")
    emit("lsr\tx16, x16, #3")
    emit("add\tx15, x1, x15, lsl #1")
    emit("mov\tx17, x4")
    emit(f"bl\t{lab('region')}")
    # negative region on the complemented lo counter
    for lane in (0, 1):
        for r in L[lane]:
            vop("mvn", r, r)
    emit(f"movi\t{ZP}.16b, #0xff")
    emit("ubfx\tx15, x21, #32, #16")
    emit("lsr\tx16, x21, #48")
    emit("sub\tx16, x16, x15")
    emit("lsr\tx16, x16, #3")
    emit("add\tx15, x2, x15, lsl #1")
    emit("add\tx17, x4, #16")
    emit(f"bl\t{lab('region')}")
    for lane in (0, 1):
        for r in L[lane]:
            vop("mvn", r, r)
    for lane in (0, 1):
        for b in range(0, 6, 2):
            emit(f"stp\tq{L[lane][b][1:]}, q{L[lane][b + 1][1:]}, [x5, #{96 * lane + 16 * b}]")
    emit(f"bl\t{lab('flush')}")
    emit("add\tx5, x5, #192")
    emit("add\tx6, x6, #160")
    emit("add\tx4, x4, #32")
    emit("add\tx0, x0, #32")
    emit("subs\tx7, x7, #1")
    emit(f"b.ne\t{lab('quad')}")
    emit(f"{lab('done')}:")
    emit("ldp\tx25, x26, [sp, #112]")
    emit("ldp\tx24, x30, [sp, #96]")
    emit("ldp\tx21, x22, [sp, #80]")
    emit("ldp\tx19, x20, [sp, #64]")
    emit("ldp\td14, d15, [sp, #48]")
    emit("ldp\td12, d13, [sp, #32]")
    emit("ldp\td10, d11, [sp, #16]")
    emit("ldp\td8, d9, [sp], #128")
    emit("ret")
    region()
    emit(".p2align 4")
    flush()
    if not MACHO:
        emit(f".size\t{SYM}, .-{SYM}")


emit(".arch_extension sha3")
emit(".text")
main_fn()
sys.stdout.write("// Generated by gen_fold_pass_h5.py; do not edit by hand.\n" + "\n".join(out) + "\n")
sys.stderr.write(f"vector ops {stats['vec']} eor3 {stats['eor3']} pool peak {P.peak}\n")
