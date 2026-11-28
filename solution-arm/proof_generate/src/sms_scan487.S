.text
.p2align 4
.globl {entry}

// x0: [648][8] signed centered residues, one group of eight columns.
// x1: [162][2] signed side-root powers.
// x2: [4][2] projected integer means. x3: [4][2][8] signed output halfwords.
.macro clear a, b, c, d
    movi v\a\().4s, #0
    movi v\b\().4s, #0
    movi v\c\().4s, #0
    movi v\d\().4s, #0
.endm

.macro update a, b, c, d, x
    smlal v\a\().4s, v\x\().4h, v7.h[0]
    smlal2 v\b\().4s, v\x\().8h, v7.h[0]
    smlal v\c\().4s, v\x\().4h, v7.h[1]
    smlal2 v\d\().4s, v\x\().8h, v7.h[1]
.endm

.macro reduce a, b
    ldrsh w4, [x2], #2
    dup v25.4s, w4
    add v\a\().4s, v\a\().4s, v25.4s
    add v\b\().4s, v\b\().4s, v25.4s
    sqrdmulh v26.4s, v\a\().4s, v29.4s
    sqrdmulh v27.4s, v\b\().4s, v29.4s
    mls v\a\().4s, v26.4s, v30.4s
    mls v\b\().4s, v27.4s, v30.4s
.endm

.macro store a, b, c, d
    reduce \a, \b
    reduce \c, \d
    uzp1 v\a\().8h, v\a\().8h, v\b\().8h
    uzp1 v\c\().8h, v\c\().8h, v\d\().8h
    stp q\a, q\c, [x3], #32
.endm

{entry}:
    clear 0, 1, 2, 3
    clear 4, 5, 6, 16
    clear 17, 18, 19, 20
    clear 21, 22, 23, 24
    mov w8, #162
Llabinius_saved487_projection:
    ldp q25, q26, [x0], #32
    ldp q27, q28, [x0], #32
    ldr s7, [x1], #4
    update 0, 1, 2, 3, 25
    update 4, 5, 6, 16, 26
    update 17, 18, 19, 20, 27
    update 21, 22, 23, 24, 28
    subs w8, w8, #1
    b.ne Llabinius_saved487_projection
    movz w4, #0x4911
    movk w4, #0x43, lsl #16
    dup v29.4s, w4
    mov w4, #487
    dup v30.4s, w4
    store 0, 1, 2, 3
    store 4, 5, 6, 16
    store 17, 18, 19, 20
    store 21, 22, 23, 24
    ret
