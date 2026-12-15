#!/usr/bin/env python3
"""Generate Neoverse-V2 optimized single-chain register-resident `labinius_fold_pass_h5_half`.

v5 architecture (combines v3c's fast register-resident 1-chain 64-term body with an unrolled
binary remainder tree `rem32 / rem16 / rem8 + tail`, ZERO rolled remainder loop):
- `s0[0..5]` in `v0..v5`, `s1[0..5]` in `v6..v11`, `h0[0..2]` in `v12..v14`, `h1[0..2]` in `v15..v17`.
- Single continuous chained FA per lane (`v0`, `v6`): alternating `eor3 v0` / `eor3 v6` hides
  2-cycle `eor3` latency on Neoverse V2's single V0 pipe, holding `eor3` to 19.6% of SIMD ops.
- 40-instruction early `ldp` + branchless `csel` preload eliminates top-of-loop load stalls.
- Unrolled `rem32 / rem16 / rem8` binary tree replaces random-trip rolled remainder loop.
"""

from pathlib import Path


class Asm:
    def __init__(self):
        self.lines = []

    def label(self, name):
        self.lines.append(f"{name}:")

    def op(self, s):
        self.lines.append(f"\t{s}")

    def text(self):
        return "\n".join(self.lines) + "\n"


def emit_plain_fa_pair(a: Asm, s0: int, s1: int, x0: int, x1: int, y0: int, y1: int):
    a.op(f"eor\tv{y0}.16b, v{x0}.16b, v{y0}.16b")
    a.op(f"eor\tv{y1}.16b, v{x1}.16b, v{y1}.16b")
    a.op(f"bit\tv{x0}.16b, v{s0}.16b, v{y0}.16b")
    a.op(f"bit\tv{x1}.16b, v{s1}.16b, v{y1}.16b")
    a.op(f"eor\tv{s0}.16b, v{s0}.16b, v{y0}.16b")
    a.op(f"eor\tv{s1}.16b, v{s1}.16b, v{y1}.16b")


def emit_add_h_reg(a: Asm, c0: int, c1: int, neg: bool, flush_label: str, ret_label: str):
    if neg:
        a.op(f"mvn\tv{c0}.16b, v{c0}.16b")
        a.op(f"mvn\tv{c1}.16b, v{c1}.16b")
    a.op(f"and\tv18.16b, v12.16b, v{c0}.16b")
    a.op(f"and\tv19.16b, v15.16b, v{c1}.16b")
    a.op(f"eor\tv12.16b, v12.16b, v{c0}.16b")
    a.op(f"eor\tv15.16b, v15.16b, v{c1}.16b")
    a.op("and\tv20.16b, v13.16b, v18.16b")
    a.op("and\tv21.16b, v16.16b, v19.16b")
    a.op("eor\tv13.16b, v13.16b, v18.16b")
    a.op("eor\tv16.16b, v16.16b, v19.16b")
    a.op("eor\tv14.16b, v14.16b, v20.16b")
    a.op("eor\tv17.16b, v17.16b, v21.16b")
    a.op("add\tw21, w21, #1")
    a.op("cmp\tw21, #7")
    a.op(f"b.eq\t{flush_label}")
    a.label(ret_label)


def emit_flush_h_reg(a: Asm, advance_x6: bool = False):
    a.op("ldp\tq18, q19, [x6, #0]")
    a.op("ldp\tq20, q21, [x6, #32]")
    a.op("ldp\tq22, q23, [x6, #64]")
    a.op("ldp\tq24, q25, [x6, #96]")
    a.op("ldp\tq26, q27, [x6, #128]")

    a.op("and\tv28.16b, v18.16b, v12.16b")
    a.op("and\tv29.16b, v23.16b, v15.16b")
    a.op("eor\tv18.16b, v18.16b, v12.16b")
    a.op("eor\tv23.16b, v23.16b, v15.16b")

    a.op("eor\tv30.16b, v19.16b, v13.16b")
    a.op("eor\tv31.16b, v24.16b, v16.16b")
    a.op("bit\tv19.16b, v28.16b, v30.16b")
    a.op("bit\tv24.16b, v29.16b, v31.16b")
    a.op("eor\tv28.16b, v30.16b, v28.16b")
    a.op("eor\tv29.16b, v31.16b, v29.16b")
    a.op("stp\tq18, q28, [x6, #0]")

    a.op("eor\tv30.16b, v20.16b, v14.16b")
    a.op("eor\tv31.16b, v25.16b, v17.16b")
    a.op("bit\tv20.16b, v19.16b, v30.16b")
    a.op("bit\tv25.16b, v24.16b, v31.16b")
    a.op("eor\tv19.16b, v30.16b, v19.16b")
    a.op("eor\tv24.16b, v31.16b, v24.16b")

    a.op("and\tv30.16b, v21.16b, v20.16b")
    a.op("and\tv31.16b, v26.16b, v25.16b")
    a.op("eor\tv21.16b, v21.16b, v20.16b")
    a.op("eor\tv26.16b, v26.16b, v25.16b")

    a.op("eor\tv22.16b, v22.16b, v30.16b")
    a.op("eor\tv27.16b, v27.16b, v31.16b")

    a.op("stp\tq19, q21, [x6, #32]")
    a.op("stp\tq22, q23, [x6, #64]")
    a.op("stp\tq29, q24, [x6, #96]")
    a.op("stp\tq26, q27, [x6, #128]")

    if advance_x6:
        a.op("add\tx6, x6, #160")
    else:
        a.op("movi\tv12.16b, #0")
        a.op("movi\tv13.16b, #0")
        a.op("movi\tv14.16b, #0")
        a.op("movi\tv15.16b, #0")
        a.op("movi\tv16.16b, #0")
        a.op("movi\tv17.16b, #0")
        a.op("mov\tw21, #0")


def emit_1chain_nblocks(a: Asm, nblocks: int, base_off: int, is_loop64: bool = False):
    """Emit `nblocks` (1, 2, 4, or 8) blocks of 8 terms with 1 continuous chain per lane (v0, v6)
    and h0/h1 preserved in v12..v17.
    When `nblocks < 8`, preserves `(v26, v27)` (`csum`)!
    Output carry:
      nblocks == 8 -> c64 in (24, 25)
      nblocks == 4 -> g   in (24, 25) (weight 32)
      nblocks == 2 -> f   in (24, 25) (weight 16)
      nblocks == 1 -> e   in (28, 29) (weight 8)
    """
    prev = (18, 19)
    pool = [(20, 21), (22, 23)]

    for blk in range(nblocks):
        for sub in range(2):
            first_pair = (blk == 0 and sub == 0)
            last_pair = (blk == nblocks - 1 and sub == 1)

            if blk % 2 == 0 and sub == 0:
                dstA = (28, 29); dstA_pool = False
            elif blk % 2 == 0 and sub == 1:
                dstA = (24, 25); dstA_pool = False
            elif blk == 1 and sub == 0:
                dstA = (30, 31) if nblocks >= 4 else (24, 25); dstA_pool = False
            elif blk == 3 and sub == 0:
                dstA = (26, 27) if nblocks == 8 else (24, 25); dstA_pool = False
            elif blk == 5 and sub == 0:
                dstA = (30, 31); dstA_pool = False
            elif blk == 7 and sub == 0:
                dstA = (24, 25); dstA_pool = False
            else:
                # blk odd, sub == 1
                if blk == 1 and nblocks == 8:
                    dstA = (26, 27); dstA_pool = False
                elif blk in (3, 5) and nblocks == 8:
                    dstA = (24, 25); dstA_pool = False
                elif blk == 1 and nblocks == 4:
                    dstA = (24, 25); dstA_pool = False
                else:
                    # blk==7 (nblocks=8), blk==3 (nblocks=4), blk==1 (nblocks=2): use pool
                    dstA = pool.pop(0); dstA_pool = True

            oddA = pool.pop(0)
            oddB = oddA if dstA_pool else pool.pop(0)

            a.op(f"ldr\tq{dstA[0]}, [x10, x12]")
            a.op(f"ldr\tq{dstA[1]}, [x11, x12]")
            a.op(f"ldr\tq{oddA[0]}, [x10, x13]")
            a.op(f"ldr\tq{oddA[1]}, [x11, x13]")
            if not dstA_pool:
                a.op(f"ldr\tq{oddB[0]}, [x10, x9]")
                a.op(f"ldr\tq{oddB[1]}, [x11, x9]")

            if sub == 0:
                a.op("and\tx12, x16, #0xffff")
                a.op("ubfx\tx13, x16, #16, #16")
            elif not last_pair or is_loop64:
                a.op("and\tx12, x14, #0xffff")
                a.op("ubfx\tx13, x14, #16, #16")

            if first_pair:
                a.op(f"eor\tv0.16b, v0.16b, v{dstA[0]}.16b")
                a.op(f"eor\tv6.16b, v6.16b, v{dstA[1]}.16b")
            else:
                a.op(f"eor3\tv0.16b, v0.16b, v{prev[0]}.16b, v{dstA[0]}.16b")
                a.op(f"eor3\tv6.16b, v6.16b, v{prev[1]}.16b, v{dstA[1]}.16b")

            tmpB = prev
            a.op(f"ldr\tq{tmpB[0]}, [x10, x8]")
            a.op(f"ldr\tq{tmpB[1]}, [x11, x8]")

            if sub == 0:
                a.op("ubfx\tx8, x16, #32, #16")
                a.op("lsr\tx9, x16, #48")
                if blk < nblocks - 1:
                    off = base_off + (blk + 1) * 16
                    a.op(f"ldp\tx14, x16, [x15, #{off}]")
                elif is_loop64:
                    a.op("cmp\tx22, #1")
                    a.op("csel\tx23, x15, x17, hi")
                    a.op("ldp\tx14, x16, [x23]")
            elif not last_pair:
                a.op("ubfx\tx8, x14, #32, #16")
                a.op("lsr\tx9, x14, #48")

            a.op(f"bit\tv{dstA[0]}.16b, v{oddA[0]}.16b, v0.16b")
            a.op(f"bit\tv{dstA[1]}.16b, v{oddA[1]}.16b, v6.16b")

            a.op(f"eor3\tv0.16b, v0.16b, v{oddA[0]}.16b, v{tmpB[0]}.16b")
            a.op(f"eor3\tv6.16b, v6.16b, v{oddA[1]}.16b, v{tmpB[1]}.16b")

            if dstA_pool:
                a.op(f"ldr\tq{oddB[0]}, [x10, x9]")
                a.op(f"ldr\tq{oddB[1]}, [x11, x9]")
                if is_loop64 and last_pair:
                    a.op("ubfx\tx8, x14, #32, #16")
                    a.op("lsr\tx9, x14, #48")
            else:
                pool.append(oddA)

            a.op(f"bit\tv{tmpB[0]}.16b, v{oddB[0]}.16b, v0.16b")
            a.op(f"bit\tv{tmpB[1]}.16b, v{oddB[1]}.16b, v6.16b")

            if last_pair:
                a.op(f"eor\tv0.16b, v0.16b, v{oddB[0]}.16b")
                a.op(f"eor\tv6.16b, v6.16b, v{oddB[1]}.16b")

            emit_plain_fa_pair(a, 1, 7, dstA[0], dstA[1], tmpB[0], tmpB[1])
            pool.append(tmpB)
            prev = oddB

            if sub == 1:
                if blk % 2 == 0:
                    emit_plain_fa_pair(a, 2, 8, 28, 29, 24, 25)
                else:
                    if blk == 1:
                        target = (30, 31) if nblocks >= 4 else (24, 25)
                    elif blk == 3:
                        target = (26, 27) if nblocks == 8 else (24, 25)
                    elif blk == 5:
                        target = (30, 31)
                    else:
                        target = (24, 25)
                    emit_plain_fa_pair(a, 2, 8, target[0], target[1], dstA[0], dstA[1])
                    if dstA_pool:
                        pool.append(dstA)
                    emit_plain_fa_pair(a, 3, 9, target[0], target[1], 28, 29)
                    if blk == 3:
                        emit_plain_fa_pair(a, 4, 10, target[0], target[1], 30, 31)
                    elif blk == 7:
                        emit_plain_fa_pair(a, 4, 10, 24, 25, 30, 31)
                        emit_plain_fa_pair(a, 5, 11, 24, 25, 26, 27)


def emit_region(a: Asm, tag: str, neg: bool):
    a.op("lsr\tx22, x16, #3")
    a.op("and\tx20, x16, #7")
    a.op(f"cbz\tx22, .L{tag}_rem")

    a.op("ldp\tx14, x16, [x15], #128")
    a.op("and\tx12, x14, #0xffff")
    a.op("ubfx\tx13, x14, #16, #16")
    a.op("ubfx\tx8, x14, #32, #16")
    a.op("lsr\tx9, x14, #48")

    a.op(".p2align 5")
    a.label(f".L{tag}_64")
    emit_1chain_nblocks(a, 8, -128, is_loop64=True)
    emit_add_h_reg(a, 24, 25, neg, f".L{tag}_64_flush", f".L{tag}_64_next")
    a.op("subs\tx22, x22, #1")
    a.op(f"b.eq\t.L{tag}_rem")
    a.op("add\tx15, x15, #128")
    a.op(f"b\t.L{tag}_64")

    # Unrolled binary remainder tree: rem32, rem16, rem8, tail (all preserving csum in v26/v27!)
    a.label(f".L{tag}_rem")
    a.op("movi\tv26.16b, #0")
    a.op("movi\tv27.16b, #0")

    # rem32 (4 blocks -> g in 24/25 -> 1 half-adder on s[5])
    a.op(f"tbz\tx20, #2, .L{tag}_rem16")
    a.op("ldp\tx14, x16, [x15], #64")
    a.op("and\tx12, x14, #0xffff")
    a.op("ubfx\tx13, x14, #16, #16")
    a.op("ubfx\tx8, x14, #32, #16")
    a.op("lsr\tx9, x14, #48")
    emit_1chain_nblocks(a, 4, -64)
    a.op("and\tv22.16b, v5.16b, v24.16b")
    a.op("and\tv23.16b, v11.16b, v25.16b")
    a.op("eor\tv5.16b, v5.16b, v24.16b")
    a.op("eor\tv11.16b, v11.16b, v25.16b")
    a.op("orr\tv26.16b, v26.16b, v22.16b")
    a.op("orr\tv27.16b, v27.16b, v23.16b")

    # rem16 (2 blocks -> f in 24/25 -> 2 half-adders on s[4..5])
    a.label(f".L{tag}_rem16")
    a.op(f"tbz\tx20, #1, .L{tag}_rem8")
    a.op("ldp\tx14, x16, [x15], #32")
    a.op("and\tx12, x14, #0xffff")
    a.op("ubfx\tx13, x14, #16, #16")
    a.op("ubfx\tx8, x14, #32, #16")
    a.op("lsr\tx9, x14, #48")
    emit_1chain_nblocks(a, 2, -32)
    a.op("and\tv22.16b, v4.16b, v24.16b")
    a.op("and\tv23.16b, v10.16b, v25.16b")
    a.op("eor\tv4.16b, v4.16b, v24.16b")
    a.op("eor\tv10.16b, v10.16b, v25.16b")
    a.op("and\tv24.16b, v5.16b, v22.16b")
    a.op("and\tv25.16b, v11.16b, v23.16b")
    a.op("eor\tv5.16b, v5.16b, v22.16b")
    a.op("eor\tv11.16b, v11.16b, v23.16b")
    a.op("orr\tv26.16b, v26.16b, v24.16b")
    a.op("orr\tv27.16b, v27.16b, v25.16b")

    # rem8 (1 block -> e in 28/29 -> 3 half-adders on s[3..5])
    a.label(f".L{tag}_rem8")
    a.op(f"tbz\tx20, #0, .L{tag}_tail")
    a.op("ldp\tx14, x16, [x15], #16")
    a.op("and\tx12, x14, #0xffff")
    a.op("ubfx\tx13, x14, #16, #16")
    a.op("ubfx\tx8, x14, #32, #16")
    a.op("lsr\tx9, x14, #48")
    emit_1chain_nblocks(a, 1, -16)
    a.op("and\tv22.16b, v3.16b, v28.16b")
    a.op("and\tv23.16b, v9.16b, v29.16b")
    a.op("eor\tv3.16b, v3.16b, v28.16b")
    a.op("eor\tv9.16b, v9.16b, v29.16b")
    a.op("and\tv24.16b, v4.16b, v22.16b")
    a.op("and\tv25.16b, v10.16b, v23.16b")
    a.op("eor\tv4.16b, v4.16b, v22.16b")
    a.op("eor\tv10.16b, v10.16b, v23.16b")
    a.op("and\tv22.16b, v5.16b, v24.16b")
    a.op("and\tv23.16b, v11.16b, v25.16b")
    a.op("eor\tv5.16b, v5.16b, v24.16b")
    a.op("eor\tv11.16b, v11.16b, v25.16b")
    a.op("orr\tv26.16b, v26.16b, v22.16b")
    a.op("orr\tv27.16b, v27.16b, v23.16b")

    # tail (1 block from [x17])
    a.label(f".L{tag}_tail")
    a.op("ldp\tx14, x16, [x17]")
    a.op("and\tx12, x14, #0xffff")
    a.op("ubfx\tx13, x14, #16, #16")
    a.op("ubfx\tx8, x14, #32, #16")
    a.op("lsr\tx9, x14, #48")
    emit_1chain_nblocks(a, 1, 0)
    a.op("and\tv22.16b, v3.16b, v28.16b")
    a.op("and\tv23.16b, v9.16b, v29.16b")
    a.op("eor\tv3.16b, v3.16b, v28.16b")
    a.op("eor\tv9.16b, v9.16b, v29.16b")
    a.op("and\tv24.16b, v4.16b, v22.16b")
    a.op("and\tv25.16b, v10.16b, v23.16b")
    a.op("eor\tv4.16b, v4.16b, v22.16b")
    a.op("eor\tv10.16b, v10.16b, v23.16b")
    a.op("and\tv22.16b, v5.16b, v24.16b")
    a.op("and\tv23.16b, v11.16b, v25.16b")
    a.op("eor\tv5.16b, v5.16b, v24.16b")
    a.op("eor\tv11.16b, v11.16b, v25.16b")
    a.op("orr\tv26.16b, v26.16b, v22.16b")
    a.op("orr\tv27.16b, v27.16b, v23.16b")

    if neg:
        a.op("mov\tx22, #7")
        a.op("sub\tx22, x22, x20")
        a.op(f"tbz\tx22, #0, .L{tag}_pad1")
        a.op("mov\tv20.16b, v3.16b")
        a.op("mov\tv21.16b, v9.16b")
        a.op("mvn\tv3.16b, v3.16b")
        a.op("mvn\tv9.16b, v9.16b")
        a.op("and\tv22.16b, v4.16b, v20.16b")
        a.op("and\tv23.16b, v10.16b, v21.16b")
        a.op("eor\tv4.16b, v4.16b, v20.16b")
        a.op("eor\tv10.16b, v10.16b, v21.16b")
        a.op("and\tv20.16b, v5.16b, v22.16b")
        a.op("and\tv21.16b, v11.16b, v23.16b")
        a.op("eor\tv5.16b, v5.16b, v22.16b")
        a.op("eor\tv11.16b, v11.16b, v23.16b")
        a.op("orr\tv26.16b, v26.16b, v20.16b")
        a.op("orr\tv27.16b, v27.16b, v21.16b")
        a.label(f".L{tag}_pad1")
        a.op(f"tbz\tx22, #1, .L{tag}_pad2")
        a.op("mov\tv20.16b, v4.16b")
        a.op("mov\tv21.16b, v10.16b")
        a.op("mvn\tv4.16b, v4.16b")
        a.op("mvn\tv10.16b, v10.16b")
        a.op("and\tv22.16b, v5.16b, v20.16b")
        a.op("and\tv23.16b, v11.16b, v21.16b")
        a.op("eor\tv5.16b, v5.16b, v20.16b")
        a.op("eor\tv11.16b, v11.16b, v21.16b")
        a.op("orr\tv26.16b, v26.16b, v22.16b")
        a.op("orr\tv27.16b, v27.16b, v23.16b")
        a.label(f".L{tag}_pad2")
        a.op(f"tbz\tx22, #2, .L{tag}_pad_done")
        a.op("orr\tv26.16b, v26.16b, v5.16b")
        a.op("orr\tv27.16b, v27.16b, v11.16b")
        a.op("mvn\tv5.16b, v5.16b")
        a.op("mvn\tv11.16b, v11.16b")
        a.label(f".L{tag}_pad_done")

    emit_add_h_reg(a, 26, 27, neg, f".L{tag}_rem_flush", f".L{tag}_done")


def generate() -> str:
    a = Asm()
    a.op(".arch_extension sha3")
    a.op(".text")
    a.op(".align\t2")
    a.op(".p2align 6")
    a.op(".global\tlabinius_fold_pass_h5_half")
    a.op(".type\tlabinius_fold_pass_h5_half, %function")
    a.label("labinius_fold_pass_h5_half")
    a.op("stp\td8, d9, [sp, #-128]!")
    a.op("stp\td10, d11, [sp, #16]")
    a.op("stp\td12, d13, [sp, #32]")
    a.op("stp\td14, d15, [sp, #48]")
    a.op("stp\tx19, x20, [sp, #64]")
    a.op("stp\tx21, x22, [sp, #80]")
    a.op("str\tx23, [sp, #96]")
    a.op("cbz\tx7, .Ldone")

    a.op(".p2align 5")
    a.label(".Lquad")
    a.op("mov\tx10, x0")
    a.op("add\tx11, x0, #16")
    a.op("ldr\tx8, [x3], #8")
    a.op("and\tx9, x8, #0xffff")
    a.op("ubfx\tx16, x8, #16, #16")
    a.op("sub\tx16, x16, x9")
    a.op("lsr\tx16, x16, #3")
    a.op("add\tx15, x1, x9, lsl #1")
    a.op("ubfx\tx9, x8, #32, #16")
    a.op("lsr\tx19, x8, #48")
    a.op("sub\tx19, x19, x9")
    a.op("lsr\tx19, x19, #3")
    a.op("add\tx9, x2, x9, lsl #1")
    a.op("str\tx9, [sp, #104]")

    a.op("ldp\tq0, q1, [x5, #0]")
    a.op("ldp\tq2, q3, [x5, #32]")
    a.op("ldp\tq4, q5, [x5, #64]")
    a.op("ldp\tq6, q7, [x5, #96]")
    a.op("ldp\tq8, q9, [x5, #128]")
    a.op("ldp\tq10, q11, [x5, #160]")
    a.op("movi\tv12.16b, #0")
    a.op("movi\tv13.16b, #0")
    a.op("movi\tv14.16b, #0")
    a.op("movi\tv15.16b, #0")
    a.op("movi\tv16.16b, #0")
    a.op("movi\tv17.16b, #0")
    a.op("mov\tw21, #0")

    a.op("mov\tx17, x4")
    emit_region(a, "pos", neg=False)

    for r in range(12):
        a.op(f"mvn\tv{r}.16b, v{r}.16b")

    a.op("ldr\tx15, [sp, #104]")
    a.op("mov\tx16, x19")
    a.op("add\tx17, x4, #16")
    emit_region(a, "neg", neg=True)

    for r in range(12):
        a.op(f"mvn\tv{r}.16b, v{r}.16b")
    a.op("stp\tq0, q1, [x5, #0]")
    a.op("stp\tq2, q3, [x5, #32]")
    a.op("stp\tq4, q5, [x5, #64]")
    a.op("stp\tq6, q7, [x5, #96]")
    a.op("stp\tq8, q9, [x5, #128]")
    a.op("stp\tq10, q11, [x5, #160]")
    a.op("add\tx5, x5, #192")

    emit_flush_h_reg(a, advance_x6=True)

    a.op("add\tx0, x0, #32")
    a.op("add\tx4, x4, #32")
    a.op("subs\tx7, x7, #1")
    a.op("b.ne\t.Lquad")

    a.label(".Ldone")
    a.op("ldr\tx23, [sp, #96]")
    a.op("ldp\tx21, x22, [sp, #80]")
    a.op("ldp\tx19, x20, [sp, #64]")
    a.op("ldp\td14, d15, [sp, #48]")
    a.op("ldp\td12, d13, [sp, #32]")
    a.op("ldp\td10, d11, [sp, #16]")
    a.op("ldp\td8, d9, [sp], #128")
    a.op("ret")

    for tag, ret in [
        ("pos_64", ".Lpos_64_next"),
        ("pos_rem", ".Lpos_done"),
        ("neg_64", ".Lneg_64_next"),
        ("neg_rem", ".Lneg_done"),
    ]:
        a.label(f".L{tag}_flush")
        emit_flush_h_reg(a, advance_x6=False)
        a.op(f"b\t{ret}")

    a.op(".size\tlabinius_fold_pass_h5_half, .-labinius_fold_pass_h5_half")
    return a.text()


if __name__ == "__main__":
    out = Path(__file__).parent / "fold_pass_h5.S"
    asm = generate()
    out.write_text(asm)
    from collections import Counter
    import re
    c = Counter()
    for line in asm.splitlines():
        m = re.match(r"\t([a-z0-9]+)\b", line)
        if m:
            c[m.group(1)] += 1
    tot = sum(c.values())
    print(f"Wrote {out} ({len(asm.splitlines())} lines, {tot} insns)")
    for k, v in c.most_common(12):
        print(f"  {k:8s}: {v}")
