// Neoverse-V2 PASS=10 (40 KiB LUT) partial-evaluations block loop:
// pure EOR3 (5/vec), ubfiz + unscaled ldr q, interleaved ldr x, immediate prfm pldl2strm,
// and 4x add v,x,x in .pat (replacing V13-only shl #1 with 4-pipe V0123 add).
	.arch_extension sha3
	.text
	.align	2
	.p2align 5,,15
	.global	labinius_partials_blocks_v1
	.type	labinius_partials_blocks_v1, %function
labinius_partials_blocks_v1:
	sub	sp, sp, #1536
	stp	x29, x30, [sp, #0]
	mov	x29, sp
	stp	x19, x20, [sp, #16]
	stp	x21, x22, [sp, #32]
	stp	x23, x24, [sp, #48]
	stp	x25, x26, [sp, #64]
	stp	x27, x28, [sp, #80]
	cbz	x5, .Lp10_done
	stp	x1, x2, [sp, #96]
	stp	x3, x4, [sp, #112]
	lsl	x8, x2, #4
	stp	x5, x8, [sp, #128]
	add	x9, x1, x3, lsl #4
	stp	x9, xzr, [sp, #144]
	add	x10, sp, #255
	and	x10, x10, #-64
	stp	x6, x10, [sp, #160]
	mov	x11, x0
	add	x12, x11, #4096
	add	x13, x12, #4096
	add	x14, x13, #4096
	add	x15, x14, #4096
	add	x16, x15, #4096
	add	x17, x16, #4096
	add	x18, x17, #4096
	add	x19, x18, #4096
	add	x20, x19, #4096
	mov	x0, #4080
	movi	v3.16b, #0x55
	movi	v2.16b, #0x33
	.p2align 4,,15
.Lp10_block:
	ldr	x7, [sp, #152]
	ldr	x8, [sp, #128]
	add	x2, x7, #2
	ldp	x3, x4, [sp, #112]
	cmp	x2, x8
	b.lo	.Lp10_pf_same
	sub	x2, x2, x8
	add	x3, x3, #80
	cmp	x2, x8
	b.hs	.Lp10_nopf
	cmp	x2, x7
	b.eq	.Lp10_nopf
.Lp10_pf_same:
	add	x5, x3, #80
	cmp	x5, x4
	b.hi	.Lp10_nopf
	ldp	x1, x6, [sp, #96]
	madd	x2, x2, x6, x3
	add	x2, x1, x2, lsl #4
	prfm	pldl2strm, [x2]
	prfm	pldl2strm, [x2, #64]
	prfm	pldl2strm, [x2, #128]
	prfm	pldl2strm, [x2, #192]
	prfm	pldl2strm, [x2, #256]
	prfm	pldl2strm, [x2, #320]
	prfm	pldl2strm, [x2, #384]
	prfm	pldl2strm, [x2, #448]
	prfm	pldl2strm, [x2, #512]
	prfm	pldl2strm, [x2, #576]
	prfm	pldl2strm, [x2, #640]
	prfm	pldl2strm, [x2, #704]
	prfm	pldl2strm, [x2, #768]
	prfm	pldl2strm, [x2, #832]
	prfm	pldl2strm, [x2, #896]
	prfm	pldl2strm, [x2, #960]
	prfm	pldl2strm, [x2, #1024]
	prfm	pldl2strm, [x2, #1088]
	prfm	pldl2strm, [x2, #1152]
	prfm	pldl2strm, [x2, #1216]
.Lp10_nopf:
	ldr	x1, [sp, #144]
	ldr	x2, [sp, #168]
	add	x4, x1, #1280
	.p2align 4,,15
.Lp10_pat:
	ldp	q4, q1, [x1]
	ldp	q16, q18, [x1, #32]
	ldp	q0, q6, [x1, #64]
	ushr	v7.16b, v4.16b, #1
	add	v5.16b, v1.16b, v1.16b
	add	v21.16b, v18.16b, v18.16b
	ushr	v19.16b, v16.16b, #1
	bit	v1.16b, v7.16b, v3.16b
	bif	v4.16b, v5.16b, v3.16b
	ldp	q7, q5, [x1, #96]
	add	v20.16b, v6.16b, v6.16b
	add	x1, x1, #128
	bif	v16.16b, v21.16b, v3.16b
	mov	v17.16b, v1.16b
	ushr	v1.16b, v0.16b, #1
	bif	v19.16b, v18.16b, v3.16b
	bif	v0.16b, v20.16b, v3.16b
	shl	v25.16b, v16.16b, #2
	bif	v1.16b, v6.16b, v3.16b
	shl	v23.16b, v19.16b, #2
	ushr	v21.16b, v4.16b, #2
	add	v6.16b, v5.16b, v5.16b
	ushr	v18.16b, v7.16b, #1
	bif	v4.16b, v25.16b, v2.16b
	bif	v21.16b, v16.16b, v2.16b
	bif	v7.16b, v6.16b, v3.16b
	ushr	v6.16b, v0.16b, #2
	mov	v16.16b, v19.16b
	bif	v18.16b, v5.16b, v3.16b
	ushr	v5.16b, v1.16b, #2
	shl	v24.16b, v7.16b, #2
	bif	v6.16b, v7.16b, v2.16b
	mov	v7.16b, v23.16b
	shl	v22.16b, v18.16b, #2
	bif	v5.16b, v18.16b, v2.16b
	bif	v0.16b, v24.16b, v2.16b
	mov	v18.16b, v4.16b
	ushr	v20.16b, v17.16b, #2
	bit	v7.16b, v17.16b, v2.16b
	bif	v1.16b, v22.16b, v2.16b
	mov	v17.16b, v21.16b
	sli	v18.16b, v0.16b, #4
	sri	v0.16b, v4.16b, #4
	mov	v4.16b, v7.16b
	bit	v16.16b, v20.16b, v2.16b
	sli	v17.16b, v6.16b, #4
	sri	v6.16b, v21.16b, #4
	sli	v4.16b, v1.16b, #4
	sri	v1.16b, v7.16b, #4
	stp	q18, q4, [x2]
	stp	q0, q1, [x2, #64]
	mov	v0.16b, v16.16b
	add	x2, x2, #128
	sli	v0.16b, v5.16b, #4
	sri	v5.16b, v16.16b, #4
	stp	q17, q0, [x2, #-96]
	stp	q6, q5, [x2, #-32]
	cmp	x1, x4
	b.ne	.Lp10_pat
	ldp	x1, x3, [sp, #160]
	add	x6, x1, #2048
	.p2align 5,,15
.Lp10_look:
	ldp	q16, q17, [x1]
	ldp	q18, q19, [x1, #32]
	ldp	q20, q21, [x1, #64]
	ldp	q22, q23, [x1, #96]
	add	x1, x1, #128
	ldr	x2, [x3]
	ldr	x4, [x3, #128]
	ubfiz	x5, x2, #4, #8
	ldr	x7, [x3, #256]
	ubfiz	x30, x4, #4, #8
	ldr	q4, [x11, x5]
	ldr	x8, [x3, #384]
	ubfiz	x5, x7, #4, #8
	ldr	q0, [x12, x30]
	ldr	x9, [x3, #512]
	ubfiz	x30, x8, #4, #8
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	ldr	x10, [x3, #640]
	ubfiz	x5, x9, #4, #8
	ldr	q5, [x14, x30]
	ldr	x23, [x3, #768]
	ubfiz	x30, x10, #4, #8
	ldr	q0, [x15, x5]
	ldr	x24, [x3, #896]
	ubfiz	x5, x23, #4, #8
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	ldr	x25, [x3, #1024]
	ubfiz	x30, x24, #4, #8
	ldr	q6, [x17, x5]
	ldr	x26, [x3, #1152]
	add	x3, x3, #8
	ubfiz	x5, x25, #4, #8
	ldr	q0, [x18, x30]
	ubfiz	x30, x26, #4, #8
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #4
	ldr	q7, [x20, x30]
	eor3	v16.16b, v16.16b, v7.16b, v4.16b
	eor3	v16.16b, v16.16b, v5.16b, v6.16b
	and	x30, x0, x4, lsr #4
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #4
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #4
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #4
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #4
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #4
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #4
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #4
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #4
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #12
	ldr	q7, [x20, x30]
	eor3	v17.16b, v17.16b, v7.16b, v4.16b
	eor3	v17.16b, v17.16b, v5.16b, v6.16b
	stp	q16, q17, [x1, #-128]
	and	x30, x0, x4, lsr #12
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #12
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #12
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #12
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #12
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #12
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #12
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #12
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #12
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #20
	ldr	q7, [x20, x30]
	eor3	v18.16b, v18.16b, v7.16b, v4.16b
	eor3	v18.16b, v18.16b, v5.16b, v6.16b
	and	x30, x0, x4, lsr #20
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #20
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #20
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #20
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #20
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #20
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #20
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #20
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #20
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #28
	ldr	q7, [x20, x30]
	eor3	v19.16b, v19.16b, v7.16b, v4.16b
	eor3	v19.16b, v19.16b, v5.16b, v6.16b
	stp	q18, q19, [x1, #-96]
	and	x30, x0, x4, lsr #28
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #28
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #28
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #28
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #28
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #28
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #28
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #28
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #28
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #36
	ldr	q7, [x20, x30]
	eor3	v20.16b, v20.16b, v7.16b, v4.16b
	eor3	v20.16b, v20.16b, v5.16b, v6.16b
	and	x30, x0, x4, lsr #36
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #36
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #36
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #36
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #36
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #36
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #36
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #36
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #36
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #44
	ldr	q7, [x20, x30]
	eor3	v21.16b, v21.16b, v7.16b, v4.16b
	eor3	v21.16b, v21.16b, v5.16b, v6.16b
	stp	q20, q21, [x1, #-64]
	and	x30, x0, x4, lsr #44
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #44
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #44
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #44
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #44
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #44
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #44
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #44
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #44
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #52
	ldr	q7, [x20, x30]
	eor3	v22.16b, v22.16b, v7.16b, v4.16b
	eor3	v22.16b, v22.16b, v5.16b, v6.16b
	and	x30, x0, x4, lsr #52
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #52
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #52
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #52
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #52
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #52
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #52
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #52
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #52
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	ldr	q7, [x20, x30]
	eor3	v23.16b, v23.16b, v7.16b, v4.16b
	eor3	v23.16b, v23.16b, v5.16b, v6.16b
	stp	q22, q23, [x1, #-32]
	cmp	x1, x6
	b.ne	.Lp10_look
	str	x1, [sp, #160]
	ldp	x4, x5, [sp, #128]
	ldp	x2, x3, [sp, #144]
	add	x2, x2, x5
	add	x3, x3, #1
	stp	x2, x3, [sp, #144]
	cmp	x3, x4
	b.lo	.Lp10_block
.Lp10_done:
	ldp	x27, x28, [sp, #80]
	ldp	x25, x26, [sp, #64]
	ldp	x23, x24, [sp, #48]
	ldp	x21, x22, [sp, #32]
	ldp	x19, x20, [sp, #16]
	ldp	x29, x30, [sp, #0]
	add	sp, sp, #1536
	ret
	.size	labinius_partials_blocks_v1, .-labinius_partials_blocks_v1

// R35 clean PASS=10 pure-EOR3 partials_blocks: reg-kept block state (x21/x22/x27/x28),
// 4-mov .Lp10_pat with post-indexed ldp/stp, post-indexed .Lp10_look, .p2align 6.
	.align	2
	.p2align 6
	.global	labinius_partials_blocks_v1_r35
	.type	labinius_partials_blocks_v1_r35, %function
labinius_partials_blocks_v1_r35:
	sub	sp, sp, #1536
	stp	x29, x30, [sp, #0]
	mov	x29, sp
	stp	x19, x20, [sp, #16]
	stp	x21, x22, [sp, #32]
	stp	x23, x24, [sp, #48]
	stp	x25, x26, [sp, #64]
	stp	x27, x28, [sp, #80]
	cbz	x5, .Lr35_done
	stp	x1, x2, [sp, #96]
	stp	x3, x4, [sp, #112]
	lsl	x8, x2, #4
	stp	x5, x8, [sp, #128]
	add	x21, x1, x3, lsl #4
	mov	x22, xzr
	mov	x27, x6
	add	x28, sp, #255
	and	x28, x28, #-64
	mov	x11, x0
	add	x12, x11, #4096
	add	x13, x12, #4096
	add	x14, x13, #4096
	add	x15, x14, #4096
	add	x16, x15, #4096
	add	x17, x16, #4096
	add	x18, x17, #4096
	add	x19, x18, #4096
	add	x20, x19, #4096
	mov	x0, #4080
	movi	v3.16b, #0x55
	movi	v2.16b, #0x33
	.p2align 6
.Lr35_block:
	ldr	x8, [sp, #128]
	add	x2, x22, #2
	ldp	x3, x4, [sp, #112]
	cmp	x2, x8
	b.lo	.Lr35_pf_same
	sub	x2, x2, x8
	add	x3, x3, #80
	cmp	x2, x8
	b.hs	.Lr35_nopf
	cmp	x2, x22
	b.eq	.Lr35_nopf
.Lr35_pf_same:
	add	x5, x3, #80
	cmp	x5, x4
	b.hi	.Lr35_nopf
	ldp	x1, x6, [sp, #96]
	madd	x2, x2, x6, x3
	add	x2, x1, x2, lsl #4
	prfm	pldl2strm, [x2]
	prfm	pldl2strm, [x2, #64]
	prfm	pldl2strm, [x2, #128]
	prfm	pldl2strm, [x2, #192]
	prfm	pldl2strm, [x2, #256]
	prfm	pldl2strm, [x2, #320]
	prfm	pldl2strm, [x2, #384]
	prfm	pldl2strm, [x2, #448]
	prfm	pldl2strm, [x2, #512]
	prfm	pldl2strm, [x2, #576]
	prfm	pldl2strm, [x2, #640]
	prfm	pldl2strm, [x2, #704]
	prfm	pldl2strm, [x2, #768]
	prfm	pldl2strm, [x2, #832]
	prfm	pldl2strm, [x2, #896]
	prfm	pldl2strm, [x2, #960]
	prfm	pldl2strm, [x2, #1024]
	prfm	pldl2strm, [x2, #1088]
	prfm	pldl2strm, [x2, #1152]
	prfm	pldl2strm, [x2, #1216]
.Lr35_nopf:
	mov	x1, x21
	mov	x2, x28
	add	x4, x1, #1280
	.p2align 6
.Lr35_pat:
	ldp	q4, q5, [x1], #128
	ldp	q6, q7, [x1, #-96]
	ldp	q20, q21, [x1, #-64]
	ldp	q22, q23, [x1, #-32]
	add	v24.16b, v5.16b, v5.16b
	ushr	v25.16b, v4.16b, #1
	add	v26.16b, v7.16b, v7.16b
	ushr	v27.16b, v6.16b, #1
	bit	v24.16b, v4.16b, v3.16b
	bif	v25.16b, v5.16b, v3.16b
	bit	v26.16b, v6.16b, v3.16b
	bif	v27.16b, v7.16b, v3.16b
	add	v16.16b, v21.16b, v21.16b
	ushr	v17.16b, v20.16b, #1
	add	v18.16b, v23.16b, v23.16b
	ushr	v19.16b, v22.16b, #1
	bit	v16.16b, v20.16b, v3.16b
	bif	v17.16b, v21.16b, v3.16b
	bit	v18.16b, v22.16b, v3.16b
	bif	v19.16b, v23.16b, v3.16b
	shl	v4.16b, v26.16b, #2
	ushr	v6.16b, v24.16b, #2
	shl	v5.16b, v27.16b, #2
	ushr	v7.16b, v25.16b, #2
	bit	v4.16b, v24.16b, v2.16b
	bif	v6.16b, v26.16b, v2.16b
	bit	v5.16b, v25.16b, v2.16b
	bif	v7.16b, v27.16b, v2.16b
	shl	v20.16b, v18.16b, #2
	ushr	v22.16b, v16.16b, #2
	shl	v21.16b, v19.16b, #2
	ushr	v23.16b, v17.16b, #2
	bit	v20.16b, v16.16b, v2.16b
	bif	v22.16b, v18.16b, v2.16b
	bit	v21.16b, v17.16b, v2.16b
	bif	v23.16b, v19.16b, v2.16b
	mov	v24.16b, v4.16b
	mov	v25.16b, v5.16b
	mov	v26.16b, v6.16b
	mov	v27.16b, v7.16b
	sli	v24.16b, v20.16b, #4
	sri	v20.16b, v4.16b, #4
	sli	v25.16b, v21.16b, #4
	sri	v21.16b, v5.16b, #4
	sli	v26.16b, v22.16b, #4
	sri	v22.16b, v6.16b, #4
	sli	v27.16b, v23.16b, #4
	sri	v23.16b, v7.16b, #4
	stp	q24, q25, [x2], #128
	stp	q26, q27, [x2, #-96]
	stp	q20, q21, [x2, #-64]
	stp	q22, q23, [x2, #-32]
	cmp	x1, x4
	b.ne	.Lr35_pat
	mov	x1, x27
	mov	x3, x28
	add	x6, x1, #2048
	.p2align 6
.Lr35_look:
	ldp	q16, q17, [x1], #128
	ldp	q18, q19, [x1, #-96]
	ldp	q20, q21, [x1, #-64]
	ldp	q22, q23, [x1, #-32]
	ldr	x2, [x3], #8
	ldr	x4, [x3, #120]
	ubfiz	x5, x2, #4, #8
	ldr	x7, [x3, #248]
	ubfiz	x30, x4, #4, #8
	ldr	q4, [x11, x5]
	ldr	x8, [x3, #376]
	ubfiz	x5, x7, #4, #8
	ldr	q0, [x12, x30]
	ldr	x9, [x3, #504]
	ubfiz	x30, x8, #4, #8
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	ldr	x10, [x3, #632]
	ubfiz	x5, x9, #4, #8
	ldr	q5, [x14, x30]
	ldr	x23, [x3, #760]
	ubfiz	x30, x10, #4, #8
	ldr	q0, [x15, x5]
	ldr	x24, [x3, #888]
	ubfiz	x5, x23, #4, #8
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	ldr	x25, [x3, #1016]
	ubfiz	x30, x24, #4, #8
	ldr	q6, [x17, x5]
	ldr	x26, [x3, #1144]
	ubfiz	x5, x25, #4, #8
	ldr	q0, [x18, x30]
	ubfiz	x30, x26, #4, #8
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #4
	ldr	q7, [x20, x30]
	eor3	v16.16b, v16.16b, v7.16b, v4.16b
	eor3	v16.16b, v16.16b, v5.16b, v6.16b
	and	x30, x0, x4, lsr #4
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #4
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #4
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #4
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #4
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #4
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #4
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #4
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #4
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #12
	ldr	q7, [x20, x30]
	eor3	v17.16b, v17.16b, v7.16b, v4.16b
	eor3	v17.16b, v17.16b, v5.16b, v6.16b
	stp	q16, q17, [x1, #-128]
	and	x30, x0, x4, lsr #12
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #12
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #12
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #12
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #12
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #12
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #12
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #12
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #12
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #20
	ldr	q7, [x20, x30]
	eor3	v18.16b, v18.16b, v7.16b, v4.16b
	eor3	v18.16b, v18.16b, v5.16b, v6.16b
	and	x30, x0, x4, lsr #20
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #20
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #20
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #20
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #20
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #20
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #20
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #20
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #20
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #28
	ldr	q7, [x20, x30]
	eor3	v19.16b, v19.16b, v7.16b, v4.16b
	eor3	v19.16b, v19.16b, v5.16b, v6.16b
	stp	q18, q19, [x1, #-96]
	and	x30, x0, x4, lsr #28
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #28
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #28
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #28
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #28
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #28
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #28
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #28
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #28
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #36
	ldr	q7, [x20, x30]
	eor3	v20.16b, v20.16b, v7.16b, v4.16b
	eor3	v20.16b, v20.16b, v5.16b, v6.16b
	and	x30, x0, x4, lsr #36
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #36
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #36
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #36
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #36
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #36
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #36
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #36
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #36
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #44
	ldr	q7, [x20, x30]
	eor3	v21.16b, v21.16b, v7.16b, v4.16b
	eor3	v21.16b, v21.16b, v5.16b, v6.16b
	stp	q20, q21, [x1, #-64]
	and	x30, x0, x4, lsr #44
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #44
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #44
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #44
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #44
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #44
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #44
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #44
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #44
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	and	x5, x0, x2, lsr #52
	ldr	q7, [x20, x30]
	eor3	v22.16b, v22.16b, v7.16b, v4.16b
	eor3	v22.16b, v22.16b, v5.16b, v6.16b
	and	x30, x0, x4, lsr #52
	ldr	q4, [x11, x5]
	and	x5, x0, x7, lsr #52
	ldr	q0, [x12, x30]
	and	x30, x0, x8, lsr #52
	ldr	q1, [x13, x5]
	eor3	v4.16b, v4.16b, v0.16b, v1.16b
	and	x5, x0, x9, lsr #52
	ldr	q5, [x14, x30]
	and	x30, x0, x10, lsr #52
	ldr	q0, [x15, x5]
	and	x5, x0, x23, lsr #52
	ldr	q1, [x16, x30]
	eor3	v5.16b, v5.16b, v0.16b, v1.16b
	and	x30, x0, x24, lsr #52
	ldr	q6, [x17, x5]
	and	x5, x0, x25, lsr #52
	ldr	q0, [x18, x30]
	and	x30, x0, x26, lsr #52
	ldr	q1, [x19, x5]
	eor3	v6.16b, v6.16b, v0.16b, v1.16b
	ldr	q7, [x20, x30]
	eor3	v23.16b, v23.16b, v7.16b, v4.16b
	eor3	v23.16b, v23.16b, v5.16b, v6.16b
	stp	q22, q23, [x1, #-32]
	cmp	x1, x6
	b.ne	.Lr35_look
	mov	x27, x1
	ldp	x4, x5, [sp, #128]
	add	x21, x21, x5
	add	x22, x22, #1
	cmp	x22, x4
	b.lo	.Lr35_block
.Lr35_done:
	ldp	x27, x28, [sp, #80]
	ldp	x25, x26, [sp, #64]
	ldp	x23, x24, [sp, #48]
	ldp	x21, x22, [sp, #32]
	ldp	x19, x20, [sp, #16]
	ldp	x29, x30, [sp, #0]
	add	sp, sp, #1536
	ret
	.size	labinius_partials_blocks_v1_r35, .-labinius_partials_blocks_v1_r35
