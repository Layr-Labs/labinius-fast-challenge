	.arch_extension sha3
	.text
	.align	2
	.p2align 6
	.global	labinius_fold_pass_h5_half
	.type	labinius_fold_pass_h5_half, %function
labinius_fold_pass_h5_half:
	stp	d8, d9, [sp, #-128]!
	stp	d10, d11, [sp, #16]
	stp	d12, d13, [sp, #32]
	stp	d14, d15, [sp, #48]
	stp	x19, x20, [sp, #64]
	stp	x21, x22, [sp, #80]
	str	x23, [sp, #96]
	cbz	x7, .Ldone
	.p2align 5
.Lquad:
	mov	x10, x0
	add	x11, x0, #16
	ldr	x8, [x3], #8
	and	x9, x8, #0xffff
	ubfx	x16, x8, #16, #16
	sub	x16, x16, x9
	lsr	x16, x16, #3
	add	x15, x1, x9, lsl #1
	ubfx	x9, x8, #32, #16
	lsr	x19, x8, #48
	sub	x19, x19, x9
	lsr	x19, x19, #3
	add	x9, x2, x9, lsl #1
	str	x9, [sp, #104]
	ldp	q0, q1, [x5, #0]
	ldp	q2, q3, [x5, #32]
	ldp	q4, q5, [x5, #64]
	ldp	q6, q7, [x5, #96]
	ldp	q8, q9, [x5, #128]
	ldp	q10, q11, [x5, #160]
	movi	v12.16b, #0
	movi	v13.16b, #0
	movi	v14.16b, #0
	movi	v15.16b, #0
	movi	v16.16b, #0
	movi	v17.16b, #0
	mov	w21, #0
	mov	x17, x4
	lsr	x22, x16, #3
	and	x20, x16, #7
	cbz	x22, .Lpos_rem
	ldp	x14, x16, [x15], #128
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	.p2align 5
.Lpos_64:
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-112]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v30.16b
	eor3	v6.16b, v6.16b, v19.16b, v31.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-96]
	bit	v30.16b, v20.16b, v0.16b
	bit	v31.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v30.16b, v18.16b
	eor	v19.16b, v31.16b, v19.16b
	bit	v30.16b, v1.16b, v18.16b
	bit	v31.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v26.16b
	eor3	v6.16b, v6.16b, v23.16b, v27.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v26.16b, v20.16b, v0.16b
	bit	v27.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v26.16b, v22.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v26.16b, v1.16b, v22.16b
	bit	v27.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v26.16b, v30.16b, v26.16b
	eor	v27.16b, v31.16b, v27.16b
	bit	v30.16b, v2.16b, v26.16b
	bit	v31.16b, v8.16b, v27.16b
	eor	v2.16b, v2.16b, v26.16b
	eor	v8.16b, v8.16b, v27.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v30.16b, v3.16b, v28.16b
	bit	v31.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v28.16b
	eor3	v6.16b, v6.16b, v19.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-80]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v26.16b
	eor3	v6.16b, v6.16b, v19.16b, v27.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-64]
	bit	v26.16b, v20.16b, v0.16b
	bit	v27.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v26.16b, v18.16b
	eor	v19.16b, v27.16b, v19.16b
	bit	v26.16b, v1.16b, v18.16b
	bit	v27.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v26.16b, v24.16b
	eor	v25.16b, v27.16b, v25.16b
	bit	v26.16b, v2.16b, v24.16b
	bit	v27.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	eor	v28.16b, v26.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v26.16b, v3.16b, v28.16b
	bit	v27.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	eor	v30.16b, v26.16b, v30.16b
	eor	v31.16b, v27.16b, v31.16b
	bit	v26.16b, v4.16b, v30.16b
	bit	v27.16b, v10.16b, v31.16b
	eor	v4.16b, v4.16b, v30.16b
	eor	v10.16b, v10.16b, v31.16b
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v28.16b
	eor3	v6.16b, v6.16b, v19.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-48]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v30.16b
	eor3	v6.16b, v6.16b, v19.16b, v31.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-32]
	bit	v30.16b, v20.16b, v0.16b
	bit	v31.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v30.16b, v18.16b
	eor	v19.16b, v31.16b, v19.16b
	bit	v30.16b, v1.16b, v18.16b
	bit	v31.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v30.16b, v24.16b
	eor	v25.16b, v31.16b, v25.16b
	bit	v30.16b, v2.16b, v24.16b
	bit	v31.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v30.16b, v3.16b, v28.16b
	bit	v31.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v28.16b
	eor3	v6.16b, v6.16b, v19.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-16]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v24.16b
	eor3	v6.16b, v6.16b, v19.16b, v25.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	cmp	x22, #1
	csel	x23, x15, x17, hi
	ldp	x14, x16, [x23]
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v24.16b, v18.16b
	eor	v19.16b, v25.16b, v19.16b
	bit	v24.16b, v1.16b, v18.16b
	bit	v25.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q18, [x10, x13]
	ldr	q19, [x11, x13]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v20.16b
	eor3	v6.16b, v6.16b, v23.16b, v21.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v20.16b, v18.16b, v0.16b
	bit	v21.16b, v19.16b, v6.16b
	eor3	v0.16b, v0.16b, v18.16b, v22.16b
	eor3	v6.16b, v6.16b, v19.16b, v23.16b
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v20.16b, v22.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v20.16b, v1.16b, v22.16b
	bit	v21.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v20.16b, v24.16b, v20.16b
	eor	v21.16b, v25.16b, v21.16b
	bit	v24.16b, v2.16b, v20.16b
	bit	v25.16b, v8.16b, v21.16b
	eor	v2.16b, v2.16b, v20.16b
	eor	v8.16b, v8.16b, v21.16b
	eor	v28.16b, v24.16b, v28.16b
	eor	v29.16b, v25.16b, v29.16b
	bit	v24.16b, v3.16b, v28.16b
	bit	v25.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	eor	v30.16b, v24.16b, v30.16b
	eor	v31.16b, v25.16b, v31.16b
	bit	v24.16b, v4.16b, v30.16b
	bit	v25.16b, v10.16b, v31.16b
	eor	v4.16b, v4.16b, v30.16b
	eor	v10.16b, v10.16b, v31.16b
	eor	v26.16b, v24.16b, v26.16b
	eor	v27.16b, v25.16b, v27.16b
	bit	v24.16b, v5.16b, v26.16b
	bit	v25.16b, v11.16b, v27.16b
	eor	v5.16b, v5.16b, v26.16b
	eor	v11.16b, v11.16b, v27.16b
	and	v18.16b, v12.16b, v24.16b
	and	v19.16b, v15.16b, v25.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v15.16b, v15.16b, v25.16b
	and	v20.16b, v13.16b, v18.16b
	and	v21.16b, v16.16b, v19.16b
	eor	v13.16b, v13.16b, v18.16b
	eor	v16.16b, v16.16b, v19.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	add	w21, w21, #1
	cmp	w21, #7
	b.eq	.Lpos_64_flush
.Lpos_64_next:
	subs	x22, x22, #1
	b.eq	.Lpos_rem
	add	x15, x15, #128
	b	.Lpos_64
.Lpos_rem:
	movi	v26.16b, #0
	movi	v27.16b, #0
	tbz	x20, #2, .Lpos_rem16
	ldp	x14, x16, [x15], #64
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-48]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v30.16b
	eor3	v6.16b, v6.16b, v19.16b, v31.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-32]
	bit	v30.16b, v20.16b, v0.16b
	bit	v31.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v30.16b, v18.16b
	eor	v19.16b, v31.16b, v19.16b
	bit	v30.16b, v1.16b, v18.16b
	bit	v31.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v30.16b, v24.16b
	eor	v25.16b, v31.16b, v25.16b
	bit	v30.16b, v2.16b, v24.16b
	bit	v31.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v30.16b, v3.16b, v28.16b
	bit	v31.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v28.16b
	eor3	v6.16b, v6.16b, v19.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-16]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v24.16b
	eor3	v6.16b, v6.16b, v19.16b, v25.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v24.16b, v18.16b
	eor	v19.16b, v25.16b, v19.16b
	bit	v24.16b, v1.16b, v18.16b
	bit	v25.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q18, [x10, x13]
	ldr	q19, [x11, x13]
	eor3	v0.16b, v0.16b, v22.16b, v20.16b
	eor3	v6.16b, v6.16b, v23.16b, v21.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v20.16b, v18.16b, v0.16b
	bit	v21.16b, v19.16b, v6.16b
	eor3	v0.16b, v0.16b, v18.16b, v22.16b
	eor3	v6.16b, v6.16b, v19.16b, v23.16b
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v20.16b, v22.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v20.16b, v1.16b, v22.16b
	bit	v21.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v20.16b, v24.16b, v20.16b
	eor	v21.16b, v25.16b, v21.16b
	bit	v24.16b, v2.16b, v20.16b
	bit	v25.16b, v8.16b, v21.16b
	eor	v2.16b, v2.16b, v20.16b
	eor	v8.16b, v8.16b, v21.16b
	eor	v28.16b, v24.16b, v28.16b
	eor	v29.16b, v25.16b, v29.16b
	bit	v24.16b, v3.16b, v28.16b
	bit	v25.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	eor	v30.16b, v24.16b, v30.16b
	eor	v31.16b, v25.16b, v31.16b
	bit	v24.16b, v4.16b, v30.16b
	bit	v25.16b, v10.16b, v31.16b
	eor	v4.16b, v4.16b, v30.16b
	eor	v10.16b, v10.16b, v31.16b
	and	v22.16b, v5.16b, v24.16b
	and	v23.16b, v11.16b, v25.16b
	eor	v5.16b, v5.16b, v24.16b
	eor	v11.16b, v11.16b, v25.16b
	orr	v26.16b, v26.16b, v22.16b
	orr	v27.16b, v27.16b, v23.16b
.Lpos_rem16:
	tbz	x20, #1, .Lpos_rem8
	ldp	x14, x16, [x15], #32
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-16]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v24.16b
	eor3	v6.16b, v6.16b, v19.16b, v25.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v24.16b, v18.16b
	eor	v19.16b, v25.16b, v19.16b
	bit	v24.16b, v1.16b, v18.16b
	bit	v25.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q18, [x10, x13]
	ldr	q19, [x11, x13]
	eor3	v0.16b, v0.16b, v22.16b, v20.16b
	eor3	v6.16b, v6.16b, v23.16b, v21.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v20.16b, v18.16b, v0.16b
	bit	v21.16b, v19.16b, v6.16b
	eor3	v0.16b, v0.16b, v18.16b, v22.16b
	eor3	v6.16b, v6.16b, v19.16b, v23.16b
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v20.16b, v22.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v20.16b, v1.16b, v22.16b
	bit	v21.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v20.16b, v24.16b, v20.16b
	eor	v21.16b, v25.16b, v21.16b
	bit	v24.16b, v2.16b, v20.16b
	bit	v25.16b, v8.16b, v21.16b
	eor	v2.16b, v2.16b, v20.16b
	eor	v8.16b, v8.16b, v21.16b
	eor	v28.16b, v24.16b, v28.16b
	eor	v29.16b, v25.16b, v29.16b
	bit	v24.16b, v3.16b, v28.16b
	bit	v25.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	and	v22.16b, v4.16b, v24.16b
	and	v23.16b, v10.16b, v25.16b
	eor	v4.16b, v4.16b, v24.16b
	eor	v10.16b, v10.16b, v25.16b
	and	v24.16b, v5.16b, v22.16b
	and	v25.16b, v11.16b, v23.16b
	eor	v5.16b, v5.16b, v22.16b
	eor	v11.16b, v11.16b, v23.16b
	orr	v26.16b, v26.16b, v24.16b
	orr	v27.16b, v27.16b, v25.16b
.Lpos_rem8:
	tbz	x20, #0, .Lpos_tail
	ldp	x14, x16, [x15], #16
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	and	v22.16b, v3.16b, v28.16b
	and	v23.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	and	v24.16b, v4.16b, v22.16b
	and	v25.16b, v10.16b, v23.16b
	eor	v4.16b, v4.16b, v22.16b
	eor	v10.16b, v10.16b, v23.16b
	and	v22.16b, v5.16b, v24.16b
	and	v23.16b, v11.16b, v25.16b
	eor	v5.16b, v5.16b, v24.16b
	eor	v11.16b, v11.16b, v25.16b
	orr	v26.16b, v26.16b, v22.16b
	orr	v27.16b, v27.16b, v23.16b
.Lpos_tail:
	ldp	x14, x16, [x17]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	and	v22.16b, v3.16b, v28.16b
	and	v23.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	and	v24.16b, v4.16b, v22.16b
	and	v25.16b, v10.16b, v23.16b
	eor	v4.16b, v4.16b, v22.16b
	eor	v10.16b, v10.16b, v23.16b
	and	v22.16b, v5.16b, v24.16b
	and	v23.16b, v11.16b, v25.16b
	eor	v5.16b, v5.16b, v24.16b
	eor	v11.16b, v11.16b, v25.16b
	orr	v26.16b, v26.16b, v22.16b
	orr	v27.16b, v27.16b, v23.16b
	and	v18.16b, v12.16b, v26.16b
	and	v19.16b, v15.16b, v27.16b
	eor	v12.16b, v12.16b, v26.16b
	eor	v15.16b, v15.16b, v27.16b
	and	v20.16b, v13.16b, v18.16b
	and	v21.16b, v16.16b, v19.16b
	eor	v13.16b, v13.16b, v18.16b
	eor	v16.16b, v16.16b, v19.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	add	w21, w21, #1
	cmp	w21, #7
	b.eq	.Lpos_rem_flush
.Lpos_done:
	mvn	v0.16b, v0.16b
	mvn	v1.16b, v1.16b
	mvn	v2.16b, v2.16b
	mvn	v3.16b, v3.16b
	mvn	v4.16b, v4.16b
	mvn	v5.16b, v5.16b
	mvn	v6.16b, v6.16b
	mvn	v7.16b, v7.16b
	mvn	v8.16b, v8.16b
	mvn	v9.16b, v9.16b
	mvn	v10.16b, v10.16b
	mvn	v11.16b, v11.16b
	ldr	x15, [sp, #104]
	mov	x16, x19
	add	x17, x4, #16
	lsr	x22, x16, #3
	and	x20, x16, #7
	cbz	x22, .Lneg_rem
	ldp	x14, x16, [x15], #128
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	.p2align 5
.Lneg_64:
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-112]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v30.16b
	eor3	v6.16b, v6.16b, v19.16b, v31.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-96]
	bit	v30.16b, v20.16b, v0.16b
	bit	v31.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v30.16b, v18.16b
	eor	v19.16b, v31.16b, v19.16b
	bit	v30.16b, v1.16b, v18.16b
	bit	v31.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v26.16b
	eor3	v6.16b, v6.16b, v23.16b, v27.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v26.16b, v20.16b, v0.16b
	bit	v27.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v26.16b, v22.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v26.16b, v1.16b, v22.16b
	bit	v27.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v26.16b, v30.16b, v26.16b
	eor	v27.16b, v31.16b, v27.16b
	bit	v30.16b, v2.16b, v26.16b
	bit	v31.16b, v8.16b, v27.16b
	eor	v2.16b, v2.16b, v26.16b
	eor	v8.16b, v8.16b, v27.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v30.16b, v3.16b, v28.16b
	bit	v31.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v28.16b
	eor3	v6.16b, v6.16b, v19.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-80]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v26.16b
	eor3	v6.16b, v6.16b, v19.16b, v27.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-64]
	bit	v26.16b, v20.16b, v0.16b
	bit	v27.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v26.16b, v18.16b
	eor	v19.16b, v27.16b, v19.16b
	bit	v26.16b, v1.16b, v18.16b
	bit	v27.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v26.16b, v24.16b
	eor	v25.16b, v27.16b, v25.16b
	bit	v26.16b, v2.16b, v24.16b
	bit	v27.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	eor	v28.16b, v26.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v26.16b, v3.16b, v28.16b
	bit	v27.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	eor	v30.16b, v26.16b, v30.16b
	eor	v31.16b, v27.16b, v31.16b
	bit	v26.16b, v4.16b, v30.16b
	bit	v27.16b, v10.16b, v31.16b
	eor	v4.16b, v4.16b, v30.16b
	eor	v10.16b, v10.16b, v31.16b
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v28.16b
	eor3	v6.16b, v6.16b, v19.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-48]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v30.16b
	eor3	v6.16b, v6.16b, v19.16b, v31.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-32]
	bit	v30.16b, v20.16b, v0.16b
	bit	v31.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v30.16b, v18.16b
	eor	v19.16b, v31.16b, v19.16b
	bit	v30.16b, v1.16b, v18.16b
	bit	v31.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v30.16b, v24.16b
	eor	v25.16b, v31.16b, v25.16b
	bit	v30.16b, v2.16b, v24.16b
	bit	v31.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v30.16b, v3.16b, v28.16b
	bit	v31.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v28.16b
	eor3	v6.16b, v6.16b, v19.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-16]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v24.16b
	eor3	v6.16b, v6.16b, v19.16b, v25.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	cmp	x22, #1
	csel	x23, x15, x17, hi
	ldp	x14, x16, [x23]
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v24.16b, v18.16b
	eor	v19.16b, v25.16b, v19.16b
	bit	v24.16b, v1.16b, v18.16b
	bit	v25.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q18, [x10, x13]
	ldr	q19, [x11, x13]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v20.16b
	eor3	v6.16b, v6.16b, v23.16b, v21.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v20.16b, v18.16b, v0.16b
	bit	v21.16b, v19.16b, v6.16b
	eor3	v0.16b, v0.16b, v18.16b, v22.16b
	eor3	v6.16b, v6.16b, v19.16b, v23.16b
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v20.16b, v22.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v20.16b, v1.16b, v22.16b
	bit	v21.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v20.16b, v24.16b, v20.16b
	eor	v21.16b, v25.16b, v21.16b
	bit	v24.16b, v2.16b, v20.16b
	bit	v25.16b, v8.16b, v21.16b
	eor	v2.16b, v2.16b, v20.16b
	eor	v8.16b, v8.16b, v21.16b
	eor	v28.16b, v24.16b, v28.16b
	eor	v29.16b, v25.16b, v29.16b
	bit	v24.16b, v3.16b, v28.16b
	bit	v25.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	eor	v30.16b, v24.16b, v30.16b
	eor	v31.16b, v25.16b, v31.16b
	bit	v24.16b, v4.16b, v30.16b
	bit	v25.16b, v10.16b, v31.16b
	eor	v4.16b, v4.16b, v30.16b
	eor	v10.16b, v10.16b, v31.16b
	eor	v26.16b, v24.16b, v26.16b
	eor	v27.16b, v25.16b, v27.16b
	bit	v24.16b, v5.16b, v26.16b
	bit	v25.16b, v11.16b, v27.16b
	eor	v5.16b, v5.16b, v26.16b
	eor	v11.16b, v11.16b, v27.16b
	mvn	v24.16b, v24.16b
	mvn	v25.16b, v25.16b
	and	v18.16b, v12.16b, v24.16b
	and	v19.16b, v15.16b, v25.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v15.16b, v15.16b, v25.16b
	and	v20.16b, v13.16b, v18.16b
	and	v21.16b, v16.16b, v19.16b
	eor	v13.16b, v13.16b, v18.16b
	eor	v16.16b, v16.16b, v19.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	add	w21, w21, #1
	cmp	w21, #7
	b.eq	.Lneg_64_flush
.Lneg_64_next:
	subs	x22, x22, #1
	b.eq	.Lneg_rem
	add	x15, x15, #128
	b	.Lneg_64
.Lneg_rem:
	movi	v26.16b, #0
	movi	v27.16b, #0
	tbz	x20, #2, .Lneg_rem16
	ldp	x14, x16, [x15], #64
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-48]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v30.16b
	eor3	v6.16b, v6.16b, v19.16b, v31.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-32]
	bit	v30.16b, v20.16b, v0.16b
	bit	v31.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v30.16b, v18.16b
	eor	v19.16b, v31.16b, v19.16b
	bit	v30.16b, v1.16b, v18.16b
	bit	v31.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v30.16b, v24.16b
	eor	v25.16b, v31.16b, v25.16b
	bit	v30.16b, v2.16b, v24.16b
	bit	v31.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v30.16b, v3.16b, v28.16b
	bit	v31.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v28.16b
	eor3	v6.16b, v6.16b, v19.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-16]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v24.16b
	eor3	v6.16b, v6.16b, v19.16b, v25.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v24.16b, v18.16b
	eor	v19.16b, v25.16b, v19.16b
	bit	v24.16b, v1.16b, v18.16b
	bit	v25.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q18, [x10, x13]
	ldr	q19, [x11, x13]
	eor3	v0.16b, v0.16b, v22.16b, v20.16b
	eor3	v6.16b, v6.16b, v23.16b, v21.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v20.16b, v18.16b, v0.16b
	bit	v21.16b, v19.16b, v6.16b
	eor3	v0.16b, v0.16b, v18.16b, v22.16b
	eor3	v6.16b, v6.16b, v19.16b, v23.16b
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v20.16b, v22.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v20.16b, v1.16b, v22.16b
	bit	v21.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v20.16b, v24.16b, v20.16b
	eor	v21.16b, v25.16b, v21.16b
	bit	v24.16b, v2.16b, v20.16b
	bit	v25.16b, v8.16b, v21.16b
	eor	v2.16b, v2.16b, v20.16b
	eor	v8.16b, v8.16b, v21.16b
	eor	v28.16b, v24.16b, v28.16b
	eor	v29.16b, v25.16b, v29.16b
	bit	v24.16b, v3.16b, v28.16b
	bit	v25.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	eor	v30.16b, v24.16b, v30.16b
	eor	v31.16b, v25.16b, v31.16b
	bit	v24.16b, v4.16b, v30.16b
	bit	v25.16b, v10.16b, v31.16b
	eor	v4.16b, v4.16b, v30.16b
	eor	v10.16b, v10.16b, v31.16b
	and	v22.16b, v5.16b, v24.16b
	and	v23.16b, v11.16b, v25.16b
	eor	v5.16b, v5.16b, v24.16b
	eor	v11.16b, v11.16b, v25.16b
	orr	v26.16b, v26.16b, v22.16b
	orr	v27.16b, v27.16b, v23.16b
.Lneg_rem16:
	tbz	x20, #1, .Lneg_rem8
	ldp	x14, x16, [x15], #32
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	ldp	x14, x16, [x15, #-16]
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor3	v0.16b, v0.16b, v18.16b, v24.16b
	eor3	v6.16b, v6.16b, v19.16b, v25.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v24.16b, v18.16b
	eor	v19.16b, v25.16b, v19.16b
	bit	v24.16b, v1.16b, v18.16b
	bit	v25.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q18, [x10, x13]
	ldr	q19, [x11, x13]
	eor3	v0.16b, v0.16b, v22.16b, v20.16b
	eor3	v6.16b, v6.16b, v23.16b, v21.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v20.16b, v18.16b, v0.16b
	bit	v21.16b, v19.16b, v6.16b
	eor3	v0.16b, v0.16b, v18.16b, v22.16b
	eor3	v6.16b, v6.16b, v19.16b, v23.16b
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v20.16b, v22.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v20.16b, v1.16b, v22.16b
	bit	v21.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v20.16b, v24.16b, v20.16b
	eor	v21.16b, v25.16b, v21.16b
	bit	v24.16b, v2.16b, v20.16b
	bit	v25.16b, v8.16b, v21.16b
	eor	v2.16b, v2.16b, v20.16b
	eor	v8.16b, v8.16b, v21.16b
	eor	v28.16b, v24.16b, v28.16b
	eor	v29.16b, v25.16b, v29.16b
	bit	v24.16b, v3.16b, v28.16b
	bit	v25.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	and	v22.16b, v4.16b, v24.16b
	and	v23.16b, v10.16b, v25.16b
	eor	v4.16b, v4.16b, v24.16b
	eor	v10.16b, v10.16b, v25.16b
	and	v24.16b, v5.16b, v22.16b
	and	v25.16b, v11.16b, v23.16b
	eor	v5.16b, v5.16b, v22.16b
	eor	v11.16b, v11.16b, v23.16b
	orr	v26.16b, v26.16b, v24.16b
	orr	v27.16b, v27.16b, v25.16b
.Lneg_rem8:
	tbz	x20, #0, .Lneg_tail
	ldp	x14, x16, [x15], #16
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	and	v22.16b, v3.16b, v28.16b
	and	v23.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	and	v24.16b, v4.16b, v22.16b
	and	v25.16b, v10.16b, v23.16b
	eor	v4.16b, v4.16b, v22.16b
	eor	v10.16b, v10.16b, v23.16b
	and	v22.16b, v5.16b, v24.16b
	and	v23.16b, v11.16b, v25.16b
	eor	v5.16b, v5.16b, v24.16b
	eor	v11.16b, v11.16b, v25.16b
	orr	v26.16b, v26.16b, v22.16b
	orr	v27.16b, v27.16b, v23.16b
.Lneg_tail:
	ldp	x14, x16, [x17]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	and	x12, x16, #0xffff
	ubfx	x13, x16, #16, #16
	eor	v0.16b, v0.16b, v28.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q18, [x10, x8]
	ldr	q19, [x11, x8]
	ubfx	x8, x16, #32, #16
	lsr	x9, x16, #48
	bit	v28.16b, v20.16b, v0.16b
	bit	v29.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v18.16b
	eor3	v6.16b, v6.16b, v21.16b, v19.16b
	bit	v18.16b, v22.16b, v0.16b
	bit	v19.16b, v23.16b, v6.16b
	eor	v18.16b, v28.16b, v18.16b
	eor	v19.16b, v29.16b, v19.16b
	bit	v28.16b, v1.16b, v18.16b
	bit	v29.16b, v7.16b, v19.16b
	eor	v1.16b, v1.16b, v18.16b
	eor	v7.16b, v7.16b, v19.16b
	ldr	q24, [x10, x12]
	ldr	q25, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q21, [x11, x13]
	ldr	q18, [x10, x9]
	ldr	q19, [x11, x9]
	eor3	v0.16b, v0.16b, v22.16b, v24.16b
	eor3	v6.16b, v6.16b, v23.16b, v25.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	bit	v24.16b, v20.16b, v0.16b
	bit	v25.16b, v21.16b, v6.16b
	eor3	v0.16b, v0.16b, v20.16b, v22.16b
	eor3	v6.16b, v6.16b, v21.16b, v23.16b
	bit	v22.16b, v18.16b, v0.16b
	bit	v23.16b, v19.16b, v6.16b
	eor	v0.16b, v0.16b, v18.16b
	eor	v6.16b, v6.16b, v19.16b
	eor	v22.16b, v24.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v24.16b, v1.16b, v22.16b
	bit	v25.16b, v7.16b, v23.16b
	eor	v1.16b, v1.16b, v22.16b
	eor	v7.16b, v7.16b, v23.16b
	eor	v24.16b, v28.16b, v24.16b
	eor	v25.16b, v29.16b, v25.16b
	bit	v28.16b, v2.16b, v24.16b
	bit	v29.16b, v8.16b, v25.16b
	eor	v2.16b, v2.16b, v24.16b
	eor	v8.16b, v8.16b, v25.16b
	and	v22.16b, v3.16b, v28.16b
	and	v23.16b, v9.16b, v29.16b
	eor	v3.16b, v3.16b, v28.16b
	eor	v9.16b, v9.16b, v29.16b
	and	v24.16b, v4.16b, v22.16b
	and	v25.16b, v10.16b, v23.16b
	eor	v4.16b, v4.16b, v22.16b
	eor	v10.16b, v10.16b, v23.16b
	and	v22.16b, v5.16b, v24.16b
	and	v23.16b, v11.16b, v25.16b
	eor	v5.16b, v5.16b, v24.16b
	eor	v11.16b, v11.16b, v25.16b
	orr	v26.16b, v26.16b, v22.16b
	orr	v27.16b, v27.16b, v23.16b
	mov	x22, #7
	sub	x22, x22, x20
	tbz	x22, #0, .Lneg_pad1
	mov	v20.16b, v3.16b
	mov	v21.16b, v9.16b
	mvn	v3.16b, v3.16b
	mvn	v9.16b, v9.16b
	and	v22.16b, v4.16b, v20.16b
	and	v23.16b, v10.16b, v21.16b
	eor	v4.16b, v4.16b, v20.16b
	eor	v10.16b, v10.16b, v21.16b
	and	v20.16b, v5.16b, v22.16b
	and	v21.16b, v11.16b, v23.16b
	eor	v5.16b, v5.16b, v22.16b
	eor	v11.16b, v11.16b, v23.16b
	orr	v26.16b, v26.16b, v20.16b
	orr	v27.16b, v27.16b, v21.16b
.Lneg_pad1:
	tbz	x22, #1, .Lneg_pad2
	mov	v20.16b, v4.16b
	mov	v21.16b, v10.16b
	mvn	v4.16b, v4.16b
	mvn	v10.16b, v10.16b
	and	v22.16b, v5.16b, v20.16b
	and	v23.16b, v11.16b, v21.16b
	eor	v5.16b, v5.16b, v20.16b
	eor	v11.16b, v11.16b, v21.16b
	orr	v26.16b, v26.16b, v22.16b
	orr	v27.16b, v27.16b, v23.16b
.Lneg_pad2:
	tbz	x22, #2, .Lneg_pad_done
	orr	v26.16b, v26.16b, v5.16b
	orr	v27.16b, v27.16b, v11.16b
	mvn	v5.16b, v5.16b
	mvn	v11.16b, v11.16b
.Lneg_pad_done:
	mvn	v26.16b, v26.16b
	mvn	v27.16b, v27.16b
	and	v18.16b, v12.16b, v26.16b
	and	v19.16b, v15.16b, v27.16b
	eor	v12.16b, v12.16b, v26.16b
	eor	v15.16b, v15.16b, v27.16b
	and	v20.16b, v13.16b, v18.16b
	and	v21.16b, v16.16b, v19.16b
	eor	v13.16b, v13.16b, v18.16b
	eor	v16.16b, v16.16b, v19.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	add	w21, w21, #1
	cmp	w21, #7
	b.eq	.Lneg_rem_flush
.Lneg_done:
	mvn	v0.16b, v0.16b
	mvn	v1.16b, v1.16b
	mvn	v2.16b, v2.16b
	mvn	v3.16b, v3.16b
	mvn	v4.16b, v4.16b
	mvn	v5.16b, v5.16b
	mvn	v6.16b, v6.16b
	mvn	v7.16b, v7.16b
	mvn	v8.16b, v8.16b
	mvn	v9.16b, v9.16b
	mvn	v10.16b, v10.16b
	mvn	v11.16b, v11.16b
	stp	q0, q1, [x5, #0]
	stp	q2, q3, [x5, #32]
	stp	q4, q5, [x5, #64]
	stp	q6, q7, [x5, #96]
	stp	q8, q9, [x5, #128]
	stp	q10, q11, [x5, #160]
	add	x5, x5, #192
	ldp	q18, q19, [x6, #0]
	ldp	q20, q21, [x6, #32]
	ldp	q22, q23, [x6, #64]
	ldp	q24, q25, [x6, #96]
	ldp	q26, q27, [x6, #128]
	and	v28.16b, v18.16b, v12.16b
	and	v29.16b, v23.16b, v15.16b
	eor	v18.16b, v18.16b, v12.16b
	eor	v23.16b, v23.16b, v15.16b
	eor	v30.16b, v19.16b, v13.16b
	eor	v31.16b, v24.16b, v16.16b
	bit	v19.16b, v28.16b, v30.16b
	bit	v24.16b, v29.16b, v31.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	stp	q18, q28, [x6, #0]
	eor	v30.16b, v20.16b, v14.16b
	eor	v31.16b, v25.16b, v17.16b
	bit	v20.16b, v19.16b, v30.16b
	bit	v25.16b, v24.16b, v31.16b
	eor	v19.16b, v30.16b, v19.16b
	eor	v24.16b, v31.16b, v24.16b
	and	v30.16b, v21.16b, v20.16b
	and	v31.16b, v26.16b, v25.16b
	eor	v21.16b, v21.16b, v20.16b
	eor	v26.16b, v26.16b, v25.16b
	eor	v22.16b, v22.16b, v30.16b
	eor	v27.16b, v27.16b, v31.16b
	stp	q19, q21, [x6, #32]
	stp	q22, q23, [x6, #64]
	stp	q29, q24, [x6, #96]
	stp	q26, q27, [x6, #128]
	add	x6, x6, #160
	add	x0, x0, #32
	add	x4, x4, #32
	subs	x7, x7, #1
	b.ne	.Lquad
.Ldone:
	ldr	x23, [sp, #96]
	ldp	x21, x22, [sp, #80]
	ldp	x19, x20, [sp, #64]
	ldp	d14, d15, [sp, #48]
	ldp	d12, d13, [sp, #32]
	ldp	d10, d11, [sp, #16]
	ldp	d8, d9, [sp], #128
	ret
.Lpos_64_flush:
	ldp	q18, q19, [x6, #0]
	ldp	q20, q21, [x6, #32]
	ldp	q22, q23, [x6, #64]
	ldp	q24, q25, [x6, #96]
	ldp	q26, q27, [x6, #128]
	and	v28.16b, v18.16b, v12.16b
	and	v29.16b, v23.16b, v15.16b
	eor	v18.16b, v18.16b, v12.16b
	eor	v23.16b, v23.16b, v15.16b
	eor	v30.16b, v19.16b, v13.16b
	eor	v31.16b, v24.16b, v16.16b
	bit	v19.16b, v28.16b, v30.16b
	bit	v24.16b, v29.16b, v31.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	stp	q18, q28, [x6, #0]
	eor	v30.16b, v20.16b, v14.16b
	eor	v31.16b, v25.16b, v17.16b
	bit	v20.16b, v19.16b, v30.16b
	bit	v25.16b, v24.16b, v31.16b
	eor	v19.16b, v30.16b, v19.16b
	eor	v24.16b, v31.16b, v24.16b
	and	v30.16b, v21.16b, v20.16b
	and	v31.16b, v26.16b, v25.16b
	eor	v21.16b, v21.16b, v20.16b
	eor	v26.16b, v26.16b, v25.16b
	eor	v22.16b, v22.16b, v30.16b
	eor	v27.16b, v27.16b, v31.16b
	stp	q19, q21, [x6, #32]
	stp	q22, q23, [x6, #64]
	stp	q29, q24, [x6, #96]
	stp	q26, q27, [x6, #128]
	movi	v12.16b, #0
	movi	v13.16b, #0
	movi	v14.16b, #0
	movi	v15.16b, #0
	movi	v16.16b, #0
	movi	v17.16b, #0
	mov	w21, #0
	b	.Lpos_64_next
.Lpos_rem_flush:
	ldp	q18, q19, [x6, #0]
	ldp	q20, q21, [x6, #32]
	ldp	q22, q23, [x6, #64]
	ldp	q24, q25, [x6, #96]
	ldp	q26, q27, [x6, #128]
	and	v28.16b, v18.16b, v12.16b
	and	v29.16b, v23.16b, v15.16b
	eor	v18.16b, v18.16b, v12.16b
	eor	v23.16b, v23.16b, v15.16b
	eor	v30.16b, v19.16b, v13.16b
	eor	v31.16b, v24.16b, v16.16b
	bit	v19.16b, v28.16b, v30.16b
	bit	v24.16b, v29.16b, v31.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	stp	q18, q28, [x6, #0]
	eor	v30.16b, v20.16b, v14.16b
	eor	v31.16b, v25.16b, v17.16b
	bit	v20.16b, v19.16b, v30.16b
	bit	v25.16b, v24.16b, v31.16b
	eor	v19.16b, v30.16b, v19.16b
	eor	v24.16b, v31.16b, v24.16b
	and	v30.16b, v21.16b, v20.16b
	and	v31.16b, v26.16b, v25.16b
	eor	v21.16b, v21.16b, v20.16b
	eor	v26.16b, v26.16b, v25.16b
	eor	v22.16b, v22.16b, v30.16b
	eor	v27.16b, v27.16b, v31.16b
	stp	q19, q21, [x6, #32]
	stp	q22, q23, [x6, #64]
	stp	q29, q24, [x6, #96]
	stp	q26, q27, [x6, #128]
	movi	v12.16b, #0
	movi	v13.16b, #0
	movi	v14.16b, #0
	movi	v15.16b, #0
	movi	v16.16b, #0
	movi	v17.16b, #0
	mov	w21, #0
	b	.Lpos_done
.Lneg_64_flush:
	ldp	q18, q19, [x6, #0]
	ldp	q20, q21, [x6, #32]
	ldp	q22, q23, [x6, #64]
	ldp	q24, q25, [x6, #96]
	ldp	q26, q27, [x6, #128]
	and	v28.16b, v18.16b, v12.16b
	and	v29.16b, v23.16b, v15.16b
	eor	v18.16b, v18.16b, v12.16b
	eor	v23.16b, v23.16b, v15.16b
	eor	v30.16b, v19.16b, v13.16b
	eor	v31.16b, v24.16b, v16.16b
	bit	v19.16b, v28.16b, v30.16b
	bit	v24.16b, v29.16b, v31.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	stp	q18, q28, [x6, #0]
	eor	v30.16b, v20.16b, v14.16b
	eor	v31.16b, v25.16b, v17.16b
	bit	v20.16b, v19.16b, v30.16b
	bit	v25.16b, v24.16b, v31.16b
	eor	v19.16b, v30.16b, v19.16b
	eor	v24.16b, v31.16b, v24.16b
	and	v30.16b, v21.16b, v20.16b
	and	v31.16b, v26.16b, v25.16b
	eor	v21.16b, v21.16b, v20.16b
	eor	v26.16b, v26.16b, v25.16b
	eor	v22.16b, v22.16b, v30.16b
	eor	v27.16b, v27.16b, v31.16b
	stp	q19, q21, [x6, #32]
	stp	q22, q23, [x6, #64]
	stp	q29, q24, [x6, #96]
	stp	q26, q27, [x6, #128]
	movi	v12.16b, #0
	movi	v13.16b, #0
	movi	v14.16b, #0
	movi	v15.16b, #0
	movi	v16.16b, #0
	movi	v17.16b, #0
	mov	w21, #0
	b	.Lneg_64_next
.Lneg_rem_flush:
	ldp	q18, q19, [x6, #0]
	ldp	q20, q21, [x6, #32]
	ldp	q22, q23, [x6, #64]
	ldp	q24, q25, [x6, #96]
	ldp	q26, q27, [x6, #128]
	and	v28.16b, v18.16b, v12.16b
	and	v29.16b, v23.16b, v15.16b
	eor	v18.16b, v18.16b, v12.16b
	eor	v23.16b, v23.16b, v15.16b
	eor	v30.16b, v19.16b, v13.16b
	eor	v31.16b, v24.16b, v16.16b
	bit	v19.16b, v28.16b, v30.16b
	bit	v24.16b, v29.16b, v31.16b
	eor	v28.16b, v30.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	stp	q18, q28, [x6, #0]
	eor	v30.16b, v20.16b, v14.16b
	eor	v31.16b, v25.16b, v17.16b
	bit	v20.16b, v19.16b, v30.16b
	bit	v25.16b, v24.16b, v31.16b
	eor	v19.16b, v30.16b, v19.16b
	eor	v24.16b, v31.16b, v24.16b
	and	v30.16b, v21.16b, v20.16b
	and	v31.16b, v26.16b, v25.16b
	eor	v21.16b, v21.16b, v20.16b
	eor	v26.16b, v26.16b, v25.16b
	eor	v22.16b, v22.16b, v30.16b
	eor	v27.16b, v27.16b, v31.16b
	stp	q19, q21, [x6, #32]
	stp	q22, q23, [x6, #64]
	stp	q29, q24, [x6, #96]
	stp	q26, q27, [x6, #128]
	movi	v12.16b, #0
	movi	v13.16b, #0
	movi	v14.16b, #0
	movi	v15.16b, #0
	movi	v16.16b, #0
	movi	v17.16b, #0
	mov	w21, #0
	b	.Lneg_done
	.size	labinius_fold_pass_h5_half, .-labinius_fold_pass_h5_half
