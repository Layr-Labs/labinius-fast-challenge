	.text
	.globl	clang24dev_neon                 // -- Begin function clang24dev_neon
	.p2align	2
	.type	clang24dev_neon,@function
.p2align 6
clang24dev_neon:                        // @clang24dev_neon
// %bb.0:
	mov	x10, #34639                     // =0x874f
	add	x8, x0, #32
	mov	x9, #-8                         // =0xfffffffffffffff8
	movk	x10, #28382, lsl #16
	movk	x10, #63358, lsl #32
	movk	x10, #16154, lsl #48
	dup	v0.2d, x10
	mov	w10, #9721                      // =0x25f9
	dup	v1.2s, w10
	.p2align	5, , 16
.LBB0_1:                                // =>This Inner Loop Header: Depth=1
	ldp	q2, q3, [x8, #-32]
	add	x9, x9, #8
	lsr	x10, x9, #3
	scvtf	v7.2d, v3.2d
	ldp	q4, q5, [x8], #64
	scvtf	v17.2d, v5.2d
	scvtf	v6.2d, v2.2d
	scvtf	v16.2d, v4.2d
	fmul	v7.2d, v7.2d, v0.2d
	fmul	v17.2d, v17.2d, v0.2d
	fmul	v6.2d, v6.2d, v0.2d
	fmul	v16.2d, v16.2d, v0.2d
	fcvtns	v7.2d, v7.2d
	fcvtns	v17.2d, v17.2d
	fcvtns	v6.2d, v6.2d
	fcvtns	v16.2d, v16.2d
	xtn	v7.2s, v7.2d
	xtn	v17.2s, v17.2d
	xtn	v6.2s, v6.2d
	xtn	v16.2s, v16.2d
	smlsl	v3.2d, v7.2s, v1.2s
	smlsl	v5.2d, v17.2s, v1.2s
	smlsl	v2.2d, v6.2s, v1.2s
	smlsl	v4.2d, v16.2s, v1.2s
	uzp1	v4.4s, v4.4s, v5.4s
	uzp1	v2.4s, v2.4s, v3.4s
	uzp1	v2.8h, v2.8h, v4.8h
	str	q2, [x1], #16
	cmp	x10, #647
	b.lo	.LBB0_1
// %bb.2:
	ret
.Lfunc_end0:
	.size	clang24dev_neon, .Lfunc_end0-clang24dev_neon
                                        // -- End function
	.section	".note.GNU-stack","",@progbits
