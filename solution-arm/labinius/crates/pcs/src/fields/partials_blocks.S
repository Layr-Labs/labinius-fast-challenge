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
	sub	sp, sp, #1264
	mov	x11, x0
	add	x12, x0, 4096
	add	x13, x0, 8192
	stp	x29, x30, [sp]
	mov	x29, sp
	add	x14, x0, 12288
	add	x15, x0, 16384
	add	x16, x0, 20480
	add	x17, x0, 24576
	add	x18, x0, 28672
	stp	x19, x20, [sp, 16]
	mov	x0, 4080
	mov	x20, x5
	stp	x11, x12, [sp, 128]
	stp	x13, x14, [sp, 144]
	stp	x15, x16, [sp, 160]
	stp	x17, x18, [sp, 176]
	cbz	x5, .Lpbv1_1
	mov	x5, x3
	add	x30, x1, 1024
	movi	v3.16b, 0x55
	movi	v2.16b, 0x33
	mov	x3, 2
	add	x8, sp, 255
	add	x30, x30, x5, lsl 4
	stp	x21, x22, [sp, 32]
	mov	x21, x6
	mov	x22, x4
	and	x6, x8, -64
	mov	x19, x1
	add	x21, x21, 2048
	sub	x4, x3, x20
	stp	x25, x26, [sp, 64]
	lsl	x8, x2, 4
	add	x9, x20, x3
	mov	x25, x2
	mov	x7, x3
	stp	x23, x24, [sp, 48]
	stp	x27, x28, [sp, 80]
.Lpbv1_7:
	mov	x1, x5
	mov	x2, x7
	cmp	x20, x7
	bls	.Lpbv1_18
	add	x3, x1, 64
	cmp	x3, x22
	bls	.Lpbv1_19
.Lpbv1_4:
	sub	x1, x30, #1024
	mov	x3, x6
	mov	x2, x6
.Lpbv1_5:
	ldp	q4, q1, [x1]
	ldp	q16, q18, [x1, 32]
	ldp	q0, q6, [x1, 64]
	ushr	v7.16b, v4.16b, 1
	shl	v5.16b, v1.16b, 1
	shl	v21.16b, v18.16b, 1
	ushr	v19.16b, v16.16b, 1
	bit	v1.16b, v7.16b, v3.16b
	bif	v4.16b, v5.16b, v3.16b
	ldp	q7, q5, [x1, 96]
	shl	v20.16b, v6.16b, 1
	add	x1, x1, 128
	bif	v16.16b, v21.16b, v3.16b
	mov	v17.16b, v1.16b
	ushr	v1.16b, v0.16b, 1
	bif	v19.16b, v18.16b, v3.16b
	bif	v0.16b, v20.16b, v3.16b
	shl	v25.16b, v16.16b, 2
	bif	v1.16b, v6.16b, v3.16b
	shl	v23.16b, v19.16b, 2
	ushr	v21.16b, v4.16b, 2
	shl	v6.16b, v5.16b, 1
	ushr	v18.16b, v7.16b, 1
	bif	v4.16b, v25.16b, v2.16b
	bif	v21.16b, v16.16b, v2.16b
	bif	v7.16b, v6.16b, v3.16b
	ushr	v6.16b, v0.16b, 2
	mov	v16.16b, v19.16b
	bif	v18.16b, v5.16b, v3.16b
	ushr	v5.16b, v1.16b, 2
	shl	v24.16b, v7.16b, 2
	bif	v6.16b, v7.16b, v2.16b
	mov	v7.16b, v23.16b
	shl	v22.16b, v18.16b, 2
	bif	v5.16b, v18.16b, v2.16b
	bif	v0.16b, v24.16b, v2.16b
	mov	v18.16b, v4.16b
	ushr	v20.16b, v17.16b, 2
	bit	v7.16b, v17.16b, v2.16b
	bif	v1.16b, v22.16b, v2.16b
	mov	v17.16b, v21.16b
	sli	v18.16b, v0.16b, 4
	sri	v0.16b, v4.16b, 4
	mov	v4.16b, v7.16b
	bit	v16.16b, v20.16b, v2.16b
	sli	v17.16b, v6.16b, 4
	sri	v6.16b, v21.16b, 4
	sli	v4.16b, v1.16b, 4
	sri	v1.16b, v7.16b, 4
	stp	q18, q4, [x2]
	stp	q0, q1, [x2, 64]
	mov	v0.16b, v16.16b
	add	x2, x2, 128
	sli	v0.16b, v5.16b, 4
	sri	v5.16b, v16.16b, 4
	stp	q17, q0, [x2, -96]
	stp	q6, q5, [x2, -32]
	cmp	x1, x30
	bne	.Lpbv1_5
	mov	x28, x20
	sub	x1, x21, #2048
	stp	x7, x30, [sp, 96]
	mov	x20, x5
	stp	x8, x4, [sp, 112]
	.p2align 5,,15
.Lpbv1_6:
	ldp	q16, q17, [x1]
	ldp	q18, q19, [x1, 32]
	ldp	q20, q21, [x1, 64]
	ldp	q22, q23, [x1, 96]
	add	x1, x1, 128
	add	x3, x3, 8
	ldr	x26, [x3, -8]
	ubfiz x2, x26, 4, 8
	ldr	q5, [x11, x2]
	and x30, x0, x26, lsr 4
	ldr	x24, [x3, 120]
	ubfiz x2, x24, 4, 8
	ldr	q6, [x12, x2]
	and x27, x0, x26, lsr 12
	ldr	x23, [x3, 248]
	ubfiz x2, x23, 4, 8
	ldr	q4, [x13, x2]
	eor3	v5.16b, v5.16b, v6.16b, v4.16b
	ldr	x10, [x3, 376]
	ubfiz x2, x10, 4, 8
	ldr	q4, [x14, x2]
	ldr	x8, [x3, 504]
	ubfiz x2, x8, 4, 8
	ldr	q7, [x15, x2]
	ldr	x7, [x3, 632]
	ubfiz x2, x7, 4, 8
	ldr	q6, [x16, x2]
	eor3	v4.16b, v4.16b, v7.16b, v6.16b
	ldr	x4, [x3, 760]
	ubfiz x2, x4, 4, 8
	ldr	q7, [x17, x2]
	ldr	x2, [x3, 888]
	ubfiz x5, x2, 4, 8
	ldr	q6, [x18, x5]
	eor	v7.16b, v7.16b, v6.16b
	eor	v16.16b, v16.16b, v7.16b
	eor3	v16.16b, v16.16b, v5.16b, v4.16b
	and x5, x0, x24, lsr 4
	ldr	q5, [x12, x5]
	and x5, x0, x23, lsr 4
	ldr	q1, [x13, x5]
	and x5, x0, x10, lsr 4
	ldr	q4, [x11, x30]
	eor3	v4.16b, v4.16b, v5.16b, v1.16b
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 4
	ldr	q6, [x15, x5]
	and x5, x0, x7, lsr 4
	ldr	q5, [x16, x5]
	eor3	v1.16b, v1.16b, v6.16b, v5.16b
	and x5, x0, x4, lsr 4
	ldr	q6, [x17, x5]
	and x5, x0, x2, lsr 4
	ldr	q5, [x18, x5]
	eor	v6.16b, v6.16b, v5.16b
	eor	v17.16b, v17.16b, v6.16b
	eor3	v17.16b, v17.16b, v4.16b, v1.16b
	and x5, x0, x24, lsr 12
	stp	q16, q17, [x1, -128]
	ldr	q1, [x12, x5]
	and x5, x0, x23, lsr 12
	ldr	q0, [x13, x5]
	and x5, x0, x10, lsr 12
	ldr	q4, [x11, x27]
	eor3	v4.16b, v4.16b, v1.16b, v0.16b
	and x27, x0, x2, lsr 36
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 12
	ldr	q5, [x15, x5]
	and x5, x0, x7, lsr 12
	ldr	q0, [x16, x5]
	eor3	v1.16b, v1.16b, v5.16b, v0.16b
	and x5, x0, x4, lsr 12
	ldr	q6, [x17, x5]
	and x5, x0, x2, lsr 12
	ldr	q5, [x18, x5]
	eor	v6.16b, v6.16b, v5.16b
	eor	v18.16b, v18.16b, v6.16b
	eor3	v18.16b, v18.16b, v4.16b, v1.16b
	and x5, x0, x26, lsr 20
	ldr	q4, [x11, x5]
	and x5, x0, x24, lsr 20
	ldr	q1, [x12, x5]
	and x5, x0, x23, lsr 20
	ldr	q0, [x13, x5]
	eor3	v4.16b, v4.16b, v1.16b, v0.16b
	and x5, x0, x10, lsr 20
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 20
	ldr	q5, [x15, x5]
	and x5, x0, x7, lsr 20
	ldr	q0, [x16, x5]
	eor3	v1.16b, v1.16b, v5.16b, v0.16b
	and x5, x0, x4, lsr 20
	ldr	q6, [x17, x5]
	and x5, x0, x2, lsr 20
	ldr	q5, [x18, x5]
	eor	v6.16b, v6.16b, v5.16b
	eor	v19.16b, v19.16b, v6.16b
	eor3	v19.16b, v19.16b, v4.16b, v1.16b
	and x5, x0, x26, lsr 28
	stp	q18, q19, [x1, -96]
	ldr	q4, [x11, x5]
	and x5, x0, x24, lsr 28
	ldr	q1, [x12, x5]
	and x5, x0, x23, lsr 28
	ldr	q0, [x13, x5]
	eor3	v4.16b, v4.16b, v1.16b, v0.16b
	and x5, x0, x10, lsr 28
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 28
	ldr	q5, [x15, x5]
	and x5, x0, x7, lsr 28
	ldr	q0, [x16, x5]
	eor3	v1.16b, v1.16b, v5.16b, v0.16b
	and x5, x0, x4, lsr 28
	ldr	q6, [x17, x5]
	and x5, x0, x2, lsr 28
	ldr	q5, [x18, x5]
	eor	v6.16b, v6.16b, v5.16b
	eor	v20.16b, v20.16b, v6.16b
	eor3	v20.16b, v20.16b, v4.16b, v1.16b
	and x5, x0, x26, lsr 36
	ldr	q4, [x11, x5]
	and x5, x0, x24, lsr 36
	ldr	q1, [x12, x5]
	and x5, x0, x23, lsr 36
	ldr	q0, [x13, x5]
	eor3	v4.16b, v4.16b, v1.16b, v0.16b
	and x5, x0, x10, lsr 36
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 36
	ldr	q5, [x15, x5]
	and x5, x0, x7, lsr 36
	ldr	q0, [x16, x5]
	eor3	v1.16b, v1.16b, v5.16b, v0.16b
	and x5, x0, x4, lsr 36
	ldr	q6, [x17, x5]
	and x5, x0, x26, lsr 44
	ldr	q5, [x18, x27]
	eor	v6.16b, v6.16b, v5.16b
	eor	v21.16b, v21.16b, v6.16b
	eor3	v21.16b, v21.16b, v4.16b, v1.16b
	stp	q20, q21, [x1, -64]
	ldr	q5, [x11, x5]
	and x5, x0, x24, lsr 44
	ldr	q6, [x12, x5]
	and x5, x0, x23, lsr 44
	ldr	q4, [x13, x5]
	eor3	v5.16b, v5.16b, v6.16b, v4.16b
	and x5, x0, x10, lsr 44
	ldr	q4, [x14, x5]
	and x5, x0, x8, lsr 44
	ldr	q7, [x15, x5]
	and x5, x0, x7, lsr 44
	ldr	q6, [x16, x5]
	eor3	v4.16b, v4.16b, v7.16b, v6.16b
	and x5, x0, x4, lsr 44
	and x24, x0, x24, lsr 52
	ldr	q7, [x17, x5]
	and x5, x0, x2, lsr 44
	ldr	q6, [x18, x5]
	eor	v7.16b, v7.16b, v6.16b
	eor	v22.16b, v22.16b, v7.16b
	eor3	v22.16b, v22.16b, v5.16b, v4.16b
	ldr	q5, [x12, x24]
	and x26, x0, x26, lsr 52
	ldr	q4, [x11, x26]
	and x23, x0, x23, lsr 52
	ldr	q1, [x13, x23]
	eor3	v4.16b, v4.16b, v5.16b, v1.16b
	and x8, x0, x8, lsr 52
	ldr	q6, [x15, x8]
	and x7, x0, x7, lsr 52
	ldr	q5, [x16, x7]
	and x10, x0, x10, lsr 52
	and x4, x0, x4, lsr 52
	ldr	q1, [x14, x10]
	eor3	v1.16b, v1.16b, v6.16b, v5.16b
	and x2, x0, x2, lsr 52
	ldr	q6, [x17, x4]
	ldr	q5, [x18, x2]
	eor	v6.16b, v6.16b, v5.16b
	eor	v23.16b, v23.16b, v6.16b
	eor3	v23.16b, v23.16b, v4.16b, v1.16b
	stp	q22, q23, [x1, -32]
	cmp	x1, x21
	bne	.Lpbv1_6
	ldp	x7, x30, [sp, 96]
	mov	x5, x20
	add	x21, x21, 2048
	mov	x20, x28
	ldp	x8, x4, [sp, 112]
	add	x7, x7, 1
	add	x30, x30, x8
	add	x4, x4, 1
	cmp	x7, x9
	bne	.Lpbv1_7
	ldp	x21, x22, [sp, 32]
	ldp	x23, x24, [sp, 48]
	ldp	x25, x26, [sp, 64]
	ldp	x27, x28, [sp, 80]
.Lpbv1_1:
	ldp	x29, x30, [sp]
	ldp	x19, x20, [sp, 16]
	add	sp, sp, 1264
	ret
.Lpbv1_18:
	sub	x1, x7, #2
	cmp	x1, x4
	ccmp	x20, x4, 0, ne
	bls	.Lpbv1_4
	add	x1, x5, 64
	mov	x2, x4
	add	x3, x1, 64
	cmp	x3, x22
	bhi	.Lpbv1_4
.Lpbv1_19:
	madd	x2, x25, x2, x1
	lsl	x1, x2, 4
	add	x2, x19, x2, lsl 4
	prfm pldl2keep, [x2]
	add	x2, x1, 64
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 128
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 192
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 256
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 320
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 384
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 448
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 512
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 576
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 640
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 704
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 768
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 832
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 896
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x1, x1, 960
	add	x1, x19, x1
	prfm pldl2keep, [x1]
	b	.Lpbv1_4
.Lpbv1_FE3915:
	.size	labinius_partials_blocks_v1, .-labinius_partials_blocks_v1

// The partial-evaluations block loop (partials_blocks.c next to this file), compiled with
// gcc-13 -O3 -mcpu=neoverse-v2+sha3 -fno-asynchronous-unwind-tables -fno-ident -fno-stack-protector -S
// and passed through gen/asm_to_global.py (local labels prefixed, .arch/.file/.ident/.cfi dropped).
	.text
	.align	2
	.p2align 5,,15
	.global	labinius_partials_blocks_orig
	.type	labinius_partials_blocks_orig, %function
labinius_partials_blocks_orig:
.Lpbv0_FB3915:
	sub	sp, sp, #1264
	mov	x11, x0
	add	x12, x0, 4096
	add	x13, x0, 8192
	stp	x29, x30, [sp]
	mov	x29, sp
	add	x14, x0, 12288
	add	x15, x0, 16384
	add	x16, x0, 20480
	add	x17, x0, 24576
	add	x18, x0, 28672
	stp	x19, x20, [sp, 16]
	mov	x0, 4080
	mov	x20, x5
	stp	x11, x12, [sp, 128]
	stp	x13, x14, [sp, 144]
	stp	x15, x16, [sp, 160]
	stp	x17, x18, [sp, 176]
	cbz	x5, .Lpbv0_1
	mov	x5, x3
	add	x30, x1, 1024
	movi	v3.16b, 0x55
	movi	v2.16b, 0x33
	mov	x3, 2
	add	x8, sp, 255
	add	x30, x30, x5, lsl 4
	stp	x21, x22, [sp, 32]
	mov	x21, x6
	mov	x22, x4
	and	x6, x8, -64
	mov	x19, x1
	add	x21, x21, 2048
	sub	x4, x3, x20
	stp	x25, x26, [sp, 64]
	lsl	x8, x2, 4
	add	x9, x20, x3
	mov	x25, x2
	mov	x7, x3
	stp	x23, x24, [sp, 48]
	stp	x27, x28, [sp, 80]
.Lpbv0_7:
	mov	x1, x5
	mov	x2, x7
	cmp	x20, x7
	bls	.Lpbv0_18
	add	x3, x1, 64
	cmp	x3, x22
	bls	.Lpbv0_19
.Lpbv0_4:
	sub	x1, x30, #1024
	mov	x3, x6
	mov	x2, x6
.Lpbv0_5:
	ldp	q4, q1, [x1]
	ldp	q16, q18, [x1, 32]
	ldp	q0, q6, [x1, 64]
	ushr	v7.16b, v4.16b, 1
	shl	v5.16b, v1.16b, 1
	shl	v21.16b, v18.16b, 1
	ushr	v19.16b, v16.16b, 1
	bit	v1.16b, v7.16b, v3.16b
	bif	v4.16b, v5.16b, v3.16b
	ldp	q7, q5, [x1, 96]
	shl	v20.16b, v6.16b, 1
	add	x1, x1, 128
	bif	v16.16b, v21.16b, v3.16b
	mov	v17.16b, v1.16b
	ushr	v1.16b, v0.16b, 1
	bif	v19.16b, v18.16b, v3.16b
	bif	v0.16b, v20.16b, v3.16b
	shl	v25.16b, v16.16b, 2
	bif	v1.16b, v6.16b, v3.16b
	shl	v23.16b, v19.16b, 2
	ushr	v21.16b, v4.16b, 2
	shl	v6.16b, v5.16b, 1
	ushr	v18.16b, v7.16b, 1
	bif	v4.16b, v25.16b, v2.16b
	bif	v21.16b, v16.16b, v2.16b
	bif	v7.16b, v6.16b, v3.16b
	ushr	v6.16b, v0.16b, 2
	mov	v16.16b, v19.16b
	bif	v18.16b, v5.16b, v3.16b
	ushr	v5.16b, v1.16b, 2
	shl	v24.16b, v7.16b, 2
	bif	v6.16b, v7.16b, v2.16b
	mov	v7.16b, v23.16b
	shl	v22.16b, v18.16b, 2
	bif	v5.16b, v18.16b, v2.16b
	bif	v0.16b, v24.16b, v2.16b
	mov	v18.16b, v4.16b
	ushr	v20.16b, v17.16b, 2
	bit	v7.16b, v17.16b, v2.16b
	bif	v1.16b, v22.16b, v2.16b
	mov	v17.16b, v21.16b
	sli	v18.16b, v0.16b, 4
	sri	v0.16b, v4.16b, 4
	mov	v4.16b, v7.16b
	bit	v16.16b, v20.16b, v2.16b
	sli	v17.16b, v6.16b, 4
	sri	v6.16b, v21.16b, 4
	sli	v4.16b, v1.16b, 4
	sri	v1.16b, v7.16b, 4
	stp	q18, q4, [x2]
	stp	q0, q1, [x2, 64]
	mov	v0.16b, v16.16b
	add	x2, x2, 128
	sli	v0.16b, v5.16b, 4
	sri	v5.16b, v16.16b, 4
	stp	q17, q0, [x2, -96]
	stp	q6, q5, [x2, -32]
	cmp	x1, x30
	bne	.Lpbv0_5
	mov	x28, x20
	sub	x1, x21, #2048
	stp	x7, x30, [sp, 96]
	mov	x20, x5
	stp	x8, x4, [sp, 112]
	.p2align 5,,15
.Lpbv0_6:
	ldp	q16, q17, [x1]
	ldp	q18, q19, [x1, 32]
	ldp	q20, q21, [x1, 64]
	ldp	q22, q23, [x1, 96]
	add	x1, x1, 128
	add	x3, x3, 8
	ldr	x26, [x3, -8]
	ubfiz x2, x26, 4, 8
	ldr	q5, [x11, x2]
	and x30, x0, x26, lsr 4
	ldr	x24, [x3, 120]
	ubfiz x2, x24, 4, 8
	ldr	q6, [x12, x2]
	and x27, x0, x26, lsr 12
	ldr	x23, [x3, 248]
	ubfiz x2, x23, 4, 8
	ldr	q4, [x13, x2]
	eor3	v5.16b, v5.16b, v6.16b, v4.16b
	ldr	x10, [x3, 376]
	ubfiz x2, x10, 4, 8
	ldr	q4, [x14, x2]
	ldr	x8, [x3, 504]
	ubfiz x2, x8, 4, 8
	ldr	q7, [x15, x2]
	ldr	x7, [x3, 632]
	ubfiz x2, x7, 4, 8
	ldr	q6, [x16, x2]
	eor3	v4.16b, v4.16b, v7.16b, v6.16b
	ldr	x4, [x3, 760]
	ubfiz x2, x4, 4, 8
	ldr	q7, [x17, x2]
	ldr	x2, [x3, 888]
	ubfiz x5, x2, 4, 8
	ldr	q6, [x18, x5]
	eor3	v16.16b, v16.16b, v7.16b, v6.16b
	eor3	v16.16b, v16.16b, v5.16b, v4.16b
	and x5, x0, x24, lsr 4
	ldr	q5, [x12, x5]
	and x5, x0, x23, lsr 4
	ldr	q1, [x13, x5]
	and x5, x0, x10, lsr 4
	ldr	q4, [x11, x30]
	eor3	v4.16b, v4.16b, v5.16b, v1.16b
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 4
	ldr	q6, [x15, x5]
	and x5, x0, x7, lsr 4
	ldr	q5, [x16, x5]
	eor3	v1.16b, v1.16b, v6.16b, v5.16b
	and x5, x0, x4, lsr 4
	ldr	q6, [x17, x5]
	and x5, x0, x2, lsr 4
	ldr	q5, [x18, x5]
	eor3	v17.16b, v17.16b, v6.16b, v5.16b
	eor3	v17.16b, v17.16b, v4.16b, v1.16b
	and x5, x0, x24, lsr 12
	stp	q16, q17, [x1, -128]
	ldr	q1, [x12, x5]
	and x5, x0, x23, lsr 12
	ldr	q0, [x13, x5]
	and x5, x0, x10, lsr 12
	ldr	q4, [x11, x27]
	eor3	v4.16b, v4.16b, v1.16b, v0.16b
	and x27, x0, x2, lsr 36
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 12
	ldr	q5, [x15, x5]
	and x5, x0, x7, lsr 12
	ldr	q0, [x16, x5]
	eor3	v1.16b, v1.16b, v5.16b, v0.16b
	and x5, x0, x4, lsr 12
	ldr	q6, [x17, x5]
	and x5, x0, x2, lsr 12
	ldr	q5, [x18, x5]
	eor3	v18.16b, v18.16b, v6.16b, v5.16b
	eor3	v18.16b, v18.16b, v4.16b, v1.16b
	and x5, x0, x26, lsr 20
	ldr	q4, [x11, x5]
	and x5, x0, x24, lsr 20
	ldr	q1, [x12, x5]
	and x5, x0, x23, lsr 20
	ldr	q0, [x13, x5]
	eor3	v4.16b, v4.16b, v1.16b, v0.16b
	and x5, x0, x10, lsr 20
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 20
	ldr	q5, [x15, x5]
	and x5, x0, x7, lsr 20
	ldr	q0, [x16, x5]
	eor3	v1.16b, v1.16b, v5.16b, v0.16b
	and x5, x0, x4, lsr 20
	ldr	q6, [x17, x5]
	and x5, x0, x2, lsr 20
	ldr	q5, [x18, x5]
	eor3	v19.16b, v19.16b, v6.16b, v5.16b
	eor3	v19.16b, v19.16b, v4.16b, v1.16b
	and x5, x0, x26, lsr 28
	stp	q18, q19, [x1, -96]
	ldr	q4, [x11, x5]
	and x5, x0, x24, lsr 28
	ldr	q1, [x12, x5]
	and x5, x0, x23, lsr 28
	ldr	q0, [x13, x5]
	eor3	v4.16b, v4.16b, v1.16b, v0.16b
	and x5, x0, x10, lsr 28
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 28
	ldr	q5, [x15, x5]
	and x5, x0, x7, lsr 28
	ldr	q0, [x16, x5]
	eor3	v1.16b, v1.16b, v5.16b, v0.16b
	and x5, x0, x4, lsr 28
	ldr	q6, [x17, x5]
	and x5, x0, x2, lsr 28
	ldr	q5, [x18, x5]
	eor3	v20.16b, v20.16b, v6.16b, v5.16b
	eor3	v20.16b, v20.16b, v4.16b, v1.16b
	and x5, x0, x26, lsr 36
	ldr	q4, [x11, x5]
	and x5, x0, x24, lsr 36
	ldr	q1, [x12, x5]
	and x5, x0, x23, lsr 36
	ldr	q0, [x13, x5]
	eor3	v4.16b, v4.16b, v1.16b, v0.16b
	and x5, x0, x10, lsr 36
	ldr	q1, [x14, x5]
	and x5, x0, x8, lsr 36
	ldr	q5, [x15, x5]
	and x5, x0, x7, lsr 36
	ldr	q0, [x16, x5]
	eor3	v1.16b, v1.16b, v5.16b, v0.16b
	and x5, x0, x4, lsr 36
	ldr	q6, [x17, x5]
	and x5, x0, x26, lsr 44
	ldr	q5, [x18, x27]
	eor3	v21.16b, v21.16b, v6.16b, v5.16b
	eor3	v21.16b, v21.16b, v4.16b, v1.16b
	stp	q20, q21, [x1, -64]
	ldr	q5, [x11, x5]
	and x5, x0, x24, lsr 44
	ldr	q6, [x12, x5]
	and x5, x0, x23, lsr 44
	ldr	q4, [x13, x5]
	eor3	v5.16b, v5.16b, v6.16b, v4.16b
	and x5, x0, x10, lsr 44
	ldr	q4, [x14, x5]
	and x5, x0, x8, lsr 44
	ldr	q7, [x15, x5]
	and x5, x0, x7, lsr 44
	ldr	q6, [x16, x5]
	eor3	v4.16b, v4.16b, v7.16b, v6.16b
	and x5, x0, x4, lsr 44
	and x24, x0, x24, lsr 52
	ldr	q7, [x17, x5]
	and x5, x0, x2, lsr 44
	ldr	q6, [x18, x5]
	eor3	v22.16b, v22.16b, v7.16b, v6.16b
	eor3	v22.16b, v22.16b, v5.16b, v4.16b
	ldr	q5, [x12, x24]
	and x26, x0, x26, lsr 52
	ldr	q4, [x11, x26]
	and x23, x0, x23, lsr 52
	ldr	q1, [x13, x23]
	eor3	v4.16b, v4.16b, v5.16b, v1.16b
	and x8, x0, x8, lsr 52
	ldr	q6, [x15, x8]
	and x7, x0, x7, lsr 52
	ldr	q5, [x16, x7]
	and x10, x0, x10, lsr 52
	and x4, x0, x4, lsr 52
	ldr	q1, [x14, x10]
	eor3	v1.16b, v1.16b, v6.16b, v5.16b
	and x2, x0, x2, lsr 52
	ldr	q6, [x17, x4]
	ldr	q5, [x18, x2]
	eor3	v23.16b, v23.16b, v6.16b, v5.16b
	eor3	v23.16b, v23.16b, v4.16b, v1.16b
	stp	q22, q23, [x1, -32]
	cmp	x1, x21
	bne	.Lpbv0_6
	ldp	x7, x30, [sp, 96]
	mov	x5, x20
	add	x21, x21, 2048
	mov	x20, x28
	ldp	x8, x4, [sp, 112]
	add	x7, x7, 1
	add	x30, x30, x8
	add	x4, x4, 1
	cmp	x7, x9
	bne	.Lpbv0_7
	ldp	x21, x22, [sp, 32]
	ldp	x23, x24, [sp, 48]
	ldp	x25, x26, [sp, 64]
	ldp	x27, x28, [sp, 80]
.Lpbv0_1:
	ldp	x29, x30, [sp]
	ldp	x19, x20, [sp, 16]
	add	sp, sp, 1264
	ret
.Lpbv0_18:
	sub	x1, x7, #2
	cmp	x1, x4
	ccmp	x20, x4, 0, ne
	bls	.Lpbv0_4
	add	x1, x5, 64
	mov	x2, x4
	add	x3, x1, 64
	cmp	x3, x22
	bhi	.Lpbv0_4
.Lpbv0_19:
	madd	x2, x25, x2, x1
	lsl	x1, x2, 4
	add	x2, x19, x2, lsl 4
	prfm pldl2keep, [x2]
	add	x2, x1, 64
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 128
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 192
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 256
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 320
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 384
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 448
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 512
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 576
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 640
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 704
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 768
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 832
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x2, x1, 896
	add	x2, x19, x2
	prfm pldl2keep, [x2]
	add	x1, x1, 960
	add	x1, x19, x1
	prfm pldl2keep, [x1]
	b	.Lpbv0_4
.Lpbv0_FE3915:
	.size	labinius_partials_blocks_orig, .-labinius_partials_blocks_orig
