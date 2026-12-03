	.text
	.globl	clang18_scalar                  // -- Begin function clang18_scalar
	.p2align	4
	.type	clang18_scalar,@function
.p2align 6
clang18_scalar:                         // @clang18_scalar
// %bb.0:
	mov	w9, #9721                       // =0x25f9
	ptrue	p0.d
	mov	x8, #-10368                     // =0xffffffffffffd780
	dup	v0.2d, x9
	mov	w9, #4860                       // =0x12fc
	dup	v1.2d, x9
	mov	w9, #55815                      // =0xda07
	dup	v2.2d, x9
	mov	x9, #-4860                      // =0xffffffffffffed04
	dup	v3.2d, x9
	.p2align	5, , 16
.LBB0_1:                                // =>This Inner Loop Header: Depth=1
	ldp	q4, q5, [x0, #32]
	ldp	q6, q7, [x0], #64
	movprfx	z16, z7
	sdiv	z16.d, p0/m, z16.d, z0.d
	add	x9, x1, x8
	adds	x8, x8, #16
	mls	z7.d, p0/m, z16.d, z0.d
	movprfx	z16, z6
	sdiv	z16.d, p0/m, z16.d, z0.d
	mls	z6.d, p0/m, z16.d, z0.d
	movprfx	z16, z5
	sdiv	z16.d, p0/m, z16.d, z0.d
	mls	z5.d, p0/m, z16.d, z0.d
	movprfx	z16, z4
	sdiv	z16.d, p0/m, z16.d, z0.d
	mls	z4.d, p0/m, z16.d, z0.d
	cmgt	v19.2d, v7.2d, v1.2d
	cmgt	v20.2d, v3.2d, v7.2d
	cmgt	v16.2d, v4.2d, v1.2d
	cmgt	v17.2d, v5.2d, v1.2d
	cmgt	v18.2d, v6.2d, v1.2d
	and	v19.16b, v19.16b, v2.16b
	and	v18.16b, v18.16b, v2.16b
	and	v17.16b, v17.16b, v2.16b
	and	v16.16b, v16.16b, v2.16b
	add	v7.2d, v19.2d, v7.2d
	and	v19.16b, v20.16b, v0.16b
	add	v16.2d, v16.2d, v4.2d
	add	v17.2d, v17.2d, v5.2d
	add	v18.2d, v18.2d, v6.2d
	cmgt	v6.2d, v3.2d, v6.2d
	cmgt	v5.2d, v3.2d, v5.2d
	cmgt	v4.2d, v3.2d, v4.2d
	add	v7.2d, v7.2d, v19.2d
	and	v4.16b, v4.16b, v0.16b
	and	v5.16b, v5.16b, v0.16b
	and	v6.16b, v6.16b, v0.16b
	add	v6.2d, v18.2d, v6.2d
	add	v5.2d, v17.2d, v5.2d
	add	v4.2d, v16.2d, v4.2d
	uzp1	v4.4s, v4.4s, v5.4s
	uzp1	v5.4s, v6.4s, v7.4s
	uzp1	v4.8h, v5.8h, v4.8h
	str	q4, [x9, #10368]
	b.ne	.LBB0_1
// %bb.2:
	ret
.Lfunc_end0:
	.size	clang18_scalar, .Lfunc_end0-clang18_scalar
                                        // -- End function
	.section	".note.GNU-stack","",@progbits
