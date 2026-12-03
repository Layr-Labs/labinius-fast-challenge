	.text
	.globl	clang24dev_scalar               // -- Begin function clang24dev_scalar
	.p2align	2
	.type	clang24dev_scalar,@function
.p2align 6
clang24dev_scalar:                      // @clang24dev_scalar
// %bb.0:
	mov	x9, #42857                      // =0xa769
	ptrue	p0.d
	mov	w8, #5184                       // =0x1440
	movk	x9, #28483, lsl #16
	movk	x9, #48951, lsl #32
	movk	x9, #3451, lsl #48
	mov	z0.d, x9
	mov	w9, #9721                       // =0x25f9
	mov	z1.d, x9
	mov	w9, #4860                       // =0x12fc
	mov	z2.d, x9
	mov	w9, #55815                      // =0xda07
	mov	z3.d, x9
	mov	x9, #-4860                      // =0xffffffffffffed04
	mov	z4.d, x9
	.p2align	5, , 16
.LBB0_1:                                // =>This Inner Loop Header: Depth=1
	ldp	q16, q7, [x0, #32]
	ldp	q6, q5, [x0], #64
	smulh	z17.d, z16.d, z0.d
	asr	z18.d, z17.d, #9
	usra	z18.d, z17.d, #63
	mls	z16.d, p0/m, z18.d, z1.d
	smulh	z17.d, z7.d, z0.d
	asr	z18.d, z17.d, #9
	usra	z18.d, z17.d, #63
	smulh	z17.d, z6.d, z0.d
	cmpgt	p5.d, p0/z, z16.d, z2.d
	cmpgt	p2.d, p0/z, z4.d, z16.d
	mls	z7.d, p0/m, z18.d, z1.d
	asr	z18.d, z17.d, #9
	add	z16.d, p5/m, z16.d, z3.d
	usra	z18.d, z17.d, #63
	smulh	z17.d, z5.d, z0.d
	add	z16.d, p2/m, z16.d, z1.d
	mls	z6.d, p0/m, z18.d, z1.d
	cmpgt	p4.d, p0/z, z7.d, z2.d
	cmpgt	p5.d, p0/z, z4.d, z7.d
	asr	z18.d, z17.d, #9
	add	z7.d, p4/m, z7.d, z3.d
	usra	z18.d, z17.d, #63
	add	z7.d, p5/m, z7.d, z1.d
	cmpgt	p3.d, p0/z, z6.d, z2.d
	cmpgt	p4.d, p0/z, z4.d, z6.d
	uzp1	z7.s, z16.s, z7.s
	mls	z5.d, p0/m, z18.d, z1.d
	add	z6.d, p3/m, z6.d, z3.d
	add	z6.d, p4/m, z6.d, z1.d
	cmpgt	p1.d, p0/z, z5.d, z2.d
	cmpgt	p3.d, p0/z, z4.d, z5.d
	subs	x8, x8, #8
	add	z5.d, p1/m, z5.d, z3.d
	add	z5.d, p3/m, z5.d, z1.d
	uzp1	z5.s, z6.s, z5.s
	uzp1	z5.h, z5.h, z7.h
	str	z5, [x1]
	add	x1, x1, #16
	b.ne	.LBB0_1
// %bb.2:
	ret
.Lfunc_end0:
	.size	clang24dev_scalar, .Lfunc_end0-clang24dev_scalar
                                        // -- End function
	.section	".note.GNU-stack","",@progbits
