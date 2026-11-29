// The partial-evaluations block loop (partials_blocks.c next to this file), compiled with
// gcc-13 -O3 -mcpu=neoverse-v2+sha3 -fno-asynchronous-unwind-tables -fno-ident -fno-stack-protector -S
// and passed through gen/asm_to_global.py (local labels prefixed, .arch/.file/.ident/.cfi dropped).
	.arch_extension sha3
	.text
	.align	2
	.p2align 5,,15
	.global	labinius_partials_blocks_v1
	.type	labinius_partials_blocks_v1, %function
labinius_partials_blocks_v1:
.Lpbv1_FB3915:
	sub	sp, sp, #1200
	stp	x29, x30, [sp]
	mov	x29, sp
	stp	x23, x24, [sp, 48]
	mov	x23, x5
	cbz	x5, .Lpbv1_1
	mov	x24, 2
	movi	v2.16b, 0x55
	movi	v1.16b, 0x33
	add	x7, sp, 191
	mov	x5, x2
	lsl	x11, x2, 4
	stp	x21, x22, [sp, 32]
	add	x2, x23, x24
	add	x22, x1, 1024
	add	x22, x22, x3, lsl 4
	mov	x12, x2
	add	x21, x6, 2048
	mov	x2, x3
	mov	x3, x4
	stp	x25, x26, [sp, 64]
	mov	x25, x1
	sub	x26, x24, x23
	stp	x27, x28, [sp, 80]
	and	x27, x7, -64
	stp	x19, x20, [sp, 16]
.Lpbv1_7:
	mov	x4, x2
	mov	x1, x24
	cmp	x23, x24
	bls	.Lpbv1_18
	add	x6, x4, 64
	cmp	x6, x3
	bls	.Lpbv1_19
.Lpbv1_4:
	sub	x1, x22, #1024
	mov	x10, x27
	mov	x4, x27
	.p2align 5,,15
.Lpbv1_5:
	ldp	q4, q3, [x1]
	ldp	q16, q18, [x1, 32]
	ldp	q0, q6, [x1, 64]
	ushr	v7.16b, v4.16b, 1
	shl	v5.16b, v3.16b, 1
	shl	v21.16b, v18.16b, 1
	ushr	v19.16b, v16.16b, 1
	bit	v3.16b, v7.16b, v2.16b
	bif	v4.16b, v5.16b, v2.16b
	ldp	q7, q5, [x1, 96]
	shl	v20.16b, v6.16b, 1
	add	x1, x1, 128
	bif	v16.16b, v21.16b, v2.16b
	mov	v17.16b, v3.16b
	ushr	v3.16b, v0.16b, 1
	bif	v19.16b, v18.16b, v2.16b
	bif	v0.16b, v20.16b, v2.16b
	shl	v25.16b, v16.16b, 2
	bif	v3.16b, v6.16b, v2.16b
	shl	v23.16b, v19.16b, 2
	ushr	v21.16b, v4.16b, 2
	shl	v6.16b, v5.16b, 1
	ushr	v18.16b, v7.16b, 1
	bif	v4.16b, v25.16b, v1.16b
	bif	v21.16b, v16.16b, v1.16b
	bif	v7.16b, v6.16b, v2.16b
	ushr	v6.16b, v0.16b, 2
	mov	v16.16b, v19.16b
	bif	v18.16b, v5.16b, v2.16b
	ushr	v5.16b, v3.16b, 2
	shl	v24.16b, v7.16b, 2
	bif	v6.16b, v7.16b, v1.16b
	mov	v7.16b, v23.16b
	shl	v22.16b, v18.16b, 2
	bif	v5.16b, v18.16b, v1.16b
	bif	v0.16b, v24.16b, v1.16b
	mov	v18.16b, v4.16b
	ushr	v20.16b, v17.16b, 2
	bit	v7.16b, v17.16b, v1.16b
	bif	v3.16b, v22.16b, v1.16b
	mov	v17.16b, v21.16b
	sli	v18.16b, v0.16b, 4
	sri	v0.16b, v4.16b, 4
	mov	v4.16b, v7.16b
	bit	v16.16b, v20.16b, v1.16b
	sli	v17.16b, v6.16b, 4
	sri	v6.16b, v21.16b, 4
	sli	v4.16b, v3.16b, 4
	sri	v3.16b, v7.16b, 4
	str	q17, [x4, 32]
	str	q6, [x4, 96]
	stp	q18, q4, [x4]
	stp	q0, q3, [x4, 64]
	mov	v0.16b, v16.16b
	add	x4, x4, 128
	sli	v0.16b, v5.16b, 4
	sri	v5.16b, v16.16b, 4
	str	q0, [x4, -80]
	str	q5, [x4, -16]
	cmp	x22, x1
	bne	.Lpbv1_5
	sub	x1, x21, #2048
	stp	x12, x26, [sp, 96]
	stp	x11, x22, [sp, 112]
	.p2align 5,,15
.Lpbv1_6:
	add	x10, x10, 8
	ldr	x12, [x10, 120]
	ldr	x11, [x10, 248]
	ldr	x9, [x10, 376]
	ubfiz	x18, x12, 4, 8
	ubfx	x28, x12, 8, 8
	ldp	q4, q3, [x1]
	add	x18, x18, 4096
	add	x28, x0, x28, lsl 4
	ubfx	x16, x12, 16, 8
	ubfiz	x30, x11, 4, 8
	ubfx	x26, x11, 8, 8
	add	x16, x0, x16, lsl 4
	ldr	x8, [x10, 504]
	add	x30, x30, 8192
	add	x26, x0, x26, lsl 4
	ubfx	x15, x11, 16, 8
	ubfiz	x17, x9, 4, 8
	ubfx	x22, x9, 8, 8
	add	x15, x0, x15, lsl 4
	ldr	x7, [x10, 632]
	add	x17, x17, 12288
	add	x22, x0, x22, lsl 4
	ubfx	x14, x9, 16, 8
	add	x14, x0, x14, lsl 4
	ldr	x13, [x10, -8]
	ubfiz	x20, x8, 4, 8
	ldr	x6, [x10, 760]
	add	x20, x20, 16384
	ubfiz	x19, x7, 4, 8
	ldr	x4, [x10, 888]
	add	x19, x19, 20480
	ldr	q7, [x0, x18]
	ubfiz	x18, x6, 4, 8
	ldr	q6, [x0, x30]
	ubfiz	x30, x13, 4, 8
	add	x18, x18, 24576
	ldr	q5, [x0, x17]
	ubfiz	x17, x4, 4, 8
	add	x17, x17, 28672
	ldr	q0, [x0, x30]
	eor3	v0.16b, v0.16b, v7.16b, v6.16b
	ubfx	x30, x13, 8, 8
	lsl	x30, x30, 4
	ldr	q6, [x0, x19]
	ubfx	x19, x7, 8, 8
	add	x19, x0, x19, lsl 4
	ldr	q7, [x0, x20]
	eor3	v5.16b, v5.16b, v7.16b, v6.16b
	eor	v0.16b, v0.16b, v5.16b
	ubfx	x20, x8, 8, 8
	add	x20, x0, x20, lsl 4
	ldr	q6, [x0, x18]
	ubfx	x18, x6, 8, 8
	add	x18, x0, x18, lsl 4
	ldr	q5, [x0, x17]
	eor3	v0.16b, v0.16b, v6.16b, v5.16b
	eor	v0.16b, v4.16b, v0.16b
	ubfx	x17, x4, 8, 8
	add	x17, x0, x17, lsl 4
	str	q0, [x1]
	ldr	q5, [x28, 4096]
	ubfx	x28, x6, 16, 8
	add	x28, x0, x28, lsl 4
	ldr	q4, [x26, 8192]
	ubfx	x26, x13, 16, 8
	lsl	x26, x26, 4
	ldr	q0, [x0, x30]
	eor3	v0.16b, v0.16b, v5.16b, v4.16b
	ldr	q4, [x22, 12288]
	ubfx	x22, x8, 16, 8
	add	x22, x0, x22, lsl 4
	ldr	q6, [x20, 16384]
	ubfx	x20, x7, 16, 8
	add	x20, x0, x20, lsl 4
	ldr	q5, [x19, 20480]
	eor3	v4.16b, v4.16b, v6.16b, v5.16b
	eor	v0.16b, v0.16b, v4.16b
	lsr	w19, w12, 24
	add	x19, x0, x19, lsl 4
	ldr	q5, [x18, 24576]
	lsr	w18, w11, 24
	add	x18, x0, x18, lsl 4
	ldr	q4, [x17, 28672]
	eor3	v0.16b, v0.16b, v5.16b, v4.16b
	eor	v0.16b, v3.16b, v0.16b
	ubfx	x17, x4, 16, 8
	add	x17, x0, x17, lsl 4
	str	q0, [x1, 16]
	ldr	q4, [x16, 4096]
	ubfx	x16, x11, 32, 8
	add	x16, x0, x16, lsl 4
	ldr	q3, [x15, 8192]
	lsr	w15, w9, 24
	add	x15, x0, x15, lsl 4
	ldr	q0, [x0, x26]
	eor3	v0.16b, v0.16b, v4.16b, v3.16b
	lsr	w26, w4, 24
	add	x26, x0, x26, lsl 4
	ldr	q5, [x14, 12288]
	lsr	w14, w8, 24
	add	x14, x0, x14, lsl 4
	ldr	q7, [x22, 16384]
	lsr	w22, w7, 24
	add	x22, x0, x22, lsl 4
	ldp	q3, q4, [x1, 32]
	ldr	q6, [x20, 20480]
	eor3	v5.16b, v5.16b, v7.16b, v6.16b
	eor	v0.16b, v0.16b, v5.16b
	lsr	w20, w6, 24
	add	x20, x0, x20, lsl 4
	ldr	q6, [x28, 24576]
	lsr	w28, w13, 24
	lsl	x28, x28, 4
	ldr	q5, [x17, 28672]
	eor3	v0.16b, v0.16b, v6.16b, v5.16b
	ubfx	x17, x12, 32, 8
	add	x17, x0, x17, lsl 4
	eor	v0.16b, v3.16b, v0.16b
	ldr	q3, [x1, 64]
	str	q0, [x1, 32]
	ldr	q6, [x19, 4096]
	ubfx	x19, x8, 32, 8
	add	x19, x0, x19, lsl 4
	ldr	q5, [x18, 8192]
	ubfx	x18, x9, 32, 8
	add	x18, x0, x18, lsl 4
	ldr	q0, [x0, x28]
	eor3	v0.16b, v0.16b, v6.16b, v5.16b
	ubfx	x28, x7, 32, 8
	add	x28, x0, x28, lsl 4
	ldr	q5, [x15, 12288]
	ubfx	x15, x12, 40, 8
	add	x15, x0, x15, lsl 4
	ldr	q7, [x14, 16384]
	ubfx	x14, x11, 40, 8
	add	x14, x0, x14, lsl 4
	ldr	q6, [x22, 20480]
	eor3	v5.16b, v5.16b, v7.16b, v6.16b
	eor	v0.16b, v0.16b, v5.16b
	ubfx	x22, x6, 32, 8
	add	x22, x0, x22, lsl 4
	ldr	q6, [x20, 24576]
	ubfx	x20, x4, 32, 8
	add	x20, x0, x20, lsl 4
	ldr	q5, [x26, 28672]
	eor3	v0.16b, v0.16b, v6.16b, v5.16b
	eor	v0.16b, v4.16b, v0.16b
	ubfx	x26, x13, 32, 8
	lsl	x26, x26, 4
	str	q0, [x1, 48]
	ldr	q5, [x17, 4096]
	ubfx	x17, x9, 40, 8
	add	x17, x0, x17, lsl 4
	ldr	q4, [x16, 8192]
	ubfx	x16, x12, 48, 8
	lsr	x12, x12, 56
	add	x16, x0, x16, lsl 4
	ldr	q0, [x0, x26]
	eor3	v0.16b, v0.16b, v5.16b, v4.16b
	ubfx	x26, x6, 40, 8
	add	x12, x0, x12, lsl 4
	add	x26, x0, x26, lsl 4
	ldr	q4, [x18, 12288]
	ubfx	x18, x8, 40, 8
	add	x18, x0, x18, lsl 4
	ldr	q6, [x19, 16384]
	ubfx	x19, x7, 40, 8
	add	x19, x0, x19, lsl 4
	ldr	q5, [x28, 20480]
	eor3	v4.16b, v4.16b, v6.16b, v5.16b
	eor	v0.16b, v0.16b, v4.16b
	ldr	q5, [x22, 24576]
	ubfx	x22, x13, 40, 8
	lsl	x22, x22, 4
	ldr	q4, [x20, 28672]
	eor3	v0.16b, v0.16b, v5.16b, v4.16b
	eor	v0.16b, v3.16b, v0.16b
	ubfx	x20, x4, 40, 8
	add	x20, x0, x20, lsl 4
	str	q0, [x1, 64]
	ldr	q4, [x15, 4096]
	ubfx	x15, x11, 48, 8
	lsr	x11, x11, 56
	add	x15, x0, x15, lsl 4
	ldr	q3, [x14, 8192]
	ubfx	x14, x9, 48, 8
	add	x11, x0, x11, lsl 4
	lsr	x9, x9, 56
	add	x14, x0, x14, lsl 4
	ldr	q0, [x0, x22]
	eor3	v0.16b, v0.16b, v4.16b, v3.16b
	ubfx	x22, x4, 48, 8
	add	x9, x0, x9, lsl 4
	lsr	x4, x4, 56
	add	x22, x0, x22, lsl 4
	ldr	q3, [x17, 12288]
	ubfx	x17, x8, 48, 8
	lsr	x8, x8, 56
	add	x4, x0, x4, lsl 4
	add	x17, x0, x17, lsl 4
	ldr	q5, [x18, 16384]
	ubfx	x18, x7, 48, 8
	lsr	x7, x7, 56
	add	x8, x0, x8, lsl 4
	add	x18, x0, x18, lsl 4
	ldr	q4, [x19, 20480]
	eor3	v3.16b, v3.16b, v5.16b, v4.16b
	eor	v0.16b, v0.16b, v3.16b
	ubfx	x19, x6, 48, 8
	add	x7, x0, x7, lsl 4
	add	x19, x0, x19, lsl 4
	lsr	x6, x6, 56
	ldr	q6, [x26, 24576]
	add	x6, x0, x6, lsl 4
	ldp	q3, q4, [x1, 80]
	add	x1, x1, 128
	ldr	q5, [x20, 28672]
	eor3	v0.16b, v0.16b, v6.16b, v5.16b
	ubfx	x20, x13, 48, 8
	lsr	x13, x13, 56
	lsl	x20, x20, 4
	lsl	x13, x13, 4
	eor	v0.16b, v3.16b, v0.16b
	ldr	q3, [x1, -16]
	str	q0, [x1, -48]
	ldr	q6, [x16, 4096]
	ldr	q5, [x15, 8192]
	ldr	q0, [x0, x20]
	eor3	v0.16b, v0.16b, v6.16b, v5.16b
	ldr	q5, [x14, 12288]
	ldr	q7, [x17, 16384]
	ldr	q6, [x18, 20480]
	eor3	v5.16b, v5.16b, v7.16b, v6.16b
	eor	v0.16b, v0.16b, v5.16b
	ldr	q6, [x19, 24576]
	ldr	q5, [x22, 28672]
	eor3	v0.16b, v0.16b, v6.16b, v5.16b
	eor	v0.16b, v4.16b, v0.16b
	str	q0, [x1, -32]
	ldr	q5, [x12, 4096]
	ldr	q4, [x11, 8192]
	ldr	q0, [x0, x13]
	eor3	v0.16b, v0.16b, v5.16b, v4.16b
	ldr	q4, [x9, 12288]
	ldr	q6, [x8, 16384]
	ldr	q5, [x7, 20480]
	eor3	v4.16b, v4.16b, v6.16b, v5.16b
	eor	v0.16b, v0.16b, v4.16b
	ldr	q5, [x6, 24576]
	ldr	q4, [x4, 28672]
	eor3	v0.16b, v0.16b, v5.16b, v4.16b
	eor	v0.16b, v3.16b, v0.16b
	str	q0, [x1, -16]
	cmp	x21, x1
	bne	.Lpbv1_6
	ldp	x12, x26, [sp, 96]
	add	x24, x24, 1
	add	x21, x21, 2048
	ldp	x11, x22, [sp, 112]
	add	x26, x26, 1
	add	x22, x22, x11
	cmp	x12, x24
	bne	.Lpbv1_7
	ldp	x19, x20, [sp, 16]
	ldp	x21, x22, [sp, 32]
	ldp	x25, x26, [sp, 64]
	ldp	x27, x28, [sp, 80]
.Lpbv1_1:
	ldp	x29, x30, [sp]
	ldp	x23, x24, [sp, 48]
	add	sp, sp, 1200
	ret
.Lpbv1_18:
	sub	x1, x24, #2
	cmp	x1, x26
	ccmp	x23, x26, 0, ne
	bls	.Lpbv1_4
	add	x4, x2, 64
	mov	x1, x26
	add	x6, x4, 64
	cmp	x6, x3
	bhi	.Lpbv1_4
.Lpbv1_19:
	madd	x4, x5, x1, x4
	lsl	x1, x4, 4
	add	x4, x25, x4, lsl 4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 64
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 128
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 192
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 256
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 320
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 384
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 448
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 512
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 576
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 640
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 704
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 768
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 832
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x4, x1, 896
	add	x4, x25, x4
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x4]
// 0 "" 2
#NO_APP
	add	x1, x1, 960
	add	x1, x25, x1
#APP
// 32 "partials_blocks.c" 1
	prfm pldl2keep, [x1]
// 0 "" 2
#NO_APP
	b	.Lpbv1_4
.Lpbv1_FE3915:
	.size	labinius_partials_blocks_v1, .-labinius_partials_blocks_v1
