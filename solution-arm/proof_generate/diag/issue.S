// Register-only issue test. Each group consumes one witness in four digit dots.
.arch armv8.6-a+sve2+i8mm
.text

.macro group route, witness, a, b, c, d, base, index
    sdot z\a\().d, z\witness\().h, z0.h[\index]
    sdot z\b\().d, z\witness\().h, z0.h[\index]
    sdot z\c\().d, z\witness\().h, z0.h[\index]
    sdot z\d\().d, z\witness\().h, z0.h[\index]
    .if \route == 1
        sdot z\base\().d, z\witness\().h, z0.h[\index]
    .elseif \route == 2
        eor z\witness\().h, z\witness\().h, #0x8000
        usmmla v\base\().4s, v\witness\().16b, v1.16b
    .endif
.endm

.macro kernel name, route
    .p2align 6
    .global \name
    .type \name, %function
\name:
    sub sp, sp, #64
    stp d8, d9, [sp]
    stp d10, d11, [sp, #16]
    stp d12, d13, [sp, #32]
    stp d14, d15, [sp, #48]
    movi v0.16b, #11
    movi v1.16b, #7
    movi v2.16b, #37
    movi v3.16b, #69
    movi v4.16b, #113
    movi v5.16b, #247
    .irp acc,v8.4s,v9.4s,v10.4s,v11.4s,v12.4s,v13.4s,v14.4s,v15.4s,v16.4s,v17.4s,v18.4s,v19.4s,v20.4s,v21.4s,v22.4s,v23.4s,v24.4s,v25.4s,v26.4s,v27.4s
        movi \acc, #0
    .endr
    .p2align 6
1:
    group \route, 2, 8, 9, 10, 11, 24, 0
    group \route, 3, 12, 13, 14, 15, 25, 0
    group \route, 4, 16, 17, 18, 19, 26, 1
    group \route, 5, 20, 21, 22, 23, 27, 1
    subs x0, x0, #1
    b.ne 1b
    ldp d8, d9, [sp]
    ldp d10, d11, [sp, #16]
    ldp d12, d13, [sp, #32]
    ldp d14, d15, [sp, #48]
    add sp, sp, #64
    ret
    .size \name, .-\name
.endm

kernel issue_dot16, 0
kernel issue_dot20, 1
kernel issue_hybrid, 2

.section .note.GNU-stack,"",%progbits
