	.text
	.globl	clang18_neon                    // -- Begin function clang18_neon
	.p2align	4
	.type	clang18_neon,@function
.p2align 6
clang18_neon:                           // @clang18_neon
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
	ldp	q4, q5, [x8], #64
	add	x9, x9, #8
	lsr	x10, x9, #3
	cmp	x10, #647
	scvtf	v6.2d, v2.2d
	fmul	v6.2d, v6.2d, v0.2d
	fcvtns	v6.2d, v6.2d
	xtn	v6.2s, v6.2d
	smlsl	v2.2d, v6.2s, v1.2s
	scvtf	v6.2d, v3.2d
	fmul	v6.2d, v6.2d, v0.2d
	fcvtns	v6.2d, v6.2d
	xtn	v6.2s, v6.2d
	smlsl	v3.2d, v6.2s, v1.2s
	scvtf	v6.2d, v4.2d
	fmul	v6.2d, v6.2d, v0.2d
	uzp1	v2.4s, v2.4s, v3.4s
	fcvtns	v6.2d, v6.2d
	xtn	v6.2s, v6.2d
	smlsl	v4.2d, v6.2s, v1.2s
	scvtf	v6.2d, v5.2d
	fmul	v6.2d, v6.2d, v0.2d
	fcvtns	v6.2d, v6.2d
	xtn	v6.2s, v6.2d
	smlsl	v5.2d, v6.2s, v1.2s
	uzp1	v3.4s, v4.4s, v5.4s
	uzp1	v2.8h, v2.8h, v3.8h
	str	q2, [x1], #16
	b.lo	.LBB0_1
// %bb.2:
	ret
.Lfunc_end0:
	.size	clang18_neon, .Lfunc_end0-clang18_neon
                                        // -- End function
	.section	".note.GNU-stack","",@progbits
