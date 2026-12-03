	.text
	.globl	clang24dev_packed               // -- Begin function clang24dev_packed
	.p2align	2
	.type	clang24dev_packed,@function
.p2align 6
clang24dev_packed:                      // @clang24dev_packed
// %bb.0:
	mov	x10, #34639                     // =0x874f
	add	x8, x0, #32
	mov	x9, #-8                         // =0xfffffffffffffff8
	movk	x10, #28382, lsl #16
	movk	x10, #63358, lsl #32
	movk	x10, #16154, lsl #48
	dup	v0.2d, x10
	mov	w10, #55815                     // =0xda07
	dup	v1.8h, w10
	.p2align	5, , 16
.LBB0_1:                                // =>This Inner Loop Header: Depth=1
	ldp	q2, q3, [x8, #-32]
	add	x9, x9, #8
	lsr	x10, x9, #3
	uzp1	v7.4s, v2.4s, v3.4s
	ldp	q4, q5, [x8], #64
	uzp1	v6.4s, v4.4s, v5.4s
	scvtf	v2.2d, v2.2d
	scvtf	v3.2d, v3.2d
	scvtf	v4.2d, v4.2d
	scvtf	v5.2d, v5.2d
	uzp1	v6.8h, v7.8h, v6.8h
	fmul	v2.2d, v2.2d, v0.2d
	fmul	v3.2d, v3.2d, v0.2d
	fmul	v4.2d, v4.2d, v0.2d
	fmul	v5.2d, v5.2d, v0.2d
	fcvtns	v2.2d, v2.2d
	fcvtns	v3.2d, v3.2d
	fcvtns	v4.2d, v4.2d
	fcvtns	v5.2d, v5.2d
	uzp1	v4.4s, v4.4s, v5.4s
	uzp1	v2.4s, v2.4s, v3.4s
	uzp1	v2.8h, v2.8h, v4.8h
	mla	v6.8h, v2.8h, v1.8h
	str	q6, [x1], #16
	cmp	x10, #647
	b.lo	.LBB0_1
// %bb.2:
	ret
.Lfunc_end0:
	.size	clang24dev_packed, .Lfunc_end0-clang24dev_packed
                                        // -- End function
	.section	".note.GNU-stack","",@progbits
