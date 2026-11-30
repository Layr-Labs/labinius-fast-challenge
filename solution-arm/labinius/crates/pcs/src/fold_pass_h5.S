	.arch_extension sha3
	.text
	.align	2
	.p2align 5,,15
	.global	labinius_fold_pass_h5_half
	.type	labinius_fold_pass_h5_half, %function
labinius_fold_pass_h5_half:
	stp	d8, d9, [sp, #-128]!
	stp	d10, d11, [sp, #16]
	stp	d12, d13, [sp, #32]
	stp	d14, d15, [sp, #48]
	stp	x19, x20, [sp, #64]
	stp	x21, x22, [sp, #80]
	cbz	x7, .Ldone_labinius_fold_pass_h5_half
.Lpair_labinius_fold_pass_h5_half:
	mov	x10, x0
	add	x11, x0, #16
	ldr	x8, [x3], #8
	and	x9, x8, #0xffff
	ubfx	x16, x8, #16, #16
	sub	x16, x16, x9
	lsr	x16, x16, #3
	add	x15, x1, x9, lsl #1
	ubfx	x9, x8, #32, #16
	lsr	x20, x8, #48
	sub	x20, x20, x9
	lsr	x20, x20, #3
	add	x19, x2, x9, lsl #1
	ldp	q0, q1, [x5, #0]
	ldp	q2, q3, [x5, #32]
	ldp	q4, q5, [x5, #64]
	ldp	q6, q7, [x5, #96]
	ldp	q8, q9, [x5, #128]
	ldp	q10, q11, [x5, #160]
	movi	v12.16b, #0
	movi	v13.16b, #0
	mov	w21, #0
	lsr	x17, x16, #3
	cbz	x17, .Lpos_rem32_labinius_fold_pass_h5_half
	.p2align 4,,15
.Lpos64_labinius_fold_pass_h5_half:
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v24.16b, v0.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v0.16b, v22.16b
	eor3	v25.16b, v6.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v6.16b, v23.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor3	v30.16b, v1.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v1.16b, v26.16b
	eor3	v31.16b, v7.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #16]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v0.16b, v24.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v24.16b, v28.16b
	eor3	v6.16b, v25.16b, v23.16b, v29.16b
	eor	v29.16b, v23.16b, v29.16b
	bit	v23.16b, v25.16b, v29.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q24, [x10, x9]
	ldr	q28, [x11, x9]
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v12.16b, v24.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v13.16b, v28.16b
	eor	v13.16b, v13.16b, v28.16b
	eor3	v1.16b, v30.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v30.16b, v26.16b
	eor3	v7.16b, v31.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v31.16b, v27.16b
	eor3	v25.16b, v2.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v2.16b, v22.16b
	eor3	v29.16b, v8.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v8.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q26, [x11, x13]
	eor3	v31.16b, v0.16b, v24.16b, v30.16b
	eor	v30.16b, v24.16b, v30.16b
	bit	v24.16b, v0.16b, v30.16b
	eor3	v27.16b, v6.16b, v28.16b, v26.16b
	eor	v26.16b, v28.16b, v26.16b
	bit	v28.16b, v6.16b, v26.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q26, [x11, x9]
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v26.16b, v23.16b, v26.16b
	bit	v23.16b, v13.16b, v26.16b
	eor	v13.16b, v13.16b, v26.16b
	eor3	v30.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v26.16b, v7.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v7.16b, v23.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #32]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v31.16b, v22.16b, v2.16b
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v31.16b, v2.16b
	eor3	v6.16b, v27.16b, v23.16b, v8.16b
	eor	v8.16b, v23.16b, v8.16b
	bit	v23.16b, v27.16b, v8.16b
	ldr	q31, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v27.16b, v7.16b
	bit	v27.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v22.16b, v31.16b
	eor	v31.16b, v22.16b, v31.16b
	bit	v22.16b, v30.16b, v31.16b
	eor3	v7.16b, v26.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v26.16b, v27.16b
	eor3	v2.16b, v25.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v25.16b, v22.16b
	eor3	v8.16b, v29.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v29.16b, v23.16b
	eor3	v30.16b, v3.16b, v20.16b, v24.16b
	eor	v24.16b, v20.16b, v24.16b
	bit	v20.16b, v3.16b, v24.16b
	eor3	v31.16b, v9.16b, v21.16b, v28.16b
	eor	v28.16b, v21.16b, v28.16b
	bit	v21.16b, v9.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q25, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v29.16b, v0.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v0.16b, v25.16b
	eor3	v23.16b, v6.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v6.16b, v22.16b
	ldr	q24, [x10, x8]
	ldr	q28, [x11, x8]
	ldr	q25, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v12.16b, v25.16b
	eor	v12.16b, v12.16b, v25.16b
	eor	v22.16b, v28.16b, v22.16b
	bit	v28.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v25.16b, v1.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v1.16b, v24.16b
	eor3	v22.16b, v7.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #48]
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v29.16b, v24.16b, v3.16b
	eor	v3.16b, v24.16b, v3.16b
	bit	v24.16b, v29.16b, v3.16b
	eor3	v6.16b, v23.16b, v28.16b, v9.16b
	eor	v9.16b, v28.16b, v9.16b
	bit	v28.16b, v23.16b, v9.16b
	ldr	q29, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v29.16b, v1.16b
	bit	v29.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v25.16b, v24.16b, v29.16b
	eor	v29.16b, v24.16b, v29.16b
	bit	v24.16b, v25.16b, v29.16b
	eor3	v7.16b, v22.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v22.16b, v23.16b
	eor3	v25.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v29.16b, v8.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v8.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q28, [x11, x13]
	eor3	v3.16b, v0.16b, v22.16b, v24.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v0.16b, v24.16b
	eor3	v24.16b, v6.16b, v23.16b, v28.16b
	eor	v28.16b, v23.16b, v28.16b
	bit	v23.16b, v6.16b, v28.16b
	ldr	q28, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v28.16b, v2.16b
	bit	v28.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v1.16b, v28.16b
	eor3	v28.16b, v7.16b, v23.16b, v9.16b
	eor	v9.16b, v23.16b, v9.16b
	bit	v23.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #64]
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v24.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v24.16b, v1.16b
	ldr	q24, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v24.16b, v7.16b
	bit	v24.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v24.16b
	eor	v24.16b, v9.16b, v24.16b
	bit	v9.16b, v2.16b, v24.16b
	eor3	v7.16b, v28.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v28.16b, v8.16b
	eor3	v2.16b, v25.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v25.16b, v9.16b
	eor3	v8.16b, v29.16b, v23.16b, v3.16b
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v29.16b, v3.16b
	eor3	v3.16b, v30.16b, v26.16b, v22.16b
	eor	v22.16b, v26.16b, v22.16b
	bit	v26.16b, v30.16b, v22.16b
	eor3	v9.16b, v31.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v31.16b, v23.16b
	eor3	v24.16b, v4.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v4.16b, v26.16b
	eor3	v28.16b, v10.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v10.16b, v27.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q25, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v31.16b, v0.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v0.16b, v30.16b
	eor3	v23.16b, v6.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v6.16b, v22.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v30.16b, v1.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v1.16b, v26.16b
	eor3	v22.16b, v7.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #80]
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q4, [x10, x13]
	ldr	q10, [x11, x13]
	eor3	v0.16b, v31.16b, v26.16b, v4.16b
	eor	v4.16b, v26.16b, v4.16b
	bit	v26.16b, v31.16b, v4.16b
	eor3	v6.16b, v23.16b, v27.16b, v10.16b
	eor	v10.16b, v27.16b, v10.16b
	bit	v27.16b, v23.16b, v10.16b
	ldr	q31, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v26.16b, v31.16b
	eor	v31.16b, v26.16b, v31.16b
	bit	v26.16b, v30.16b, v31.16b
	eor3	v7.16b, v22.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v22.16b, v23.16b
	eor3	v30.16b, v2.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v2.16b, v26.16b
	eor3	v31.16b, v8.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v8.16b, v27.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q26, [x10, x13]
	ldr	q27, [x11, x13]
	eor3	v4.16b, v0.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v0.16b, v26.16b
	eor3	v26.16b, v6.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v6.16b, v27.16b
	ldr	q27, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v27.16b, v2.16b
	bit	v27.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v27.16b
	eor	v27.16b, v22.16b, v27.16b
	bit	v22.16b, v1.16b, v27.16b
	eor3	v27.16b, v7.16b, v23.16b, v10.16b
	eor	v10.16b, v23.16b, v10.16b
	bit	v23.16b, v7.16b, v10.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #96]
	ldr	q10, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v4.16b, v10.16b, v8.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v4.16b, v8.16b
	ldr	q4, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v26.16b, v4.16b, v1.16b
	eor	v1.16b, v4.16b, v1.16b
	bit	v4.16b, v26.16b, v1.16b
	ldr	q26, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v26.16b, v7.16b
	bit	v26.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v10.16b, v26.16b
	eor	v26.16b, v10.16b, v26.16b
	bit	v10.16b, v2.16b, v26.16b
	eor3	v7.16b, v27.16b, v4.16b, v8.16b
	eor	v8.16b, v4.16b, v8.16b
	bit	v4.16b, v27.16b, v8.16b
	eor3	v2.16b, v30.16b, v22.16b, v10.16b
	eor	v10.16b, v22.16b, v10.16b
	bit	v22.16b, v30.16b, v10.16b
	eor3	v8.16b, v31.16b, v23.16b, v4.16b
	eor	v4.16b, v23.16b, v4.16b
	bit	v23.16b, v31.16b, v4.16b
	eor3	v26.16b, v3.16b, v25.16b, v22.16b
	eor	v22.16b, v25.16b, v22.16b
	bit	v25.16b, v3.16b, v22.16b
	eor3	v27.16b, v9.16b, v29.16b, v23.16b
	eor	v23.16b, v29.16b, v23.16b
	bit	v29.16b, v9.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v10.16b, v0.16b, v30.16b, v22.16b
	eor	v22.16b, v30.16b, v22.16b
	bit	v30.16b, v0.16b, v22.16b
	eor3	v22.16b, v6.16b, v31.16b, v23.16b
	eor	v23.16b, v31.16b, v23.16b
	bit	v31.16b, v6.16b, v23.16b
	ldr	q23, [x10, x8]
	ldr	q4, [x11, x8]
	ldr	q3, [x10, x9]
	ldr	q9, [x11, x9]
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v12.16b, v3.16b
	eor	v12.16b, v12.16b, v3.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v13.16b, v9.16b
	eor	v13.16b, v13.16b, v9.16b
	eor3	v3.16b, v1.16b, v30.16b, v23.16b
	eor	v23.16b, v30.16b, v23.16b
	bit	v30.16b, v1.16b, v23.16b
	eor3	v23.16b, v7.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v7.16b, v4.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #112]
	ldr	q9, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v10.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v10.16b, v1.16b
	ldr	q4, [x11, x12]
	ldr	q7, [x11, x13]
	eor3	v6.16b, v22.16b, v4.16b, v7.16b
	eor	v7.16b, v4.16b, v7.16b
	bit	v4.16b, v22.16b, v7.16b
	ldr	q22, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v22.16b, v1.16b
	bit	v22.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v10.16b, v7.16b
	bit	v10.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v3.16b, v9.16b, v22.16b
	eor	v22.16b, v9.16b, v22.16b
	bit	v9.16b, v3.16b, v22.16b
	eor3	v7.16b, v23.16b, v4.16b, v10.16b
	eor	v10.16b, v4.16b, v10.16b
	bit	v4.16b, v23.16b, v10.16b
	eor3	v22.16b, v2.16b, v30.16b, v9.16b
	eor	v9.16b, v30.16b, v9.16b
	bit	v30.16b, v2.16b, v9.16b
	eor3	v23.16b, v8.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v8.16b, v4.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q10, [x10, x12]
	ldr	q4, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q2, [x11, x13]
	eor3	v9.16b, v0.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v0.16b, v3.16b
	eor3	v8.16b, v6.16b, v4.16b, v2.16b
	eor	v2.16b, v4.16b, v2.16b
	bit	v4.16b, v6.16b, v2.16b
	ldr	q3, [x10, x8]
	ldr	q2, [x10, x9]
	eor	v2.16b, v3.16b, v2.16b
	bit	v3.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor3	v2.16b, v1.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v1.16b, v3.16b
	ldr	q3, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v3.16b, v4.16b, v3.16b
	bit	v4.16b, v7.16b, v3.16b
	eor	v7.16b, v7.16b, v3.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	add	x15, x15, #128
	ldr	q3, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v9.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v9.16b, v1.16b
	ldr	q9, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v8.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v8.16b, v1.16b
	ldr	q8, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v2.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v2.16b, v8.16b
	ldr	q2, [x11, x8]
	ldr	q8, [x11, x9]
	eor	v8.16b, v2.16b, v8.16b
	bit	v2.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor	v2.16b, v9.16b, v2.16b
	bit	v9.16b, v7.16b, v2.16b
	eor	v7.16b, v7.16b, v2.16b
	eor3	v2.16b, v22.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v22.16b, v3.16b
	eor3	v8.16b, v23.16b, v4.16b, v9.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v23.16b, v9.16b
	eor3	v3.16b, v26.16b, v30.16b, v10.16b
	eor	v10.16b, v30.16b, v10.16b
	bit	v30.16b, v26.16b, v10.16b
	eor3	v9.16b, v27.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v27.16b, v4.16b
	eor3	v4.16b, v24.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v24.16b, v30.16b
	eor3	v10.16b, v28.16b, v29.16b, v31.16b
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v28.16b, v31.16b
	eor	v25.16b, v20.16b, v25.16b
	bit	v20.16b, v5.16b, v25.16b
	eor	v5.16b, v5.16b, v25.16b
	eor	v29.16b, v21.16b, v29.16b
	bit	v21.16b, v11.16b, v29.16b
	eor	v11.16b, v11.16b, v29.16b
	sub	x17, x17, #1
	cmp	x21, #3
	b.hs	.Lpos64_s345_labinius_fold_pass_h5_half
	cbz	x21, .Lpos64_s0_labinius_fold_pass_h5_half
	tbnz	x21, #1, .Lpos64_s2_labinius_fold_pass_h5_half
	mov	v15.16b, v20.16b
	mov	v18.16b, v21.16b
	mov	w21, #2
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_half
	b	.Lpos_rem32_labinius_fold_pass_h5_half
.Lpos64_s0_labinius_fold_pass_h5_half:
	mov	v14.16b, v20.16b
	mov	v17.16b, v21.16b
	mov	w21, #1
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_half
	b	.Lpos_rem32_labinius_fold_pass_h5_half
.Lpos64_s2_labinius_fold_pass_h5_half:
	eor	v22.16b, v15.16b, v20.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	eor	v23.16b, v18.16b, v21.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mov	w21, #3
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_half
	b	.Lpos_rem32_labinius_fold_pass_h5_half
.Lpos64_s345_labinius_fold_pass_h5_half:
	b.eq	.Lpos64_s3_labinius_fold_pass_h5_half
	tbz	x21, #0, .Lpos64_s4_labinius_fold_pass_h5_half
	and	v22.16b, v14.16b, v20.16b
	and	v23.16b, v17.16b, v21.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	and	v20.16b, v15.16b, v22.16b
	and	v21.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v20.16b
	eor	v19.16b, v19.16b, v21.16b
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_half
	b	.Lpos_rem32_labinius_fold_pass_h5_half
.Lpos64_s3_labinius_fold_pass_h5_half:
	mov	v16.16b, v20.16b
	mov	v19.16b, v21.16b
	mov	w21, #4
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_half
	b	.Lpos_rem32_labinius_fold_pass_h5_half
.Lpos64_s4_labinius_fold_pass_h5_half:
	eor	v22.16b, v16.16b, v20.16b
	bit	v20.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v20.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v23.16b, v19.16b, v21.16b
	bit	v21.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v18.16b, v18.16b, v21.16b
	mov	w21, #5
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_half
.Lpos_rem32_labinius_fold_pass_h5_half:
	tbz	x16, #2, .Lpos_rem8_labinius_fold_pass_h5_half
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q30, [x11, x13]
	eor3	v28.16b, v0.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v0.16b, v24.16b
	eor3	v31.16b, v6.16b, v27.16b, v30.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v6.16b, v30.16b
	ldr	q25, [x10, x8]
	ldr	q29, [x11, x8]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	eor	v22.16b, v25.16b, v22.16b
	bit	v25.16b, v12.16b, v22.16b
	eor	v12.16b, v12.16b, v22.16b
	eor	v23.16b, v29.16b, v23.16b
	bit	v29.16b, v13.16b, v23.16b
	eor	v13.16b, v13.16b, v23.16b
	eor3	v20.16b, v1.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v1.16b, v25.16b
	eor3	v21.16b, v7.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v7.16b, v29.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #16]
	ldr	q24, [x10, x12]
	ldr	q30, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v0.16b, v28.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v28.16b, v22.16b
	eor3	v6.16b, v31.16b, v30.16b, v23.16b
	eor	v23.16b, v30.16b, v23.16b
	bit	v30.16b, v31.16b, v23.16b
	ldr	q25, [x10, x8]
	ldr	q29, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v28.16b, v25.16b, v28.16b
	bit	v25.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v1.16b, v20.16b, v24.16b, v25.16b
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v20.16b, v25.16b
	eor3	v7.16b, v21.16b, v30.16b, v29.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v21.16b, v29.16b
	eor3	v31.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v23.16b, v8.16b, v27.16b, v30.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q22, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q25, [x11, x13]
	eor3	v21.16b, v0.16b, v28.16b, v20.16b
	eor	v20.16b, v28.16b, v20.16b
	bit	v28.16b, v0.16b, v20.16b
	eor3	v29.16b, v6.16b, v22.16b, v25.16b
	eor	v25.16b, v22.16b, v25.16b
	bit	v22.16b, v6.16b, v25.16b
	ldr	q24, [x10, x8]
	ldr	q30, [x11, x8]
	ldr	q20, [x10, x9]
	ldr	q25, [x11, x9]
	eor	v20.16b, v24.16b, v20.16b
	bit	v24.16b, v12.16b, v20.16b
	eor	v12.16b, v12.16b, v20.16b
	eor	v25.16b, v30.16b, v25.16b
	bit	v30.16b, v13.16b, v25.16b
	eor	v13.16b, v13.16b, v25.16b
	eor3	v20.16b, v1.16b, v28.16b, v24.16b
	eor	v24.16b, v28.16b, v24.16b
	bit	v28.16b, v1.16b, v24.16b
	eor3	v25.16b, v7.16b, v22.16b, v30.16b
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v7.16b, v30.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #32]
	ldr	q24, [x10, x12]
	ldr	q30, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v21.16b, v24.16b, v2.16b
	eor	v2.16b, v24.16b, v2.16b
	bit	v24.16b, v21.16b, v2.16b
	eor3	v6.16b, v29.16b, v30.16b, v8.16b
	eor	v8.16b, v30.16b, v8.16b
	bit	v30.16b, v29.16b, v8.16b
	ldr	q21, [x10, x8]
	ldr	q29, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v21.16b, v1.16b
	bit	v21.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v29.16b, v7.16b
	bit	v29.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v20.16b, v24.16b, v21.16b
	eor	v21.16b, v24.16b, v21.16b
	bit	v24.16b, v20.16b, v21.16b
	eor3	v7.16b, v25.16b, v30.16b, v29.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v25.16b, v29.16b
	eor3	v2.16b, v31.16b, v28.16b, v24.16b
	eor	v24.16b, v28.16b, v24.16b
	bit	v28.16b, v31.16b, v24.16b
	eor3	v8.16b, v23.16b, v22.16b, v30.16b
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v23.16b, v30.16b
	eor3	v20.16b, v3.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v3.16b, v28.16b
	eor3	v21.16b, v9.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v9.16b, v22.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q25, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q31, [x10, x13]
	ldr	q24, [x11, x13]
	eor3	v23.16b, v0.16b, v25.16b, v31.16b
	eor	v31.16b, v25.16b, v31.16b
	bit	v25.16b, v0.16b, v31.16b
	eor3	v30.16b, v6.16b, v29.16b, v24.16b
	eor	v24.16b, v29.16b, v24.16b
	bit	v29.16b, v6.16b, v24.16b
	ldr	q28, [x10, x8]
	ldr	q22, [x11, x8]
	ldr	q31, [x10, x9]
	ldr	q24, [x11, x9]
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v12.16b, v31.16b
	eor	v12.16b, v12.16b, v31.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v13.16b, v24.16b
	eor	v13.16b, v13.16b, v24.16b
	eor3	v31.16b, v1.16b, v25.16b, v28.16b
	eor	v28.16b, v25.16b, v28.16b
	bit	v25.16b, v1.16b, v28.16b
	eor3	v24.16b, v7.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v7.16b, v22.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #48]
	ldr	q28, [x10, x12]
	ldr	q22, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v23.16b, v28.16b, v3.16b
	eor	v3.16b, v28.16b, v3.16b
	bit	v28.16b, v23.16b, v3.16b
	eor3	v6.16b, v30.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v30.16b, v9.16b
	ldr	q23, [x10, x8]
	ldr	q30, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v23.16b, v1.16b
	bit	v23.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v30.16b, v7.16b
	bit	v30.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v31.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v31.16b, v23.16b
	eor3	v7.16b, v24.16b, v22.16b, v30.16b
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v24.16b, v30.16b
	eor3	v31.16b, v2.16b, v25.16b, v28.16b
	eor	v28.16b, v25.16b, v28.16b
	bit	v25.16b, v2.16b, v28.16b
	eor3	v23.16b, v8.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v8.16b, v22.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q30, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v3.16b, v0.16b, v24.16b, v28.16b
	eor	v28.16b, v24.16b, v28.16b
	bit	v24.16b, v0.16b, v28.16b
	eor3	v28.16b, v6.16b, v30.16b, v22.16b
	eor	v22.16b, v30.16b, v22.16b
	bit	v30.16b, v6.16b, v22.16b
	ldr	q22, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v22.16b, v7.16b, v30.16b, v9.16b
	eor	v9.16b, v30.16b, v9.16b
	bit	v30.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v28.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v28.16b, v1.16b
	ldr	q28, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v28.16b, v7.16b
	bit	v28.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v28.16b
	eor	v28.16b, v9.16b, v28.16b
	bit	v9.16b, v2.16b, v28.16b
	eor3	v7.16b, v22.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v22.16b, v8.16b
	eor3	v2.16b, v31.16b, v24.16b, v9.16b
	eor	v9.16b, v24.16b, v9.16b
	bit	v24.16b, v31.16b, v9.16b
	eor3	v8.16b, v23.16b, v30.16b, v3.16b
	eor	v3.16b, v30.16b, v3.16b
	bit	v30.16b, v23.16b, v3.16b
	eor3	v3.16b, v20.16b, v25.16b, v24.16b
	eor	v24.16b, v25.16b, v24.16b
	bit	v25.16b, v20.16b, v24.16b
	eor3	v9.16b, v21.16b, v29.16b, v30.16b
	eor	v30.16b, v29.16b, v30.16b
	bit	v29.16b, v21.16b, v30.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v4.16b, v25.16b
	eor	v4.16b, v4.16b, v25.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v10.16b, v29.16b
	eor	v10.16b, v10.16b, v29.16b
	and	v20.16b, v26.16b, v5.16b
	and	v21.16b, v27.16b, v11.16b
	eor	v5.16b, v5.16b, v26.16b
	eor	v11.16b, v11.16b, v27.16b
	add	x15, x15, #64
	cmp	x21, #3
	b.hs	.Lpos32_s345_labinius_fold_pass_h5_half
	cbz	x21, .Lpos32_s0_labinius_fold_pass_h5_half
	tbnz	x21, #1, .Lpos32_s2_labinius_fold_pass_h5_half
	mov	v15.16b, v20.16b
	mov	v18.16b, v21.16b
	mov	w21, #2
	b	.Lpos_rem8_labinius_fold_pass_h5_half
.Lpos32_s0_labinius_fold_pass_h5_half:
	mov	v14.16b, v20.16b
	mov	v17.16b, v21.16b
	mov	w21, #1
	b	.Lpos_rem8_labinius_fold_pass_h5_half
.Lpos32_s2_labinius_fold_pass_h5_half:
	eor	v22.16b, v15.16b, v20.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	eor	v23.16b, v18.16b, v21.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mov	w21, #3
	b	.Lpos_rem8_labinius_fold_pass_h5_half
.Lpos32_s345_labinius_fold_pass_h5_half:
	b.eq	.Lpos32_s3_labinius_fold_pass_h5_half
	tbz	x21, #0, .Lpos32_s4_labinius_fold_pass_h5_half
	and	v22.16b, v14.16b, v20.16b
	and	v23.16b, v17.16b, v21.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	and	v20.16b, v15.16b, v22.16b
	and	v21.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v20.16b
	eor	v19.16b, v19.16b, v21.16b
	b	.Lpos_rem8_labinius_fold_pass_h5_half
.Lpos32_s3_labinius_fold_pass_h5_half:
	mov	v16.16b, v20.16b
	mov	v19.16b, v21.16b
	mov	w21, #4
	b	.Lpos_rem8_labinius_fold_pass_h5_half
.Lpos32_s4_labinius_fold_pass_h5_half:
	eor	v22.16b, v16.16b, v20.16b
	bit	v20.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v20.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v23.16b, v19.16b, v21.16b
	bit	v21.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v18.16b, v18.16b, v21.16b
	mov	w21, #5
.Lpos_rem8_labinius_fold_pass_h5_half:
	movi	v22.16b, #0
	movi	v23.16b, #0
	movi	v24.16b, #0
	movi	v25.16b, #0
	and	x17, x16, #3
	cbz	x17, .Lpos_tail_labinius_fold_pass_h5_half
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor	v0.16b, v0.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q30, [x10, x8]
	ldr	q31, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v30.16b, v28.16b
	bit	v30.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v31.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v1.16b, v30.16b
	eor	v1.16b, v1.16b, v30.16b
	eor	v31.16b, v27.16b, v31.16b
	bit	v27.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x10, x13]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v0.16b, v29.16b
	eor	v0.16b, v0.16b, v29.16b
	ldr	q30, [x11, x12]
	ldr	q31, [x11, x13]
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v6.16b, v31.16b
	eor	v6.16b, v6.16b, v31.16b
	ldr	q29, [x10, x8]
	ldr	q31, [x10, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v12.16b, v31.16b
	eor	v12.16b, v12.16b, v31.16b
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v1.16b, v29.16b
	eor	v1.16b, v1.16b, v29.16b
	ldr	q31, [x11, x8]
	ldr	q29, [x11, x9]
	eor	v29.16b, v31.16b, v29.16b
	bit	v31.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
	add	x15, x15, #16
	cmp	x17, #1
	b.eq	.Lpos_tail_labinius_fold_pass_h5_half
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	mov	v24.16b, v22.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	mov	v25.16b, v23.16b
	movi	v22.16b, #0
	movi	v23.16b, #0
	add	x15, x15, #16
	cmp	x17, #2
	b.eq	.Lpos_tail_labinius_fold_pass_h5_half
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
.Lpos_tail_labinius_fold_pass_h5_half:
	ldp	x14, x22, [x4, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v4.16b, v22.16b
	eor	v4.16b, v4.16b, v22.16b
	mvn	v20.16b, v24.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v25.16b, v10.16b, v23.16b
	eor	v10.16b, v10.16b, v23.16b
	mvn	v21.16b, v25.16b
	stp	q20, q21, [sp, #96]
	lsr	x8, x16, #3
	ubfx	x9, x16, #2, #1
	add	x8, x8, x9
	lsr	x9, x20, #3
	add	x8, x8, x9
	ubfx	x9, x20, #2, #1
	add	x8, x8, x9
	cmp	x8, #6
	b.le	.Lmid_norm_labinius_fold_pass_h5_half
	cmp	x21, #3
	b.lo	.Lmid_f012_labinius_fold_pass_h5_half
	b.eq	.Lmid_f3_labinius_fold_pass_h5_half
	tbnz	x21, #0, .Lmid_flush_do_labinius_fold_pass_h5_half
	and	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	and	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
	b	.Lmid_flush_do_labinius_fold_pass_h5_half
.Lmid_f012_labinius_fold_pass_h5_half:
	cbz	x21, .Lskip_mid_flush_labinius_fold_pass_h5_half
	tbz	x21, #1, .Lmid_f1_labinius_fold_pass_h5_half
	and	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mov	v15.16b, v22.16b
	and	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mov	v18.16b, v23.16b
	b	.Lmid_f3_labinius_fold_pass_h5_half
.Lmid_f1_labinius_fold_pass_h5_half:
	movi	v15.16b, #0
	movi	v18.16b, #0
.Lmid_f3_labinius_fold_pass_h5_half:
	movi	v16.16b, #0
	movi	v19.16b, #0
.Lmid_flush_do_labinius_fold_pass_h5_half:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldr	q24, [x6, #64]
	and	v25.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v26.16b, v21.16b, v15.16b
	bit	v21.16b, v25.16b, v26.16b
	eor	v26.16b, v26.16b, v25.16b
	stp	q20, q26, [x6, #0]
	eor	v26.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v26.16b
	eor	v26.16b, v26.16b, v21.16b
	and	v25.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q26, q23, [x6, #32]
	eor	v24.16b, v24.16b, v25.16b
	str	q24, [x6, #64]
	ldp	q27, q28, [x6, #80]
	ldp	q29, q30, [x6, #112]
	ldr	q31, [x6, #144]
	and	v20.16b, v27.16b, v17.16b
	eor	v27.16b, v27.16b, v17.16b
	eor	v21.16b, v28.16b, v18.16b
	bit	v28.16b, v20.16b, v21.16b
	eor	v21.16b, v21.16b, v20.16b
	stp	q27, q21, [x6, #80]
	eor	v21.16b, v29.16b, v19.16b
	bit	v29.16b, v28.16b, v21.16b
	eor	v21.16b, v21.16b, v28.16b
	and	v20.16b, v30.16b, v29.16b
	eor	v30.16b, v30.16b, v29.16b
	stp	q21, q30, [x6, #112]
	eor	v31.16b, v31.16b, v20.16b
	str	q31, [x6, #144]
	mov	w21, #0
	b	.Lskip_mid_flush_labinius_fold_pass_h5_half
.Lmid_norm_labinius_fold_pass_h5_half:
	cmp	x21, #3
	b.eq	.Lskip_mid_flush_labinius_fold_pass_h5_half
	b.hi	.Lmid_n45_labinius_fold_pass_h5_half
	cbz	x21, .Lskip_mid_flush_labinius_fold_pass_h5_half
	tbz	x21, #1, .Lmid_n1_labinius_fold_pass_h5_half
	and	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mov	v15.16b, v22.16b
	and	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mov	v18.16b, v23.16b
	mov	w21, #3
	b	.Lskip_mid_flush_labinius_fold_pass_h5_half
.Lmid_n1_labinius_fold_pass_h5_half:
	movi	v15.16b, #0
	movi	v18.16b, #0
	mov	w21, #3
	b	.Lskip_mid_flush_labinius_fold_pass_h5_half
.Lmid_n45_labinius_fold_pass_h5_half:
	tbnz	x21, #0, .Lskip_mid_flush_labinius_fold_pass_h5_half
	and	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	and	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
	mov	w21, #5
.Lskip_mid_flush_labinius_fold_pass_h5_half:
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
	mvn	v12.16b, v12.16b
	mvn	v13.16b, v13.16b
	lsr	x17, x20, #3
	cbz	x17, .Lneg_rem32_labinius_fold_pass_h5_half
	.p2align 4,,15
.Lneg64_labinius_fold_pass_h5_half:
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v24.16b, v0.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v0.16b, v22.16b
	eor3	v25.16b, v6.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v6.16b, v23.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor3	v30.16b, v1.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v1.16b, v26.16b
	eor3	v31.16b, v7.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #16]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v0.16b, v24.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v24.16b, v28.16b
	eor3	v6.16b, v25.16b, v23.16b, v29.16b
	eor	v29.16b, v23.16b, v29.16b
	bit	v23.16b, v25.16b, v29.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q24, [x10, x9]
	ldr	q28, [x11, x9]
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v12.16b, v24.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v13.16b, v28.16b
	eor	v13.16b, v13.16b, v28.16b
	eor3	v1.16b, v30.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v30.16b, v26.16b
	eor3	v7.16b, v31.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v31.16b, v27.16b
	eor3	v25.16b, v2.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v2.16b, v22.16b
	eor3	v29.16b, v8.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v8.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q26, [x11, x13]
	eor3	v31.16b, v0.16b, v24.16b, v30.16b
	eor	v30.16b, v24.16b, v30.16b
	bit	v24.16b, v0.16b, v30.16b
	eor3	v27.16b, v6.16b, v28.16b, v26.16b
	eor	v26.16b, v28.16b, v26.16b
	bit	v28.16b, v6.16b, v26.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q26, [x11, x9]
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v26.16b, v23.16b, v26.16b
	bit	v23.16b, v13.16b, v26.16b
	eor	v13.16b, v13.16b, v26.16b
	eor3	v30.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v26.16b, v7.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v7.16b, v23.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #32]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v31.16b, v22.16b, v2.16b
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v31.16b, v2.16b
	eor3	v6.16b, v27.16b, v23.16b, v8.16b
	eor	v8.16b, v23.16b, v8.16b
	bit	v23.16b, v27.16b, v8.16b
	ldr	q31, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v27.16b, v7.16b
	bit	v27.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v22.16b, v31.16b
	eor	v31.16b, v22.16b, v31.16b
	bit	v22.16b, v30.16b, v31.16b
	eor3	v7.16b, v26.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v26.16b, v27.16b
	eor3	v2.16b, v25.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v25.16b, v22.16b
	eor3	v8.16b, v29.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v29.16b, v23.16b
	eor3	v30.16b, v3.16b, v20.16b, v24.16b
	eor	v24.16b, v20.16b, v24.16b
	bit	v20.16b, v3.16b, v24.16b
	eor3	v31.16b, v9.16b, v21.16b, v28.16b
	eor	v28.16b, v21.16b, v28.16b
	bit	v21.16b, v9.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q25, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v29.16b, v0.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v0.16b, v25.16b
	eor3	v23.16b, v6.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v6.16b, v22.16b
	ldr	q24, [x10, x8]
	ldr	q28, [x11, x8]
	ldr	q25, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v12.16b, v25.16b
	eor	v12.16b, v12.16b, v25.16b
	eor	v22.16b, v28.16b, v22.16b
	bit	v28.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v25.16b, v1.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v1.16b, v24.16b
	eor3	v22.16b, v7.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #48]
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v29.16b, v24.16b, v3.16b
	eor	v3.16b, v24.16b, v3.16b
	bit	v24.16b, v29.16b, v3.16b
	eor3	v6.16b, v23.16b, v28.16b, v9.16b
	eor	v9.16b, v28.16b, v9.16b
	bit	v28.16b, v23.16b, v9.16b
	ldr	q29, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v29.16b, v1.16b
	bit	v29.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v25.16b, v24.16b, v29.16b
	eor	v29.16b, v24.16b, v29.16b
	bit	v24.16b, v25.16b, v29.16b
	eor3	v7.16b, v22.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v22.16b, v23.16b
	eor3	v25.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v29.16b, v8.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v8.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q28, [x11, x13]
	eor3	v3.16b, v0.16b, v22.16b, v24.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v0.16b, v24.16b
	eor3	v24.16b, v6.16b, v23.16b, v28.16b
	eor	v28.16b, v23.16b, v28.16b
	bit	v23.16b, v6.16b, v28.16b
	ldr	q28, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v28.16b, v2.16b
	bit	v28.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v1.16b, v28.16b
	eor3	v28.16b, v7.16b, v23.16b, v9.16b
	eor	v9.16b, v23.16b, v9.16b
	bit	v23.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #64]
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v24.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v24.16b, v1.16b
	ldr	q24, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v24.16b, v7.16b
	bit	v24.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v24.16b
	eor	v24.16b, v9.16b, v24.16b
	bit	v9.16b, v2.16b, v24.16b
	eor3	v7.16b, v28.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v28.16b, v8.16b
	eor3	v2.16b, v25.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v25.16b, v9.16b
	eor3	v8.16b, v29.16b, v23.16b, v3.16b
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v29.16b, v3.16b
	eor3	v3.16b, v30.16b, v26.16b, v22.16b
	eor	v22.16b, v26.16b, v22.16b
	bit	v26.16b, v30.16b, v22.16b
	eor3	v9.16b, v31.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v31.16b, v23.16b
	eor3	v24.16b, v4.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v4.16b, v26.16b
	eor3	v28.16b, v10.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v10.16b, v27.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q25, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v31.16b, v0.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v0.16b, v30.16b
	eor3	v23.16b, v6.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v6.16b, v22.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v30.16b, v1.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v1.16b, v26.16b
	eor3	v22.16b, v7.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #80]
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q4, [x10, x13]
	ldr	q10, [x11, x13]
	eor3	v0.16b, v31.16b, v26.16b, v4.16b
	eor	v4.16b, v26.16b, v4.16b
	bit	v26.16b, v31.16b, v4.16b
	eor3	v6.16b, v23.16b, v27.16b, v10.16b
	eor	v10.16b, v27.16b, v10.16b
	bit	v27.16b, v23.16b, v10.16b
	ldr	q31, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v26.16b, v31.16b
	eor	v31.16b, v26.16b, v31.16b
	bit	v26.16b, v30.16b, v31.16b
	eor3	v7.16b, v22.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v22.16b, v23.16b
	eor3	v30.16b, v2.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v2.16b, v26.16b
	eor3	v31.16b, v8.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v8.16b, v27.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q26, [x10, x13]
	ldr	q27, [x11, x13]
	eor3	v4.16b, v0.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v0.16b, v26.16b
	eor3	v26.16b, v6.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v6.16b, v27.16b
	ldr	q27, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v27.16b, v2.16b
	bit	v27.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v27.16b
	eor	v27.16b, v22.16b, v27.16b
	bit	v22.16b, v1.16b, v27.16b
	eor3	v27.16b, v7.16b, v23.16b, v10.16b
	eor	v10.16b, v23.16b, v10.16b
	bit	v23.16b, v7.16b, v10.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #96]
	ldr	q10, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v4.16b, v10.16b, v8.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v4.16b, v8.16b
	ldr	q4, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v26.16b, v4.16b, v1.16b
	eor	v1.16b, v4.16b, v1.16b
	bit	v4.16b, v26.16b, v1.16b
	ldr	q26, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v26.16b, v7.16b
	bit	v26.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v10.16b, v26.16b
	eor	v26.16b, v10.16b, v26.16b
	bit	v10.16b, v2.16b, v26.16b
	eor3	v7.16b, v27.16b, v4.16b, v8.16b
	eor	v8.16b, v4.16b, v8.16b
	bit	v4.16b, v27.16b, v8.16b
	eor3	v2.16b, v30.16b, v22.16b, v10.16b
	eor	v10.16b, v22.16b, v10.16b
	bit	v22.16b, v30.16b, v10.16b
	eor3	v8.16b, v31.16b, v23.16b, v4.16b
	eor	v4.16b, v23.16b, v4.16b
	bit	v23.16b, v31.16b, v4.16b
	eor3	v26.16b, v3.16b, v25.16b, v22.16b
	eor	v22.16b, v25.16b, v22.16b
	bit	v25.16b, v3.16b, v22.16b
	eor3	v27.16b, v9.16b, v29.16b, v23.16b
	eor	v23.16b, v29.16b, v23.16b
	bit	v29.16b, v9.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v10.16b, v0.16b, v30.16b, v22.16b
	eor	v22.16b, v30.16b, v22.16b
	bit	v30.16b, v0.16b, v22.16b
	eor3	v22.16b, v6.16b, v31.16b, v23.16b
	eor	v23.16b, v31.16b, v23.16b
	bit	v31.16b, v6.16b, v23.16b
	ldr	q23, [x10, x8]
	ldr	q4, [x11, x8]
	ldr	q3, [x10, x9]
	ldr	q9, [x11, x9]
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v12.16b, v3.16b
	eor	v12.16b, v12.16b, v3.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v13.16b, v9.16b
	eor	v13.16b, v13.16b, v9.16b
	eor3	v3.16b, v1.16b, v30.16b, v23.16b
	eor	v23.16b, v30.16b, v23.16b
	bit	v30.16b, v1.16b, v23.16b
	eor3	v23.16b, v7.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v7.16b, v4.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #112]
	ldr	q9, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v10.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v10.16b, v1.16b
	ldr	q4, [x11, x12]
	ldr	q7, [x11, x13]
	eor3	v6.16b, v22.16b, v4.16b, v7.16b
	eor	v7.16b, v4.16b, v7.16b
	bit	v4.16b, v22.16b, v7.16b
	ldr	q22, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v22.16b, v1.16b
	bit	v22.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v10.16b, v7.16b
	bit	v10.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v3.16b, v9.16b, v22.16b
	eor	v22.16b, v9.16b, v22.16b
	bit	v9.16b, v3.16b, v22.16b
	eor3	v7.16b, v23.16b, v4.16b, v10.16b
	eor	v10.16b, v4.16b, v10.16b
	bit	v4.16b, v23.16b, v10.16b
	eor3	v22.16b, v2.16b, v30.16b, v9.16b
	eor	v9.16b, v30.16b, v9.16b
	bit	v30.16b, v2.16b, v9.16b
	eor3	v23.16b, v8.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v8.16b, v4.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q10, [x10, x12]
	ldr	q4, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q2, [x11, x13]
	eor3	v9.16b, v0.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v0.16b, v3.16b
	eor3	v8.16b, v6.16b, v4.16b, v2.16b
	eor	v2.16b, v4.16b, v2.16b
	bit	v4.16b, v6.16b, v2.16b
	ldr	q3, [x10, x8]
	ldr	q2, [x10, x9]
	eor	v2.16b, v3.16b, v2.16b
	bit	v3.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor3	v2.16b, v1.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v1.16b, v3.16b
	ldr	q3, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v3.16b, v4.16b, v3.16b
	bit	v4.16b, v7.16b, v3.16b
	eor	v7.16b, v7.16b, v3.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	add	x19, x19, #128
	ldr	q3, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v9.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v9.16b, v1.16b
	ldr	q9, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v8.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v8.16b, v1.16b
	ldr	q8, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v2.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v2.16b, v8.16b
	ldr	q2, [x11, x8]
	ldr	q8, [x11, x9]
	eor	v8.16b, v2.16b, v8.16b
	bit	v2.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor	v2.16b, v9.16b, v2.16b
	bit	v9.16b, v7.16b, v2.16b
	eor	v7.16b, v7.16b, v2.16b
	eor3	v2.16b, v22.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v22.16b, v3.16b
	eor3	v8.16b, v23.16b, v4.16b, v9.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v23.16b, v9.16b
	eor3	v3.16b, v26.16b, v30.16b, v10.16b
	eor	v10.16b, v30.16b, v10.16b
	bit	v30.16b, v26.16b, v10.16b
	eor3	v9.16b, v27.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v27.16b, v4.16b
	eor3	v4.16b, v24.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v24.16b, v30.16b
	eor3	v10.16b, v28.16b, v29.16b, v31.16b
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v28.16b, v31.16b
	eor	v25.16b, v20.16b, v25.16b
	bit	v20.16b, v5.16b, v25.16b
	eor	v5.16b, v5.16b, v25.16b
	eor	v29.16b, v21.16b, v29.16b
	bit	v21.16b, v11.16b, v29.16b
	eor	v11.16b, v11.16b, v29.16b
	sub	x17, x17, #1
	cmp	x21, #3
	b.hs	.Lneg64_s345_labinius_fold_pass_h5_half
	cbz	x21, .Lneg64_s0_labinius_fold_pass_h5_half
	tbnz	x21, #1, .Lneg64_s2_labinius_fold_pass_h5_half
	mov	v15.16b, v20.16b
	mov	v18.16b, v21.16b
	mov	w21, #2
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_half
	b	.Lneg_rem32_labinius_fold_pass_h5_half
.Lneg64_s0_labinius_fold_pass_h5_half:
	mov	v14.16b, v20.16b
	mov	v17.16b, v21.16b
	mov	w21, #1
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_half
	b	.Lneg_rem32_labinius_fold_pass_h5_half
.Lneg64_s2_labinius_fold_pass_h5_half:
	eor	v22.16b, v15.16b, v20.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	mvn	v14.16b, v14.16b
	mvn	v15.16b, v15.16b
	eor	v23.16b, v18.16b, v21.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mvn	v17.16b, v17.16b
	mvn	v18.16b, v18.16b
	mov	w21, #3
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_half
	b	.Lneg_rem32_labinius_fold_pass_h5_half
.Lneg64_s345_labinius_fold_pass_h5_half:
	b.eq	.Lneg64_s3_labinius_fold_pass_h5_half
	tbz	x21, #0, .Lneg64_s4_labinius_fold_pass_h5_half
	bic	v22.16b, v14.16b, v20.16b
	bic	v23.16b, v17.16b, v21.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v20.16b, v15.16b, v22.16b
	and	v21.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v20.16b
	eor	v19.16b, v19.16b, v21.16b
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_half
	b	.Lneg_rem32_labinius_fold_pass_h5_half
.Lneg64_s3_labinius_fold_pass_h5_half:
	mov	v16.16b, v20.16b
	mov	v19.16b, v21.16b
	mov	w21, #4
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_half
	b	.Lneg_rem32_labinius_fold_pass_h5_half
.Lneg64_s4_labinius_fold_pass_h5_half:
	eor	v22.16b, v16.16b, v20.16b
	mvn	v20.16b, v20.16b
	bit	v20.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v20.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v23.16b, v19.16b, v21.16b
	mvn	v21.16b, v21.16b
	bit	v21.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v18.16b, v18.16b, v21.16b
	mov	w21, #5
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_half
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_half
.Lneg_rem32_labinius_fold_pass_h5_half:
	tbz	x20, #2, .Lneg_rem8_labinius_fold_pass_h5_half
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v24.16b, v0.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v0.16b, v22.16b
	eor3	v25.16b, v6.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v6.16b, v23.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor3	v30.16b, v1.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v1.16b, v26.16b
	eor3	v31.16b, v7.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #16]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v0.16b, v24.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v24.16b, v28.16b
	eor3	v6.16b, v25.16b, v23.16b, v29.16b
	eor	v29.16b, v23.16b, v29.16b
	bit	v23.16b, v25.16b, v29.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q24, [x10, x9]
	ldr	q28, [x11, x9]
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v12.16b, v24.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v13.16b, v28.16b
	eor	v13.16b, v13.16b, v28.16b
	eor3	v1.16b, v30.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v30.16b, v26.16b
	eor3	v7.16b, v31.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v31.16b, v27.16b
	eor3	v25.16b, v2.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v2.16b, v22.16b
	eor3	v29.16b, v8.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v8.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q26, [x11, x13]
	eor3	v31.16b, v0.16b, v24.16b, v30.16b
	eor	v30.16b, v24.16b, v30.16b
	bit	v24.16b, v0.16b, v30.16b
	eor3	v27.16b, v6.16b, v28.16b, v26.16b
	eor	v26.16b, v28.16b, v26.16b
	bit	v28.16b, v6.16b, v26.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q26, [x11, x9]
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v26.16b, v23.16b, v26.16b
	bit	v23.16b, v13.16b, v26.16b
	eor	v13.16b, v13.16b, v26.16b
	eor3	v30.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v26.16b, v7.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v7.16b, v23.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #32]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v31.16b, v22.16b, v2.16b
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v31.16b, v2.16b
	eor3	v6.16b, v27.16b, v23.16b, v8.16b
	eor	v8.16b, v23.16b, v8.16b
	bit	v23.16b, v27.16b, v8.16b
	ldr	q31, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v27.16b, v7.16b
	bit	v27.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v22.16b, v31.16b
	eor	v31.16b, v22.16b, v31.16b
	bit	v22.16b, v30.16b, v31.16b
	eor3	v7.16b, v26.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v26.16b, v27.16b
	eor3	v2.16b, v25.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v25.16b, v22.16b
	eor3	v8.16b, v29.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v29.16b, v23.16b
	eor3	v30.16b, v3.16b, v20.16b, v24.16b
	eor	v24.16b, v20.16b, v24.16b
	bit	v20.16b, v3.16b, v24.16b
	eor3	v31.16b, v9.16b, v21.16b, v28.16b
	eor	v28.16b, v21.16b, v28.16b
	bit	v21.16b, v9.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q25, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v29.16b, v0.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v0.16b, v25.16b
	eor3	v23.16b, v6.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v6.16b, v22.16b
	ldr	q24, [x10, x8]
	ldr	q28, [x11, x8]
	ldr	q25, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v12.16b, v25.16b
	eor	v12.16b, v12.16b, v25.16b
	eor	v22.16b, v28.16b, v22.16b
	bit	v28.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v25.16b, v1.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v1.16b, v24.16b
	eor3	v22.16b, v7.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #48]
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v29.16b, v24.16b, v3.16b
	eor	v3.16b, v24.16b, v3.16b
	bit	v24.16b, v29.16b, v3.16b
	eor3	v6.16b, v23.16b, v28.16b, v9.16b
	eor	v9.16b, v28.16b, v9.16b
	bit	v28.16b, v23.16b, v9.16b
	ldr	q29, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v29.16b, v1.16b
	bit	v29.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v25.16b, v24.16b, v29.16b
	eor	v29.16b, v24.16b, v29.16b
	bit	v24.16b, v25.16b, v29.16b
	eor3	v7.16b, v22.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v22.16b, v23.16b
	eor3	v25.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v29.16b, v8.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v8.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q28, [x11, x13]
	eor3	v3.16b, v0.16b, v22.16b, v24.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v0.16b, v24.16b
	eor3	v24.16b, v6.16b, v23.16b, v28.16b
	eor	v28.16b, v23.16b, v28.16b
	bit	v23.16b, v6.16b, v28.16b
	ldr	q28, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v28.16b, v2.16b
	bit	v28.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v1.16b, v28.16b
	eor3	v28.16b, v7.16b, v23.16b, v9.16b
	eor	v9.16b, v23.16b, v9.16b
	bit	v23.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v24.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v24.16b, v1.16b
	ldr	q24, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v24.16b, v7.16b
	bit	v24.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v24.16b
	eor	v24.16b, v9.16b, v24.16b
	bit	v9.16b, v2.16b, v24.16b
	eor3	v7.16b, v28.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v28.16b, v8.16b
	eor3	v2.16b, v25.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v25.16b, v9.16b
	eor3	v8.16b, v29.16b, v23.16b, v3.16b
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v29.16b, v3.16b
	eor3	v3.16b, v30.16b, v26.16b, v22.16b
	eor	v22.16b, v26.16b, v22.16b
	bit	v26.16b, v30.16b, v22.16b
	eor3	v9.16b, v31.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v31.16b, v23.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v4.16b, v26.16b
	eor	v4.16b, v4.16b, v26.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v10.16b, v27.16b
	eor	v10.16b, v10.16b, v27.16b
	orr	v24.16b, v20.16b, v5.16b
	orr	v28.16b, v21.16b, v11.16b
	eor	v5.16b, v5.16b, v20.16b
	eor	v11.16b, v11.16b, v21.16b
	mvn	v5.16b, v5.16b
	mvn	v11.16b, v11.16b
	add	x19, x19, #64
	cmp	x21, #3
	b.hs	.Lneg32_s345_labinius_fold_pass_h5_half
	cbz	x21, .Lneg32_s0_labinius_fold_pass_h5_half
	tbnz	x21, #1, .Lneg32_s2_labinius_fold_pass_h5_half
	mov	v15.16b, v24.16b
	mov	v18.16b, v28.16b
	mov	w21, #2
	b	.Lneg_rem8_labinius_fold_pass_h5_half
.Lneg32_s0_labinius_fold_pass_h5_half:
	mov	v14.16b, v24.16b
	mov	v17.16b, v28.16b
	mov	w21, #1
	b	.Lneg_rem8_labinius_fold_pass_h5_half
.Lneg32_s2_labinius_fold_pass_h5_half:
	eor	v22.16b, v15.16b, v24.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	mvn	v14.16b, v14.16b
	mvn	v15.16b, v15.16b
	eor	v23.16b, v18.16b, v28.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mvn	v17.16b, v17.16b
	mvn	v18.16b, v18.16b
	mov	w21, #3
	b	.Lneg_rem8_labinius_fold_pass_h5_half
.Lneg32_s345_labinius_fold_pass_h5_half:
	b.eq	.Lneg32_s3_labinius_fold_pass_h5_half
	tbz	x21, #0, .Lneg32_s4_labinius_fold_pass_h5_half
	bic	v22.16b, v14.16b, v24.16b
	bic	v23.16b, v17.16b, v28.16b
	eor	v14.16b, v14.16b, v24.16b
	eor	v17.16b, v17.16b, v28.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v24.16b, v15.16b, v22.16b
	and	v28.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v24.16b
	eor	v19.16b, v19.16b, v28.16b
	b	.Lneg_rem8_labinius_fold_pass_h5_half
.Lneg32_s3_labinius_fold_pass_h5_half:
	mov	v16.16b, v24.16b
	mov	v19.16b, v28.16b
	mov	w21, #4
	b	.Lneg_rem8_labinius_fold_pass_h5_half
.Lneg32_s4_labinius_fold_pass_h5_half:
	eor	v22.16b, v16.16b, v24.16b
	mvn	v24.16b, v24.16b
	bit	v24.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v24.16b
	eor	v15.16b, v15.16b, v24.16b
	eor	v23.16b, v19.16b, v28.16b
	mvn	v28.16b, v28.16b
	bit	v28.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v28.16b
	eor	v18.16b, v18.16b, v28.16b
	mov	w21, #5
.Lneg_rem8_labinius_fold_pass_h5_half:
	movi	v22.16b, #0xff
	movi	v23.16b, #0xff
	movi	v24.16b, #0xff
	movi	v25.16b, #0xff
	and	x17, x20, #3
	cbz	x17, .Lneg_tail_labinius_fold_pass_h5_half
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
	add	x19, x19, #16
	cmp	x17, #1
	b.eq	.Lneg_tail_labinius_fold_pass_h5_half
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	mov	v24.16b, v22.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	mov	v25.16b, v23.16b
	movi	v22.16b, #0xff
	movi	v23.16b, #0xff
	add	x19, x19, #16
	cmp	x17, #2
	b.eq	.Lneg_tail_labinius_fold_pass_h5_half
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
.Lneg_tail_labinius_fold_pass_h5_half:
	ldp	x14, x22, [x4, #16]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor	v0.16b, v0.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q30, [x10, x8]
	ldr	q31, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v30.16b, v28.16b
	bit	v30.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v31.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v1.16b, v30.16b
	eor	v1.16b, v1.16b, v30.16b
	eor	v31.16b, v27.16b, v31.16b
	bit	v27.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	ldr	q28, [x10, x12]
	ldr	q29, [x10, x13]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v0.16b, v29.16b
	eor	v0.16b, v0.16b, v29.16b
	ldr	q30, [x11, x12]
	ldr	q31, [x11, x13]
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v6.16b, v31.16b
	eor	v6.16b, v6.16b, v31.16b
	ldr	q29, [x10, x8]
	ldr	q31, [x11, x8]
	eor	v12.16b, v29.16b, v12.16b
	bit	v29.16b, v0.16b, v12.16b
	eor	v0.16b, v0.16b, v12.16b
	eor	v13.16b, v31.16b, v13.16b
	bit	v31.16b, v6.16b, v13.16b
	eor	v6.16b, v6.16b, v13.16b
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v1.16b, v29.16b
	eor	v1.16b, v1.16b, v29.16b
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v4.16b, v22.16b
	eor	v4.16b, v4.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v25.16b, v10.16b, v23.16b
	eor	v10.16b, v10.16b, v23.16b
	ldp	q20, q21, [sp, #96]
	eor	v20.16b, v24.16b, v20.16b
	bit	v24.16b, v5.16b, v20.16b
	eor	v5.16b, v5.16b, v20.16b
	eor	v21.16b, v25.16b, v21.16b
	bit	v25.16b, v11.16b, v21.16b
	eor	v11.16b, v11.16b, v21.16b
	cmp	x21, #3
	b.lo	.Lntail_s012_labinius_fold_pass_h5_half
	b.hi	.Lntail_s45_labinius_fold_pass_h5_half
	bic	v20.16b, v14.16b, v24.16b
	bic	v21.16b, v17.16b, v25.16b
	eor	v14.16b, v14.16b, v24.16b
	eor	v17.16b, v17.16b, v25.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v16.16b, v15.16b, v20.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v18.16b, v18.16b, v21.16b
	b	.Lntail_flush_labinius_fold_pass_h5_half
.Lntail_s012_labinius_fold_pass_h5_half:
	cbz	x21, .Lntail_s0_labinius_fold_pass_h5_half
	tbz	x21, #1, .Lntail_s1_labinius_fold_pass_h5_half
	eor	v22.16b, v15.16b, v24.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	mvn	v14.16b, v14.16b
	mvn	v15.16b, v15.16b
	eor	v23.16b, v18.16b, v25.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mvn	v17.16b, v17.16b
	mvn	v18.16b, v18.16b
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Lntail_flush_labinius_fold_pass_h5_half
.Lntail_s0_labinius_fold_pass_h5_half:
	mvn	v14.16b, v24.16b
	mvn	v17.16b, v25.16b
	movi	v15.16b, #0
	movi	v16.16b, #0
	movi	v18.16b, #0
	movi	v19.16b, #0
	b	.Lntail_flush_labinius_fold_pass_h5_half
.Lntail_s1_labinius_fold_pass_h5_half:
	orr	v22.16b, v14.16b, v24.16b
	eor	v14.16b, v14.16b, v24.16b
	mvn	v15.16b, v22.16b
	orr	v23.16b, v17.16b, v25.16b
	eor	v17.16b, v17.16b, v25.16b
	mvn	v18.16b, v23.16b
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Lntail_flush_labinius_fold_pass_h5_half
.Lntail_s45_labinius_fold_pass_h5_half:
	tbnz	x21, #0, .Lntail_s5_labinius_fold_pass_h5_half
	eor	v22.16b, v16.16b, v24.16b
	mvn	v24.16b, v24.16b
	bit	v24.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v24.16b
	eor	v15.16b, v15.16b, v24.16b
	eor	v23.16b, v19.16b, v25.16b
	mvn	v25.16b, v25.16b
	bit	v25.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v25.16b
	eor	v18.16b, v18.16b, v25.16b
	b	.Lntail_flush_labinius_fold_pass_h5_half
.Lntail_s5_labinius_fold_pass_h5_half:
	bic	v20.16b, v14.16b, v24.16b
	bic	v21.16b, v17.16b, v25.16b
	eor	v14.16b, v14.16b, v24.16b
	eor	v17.16b, v17.16b, v25.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v24.16b, v15.16b, v20.16b
	and	v25.16b, v18.16b, v21.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v18.16b, v18.16b, v21.16b
	eor	v16.16b, v16.16b, v24.16b
	eor	v19.16b, v19.16b, v25.16b
.Lntail_flush_labinius_fold_pass_h5_half:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldr	q24, [x6, #64]
	and	v25.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v26.16b, v21.16b, v15.16b
	bit	v21.16b, v25.16b, v26.16b
	eor	v26.16b, v26.16b, v25.16b
	stp	q20, q26, [x6, #0]
	eor	v26.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v26.16b
	eor	v26.16b, v26.16b, v21.16b
	and	v25.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q26, q23, [x6, #32]
	eor	v24.16b, v24.16b, v25.16b
	str	q24, [x6, #64]
	ldp	q27, q28, [x6, #80]
	ldp	q29, q30, [x6, #112]
	ldr	q31, [x6, #144]
	and	v20.16b, v27.16b, v17.16b
	eor	v27.16b, v27.16b, v17.16b
	eor	v21.16b, v28.16b, v18.16b
	bit	v28.16b, v20.16b, v21.16b
	eor	v21.16b, v21.16b, v20.16b
	stp	q27, q21, [x6, #80]
	eor	v21.16b, v29.16b, v19.16b
	bit	v29.16b, v28.16b, v21.16b
	eor	v21.16b, v21.16b, v28.16b
	and	v20.16b, v30.16b, v29.16b
	eor	v30.16b, v30.16b, v29.16b
	stp	q21, q30, [x6, #112]
	eor	v31.16b, v31.16b, v20.16b
	str	q31, [x6, #144]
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
	add	x0, x0, #32
	add	x4, x4, #32
	add	x5, x5, #192
	add	x6, x6, #160
	subs	x7, x7, #1
	b.ne	.Lpair_labinius_fold_pass_h5_half
.Ldone_labinius_fold_pass_h5_half:
	ldp	x21, x22, [sp, #80]
	ldp	x19, x20, [sp, #64]
	ldp	d14, d15, [sp, #48]
	ldp	d12, d13, [sp, #32]
	ldp	d10, d11, [sp, #16]
	ldp	d8, d9, [sp], #128
	ret
.Lpos64_flush_labinius_fold_pass_h5_half:
	cmp	x21, #3
	b.eq	.Lp64f_3_labinius_fold_pass_h5_half
	b.hi	.Lp64f_45_labinius_fold_pass_h5_half
	tbz	x21, #1, .Lp64f_1_labinius_fold_pass_h5_half
	and	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mov	v15.16b, v22.16b
	and	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mov	v18.16b, v23.16b
	b	.Lp64f_3_labinius_fold_pass_h5_half
.Lp64f_1_labinius_fold_pass_h5_half:
	movi	v15.16b, #0
	movi	v18.16b, #0
.Lp64f_3_labinius_fold_pass_h5_half:
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Lp64f_do_labinius_fold_pass_h5_half
.Lp64f_45_labinius_fold_pass_h5_half:
	tbnz	x21, #0, .Lp64f_do_labinius_fold_pass_h5_half
	and	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	and	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
.Lp64f_do_labinius_fold_pass_h5_half:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldr	q24, [x6, #64]
	and	v25.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v26.16b, v21.16b, v15.16b
	bit	v21.16b, v25.16b, v26.16b
	eor	v26.16b, v26.16b, v25.16b
	stp	q20, q26, [x6, #0]
	eor	v26.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v26.16b
	eor	v26.16b, v26.16b, v21.16b
	and	v25.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q26, q23, [x6, #32]
	eor	v24.16b, v24.16b, v25.16b
	str	q24, [x6, #64]
	ldp	q27, q28, [x6, #80]
	ldp	q29, q30, [x6, #112]
	ldr	q31, [x6, #144]
	and	v20.16b, v27.16b, v17.16b
	eor	v27.16b, v27.16b, v17.16b
	eor	v21.16b, v28.16b, v18.16b
	bit	v28.16b, v20.16b, v21.16b
	eor	v21.16b, v21.16b, v20.16b
	stp	q27, q21, [x6, #80]
	eor	v21.16b, v29.16b, v19.16b
	bit	v29.16b, v28.16b, v21.16b
	eor	v21.16b, v21.16b, v28.16b
	and	v20.16b, v30.16b, v29.16b
	eor	v30.16b, v30.16b, v29.16b
	stp	q21, q30, [x6, #112]
	eor	v31.16b, v31.16b, v20.16b
	str	q31, [x6, #144]
	mov	w21, #0
	b	.Lpos64_labinius_fold_pass_h5_half
.Lneg64_flush_labinius_fold_pass_h5_half:
	cmp	x21, #3
	b.eq	.Ln64f_3_labinius_fold_pass_h5_half
	b.hi	.Ln64f_45_labinius_fold_pass_h5_half
	tbz	x21, #1, .Ln64f_1_labinius_fold_pass_h5_half
	orr	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mvn	v15.16b, v22.16b
	orr	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mvn	v18.16b, v23.16b
	b	.Ln64f_3_labinius_fold_pass_h5_half
.Ln64f_1_labinius_fold_pass_h5_half:
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	movi	v15.16b, #0
	movi	v18.16b, #0
.Ln64f_3_labinius_fold_pass_h5_half:
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Ln64f_do_labinius_fold_pass_h5_half
.Ln64f_45_labinius_fold_pass_h5_half:
	tbnz	x21, #0, .Ln64f_do_labinius_fold_pass_h5_half
	bic	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	mvn	v14.16b, v14.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	bic	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	mvn	v17.16b, v17.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
.Ln64f_do_labinius_fold_pass_h5_half:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldr	q24, [x6, #64]
	and	v25.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v26.16b, v21.16b, v15.16b
	bit	v21.16b, v25.16b, v26.16b
	eor	v26.16b, v26.16b, v25.16b
	stp	q20, q26, [x6, #0]
	eor	v26.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v26.16b
	eor	v26.16b, v26.16b, v21.16b
	and	v25.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q26, q23, [x6, #32]
	eor	v24.16b, v24.16b, v25.16b
	str	q24, [x6, #64]
	ldp	q27, q28, [x6, #80]
	ldp	q29, q30, [x6, #112]
	ldr	q31, [x6, #144]
	and	v20.16b, v27.16b, v17.16b
	eor	v27.16b, v27.16b, v17.16b
	eor	v21.16b, v28.16b, v18.16b
	bit	v28.16b, v20.16b, v21.16b
	eor	v21.16b, v21.16b, v20.16b
	stp	q27, q21, [x6, #80]
	eor	v21.16b, v29.16b, v19.16b
	bit	v29.16b, v28.16b, v21.16b
	eor	v21.16b, v21.16b, v28.16b
	and	v20.16b, v30.16b, v29.16b
	eor	v30.16b, v30.16b, v29.16b
	stp	q21, q30, [x6, #112]
	eor	v31.16b, v31.16b, v20.16b
	str	q31, [x6, #144]
	mov	w21, #0
	b	.Lneg64_labinius_fold_pass_h5_half
	.size	labinius_fold_pass_h5_half, .-labinius_fold_pass_h5_half

	.p2align 6
	.global	labinius_fold_pass_h5_r35_clean
	.type	labinius_fold_pass_h5_r35_clean, %function
labinius_fold_pass_h5_r35_clean:
	stp	d8, d9, [sp, #-128]!
	stp	d10, d11, [sp, #16]
	stp	d12, d13, [sp, #32]
	stp	d14, d15, [sp, #48]
	stp	x19, x20, [sp, #64]
	stp	x21, x22, [sp, #80]
	cbz	x7, .Ldone_labinius_fold_pass_h5_r35_clean
.Lpair_labinius_fold_pass_h5_r35_clean:
	mov	x10, x0
	add	x11, x0, #16
	ldr	x8, [x3], #8
	and	x9, x8, #0xffff
	ubfx	x16, x8, #16, #16
	sub	x16, x16, x9
	lsr	x16, x16, #3
	add	x15, x1, x9, lsl #1
	ubfx	x9, x8, #32, #16
	lsr	x20, x8, #48
	sub	x20, x20, x9
	lsr	x20, x20, #3
	add	x19, x2, x9, lsl #1
	ldp	q0, q1, [x5, #0]
	ldp	q2, q3, [x5, #32]
	ldp	q4, q5, [x5, #64]
	ldp	q6, q7, [x5, #96]
	ldp	q8, q9, [x5, #128]
	ldp	q10, q11, [x5, #160]
	movi	v12.16b, #0
	movi	v13.16b, #0
	mov	w21, #0
	lsr	x17, x16, #3
	cbz	x17, .Lpos_rem32_labinius_fold_pass_h5_r35_clean
	.p2align 6
.Lpos64_labinius_fold_pass_h5_r35_clean:
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v24.16b, v0.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v0.16b, v22.16b
	eor3	v25.16b, v6.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v6.16b, v23.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor3	v30.16b, v1.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v1.16b, v26.16b
	eor3	v31.16b, v7.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #16]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v0.16b, v24.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v24.16b, v28.16b
	eor3	v6.16b, v25.16b, v23.16b, v29.16b
	eor	v29.16b, v23.16b, v29.16b
	bit	v23.16b, v25.16b, v29.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q24, [x10, x9]
	ldr	q28, [x11, x9]
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v12.16b, v24.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v13.16b, v28.16b
	eor	v13.16b, v13.16b, v28.16b
	eor3	v1.16b, v30.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v30.16b, v26.16b
	eor3	v7.16b, v31.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v31.16b, v27.16b
	eor3	v25.16b, v2.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v2.16b, v22.16b
	eor3	v29.16b, v8.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v8.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q26, [x11, x13]
	eor3	v31.16b, v0.16b, v24.16b, v30.16b
	eor	v30.16b, v24.16b, v30.16b
	bit	v24.16b, v0.16b, v30.16b
	eor3	v27.16b, v6.16b, v28.16b, v26.16b
	eor	v26.16b, v28.16b, v26.16b
	bit	v28.16b, v6.16b, v26.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q26, [x11, x9]
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v26.16b, v23.16b, v26.16b
	bit	v23.16b, v13.16b, v26.16b
	eor	v13.16b, v13.16b, v26.16b
	eor3	v30.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v26.16b, v7.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v7.16b, v23.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #32]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v31.16b, v22.16b, v2.16b
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v31.16b, v2.16b
	eor3	v6.16b, v27.16b, v23.16b, v8.16b
	eor	v8.16b, v23.16b, v8.16b
	bit	v23.16b, v27.16b, v8.16b
	ldr	q31, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v27.16b, v7.16b
	bit	v27.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v22.16b, v31.16b
	eor	v31.16b, v22.16b, v31.16b
	bit	v22.16b, v30.16b, v31.16b
	eor3	v7.16b, v26.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v26.16b, v27.16b
	eor3	v2.16b, v25.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v25.16b, v22.16b
	eor3	v8.16b, v29.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v29.16b, v23.16b
	eor3	v30.16b, v3.16b, v20.16b, v24.16b
	eor	v24.16b, v20.16b, v24.16b
	bit	v20.16b, v3.16b, v24.16b
	eor3	v31.16b, v9.16b, v21.16b, v28.16b
	eor	v28.16b, v21.16b, v28.16b
	bit	v21.16b, v9.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q25, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v29.16b, v0.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v0.16b, v25.16b
	eor3	v23.16b, v6.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v6.16b, v22.16b
	ldr	q24, [x10, x8]
	ldr	q28, [x11, x8]
	ldr	q25, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v12.16b, v25.16b
	eor	v12.16b, v12.16b, v25.16b
	eor	v22.16b, v28.16b, v22.16b
	bit	v28.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v25.16b, v1.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v1.16b, v24.16b
	eor3	v22.16b, v7.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #48]
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v29.16b, v24.16b, v3.16b
	eor	v3.16b, v24.16b, v3.16b
	bit	v24.16b, v29.16b, v3.16b
	eor3	v6.16b, v23.16b, v28.16b, v9.16b
	eor	v9.16b, v28.16b, v9.16b
	bit	v28.16b, v23.16b, v9.16b
	ldr	q29, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v29.16b, v1.16b
	bit	v29.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v25.16b, v24.16b, v29.16b
	eor	v29.16b, v24.16b, v29.16b
	bit	v24.16b, v25.16b, v29.16b
	eor3	v7.16b, v22.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v22.16b, v23.16b
	eor3	v25.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v29.16b, v8.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v8.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q28, [x11, x13]
	eor3	v3.16b, v0.16b, v22.16b, v24.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v0.16b, v24.16b
	eor3	v24.16b, v6.16b, v23.16b, v28.16b
	eor	v28.16b, v23.16b, v28.16b
	bit	v23.16b, v6.16b, v28.16b
	ldr	q28, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v28.16b, v2.16b
	bit	v28.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v1.16b, v28.16b
	eor3	v28.16b, v7.16b, v23.16b, v9.16b
	eor	v9.16b, v23.16b, v9.16b
	bit	v23.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #64]
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v24.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v24.16b, v1.16b
	ldr	q24, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v24.16b, v7.16b
	bit	v24.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v24.16b
	eor	v24.16b, v9.16b, v24.16b
	bit	v9.16b, v2.16b, v24.16b
	eor3	v7.16b, v28.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v28.16b, v8.16b
	eor3	v2.16b, v25.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v25.16b, v9.16b
	eor3	v8.16b, v29.16b, v23.16b, v3.16b
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v29.16b, v3.16b
	eor3	v3.16b, v30.16b, v26.16b, v22.16b
	eor	v22.16b, v26.16b, v22.16b
	bit	v26.16b, v30.16b, v22.16b
	eor3	v9.16b, v31.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v31.16b, v23.16b
	eor3	v24.16b, v4.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v4.16b, v26.16b
	eor3	v28.16b, v10.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v10.16b, v27.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q25, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v31.16b, v0.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v0.16b, v30.16b
	eor3	v23.16b, v6.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v6.16b, v22.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v30.16b, v1.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v1.16b, v26.16b
	eor3	v22.16b, v7.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #80]
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q4, [x10, x13]
	ldr	q10, [x11, x13]
	eor3	v0.16b, v31.16b, v26.16b, v4.16b
	eor	v4.16b, v26.16b, v4.16b
	bit	v26.16b, v31.16b, v4.16b
	eor3	v6.16b, v23.16b, v27.16b, v10.16b
	eor	v10.16b, v27.16b, v10.16b
	bit	v27.16b, v23.16b, v10.16b
	ldr	q31, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v26.16b, v31.16b
	eor	v31.16b, v26.16b, v31.16b
	bit	v26.16b, v30.16b, v31.16b
	eor3	v7.16b, v22.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v22.16b, v23.16b
	eor3	v30.16b, v2.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v2.16b, v26.16b
	eor3	v31.16b, v8.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v8.16b, v27.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q26, [x10, x13]
	ldr	q27, [x11, x13]
	eor3	v4.16b, v0.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v0.16b, v26.16b
	eor3	v26.16b, v6.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v6.16b, v27.16b
	ldr	q27, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v27.16b, v2.16b
	bit	v27.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v27.16b
	eor	v27.16b, v22.16b, v27.16b
	bit	v22.16b, v1.16b, v27.16b
	eor3	v27.16b, v7.16b, v23.16b, v10.16b
	eor	v10.16b, v23.16b, v10.16b
	bit	v23.16b, v7.16b, v10.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #96]
	ldr	q10, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v4.16b, v10.16b, v8.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v4.16b, v8.16b
	ldr	q4, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v26.16b, v4.16b, v1.16b
	eor	v1.16b, v4.16b, v1.16b
	bit	v4.16b, v26.16b, v1.16b
	ldr	q26, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v26.16b, v7.16b
	bit	v26.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v10.16b, v26.16b
	eor	v26.16b, v10.16b, v26.16b
	bit	v10.16b, v2.16b, v26.16b
	eor3	v7.16b, v27.16b, v4.16b, v8.16b
	eor	v8.16b, v4.16b, v8.16b
	bit	v4.16b, v27.16b, v8.16b
	eor3	v2.16b, v30.16b, v22.16b, v10.16b
	eor	v10.16b, v22.16b, v10.16b
	bit	v22.16b, v30.16b, v10.16b
	eor3	v8.16b, v31.16b, v23.16b, v4.16b
	eor	v4.16b, v23.16b, v4.16b
	bit	v23.16b, v31.16b, v4.16b
	eor3	v26.16b, v3.16b, v25.16b, v22.16b
	eor	v22.16b, v25.16b, v22.16b
	bit	v25.16b, v3.16b, v22.16b
	eor3	v27.16b, v9.16b, v29.16b, v23.16b
	eor	v23.16b, v29.16b, v23.16b
	bit	v29.16b, v9.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v10.16b, v0.16b, v30.16b, v22.16b
	eor	v22.16b, v30.16b, v22.16b
	bit	v30.16b, v0.16b, v22.16b
	eor3	v22.16b, v6.16b, v31.16b, v23.16b
	eor	v23.16b, v31.16b, v23.16b
	bit	v31.16b, v6.16b, v23.16b
	ldr	q23, [x10, x8]
	ldr	q4, [x11, x8]
	ldr	q3, [x10, x9]
	ldr	q9, [x11, x9]
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v12.16b, v3.16b
	eor	v12.16b, v12.16b, v3.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v13.16b, v9.16b
	eor	v13.16b, v13.16b, v9.16b
	eor3	v3.16b, v1.16b, v30.16b, v23.16b
	eor	v23.16b, v30.16b, v23.16b
	bit	v30.16b, v1.16b, v23.16b
	eor3	v23.16b, v7.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v7.16b, v4.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #112]
	ldr	q9, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v10.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v10.16b, v1.16b
	ldr	q4, [x11, x12]
	ldr	q7, [x11, x13]
	eor3	v6.16b, v22.16b, v4.16b, v7.16b
	eor	v7.16b, v4.16b, v7.16b
	bit	v4.16b, v22.16b, v7.16b
	ldr	q22, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v22.16b, v1.16b
	bit	v22.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v10.16b, v7.16b
	bit	v10.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v3.16b, v9.16b, v22.16b
	eor	v22.16b, v9.16b, v22.16b
	bit	v9.16b, v3.16b, v22.16b
	eor3	v7.16b, v23.16b, v4.16b, v10.16b
	eor	v10.16b, v4.16b, v10.16b
	bit	v4.16b, v23.16b, v10.16b
	eor3	v22.16b, v2.16b, v30.16b, v9.16b
	eor	v9.16b, v30.16b, v9.16b
	bit	v30.16b, v2.16b, v9.16b
	eor3	v23.16b, v8.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v8.16b, v4.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q10, [x10, x12]
	ldr	q4, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q2, [x11, x13]
	eor3	v9.16b, v0.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v0.16b, v3.16b
	eor3	v8.16b, v6.16b, v4.16b, v2.16b
	eor	v2.16b, v4.16b, v2.16b
	bit	v4.16b, v6.16b, v2.16b
	ldr	q3, [x10, x8]
	ldr	q2, [x10, x9]
	eor	v2.16b, v3.16b, v2.16b
	bit	v3.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor3	v2.16b, v1.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v1.16b, v3.16b
	ldr	q3, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v3.16b, v4.16b, v3.16b
	bit	v4.16b, v7.16b, v3.16b
	eor	v7.16b, v7.16b, v3.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	add	x15, x15, #128
	ldr	q3, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v9.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v9.16b, v1.16b
	ldr	q9, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v8.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v8.16b, v1.16b
	ldr	q8, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v2.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v2.16b, v8.16b
	ldr	q2, [x11, x8]
	ldr	q8, [x11, x9]
	eor	v8.16b, v2.16b, v8.16b
	bit	v2.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor	v2.16b, v9.16b, v2.16b
	bit	v9.16b, v7.16b, v2.16b
	eor	v7.16b, v7.16b, v2.16b
	eor3	v2.16b, v22.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v22.16b, v3.16b
	eor3	v8.16b, v23.16b, v4.16b, v9.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v23.16b, v9.16b
	eor3	v3.16b, v26.16b, v30.16b, v10.16b
	eor	v10.16b, v30.16b, v10.16b
	bit	v30.16b, v26.16b, v10.16b
	eor3	v9.16b, v27.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v27.16b, v4.16b
	eor3	v4.16b, v24.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v24.16b, v30.16b
	eor3	v10.16b, v28.16b, v29.16b, v31.16b
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v28.16b, v31.16b
	eor	v25.16b, v20.16b, v25.16b
	bit	v20.16b, v5.16b, v25.16b
	eor	v5.16b, v5.16b, v25.16b
	eor	v29.16b, v21.16b, v29.16b
	bit	v21.16b, v11.16b, v29.16b
	eor	v11.16b, v11.16b, v29.16b
	sub	x17, x17, #1
	cmp	x21, #3
	b.hs	.Lpos64_s345_labinius_fold_pass_h5_r35_clean
	cbz	x21, .Lpos64_s0_labinius_fold_pass_h5_r35_clean
	tbnz	x21, #1, .Lpos64_s2_labinius_fold_pass_h5_r35_clean
	mov	v15.16b, v20.16b
	mov	v18.16b, v21.16b
	mov	w21, #2
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_clean
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_clean
.Lpos64_s0_labinius_fold_pass_h5_r35_clean:
	mov	v14.16b, v20.16b
	mov	v17.16b, v21.16b
	mov	w21, #1
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_clean
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_clean
.Lpos64_s2_labinius_fold_pass_h5_r35_clean:
	eor	v22.16b, v15.16b, v20.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	eor	v23.16b, v18.16b, v21.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mov	w21, #3
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_clean
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_clean
.Lpos64_s345_labinius_fold_pass_h5_r35_clean:
	b.eq	.Lpos64_s3_labinius_fold_pass_h5_r35_clean
	tbz	x21, #0, .Lpos64_s4_labinius_fold_pass_h5_r35_clean
	and	v22.16b, v14.16b, v20.16b
	and	v23.16b, v17.16b, v21.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	and	v20.16b, v15.16b, v22.16b
	and	v21.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v20.16b
	eor	v19.16b, v19.16b, v21.16b
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_clean
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_clean
.Lpos64_s3_labinius_fold_pass_h5_r35_clean:
	mov	v16.16b, v20.16b
	mov	v19.16b, v21.16b
	mov	w21, #4
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_clean
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_clean
.Lpos64_s4_labinius_fold_pass_h5_r35_clean:
	eor	v22.16b, v16.16b, v20.16b
	bit	v20.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v20.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v23.16b, v19.16b, v21.16b
	bit	v21.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v18.16b, v18.16b, v21.16b
	mov	w21, #5
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_clean
.Lpos_rem32_labinius_fold_pass_h5_r35_clean:
	tbz	x16, #2, .Lpos_rem8_labinius_fold_pass_h5_r35_clean
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q30, [x11, x13]
	eor3	v28.16b, v0.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v0.16b, v24.16b
	eor3	v31.16b, v6.16b, v27.16b, v30.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v6.16b, v30.16b
	ldr	q25, [x10, x8]
	ldr	q29, [x11, x8]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	eor	v22.16b, v25.16b, v22.16b
	bit	v25.16b, v12.16b, v22.16b
	eor	v12.16b, v12.16b, v22.16b
	eor	v23.16b, v29.16b, v23.16b
	bit	v29.16b, v13.16b, v23.16b
	eor	v13.16b, v13.16b, v23.16b
	eor3	v20.16b, v1.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v1.16b, v25.16b
	eor3	v21.16b, v7.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v7.16b, v29.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #16]
	ldr	q24, [x10, x12]
	ldr	q30, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v0.16b, v28.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v28.16b, v22.16b
	eor3	v6.16b, v31.16b, v30.16b, v23.16b
	eor	v23.16b, v30.16b, v23.16b
	bit	v30.16b, v31.16b, v23.16b
	ldr	q25, [x10, x8]
	ldr	q29, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v28.16b, v25.16b, v28.16b
	bit	v25.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v1.16b, v20.16b, v24.16b, v25.16b
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v20.16b, v25.16b
	eor3	v7.16b, v21.16b, v30.16b, v29.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v21.16b, v29.16b
	eor3	v31.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v23.16b, v8.16b, v27.16b, v30.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q22, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q25, [x11, x13]
	eor3	v21.16b, v0.16b, v28.16b, v20.16b
	eor	v20.16b, v28.16b, v20.16b
	bit	v28.16b, v0.16b, v20.16b
	eor3	v29.16b, v6.16b, v22.16b, v25.16b
	eor	v25.16b, v22.16b, v25.16b
	bit	v22.16b, v6.16b, v25.16b
	ldr	q24, [x10, x8]
	ldr	q30, [x11, x8]
	ldr	q20, [x10, x9]
	ldr	q25, [x11, x9]
	eor	v20.16b, v24.16b, v20.16b
	bit	v24.16b, v12.16b, v20.16b
	eor	v12.16b, v12.16b, v20.16b
	eor	v25.16b, v30.16b, v25.16b
	bit	v30.16b, v13.16b, v25.16b
	eor	v13.16b, v13.16b, v25.16b
	eor3	v20.16b, v1.16b, v28.16b, v24.16b
	eor	v24.16b, v28.16b, v24.16b
	bit	v28.16b, v1.16b, v24.16b
	eor3	v25.16b, v7.16b, v22.16b, v30.16b
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v7.16b, v30.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #32]
	ldr	q24, [x10, x12]
	ldr	q30, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v21.16b, v24.16b, v2.16b
	eor	v2.16b, v24.16b, v2.16b
	bit	v24.16b, v21.16b, v2.16b
	eor3	v6.16b, v29.16b, v30.16b, v8.16b
	eor	v8.16b, v30.16b, v8.16b
	bit	v30.16b, v29.16b, v8.16b
	ldr	q21, [x10, x8]
	ldr	q29, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v21.16b, v1.16b
	bit	v21.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v29.16b, v7.16b
	bit	v29.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v20.16b, v24.16b, v21.16b
	eor	v21.16b, v24.16b, v21.16b
	bit	v24.16b, v20.16b, v21.16b
	eor3	v7.16b, v25.16b, v30.16b, v29.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v25.16b, v29.16b
	eor3	v2.16b, v31.16b, v28.16b, v24.16b
	eor	v24.16b, v28.16b, v24.16b
	bit	v28.16b, v31.16b, v24.16b
	eor3	v8.16b, v23.16b, v22.16b, v30.16b
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v23.16b, v30.16b
	eor3	v20.16b, v3.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v3.16b, v28.16b
	eor3	v21.16b, v9.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v9.16b, v22.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q25, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q31, [x10, x13]
	ldr	q24, [x11, x13]
	eor3	v23.16b, v0.16b, v25.16b, v31.16b
	eor	v31.16b, v25.16b, v31.16b
	bit	v25.16b, v0.16b, v31.16b
	eor3	v30.16b, v6.16b, v29.16b, v24.16b
	eor	v24.16b, v29.16b, v24.16b
	bit	v29.16b, v6.16b, v24.16b
	ldr	q28, [x10, x8]
	ldr	q22, [x11, x8]
	ldr	q31, [x10, x9]
	ldr	q24, [x11, x9]
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v12.16b, v31.16b
	eor	v12.16b, v12.16b, v31.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v13.16b, v24.16b
	eor	v13.16b, v13.16b, v24.16b
	eor3	v31.16b, v1.16b, v25.16b, v28.16b
	eor	v28.16b, v25.16b, v28.16b
	bit	v25.16b, v1.16b, v28.16b
	eor3	v24.16b, v7.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v7.16b, v22.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #48]
	ldr	q28, [x10, x12]
	ldr	q22, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v23.16b, v28.16b, v3.16b
	eor	v3.16b, v28.16b, v3.16b
	bit	v28.16b, v23.16b, v3.16b
	eor3	v6.16b, v30.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v30.16b, v9.16b
	ldr	q23, [x10, x8]
	ldr	q30, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v23.16b, v1.16b
	bit	v23.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v30.16b, v7.16b
	bit	v30.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v31.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v31.16b, v23.16b
	eor3	v7.16b, v24.16b, v22.16b, v30.16b
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v24.16b, v30.16b
	eor3	v31.16b, v2.16b, v25.16b, v28.16b
	eor	v28.16b, v25.16b, v28.16b
	bit	v25.16b, v2.16b, v28.16b
	eor3	v23.16b, v8.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v8.16b, v22.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q30, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v3.16b, v0.16b, v24.16b, v28.16b
	eor	v28.16b, v24.16b, v28.16b
	bit	v24.16b, v0.16b, v28.16b
	eor3	v28.16b, v6.16b, v30.16b, v22.16b
	eor	v22.16b, v30.16b, v22.16b
	bit	v30.16b, v6.16b, v22.16b
	ldr	q22, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v22.16b, v7.16b, v30.16b, v9.16b
	eor	v9.16b, v30.16b, v9.16b
	bit	v30.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v28.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v28.16b, v1.16b
	ldr	q28, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v28.16b, v7.16b
	bit	v28.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v28.16b
	eor	v28.16b, v9.16b, v28.16b
	bit	v9.16b, v2.16b, v28.16b
	eor3	v7.16b, v22.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v22.16b, v8.16b
	eor3	v2.16b, v31.16b, v24.16b, v9.16b
	eor	v9.16b, v24.16b, v9.16b
	bit	v24.16b, v31.16b, v9.16b
	eor3	v8.16b, v23.16b, v30.16b, v3.16b
	eor	v3.16b, v30.16b, v3.16b
	bit	v30.16b, v23.16b, v3.16b
	eor3	v3.16b, v20.16b, v25.16b, v24.16b
	eor	v24.16b, v25.16b, v24.16b
	bit	v25.16b, v20.16b, v24.16b
	eor3	v9.16b, v21.16b, v29.16b, v30.16b
	eor	v30.16b, v29.16b, v30.16b
	bit	v29.16b, v21.16b, v30.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v4.16b, v25.16b
	eor	v4.16b, v4.16b, v25.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v10.16b, v29.16b
	eor	v10.16b, v10.16b, v29.16b
	and	v20.16b, v26.16b, v5.16b
	and	v21.16b, v27.16b, v11.16b
	eor	v5.16b, v5.16b, v26.16b
	eor	v11.16b, v11.16b, v27.16b
	add	x15, x15, #64
	cmp	x21, #3
	b.hs	.Lpos32_s345_labinius_fold_pass_h5_r35_clean
	cbz	x21, .Lpos32_s0_labinius_fold_pass_h5_r35_clean
	tbnz	x21, #1, .Lpos32_s2_labinius_fold_pass_h5_r35_clean
	mov	v15.16b, v20.16b
	mov	v18.16b, v21.16b
	mov	w21, #2
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_clean
.Lpos32_s0_labinius_fold_pass_h5_r35_clean:
	mov	v14.16b, v20.16b
	mov	v17.16b, v21.16b
	mov	w21, #1
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_clean
.Lpos32_s2_labinius_fold_pass_h5_r35_clean:
	eor	v22.16b, v15.16b, v20.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	eor	v23.16b, v18.16b, v21.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mov	w21, #3
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_clean
.Lpos32_s345_labinius_fold_pass_h5_r35_clean:
	b.eq	.Lpos32_s3_labinius_fold_pass_h5_r35_clean
	tbz	x21, #0, .Lpos32_s4_labinius_fold_pass_h5_r35_clean
	and	v22.16b, v14.16b, v20.16b
	and	v23.16b, v17.16b, v21.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	and	v20.16b, v15.16b, v22.16b
	and	v21.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v20.16b
	eor	v19.16b, v19.16b, v21.16b
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_clean
.Lpos32_s3_labinius_fold_pass_h5_r35_clean:
	mov	v16.16b, v20.16b
	mov	v19.16b, v21.16b
	mov	w21, #4
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_clean
.Lpos32_s4_labinius_fold_pass_h5_r35_clean:
	eor	v22.16b, v16.16b, v20.16b
	bit	v20.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v20.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v23.16b, v19.16b, v21.16b
	bit	v21.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v18.16b, v18.16b, v21.16b
	mov	w21, #5
.Lpos_rem8_labinius_fold_pass_h5_r35_clean:
	movi	v22.16b, #0
	movi	v23.16b, #0
	movi	v24.16b, #0
	movi	v25.16b, #0
	and	x17, x16, #3
	cbz	x17, .Lpos_tail_labinius_fold_pass_h5_r35_clean
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor	v0.16b, v0.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q30, [x10, x8]
	ldr	q31, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v30.16b, v28.16b
	bit	v30.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v31.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v1.16b, v30.16b
	eor	v1.16b, v1.16b, v30.16b
	eor	v31.16b, v27.16b, v31.16b
	bit	v27.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x10, x13]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v0.16b, v29.16b
	eor	v0.16b, v0.16b, v29.16b
	ldr	q30, [x11, x12]
	ldr	q31, [x11, x13]
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v6.16b, v31.16b
	eor	v6.16b, v6.16b, v31.16b
	ldr	q29, [x10, x8]
	ldr	q31, [x10, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v12.16b, v31.16b
	eor	v12.16b, v12.16b, v31.16b
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v1.16b, v29.16b
	eor	v1.16b, v1.16b, v29.16b
	ldr	q31, [x11, x8]
	ldr	q29, [x11, x9]
	eor	v29.16b, v31.16b, v29.16b
	bit	v31.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
	add	x15, x15, #16
	cmp	x17, #1
	b.eq	.Lpos_tail_labinius_fold_pass_h5_r35_clean
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	mov	v24.16b, v22.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	mov	v25.16b, v23.16b
	movi	v22.16b, #0
	movi	v23.16b, #0
	add	x15, x15, #16
	cmp	x17, #2
	b.eq	.Lpos_tail_labinius_fold_pass_h5_r35_clean
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
.Lpos_tail_labinius_fold_pass_h5_r35_clean:
	ldp	x14, x22, [x4, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v4.16b, v22.16b
	eor	v4.16b, v4.16b, v22.16b
	mvn	v20.16b, v24.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v25.16b, v10.16b, v23.16b
	eor	v10.16b, v10.16b, v23.16b
	mvn	v21.16b, v25.16b
	stp	q20, q21, [sp, #96]
	lsr	x8, x16, #3
	ubfx	x9, x16, #2, #1
	add	x8, x8, x9
	lsr	x9, x20, #3
	add	x8, x8, x9
	ubfx	x9, x20, #2, #1
	add	x8, x8, x9
	cmp	x8, #6
	b.le	.Lmid_norm_labinius_fold_pass_h5_r35_clean
	cmp	x21, #3
	b.lo	.Lmid_f012_labinius_fold_pass_h5_r35_clean
	b.eq	.Lmid_f3_labinius_fold_pass_h5_r35_clean
	tbnz	x21, #0, .Lmid_flush_do_labinius_fold_pass_h5_r35_clean
	and	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	and	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
	b	.Lmid_flush_do_labinius_fold_pass_h5_r35_clean
.Lmid_f012_labinius_fold_pass_h5_r35_clean:
	cbz	x21, .Lskip_mid_flush_labinius_fold_pass_h5_r35_clean
	tbz	x21, #1, .Lmid_f1_labinius_fold_pass_h5_r35_clean
	and	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mov	v15.16b, v22.16b
	and	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mov	v18.16b, v23.16b
	b	.Lmid_f3_labinius_fold_pass_h5_r35_clean
.Lmid_f1_labinius_fold_pass_h5_r35_clean:
	movi	v15.16b, #0
	movi	v18.16b, #0
.Lmid_f3_labinius_fold_pass_h5_r35_clean:
	movi	v16.16b, #0
	movi	v19.16b, #0
.Lmid_flush_do_labinius_fold_pass_h5_r35_clean:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldp	q24, q25, [x6, #64]
	ldp	q26, q27, [x6, #96]
	ldp	q28, q29, [x6, #128]
	and	v30.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v31.16b, v21.16b, v15.16b
	bit	v21.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	stp	q20, q31, [x6, #0]
	eor	v30.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v30.16b
	eor	v30.16b, v30.16b, v21.16b
	and	v31.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q30, q23, [x6, #32]
	eor	v24.16b, v24.16b, v31.16b
	and	v30.16b, v25.16b, v17.16b
	eor	v25.16b, v25.16b, v17.16b
	stp	q24, q25, [x6, #64]
	eor	v31.16b, v26.16b, v18.16b
	bit	v26.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	eor	v20.16b, v27.16b, v19.16b
	bit	v27.16b, v26.16b, v20.16b
	eor	v20.16b, v20.16b, v26.16b
	stp	q31, q20, [x6, #96]
	and	v30.16b, v28.16b, v27.16b
	eor	v28.16b, v28.16b, v27.16b
	eor	v29.16b, v29.16b, v30.16b
	stp	q28, q29, [x6, #128]
	mov	w21, #0
	b	.Lskip_mid_flush_labinius_fold_pass_h5_r35_clean
.Lmid_norm_labinius_fold_pass_h5_r35_clean:
	cmp	x21, #3
	b.eq	.Lskip_mid_flush_labinius_fold_pass_h5_r35_clean
	b.hi	.Lmid_n45_labinius_fold_pass_h5_r35_clean
	cbz	x21, .Lskip_mid_flush_labinius_fold_pass_h5_r35_clean
	tbz	x21, #1, .Lmid_n1_labinius_fold_pass_h5_r35_clean
	and	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mov	v15.16b, v22.16b
	and	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mov	v18.16b, v23.16b
	mov	w21, #3
	b	.Lskip_mid_flush_labinius_fold_pass_h5_r35_clean
.Lmid_n1_labinius_fold_pass_h5_r35_clean:
	movi	v15.16b, #0
	movi	v18.16b, #0
	mov	w21, #3
	b	.Lskip_mid_flush_labinius_fold_pass_h5_r35_clean
.Lmid_n45_labinius_fold_pass_h5_r35_clean:
	tbnz	x21, #0, .Lskip_mid_flush_labinius_fold_pass_h5_r35_clean
	and	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	and	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
	mov	w21, #5
.Lskip_mid_flush_labinius_fold_pass_h5_r35_clean:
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
	mvn	v12.16b, v12.16b
	mvn	v13.16b, v13.16b
	lsr	x17, x20, #3
	cbz	x17, .Lneg_rem32_labinius_fold_pass_h5_r35_clean
	.p2align 6
.Lneg64_labinius_fold_pass_h5_r35_clean:
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v24.16b, v0.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v0.16b, v22.16b
	eor3	v25.16b, v6.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v6.16b, v23.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor3	v30.16b, v1.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v1.16b, v26.16b
	eor3	v31.16b, v7.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #16]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v0.16b, v24.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v24.16b, v28.16b
	eor3	v6.16b, v25.16b, v23.16b, v29.16b
	eor	v29.16b, v23.16b, v29.16b
	bit	v23.16b, v25.16b, v29.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q24, [x10, x9]
	ldr	q28, [x11, x9]
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v12.16b, v24.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v13.16b, v28.16b
	eor	v13.16b, v13.16b, v28.16b
	eor3	v1.16b, v30.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v30.16b, v26.16b
	eor3	v7.16b, v31.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v31.16b, v27.16b
	eor3	v25.16b, v2.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v2.16b, v22.16b
	eor3	v29.16b, v8.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v8.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q26, [x11, x13]
	eor3	v31.16b, v0.16b, v24.16b, v30.16b
	eor	v30.16b, v24.16b, v30.16b
	bit	v24.16b, v0.16b, v30.16b
	eor3	v27.16b, v6.16b, v28.16b, v26.16b
	eor	v26.16b, v28.16b, v26.16b
	bit	v28.16b, v6.16b, v26.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q26, [x11, x9]
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v26.16b, v23.16b, v26.16b
	bit	v23.16b, v13.16b, v26.16b
	eor	v13.16b, v13.16b, v26.16b
	eor3	v30.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v26.16b, v7.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v7.16b, v23.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #32]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v31.16b, v22.16b, v2.16b
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v31.16b, v2.16b
	eor3	v6.16b, v27.16b, v23.16b, v8.16b
	eor	v8.16b, v23.16b, v8.16b
	bit	v23.16b, v27.16b, v8.16b
	ldr	q31, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v27.16b, v7.16b
	bit	v27.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v22.16b, v31.16b
	eor	v31.16b, v22.16b, v31.16b
	bit	v22.16b, v30.16b, v31.16b
	eor3	v7.16b, v26.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v26.16b, v27.16b
	eor3	v2.16b, v25.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v25.16b, v22.16b
	eor3	v8.16b, v29.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v29.16b, v23.16b
	eor3	v30.16b, v3.16b, v20.16b, v24.16b
	eor	v24.16b, v20.16b, v24.16b
	bit	v20.16b, v3.16b, v24.16b
	eor3	v31.16b, v9.16b, v21.16b, v28.16b
	eor	v28.16b, v21.16b, v28.16b
	bit	v21.16b, v9.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q25, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v29.16b, v0.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v0.16b, v25.16b
	eor3	v23.16b, v6.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v6.16b, v22.16b
	ldr	q24, [x10, x8]
	ldr	q28, [x11, x8]
	ldr	q25, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v12.16b, v25.16b
	eor	v12.16b, v12.16b, v25.16b
	eor	v22.16b, v28.16b, v22.16b
	bit	v28.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v25.16b, v1.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v1.16b, v24.16b
	eor3	v22.16b, v7.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #48]
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v29.16b, v24.16b, v3.16b
	eor	v3.16b, v24.16b, v3.16b
	bit	v24.16b, v29.16b, v3.16b
	eor3	v6.16b, v23.16b, v28.16b, v9.16b
	eor	v9.16b, v28.16b, v9.16b
	bit	v28.16b, v23.16b, v9.16b
	ldr	q29, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v29.16b, v1.16b
	bit	v29.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v25.16b, v24.16b, v29.16b
	eor	v29.16b, v24.16b, v29.16b
	bit	v24.16b, v25.16b, v29.16b
	eor3	v7.16b, v22.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v22.16b, v23.16b
	eor3	v25.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v29.16b, v8.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v8.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q28, [x11, x13]
	eor3	v3.16b, v0.16b, v22.16b, v24.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v0.16b, v24.16b
	eor3	v24.16b, v6.16b, v23.16b, v28.16b
	eor	v28.16b, v23.16b, v28.16b
	bit	v23.16b, v6.16b, v28.16b
	ldr	q28, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v28.16b, v2.16b
	bit	v28.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v1.16b, v28.16b
	eor3	v28.16b, v7.16b, v23.16b, v9.16b
	eor	v9.16b, v23.16b, v9.16b
	bit	v23.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #64]
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v24.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v24.16b, v1.16b
	ldr	q24, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v24.16b, v7.16b
	bit	v24.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v24.16b
	eor	v24.16b, v9.16b, v24.16b
	bit	v9.16b, v2.16b, v24.16b
	eor3	v7.16b, v28.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v28.16b, v8.16b
	eor3	v2.16b, v25.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v25.16b, v9.16b
	eor3	v8.16b, v29.16b, v23.16b, v3.16b
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v29.16b, v3.16b
	eor3	v3.16b, v30.16b, v26.16b, v22.16b
	eor	v22.16b, v26.16b, v22.16b
	bit	v26.16b, v30.16b, v22.16b
	eor3	v9.16b, v31.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v31.16b, v23.16b
	eor3	v24.16b, v4.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v4.16b, v26.16b
	eor3	v28.16b, v10.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v10.16b, v27.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q25, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v31.16b, v0.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v0.16b, v30.16b
	eor3	v23.16b, v6.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v6.16b, v22.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v30.16b, v1.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v1.16b, v26.16b
	eor3	v22.16b, v7.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #80]
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q4, [x10, x13]
	ldr	q10, [x11, x13]
	eor3	v0.16b, v31.16b, v26.16b, v4.16b
	eor	v4.16b, v26.16b, v4.16b
	bit	v26.16b, v31.16b, v4.16b
	eor3	v6.16b, v23.16b, v27.16b, v10.16b
	eor	v10.16b, v27.16b, v10.16b
	bit	v27.16b, v23.16b, v10.16b
	ldr	q31, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v26.16b, v31.16b
	eor	v31.16b, v26.16b, v31.16b
	bit	v26.16b, v30.16b, v31.16b
	eor3	v7.16b, v22.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v22.16b, v23.16b
	eor3	v30.16b, v2.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v2.16b, v26.16b
	eor3	v31.16b, v8.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v8.16b, v27.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q26, [x10, x13]
	ldr	q27, [x11, x13]
	eor3	v4.16b, v0.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v0.16b, v26.16b
	eor3	v26.16b, v6.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v6.16b, v27.16b
	ldr	q27, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v27.16b, v2.16b
	bit	v27.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v27.16b
	eor	v27.16b, v22.16b, v27.16b
	bit	v22.16b, v1.16b, v27.16b
	eor3	v27.16b, v7.16b, v23.16b, v10.16b
	eor	v10.16b, v23.16b, v10.16b
	bit	v23.16b, v7.16b, v10.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #96]
	ldr	q10, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v4.16b, v10.16b, v8.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v4.16b, v8.16b
	ldr	q4, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v26.16b, v4.16b, v1.16b
	eor	v1.16b, v4.16b, v1.16b
	bit	v4.16b, v26.16b, v1.16b
	ldr	q26, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v26.16b, v7.16b
	bit	v26.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v10.16b, v26.16b
	eor	v26.16b, v10.16b, v26.16b
	bit	v10.16b, v2.16b, v26.16b
	eor3	v7.16b, v27.16b, v4.16b, v8.16b
	eor	v8.16b, v4.16b, v8.16b
	bit	v4.16b, v27.16b, v8.16b
	eor3	v2.16b, v30.16b, v22.16b, v10.16b
	eor	v10.16b, v22.16b, v10.16b
	bit	v22.16b, v30.16b, v10.16b
	eor3	v8.16b, v31.16b, v23.16b, v4.16b
	eor	v4.16b, v23.16b, v4.16b
	bit	v23.16b, v31.16b, v4.16b
	eor3	v26.16b, v3.16b, v25.16b, v22.16b
	eor	v22.16b, v25.16b, v22.16b
	bit	v25.16b, v3.16b, v22.16b
	eor3	v27.16b, v9.16b, v29.16b, v23.16b
	eor	v23.16b, v29.16b, v23.16b
	bit	v29.16b, v9.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v10.16b, v0.16b, v30.16b, v22.16b
	eor	v22.16b, v30.16b, v22.16b
	bit	v30.16b, v0.16b, v22.16b
	eor3	v22.16b, v6.16b, v31.16b, v23.16b
	eor	v23.16b, v31.16b, v23.16b
	bit	v31.16b, v6.16b, v23.16b
	ldr	q23, [x10, x8]
	ldr	q4, [x11, x8]
	ldr	q3, [x10, x9]
	ldr	q9, [x11, x9]
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v12.16b, v3.16b
	eor	v12.16b, v12.16b, v3.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v13.16b, v9.16b
	eor	v13.16b, v13.16b, v9.16b
	eor3	v3.16b, v1.16b, v30.16b, v23.16b
	eor	v23.16b, v30.16b, v23.16b
	bit	v30.16b, v1.16b, v23.16b
	eor3	v23.16b, v7.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v7.16b, v4.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #112]
	ldr	q9, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v10.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v10.16b, v1.16b
	ldr	q4, [x11, x12]
	ldr	q7, [x11, x13]
	eor3	v6.16b, v22.16b, v4.16b, v7.16b
	eor	v7.16b, v4.16b, v7.16b
	bit	v4.16b, v22.16b, v7.16b
	ldr	q22, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v22.16b, v1.16b
	bit	v22.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v10.16b, v7.16b
	bit	v10.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v3.16b, v9.16b, v22.16b
	eor	v22.16b, v9.16b, v22.16b
	bit	v9.16b, v3.16b, v22.16b
	eor3	v7.16b, v23.16b, v4.16b, v10.16b
	eor	v10.16b, v4.16b, v10.16b
	bit	v4.16b, v23.16b, v10.16b
	eor3	v22.16b, v2.16b, v30.16b, v9.16b
	eor	v9.16b, v30.16b, v9.16b
	bit	v30.16b, v2.16b, v9.16b
	eor3	v23.16b, v8.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v8.16b, v4.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q10, [x10, x12]
	ldr	q4, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q2, [x11, x13]
	eor3	v9.16b, v0.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v0.16b, v3.16b
	eor3	v8.16b, v6.16b, v4.16b, v2.16b
	eor	v2.16b, v4.16b, v2.16b
	bit	v4.16b, v6.16b, v2.16b
	ldr	q3, [x10, x8]
	ldr	q2, [x10, x9]
	eor	v2.16b, v3.16b, v2.16b
	bit	v3.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor3	v2.16b, v1.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v1.16b, v3.16b
	ldr	q3, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v3.16b, v4.16b, v3.16b
	bit	v4.16b, v7.16b, v3.16b
	eor	v7.16b, v7.16b, v3.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	add	x19, x19, #128
	ldr	q3, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v9.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v9.16b, v1.16b
	ldr	q9, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v8.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v8.16b, v1.16b
	ldr	q8, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v2.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v2.16b, v8.16b
	ldr	q2, [x11, x8]
	ldr	q8, [x11, x9]
	eor	v8.16b, v2.16b, v8.16b
	bit	v2.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor	v2.16b, v9.16b, v2.16b
	bit	v9.16b, v7.16b, v2.16b
	eor	v7.16b, v7.16b, v2.16b
	eor3	v2.16b, v22.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v22.16b, v3.16b
	eor3	v8.16b, v23.16b, v4.16b, v9.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v23.16b, v9.16b
	eor3	v3.16b, v26.16b, v30.16b, v10.16b
	eor	v10.16b, v30.16b, v10.16b
	bit	v30.16b, v26.16b, v10.16b
	eor3	v9.16b, v27.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v27.16b, v4.16b
	eor3	v4.16b, v24.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v24.16b, v30.16b
	eor3	v10.16b, v28.16b, v29.16b, v31.16b
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v28.16b, v31.16b
	eor	v25.16b, v20.16b, v25.16b
	bit	v20.16b, v5.16b, v25.16b
	eor	v5.16b, v5.16b, v25.16b
	eor	v29.16b, v21.16b, v29.16b
	bit	v21.16b, v11.16b, v29.16b
	eor	v11.16b, v11.16b, v29.16b
	sub	x17, x17, #1
	cmp	x21, #3
	b.hs	.Lneg64_s345_labinius_fold_pass_h5_r35_clean
	cbz	x21, .Lneg64_s0_labinius_fold_pass_h5_r35_clean
	tbnz	x21, #1, .Lneg64_s2_labinius_fold_pass_h5_r35_clean
	mov	v15.16b, v20.16b
	mov	v18.16b, v21.16b
	mov	w21, #2
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_clean
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_clean
.Lneg64_s0_labinius_fold_pass_h5_r35_clean:
	mov	v14.16b, v20.16b
	mov	v17.16b, v21.16b
	mov	w21, #1
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_clean
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_clean
.Lneg64_s2_labinius_fold_pass_h5_r35_clean:
	eor	v22.16b, v15.16b, v20.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	mvn	v14.16b, v14.16b
	mvn	v15.16b, v15.16b
	eor	v23.16b, v18.16b, v21.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mvn	v17.16b, v17.16b
	mvn	v18.16b, v18.16b
	mov	w21, #3
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_clean
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_clean
.Lneg64_s345_labinius_fold_pass_h5_r35_clean:
	b.eq	.Lneg64_s3_labinius_fold_pass_h5_r35_clean
	tbz	x21, #0, .Lneg64_s4_labinius_fold_pass_h5_r35_clean
	bic	v22.16b, v14.16b, v20.16b
	bic	v23.16b, v17.16b, v21.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v20.16b, v15.16b, v22.16b
	and	v21.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v20.16b
	eor	v19.16b, v19.16b, v21.16b
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_clean
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_clean
.Lneg64_s3_labinius_fold_pass_h5_r35_clean:
	mov	v16.16b, v20.16b
	mov	v19.16b, v21.16b
	mov	w21, #4
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_clean
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_clean
.Lneg64_s4_labinius_fold_pass_h5_r35_clean:
	eor	v22.16b, v16.16b, v20.16b
	mvn	v20.16b, v20.16b
	bit	v20.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v20.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v23.16b, v19.16b, v21.16b
	mvn	v21.16b, v21.16b
	bit	v21.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v18.16b, v18.16b, v21.16b
	mov	w21, #5
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_clean
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_clean
.Lneg_rem32_labinius_fold_pass_h5_r35_clean:
	tbz	x20, #2, .Lneg_rem8_labinius_fold_pass_h5_r35_clean
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v24.16b, v0.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v0.16b, v22.16b
	eor3	v25.16b, v6.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v6.16b, v23.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor3	v30.16b, v1.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v1.16b, v26.16b
	eor3	v31.16b, v7.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #16]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v0.16b, v24.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v24.16b, v28.16b
	eor3	v6.16b, v25.16b, v23.16b, v29.16b
	eor	v29.16b, v23.16b, v29.16b
	bit	v23.16b, v25.16b, v29.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q24, [x10, x9]
	ldr	q28, [x11, x9]
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v12.16b, v24.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v13.16b, v28.16b
	eor	v13.16b, v13.16b, v28.16b
	eor3	v1.16b, v30.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v30.16b, v26.16b
	eor3	v7.16b, v31.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v31.16b, v27.16b
	eor3	v25.16b, v2.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v2.16b, v22.16b
	eor3	v29.16b, v8.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v8.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q26, [x11, x13]
	eor3	v31.16b, v0.16b, v24.16b, v30.16b
	eor	v30.16b, v24.16b, v30.16b
	bit	v24.16b, v0.16b, v30.16b
	eor3	v27.16b, v6.16b, v28.16b, v26.16b
	eor	v26.16b, v28.16b, v26.16b
	bit	v28.16b, v6.16b, v26.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q26, [x11, x9]
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v26.16b, v23.16b, v26.16b
	bit	v23.16b, v13.16b, v26.16b
	eor	v13.16b, v13.16b, v26.16b
	eor3	v30.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v26.16b, v7.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v7.16b, v23.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #32]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v31.16b, v22.16b, v2.16b
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v31.16b, v2.16b
	eor3	v6.16b, v27.16b, v23.16b, v8.16b
	eor	v8.16b, v23.16b, v8.16b
	bit	v23.16b, v27.16b, v8.16b
	ldr	q31, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v27.16b, v7.16b
	bit	v27.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v22.16b, v31.16b
	eor	v31.16b, v22.16b, v31.16b
	bit	v22.16b, v30.16b, v31.16b
	eor3	v7.16b, v26.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v26.16b, v27.16b
	eor3	v2.16b, v25.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v25.16b, v22.16b
	eor3	v8.16b, v29.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v29.16b, v23.16b
	eor3	v30.16b, v3.16b, v20.16b, v24.16b
	eor	v24.16b, v20.16b, v24.16b
	bit	v20.16b, v3.16b, v24.16b
	eor3	v31.16b, v9.16b, v21.16b, v28.16b
	eor	v28.16b, v21.16b, v28.16b
	bit	v21.16b, v9.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q25, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v29.16b, v0.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v0.16b, v25.16b
	eor3	v23.16b, v6.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v6.16b, v22.16b
	ldr	q24, [x10, x8]
	ldr	q28, [x11, x8]
	ldr	q25, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v12.16b, v25.16b
	eor	v12.16b, v12.16b, v25.16b
	eor	v22.16b, v28.16b, v22.16b
	bit	v28.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v25.16b, v1.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v1.16b, v24.16b
	eor3	v22.16b, v7.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #48]
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v29.16b, v24.16b, v3.16b
	eor	v3.16b, v24.16b, v3.16b
	bit	v24.16b, v29.16b, v3.16b
	eor3	v6.16b, v23.16b, v28.16b, v9.16b
	eor	v9.16b, v28.16b, v9.16b
	bit	v28.16b, v23.16b, v9.16b
	ldr	q29, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v29.16b, v1.16b
	bit	v29.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v25.16b, v24.16b, v29.16b
	eor	v29.16b, v24.16b, v29.16b
	bit	v24.16b, v25.16b, v29.16b
	eor3	v7.16b, v22.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v22.16b, v23.16b
	eor3	v25.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v29.16b, v8.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v8.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q28, [x11, x13]
	eor3	v3.16b, v0.16b, v22.16b, v24.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v0.16b, v24.16b
	eor3	v24.16b, v6.16b, v23.16b, v28.16b
	eor	v28.16b, v23.16b, v28.16b
	bit	v23.16b, v6.16b, v28.16b
	ldr	q28, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v28.16b, v2.16b
	bit	v28.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v1.16b, v28.16b
	eor3	v28.16b, v7.16b, v23.16b, v9.16b
	eor	v9.16b, v23.16b, v9.16b
	bit	v23.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v24.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v24.16b, v1.16b
	ldr	q24, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v24.16b, v7.16b
	bit	v24.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v24.16b
	eor	v24.16b, v9.16b, v24.16b
	bit	v9.16b, v2.16b, v24.16b
	eor3	v7.16b, v28.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v28.16b, v8.16b
	eor3	v2.16b, v25.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v25.16b, v9.16b
	eor3	v8.16b, v29.16b, v23.16b, v3.16b
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v29.16b, v3.16b
	eor3	v3.16b, v30.16b, v26.16b, v22.16b
	eor	v22.16b, v26.16b, v22.16b
	bit	v26.16b, v30.16b, v22.16b
	eor3	v9.16b, v31.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v31.16b, v23.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v4.16b, v26.16b
	eor	v4.16b, v4.16b, v26.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v10.16b, v27.16b
	eor	v10.16b, v10.16b, v27.16b
	orr	v24.16b, v20.16b, v5.16b
	orr	v28.16b, v21.16b, v11.16b
	eor	v5.16b, v5.16b, v20.16b
	eor	v11.16b, v11.16b, v21.16b
	mvn	v5.16b, v5.16b
	mvn	v11.16b, v11.16b
	add	x19, x19, #64
	cmp	x21, #3
	b.hs	.Lneg32_s345_labinius_fold_pass_h5_r35_clean
	cbz	x21, .Lneg32_s0_labinius_fold_pass_h5_r35_clean
	tbnz	x21, #1, .Lneg32_s2_labinius_fold_pass_h5_r35_clean
	mov	v15.16b, v24.16b
	mov	v18.16b, v28.16b
	mov	w21, #2
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_clean
.Lneg32_s0_labinius_fold_pass_h5_r35_clean:
	mov	v14.16b, v24.16b
	mov	v17.16b, v28.16b
	mov	w21, #1
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_clean
.Lneg32_s2_labinius_fold_pass_h5_r35_clean:
	eor	v22.16b, v15.16b, v24.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	mvn	v14.16b, v14.16b
	mvn	v15.16b, v15.16b
	eor	v23.16b, v18.16b, v28.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mvn	v17.16b, v17.16b
	mvn	v18.16b, v18.16b
	mov	w21, #3
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_clean
.Lneg32_s345_labinius_fold_pass_h5_r35_clean:
	b.eq	.Lneg32_s3_labinius_fold_pass_h5_r35_clean
	tbz	x21, #0, .Lneg32_s4_labinius_fold_pass_h5_r35_clean
	bic	v22.16b, v14.16b, v24.16b
	bic	v23.16b, v17.16b, v28.16b
	eor	v14.16b, v14.16b, v24.16b
	eor	v17.16b, v17.16b, v28.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v24.16b, v15.16b, v22.16b
	and	v28.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v24.16b
	eor	v19.16b, v19.16b, v28.16b
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_clean
.Lneg32_s3_labinius_fold_pass_h5_r35_clean:
	mov	v16.16b, v24.16b
	mov	v19.16b, v28.16b
	mov	w21, #4
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_clean
.Lneg32_s4_labinius_fold_pass_h5_r35_clean:
	eor	v22.16b, v16.16b, v24.16b
	mvn	v24.16b, v24.16b
	bit	v24.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v24.16b
	eor	v15.16b, v15.16b, v24.16b
	eor	v23.16b, v19.16b, v28.16b
	mvn	v28.16b, v28.16b
	bit	v28.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v28.16b
	eor	v18.16b, v18.16b, v28.16b
	mov	w21, #5
.Lneg_rem8_labinius_fold_pass_h5_r35_clean:
	movi	v22.16b, #0xff
	movi	v23.16b, #0xff
	movi	v24.16b, #0xff
	movi	v25.16b, #0xff
	and	x17, x20, #3
	cbz	x17, .Lneg_tail_labinius_fold_pass_h5_r35_clean
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
	add	x19, x19, #16
	cmp	x17, #1
	b.eq	.Lneg_tail_labinius_fold_pass_h5_r35_clean
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	mov	v24.16b, v22.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	mov	v25.16b, v23.16b
	movi	v22.16b, #0xff
	movi	v23.16b, #0xff
	add	x19, x19, #16
	cmp	x17, #2
	b.eq	.Lneg_tail_labinius_fold_pass_h5_r35_clean
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
.Lneg_tail_labinius_fold_pass_h5_r35_clean:
	ldp	x14, x22, [x4, #16]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor	v0.16b, v0.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q30, [x10, x8]
	ldr	q31, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v30.16b, v28.16b
	bit	v30.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v31.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v1.16b, v30.16b
	eor	v1.16b, v1.16b, v30.16b
	eor	v31.16b, v27.16b, v31.16b
	bit	v27.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	ldr	q28, [x10, x12]
	ldr	q29, [x10, x13]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v0.16b, v29.16b
	eor	v0.16b, v0.16b, v29.16b
	ldr	q30, [x11, x12]
	ldr	q31, [x11, x13]
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v6.16b, v31.16b
	eor	v6.16b, v6.16b, v31.16b
	ldr	q29, [x10, x8]
	ldr	q31, [x11, x8]
	eor	v12.16b, v29.16b, v12.16b
	bit	v29.16b, v0.16b, v12.16b
	eor	v0.16b, v0.16b, v12.16b
	eor	v13.16b, v31.16b, v13.16b
	bit	v31.16b, v6.16b, v13.16b
	eor	v6.16b, v6.16b, v13.16b
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v1.16b, v29.16b
	eor	v1.16b, v1.16b, v29.16b
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v4.16b, v22.16b
	eor	v4.16b, v4.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v25.16b, v10.16b, v23.16b
	eor	v10.16b, v10.16b, v23.16b
	ldp	q20, q21, [sp, #96]
	eor	v20.16b, v24.16b, v20.16b
	bit	v24.16b, v5.16b, v20.16b
	eor	v5.16b, v5.16b, v20.16b
	eor	v21.16b, v25.16b, v21.16b
	bit	v25.16b, v11.16b, v21.16b
	eor	v11.16b, v11.16b, v21.16b
	cmp	x21, #3
	b.lo	.Lntail_s012_labinius_fold_pass_h5_r35_clean
	b.hi	.Lntail_s45_labinius_fold_pass_h5_r35_clean
	bic	v20.16b, v14.16b, v24.16b
	bic	v21.16b, v17.16b, v25.16b
	eor	v14.16b, v14.16b, v24.16b
	eor	v17.16b, v17.16b, v25.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v16.16b, v15.16b, v20.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v18.16b, v18.16b, v21.16b
	b	.Lntail_flush_labinius_fold_pass_h5_r35_clean
.Lntail_s012_labinius_fold_pass_h5_r35_clean:
	cbz	x21, .Lntail_s0_labinius_fold_pass_h5_r35_clean
	tbz	x21, #1, .Lntail_s1_labinius_fold_pass_h5_r35_clean
	eor	v22.16b, v15.16b, v24.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	mvn	v14.16b, v14.16b
	mvn	v15.16b, v15.16b
	eor	v23.16b, v18.16b, v25.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mvn	v17.16b, v17.16b
	mvn	v18.16b, v18.16b
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Lntail_flush_labinius_fold_pass_h5_r35_clean
.Lntail_s0_labinius_fold_pass_h5_r35_clean:
	mvn	v14.16b, v24.16b
	mvn	v17.16b, v25.16b
	movi	v15.16b, #0
	movi	v16.16b, #0
	movi	v18.16b, #0
	movi	v19.16b, #0
	b	.Lntail_flush_labinius_fold_pass_h5_r35_clean
.Lntail_s1_labinius_fold_pass_h5_r35_clean:
	orr	v22.16b, v14.16b, v24.16b
	eor	v14.16b, v14.16b, v24.16b
	mvn	v15.16b, v22.16b
	orr	v23.16b, v17.16b, v25.16b
	eor	v17.16b, v17.16b, v25.16b
	mvn	v18.16b, v23.16b
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Lntail_flush_labinius_fold_pass_h5_r35_clean
.Lntail_s45_labinius_fold_pass_h5_r35_clean:
	tbnz	x21, #0, .Lntail_s5_labinius_fold_pass_h5_r35_clean
	eor	v22.16b, v16.16b, v24.16b
	mvn	v24.16b, v24.16b
	bit	v24.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v24.16b
	eor	v15.16b, v15.16b, v24.16b
	eor	v23.16b, v19.16b, v25.16b
	mvn	v25.16b, v25.16b
	bit	v25.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v25.16b
	eor	v18.16b, v18.16b, v25.16b
	b	.Lntail_flush_labinius_fold_pass_h5_r35_clean
.Lntail_s5_labinius_fold_pass_h5_r35_clean:
	bic	v20.16b, v14.16b, v24.16b
	bic	v21.16b, v17.16b, v25.16b
	eor	v14.16b, v14.16b, v24.16b
	eor	v17.16b, v17.16b, v25.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v24.16b, v15.16b, v20.16b
	and	v25.16b, v18.16b, v21.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v18.16b, v18.16b, v21.16b
	eor	v16.16b, v16.16b, v24.16b
	eor	v19.16b, v19.16b, v25.16b
.Lntail_flush_labinius_fold_pass_h5_r35_clean:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldp	q24, q25, [x6, #64]
	ldp	q26, q27, [x6, #96]
	ldp	q28, q29, [x6, #128]
	and	v30.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v31.16b, v21.16b, v15.16b
	bit	v21.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	stp	q20, q31, [x6, #0]
	eor	v30.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v30.16b
	eor	v30.16b, v30.16b, v21.16b
	and	v31.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q30, q23, [x6, #32]
	eor	v24.16b, v24.16b, v31.16b
	and	v30.16b, v25.16b, v17.16b
	eor	v25.16b, v25.16b, v17.16b
	stp	q24, q25, [x6, #64]
	eor	v31.16b, v26.16b, v18.16b
	bit	v26.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	eor	v20.16b, v27.16b, v19.16b
	bit	v27.16b, v26.16b, v20.16b
	eor	v20.16b, v20.16b, v26.16b
	stp	q31, q20, [x6, #96]
	and	v30.16b, v28.16b, v27.16b
	eor	v28.16b, v28.16b, v27.16b
	eor	v29.16b, v29.16b, v30.16b
	stp	q28, q29, [x6, #128]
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
	add	x0, x0, #32
	add	x4, x4, #32
	add	x5, x5, #192
	add	x6, x6, #160
	subs	x7, x7, #1
	b.ne	.Lpair_labinius_fold_pass_h5_r35_clean
.Ldone_labinius_fold_pass_h5_r35_clean:
	ldp	x21, x22, [sp, #80]
	ldp	x19, x20, [sp, #64]
	ldp	d14, d15, [sp, #48]
	ldp	d12, d13, [sp, #32]
	ldp	d10, d11, [sp, #16]
	ldp	d8, d9, [sp], #128
	ret
.Lpos64_flush_labinius_fold_pass_h5_r35_clean:
	cmp	x21, #3
	b.eq	.Lp64f_3_labinius_fold_pass_h5_r35_clean
	b.hi	.Lp64f_45_labinius_fold_pass_h5_r35_clean
	tbz	x21, #1, .Lp64f_1_labinius_fold_pass_h5_r35_clean
	and	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mov	v15.16b, v22.16b
	and	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mov	v18.16b, v23.16b
	b	.Lp64f_3_labinius_fold_pass_h5_r35_clean
.Lp64f_1_labinius_fold_pass_h5_r35_clean:
	movi	v15.16b, #0
	movi	v18.16b, #0
.Lp64f_3_labinius_fold_pass_h5_r35_clean:
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Lp64f_do_labinius_fold_pass_h5_r35_clean
.Lp64f_45_labinius_fold_pass_h5_r35_clean:
	tbnz	x21, #0, .Lp64f_do_labinius_fold_pass_h5_r35_clean
	and	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	and	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
.Lp64f_do_labinius_fold_pass_h5_r35_clean:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldp	q24, q25, [x6, #64]
	ldp	q26, q27, [x6, #96]
	ldp	q28, q29, [x6, #128]
	and	v30.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v31.16b, v21.16b, v15.16b
	bit	v21.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	stp	q20, q31, [x6, #0]
	eor	v30.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v30.16b
	eor	v30.16b, v30.16b, v21.16b
	and	v31.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q30, q23, [x6, #32]
	eor	v24.16b, v24.16b, v31.16b
	and	v30.16b, v25.16b, v17.16b
	eor	v25.16b, v25.16b, v17.16b
	stp	q24, q25, [x6, #64]
	eor	v31.16b, v26.16b, v18.16b
	bit	v26.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	eor	v20.16b, v27.16b, v19.16b
	bit	v27.16b, v26.16b, v20.16b
	eor	v20.16b, v20.16b, v26.16b
	stp	q31, q20, [x6, #96]
	and	v30.16b, v28.16b, v27.16b
	eor	v28.16b, v28.16b, v27.16b
	eor	v29.16b, v29.16b, v30.16b
	stp	q28, q29, [x6, #128]
	mov	w21, #0
	b	.Lpos64_labinius_fold_pass_h5_r35_clean
.Lneg64_flush_labinius_fold_pass_h5_r35_clean:
	cmp	x21, #3
	b.eq	.Ln64f_3_labinius_fold_pass_h5_r35_clean
	b.hi	.Ln64f_45_labinius_fold_pass_h5_r35_clean
	tbz	x21, #1, .Ln64f_1_labinius_fold_pass_h5_r35_clean
	orr	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mvn	v15.16b, v22.16b
	orr	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mvn	v18.16b, v23.16b
	b	.Ln64f_3_labinius_fold_pass_h5_r35_clean
.Ln64f_1_labinius_fold_pass_h5_r35_clean:
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	movi	v15.16b, #0
	movi	v18.16b, #0
.Ln64f_3_labinius_fold_pass_h5_r35_clean:
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Ln64f_do_labinius_fold_pass_h5_r35_clean
.Ln64f_45_labinius_fold_pass_h5_r35_clean:
	tbnz	x21, #0, .Ln64f_do_labinius_fold_pass_h5_r35_clean
	bic	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	mvn	v14.16b, v14.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	bic	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	mvn	v17.16b, v17.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
.Ln64f_do_labinius_fold_pass_h5_r35_clean:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldp	q24, q25, [x6, #64]
	ldp	q26, q27, [x6, #96]
	ldp	q28, q29, [x6, #128]
	and	v30.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v31.16b, v21.16b, v15.16b
	bit	v21.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	stp	q20, q31, [x6, #0]
	eor	v30.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v30.16b
	eor	v30.16b, v30.16b, v21.16b
	and	v31.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q30, q23, [x6, #32]
	eor	v24.16b, v24.16b, v31.16b
	and	v30.16b, v25.16b, v17.16b
	eor	v25.16b, v25.16b, v17.16b
	stp	q24, q25, [x6, #64]
	eor	v31.16b, v26.16b, v18.16b
	bit	v26.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	eor	v20.16b, v27.16b, v19.16b
	bit	v27.16b, v26.16b, v20.16b
	eor	v20.16b, v20.16b, v26.16b
	stp	q31, q20, [x6, #96]
	and	v30.16b, v28.16b, v27.16b
	eor	v28.16b, v28.16b, v27.16b
	eor	v29.16b, v29.16b, v30.16b
	stp	q28, q29, [x6, #128]
	mov	w21, #0
	b	.Lneg64_labinius_fold_pass_h5_r35_clean
	.size	labinius_fold_pass_h5_r35_clean, .-labinius_fold_pass_h5_r35_clean

	.p2align 6
	.global	labinius_fold_pass_h5_r35_pipe
	.type	labinius_fold_pass_h5_r35_pipe, %function
labinius_fold_pass_h5_r35_pipe:
	stp	d8, d9, [sp, #-128]!
	stp	d10, d11, [sp, #16]
	stp	d12, d13, [sp, #32]
	stp	d14, d15, [sp, #48]
	stp	x19, x20, [sp, #64]
	stp	x21, x22, [sp, #80]
	cbz	x7, .Ldone_labinius_fold_pass_h5_r35_pipe
.Lpair_labinius_fold_pass_h5_r35_pipe:
	mov	x10, x0
	add	x11, x0, #16
	ldr	x8, [x3], #8
	and	x9, x8, #0xffff
	ubfx	x16, x8, #16, #16
	sub	x16, x16, x9
	lsr	x16, x16, #3
	add	x15, x1, x9, lsl #1
	ubfx	x9, x8, #32, #16
	lsr	x20, x8, #48
	sub	x20, x20, x9
	lsr	x20, x20, #3
	add	x19, x2, x9, lsl #1
	ldp	q0, q1, [x5, #0]
	ldp	q2, q3, [x5, #32]
	ldp	q4, q5, [x5, #64]
	ldp	q6, q7, [x5, #96]
	ldp	q8, q9, [x5, #128]
	ldp	q10, q11, [x5, #160]
	movi	v12.16b, #0
	movi	v13.16b, #0
	mov	w21, #0
	lsr	x17, x16, #3
	cbz	x17, .Lpos_rem32_labinius_fold_pass_h5_r35_pipe
	.p2align 6
.Lpos64_labinius_fold_pass_h5_r35_pipe:
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v24.16b, v0.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v0.16b, v22.16b
	eor3	v25.16b, v6.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v6.16b, v23.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #16]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor3	v30.16b, v1.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v1.16b, v26.16b
	eor3	v31.16b, v7.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v7.16b, v27.16b
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v0.16b, v24.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v24.16b, v28.16b
	eor3	v6.16b, v25.16b, v23.16b, v29.16b
	eor	v29.16b, v23.16b, v29.16b
	bit	v23.16b, v25.16b, v29.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q24, [x10, x9]
	ldr	q28, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v12.16b, v24.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v13.16b, v28.16b
	eor	v13.16b, v13.16b, v28.16b
	eor3	v1.16b, v30.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v30.16b, v26.16b
	eor3	v7.16b, v31.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v31.16b, v27.16b
	eor3	v25.16b, v2.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v2.16b, v22.16b
	eor3	v29.16b, v8.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v8.16b, v23.16b
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q26, [x11, x13]
	eor3	v31.16b, v0.16b, v24.16b, v30.16b
	eor	v30.16b, v24.16b, v30.16b
	bit	v24.16b, v0.16b, v30.16b
	eor3	v27.16b, v6.16b, v28.16b, v26.16b
	eor	v26.16b, v28.16b, v26.16b
	bit	v28.16b, v6.16b, v26.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q26, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #32]
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v26.16b, v23.16b, v26.16b
	bit	v23.16b, v13.16b, v26.16b
	eor	v13.16b, v13.16b, v26.16b
	eor3	v30.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v26.16b, v7.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v7.16b, v23.16b
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v31.16b, v22.16b, v2.16b
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v31.16b, v2.16b
	eor3	v6.16b, v27.16b, v23.16b, v8.16b
	eor	v8.16b, v23.16b, v8.16b
	bit	v23.16b, v27.16b, v8.16b
	ldr	q31, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v27.16b, v7.16b
	bit	v27.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v22.16b, v31.16b
	eor	v31.16b, v22.16b, v31.16b
	bit	v22.16b, v30.16b, v31.16b
	eor3	v7.16b, v26.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v26.16b, v27.16b
	eor3	v2.16b, v25.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v25.16b, v22.16b
	eor3	v8.16b, v29.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v29.16b, v23.16b
	eor3	v30.16b, v3.16b, v20.16b, v24.16b
	eor	v24.16b, v20.16b, v24.16b
	bit	v20.16b, v3.16b, v24.16b
	eor3	v31.16b, v9.16b, v21.16b, v28.16b
	eor	v28.16b, v21.16b, v28.16b
	bit	v21.16b, v9.16b, v28.16b
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q25, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v29.16b, v0.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v0.16b, v25.16b
	eor3	v23.16b, v6.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v6.16b, v22.16b
	ldr	q24, [x10, x8]
	ldr	q28, [x11, x8]
	ldr	q25, [x10, x9]
	ldr	q22, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #48]
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v12.16b, v25.16b
	eor	v12.16b, v12.16b, v25.16b
	eor	v22.16b, v28.16b, v22.16b
	bit	v28.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v25.16b, v1.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v1.16b, v24.16b
	eor3	v22.16b, v7.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v29.16b, v24.16b, v3.16b
	eor	v3.16b, v24.16b, v3.16b
	bit	v24.16b, v29.16b, v3.16b
	eor3	v6.16b, v23.16b, v28.16b, v9.16b
	eor	v9.16b, v28.16b, v9.16b
	bit	v28.16b, v23.16b, v9.16b
	ldr	q29, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v1.16b, v29.16b, v1.16b
	bit	v29.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v25.16b, v24.16b, v29.16b
	eor	v29.16b, v24.16b, v29.16b
	bit	v24.16b, v25.16b, v29.16b
	eor3	v7.16b, v22.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v22.16b, v23.16b
	eor3	v25.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v29.16b, v8.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v8.16b, v28.16b
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q28, [x11, x13]
	eor3	v3.16b, v0.16b, v22.16b, v24.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v0.16b, v24.16b
	eor3	v24.16b, v6.16b, v23.16b, v28.16b
	eor	v28.16b, v23.16b, v28.16b
	bit	v23.16b, v6.16b, v28.16b
	ldr	q28, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #64]
	eor	v2.16b, v28.16b, v2.16b
	bit	v28.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v1.16b, v28.16b
	eor3	v28.16b, v7.16b, v23.16b, v9.16b
	eor	v9.16b, v23.16b, v9.16b
	bit	v23.16b, v7.16b, v9.16b
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v24.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v24.16b, v1.16b
	ldr	q24, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v7.16b, v24.16b, v7.16b
	bit	v24.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v24.16b
	eor	v24.16b, v9.16b, v24.16b
	bit	v9.16b, v2.16b, v24.16b
	eor3	v7.16b, v28.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v28.16b, v8.16b
	eor3	v2.16b, v25.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v25.16b, v9.16b
	eor3	v8.16b, v29.16b, v23.16b, v3.16b
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v29.16b, v3.16b
	eor3	v3.16b, v30.16b, v26.16b, v22.16b
	eor	v22.16b, v26.16b, v22.16b
	bit	v26.16b, v30.16b, v22.16b
	eor3	v9.16b, v31.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v31.16b, v23.16b
	eor3	v24.16b, v4.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v4.16b, v26.16b
	eor3	v28.16b, v10.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v10.16b, v27.16b
	ldr	q25, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v31.16b, v0.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v0.16b, v30.16b
	eor3	v23.16b, v6.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v6.16b, v22.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q22, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #80]
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v30.16b, v1.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v1.16b, v26.16b
	eor3	v22.16b, v7.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v7.16b, v27.16b
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q4, [x10, x13]
	ldr	q10, [x11, x13]
	eor3	v0.16b, v31.16b, v26.16b, v4.16b
	eor	v4.16b, v26.16b, v4.16b
	bit	v26.16b, v31.16b, v4.16b
	eor3	v6.16b, v23.16b, v27.16b, v10.16b
	eor	v10.16b, v27.16b, v10.16b
	bit	v27.16b, v23.16b, v10.16b
	ldr	q31, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v26.16b, v31.16b
	eor	v31.16b, v26.16b, v31.16b
	bit	v26.16b, v30.16b, v31.16b
	eor3	v7.16b, v22.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v22.16b, v23.16b
	eor3	v30.16b, v2.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v2.16b, v26.16b
	eor3	v31.16b, v8.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v8.16b, v27.16b
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q26, [x10, x13]
	ldr	q27, [x11, x13]
	eor3	v4.16b, v0.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v0.16b, v26.16b
	eor3	v26.16b, v6.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v6.16b, v27.16b
	ldr	q27, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #96]
	eor	v2.16b, v27.16b, v2.16b
	bit	v27.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v27.16b
	eor	v27.16b, v22.16b, v27.16b
	bit	v22.16b, v1.16b, v27.16b
	eor3	v27.16b, v7.16b, v23.16b, v10.16b
	eor	v10.16b, v23.16b, v10.16b
	bit	v23.16b, v7.16b, v10.16b
	ldr	q10, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v4.16b, v10.16b, v8.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v4.16b, v8.16b
	ldr	q4, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v26.16b, v4.16b, v1.16b
	eor	v1.16b, v4.16b, v1.16b
	bit	v4.16b, v26.16b, v1.16b
	ldr	q26, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v7.16b, v26.16b, v7.16b
	bit	v26.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v10.16b, v26.16b
	eor	v26.16b, v10.16b, v26.16b
	bit	v10.16b, v2.16b, v26.16b
	eor3	v7.16b, v27.16b, v4.16b, v8.16b
	eor	v8.16b, v4.16b, v8.16b
	bit	v4.16b, v27.16b, v8.16b
	eor3	v2.16b, v30.16b, v22.16b, v10.16b
	eor	v10.16b, v22.16b, v10.16b
	bit	v22.16b, v30.16b, v10.16b
	eor3	v8.16b, v31.16b, v23.16b, v4.16b
	eor	v4.16b, v23.16b, v4.16b
	bit	v23.16b, v31.16b, v4.16b
	eor3	v26.16b, v3.16b, v25.16b, v22.16b
	eor	v22.16b, v25.16b, v22.16b
	bit	v25.16b, v3.16b, v22.16b
	eor3	v27.16b, v9.16b, v29.16b, v23.16b
	eor	v23.16b, v29.16b, v23.16b
	bit	v29.16b, v9.16b, v23.16b
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v10.16b, v0.16b, v30.16b, v22.16b
	eor	v22.16b, v30.16b, v22.16b
	bit	v30.16b, v0.16b, v22.16b
	eor3	v22.16b, v6.16b, v31.16b, v23.16b
	eor	v23.16b, v31.16b, v23.16b
	bit	v31.16b, v6.16b, v23.16b
	ldr	q23, [x10, x8]
	ldr	q4, [x11, x8]
	ldr	q3, [x10, x9]
	ldr	q9, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #112]
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v12.16b, v3.16b
	eor	v12.16b, v12.16b, v3.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v13.16b, v9.16b
	eor	v13.16b, v13.16b, v9.16b
	eor3	v3.16b, v1.16b, v30.16b, v23.16b
	eor	v23.16b, v30.16b, v23.16b
	bit	v30.16b, v1.16b, v23.16b
	eor3	v23.16b, v7.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v7.16b, v4.16b
	ldr	q9, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v10.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v10.16b, v1.16b
	ldr	q4, [x11, x12]
	ldr	q7, [x11, x13]
	eor3	v6.16b, v22.16b, v4.16b, v7.16b
	eor	v7.16b, v4.16b, v7.16b
	bit	v4.16b, v22.16b, v7.16b
	ldr	q22, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v1.16b, v22.16b, v1.16b
	bit	v22.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v10.16b, v7.16b
	bit	v10.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v3.16b, v9.16b, v22.16b
	eor	v22.16b, v9.16b, v22.16b
	bit	v9.16b, v3.16b, v22.16b
	eor3	v7.16b, v23.16b, v4.16b, v10.16b
	eor	v10.16b, v4.16b, v10.16b
	bit	v4.16b, v23.16b, v10.16b
	eor3	v22.16b, v2.16b, v30.16b, v9.16b
	eor	v9.16b, v30.16b, v9.16b
	bit	v30.16b, v2.16b, v9.16b
	eor3	v23.16b, v8.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v8.16b, v4.16b
	ldr	q10, [x10, x12]
	ldr	q4, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q2, [x11, x13]
	eor3	v9.16b, v0.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v0.16b, v3.16b
	eor3	v8.16b, v6.16b, v4.16b, v2.16b
	eor	v2.16b, v4.16b, v2.16b
	bit	v4.16b, v6.16b, v2.16b
	ldr	q3, [x10, x8]
	ldr	q2, [x10, x9]
	eor	v2.16b, v3.16b, v2.16b
	bit	v3.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor3	v2.16b, v1.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v1.16b, v3.16b
	ldr	q3, [x11, x8]
	ldr	q1, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	add	x15, x15, #128
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v3.16b, v4.16b, v3.16b
	bit	v4.16b, v7.16b, v3.16b
	eor	v7.16b, v7.16b, v3.16b
	ldr	q3, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v9.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v9.16b, v1.16b
	ldr	q9, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v8.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v8.16b, v1.16b
	ldr	q8, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v2.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v2.16b, v8.16b
	ldr	q2, [x11, x8]
	ldr	q8, [x11, x9]
	eor	v8.16b, v2.16b, v8.16b
	bit	v2.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor	v2.16b, v9.16b, v2.16b
	bit	v9.16b, v7.16b, v2.16b
	eor	v7.16b, v7.16b, v2.16b
	eor3	v2.16b, v22.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v22.16b, v3.16b
	eor3	v8.16b, v23.16b, v4.16b, v9.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v23.16b, v9.16b
	eor3	v3.16b, v26.16b, v30.16b, v10.16b
	eor	v10.16b, v30.16b, v10.16b
	bit	v30.16b, v26.16b, v10.16b
	eor3	v9.16b, v27.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v27.16b, v4.16b
	eor3	v4.16b, v24.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v24.16b, v30.16b
	eor3	v10.16b, v28.16b, v29.16b, v31.16b
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v28.16b, v31.16b
	eor	v25.16b, v20.16b, v25.16b
	bit	v20.16b, v5.16b, v25.16b
	eor	v5.16b, v5.16b, v25.16b
	eor	v29.16b, v21.16b, v29.16b
	bit	v21.16b, v11.16b, v29.16b
	eor	v11.16b, v11.16b, v29.16b
	sub	x17, x17, #1
	cmp	x21, #3
	b.hs	.Lpos64_s345_labinius_fold_pass_h5_r35_pipe
	cbz	x21, .Lpos64_s0_labinius_fold_pass_h5_r35_pipe
	tbnz	x21, #1, .Lpos64_s2_labinius_fold_pass_h5_r35_pipe
	mov	v15.16b, v20.16b
	mov	v18.16b, v21.16b
	mov	w21, #2
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_pipe
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_pipe
.Lpos64_s0_labinius_fold_pass_h5_r35_pipe:
	mov	v14.16b, v20.16b
	mov	v17.16b, v21.16b
	mov	w21, #1
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_pipe
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_pipe
.Lpos64_s2_labinius_fold_pass_h5_r35_pipe:
	eor	v22.16b, v15.16b, v20.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	eor	v23.16b, v18.16b, v21.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mov	w21, #3
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_pipe
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_pipe
.Lpos64_s345_labinius_fold_pass_h5_r35_pipe:
	b.eq	.Lpos64_s3_labinius_fold_pass_h5_r35_pipe
	tbz	x21, #0, .Lpos64_s4_labinius_fold_pass_h5_r35_pipe
	and	v22.16b, v14.16b, v20.16b
	and	v23.16b, v17.16b, v21.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	and	v20.16b, v15.16b, v22.16b
	and	v21.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v20.16b
	eor	v19.16b, v19.16b, v21.16b
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_pipe
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_pipe
.Lpos64_s3_labinius_fold_pass_h5_r35_pipe:
	mov	v16.16b, v20.16b
	mov	v19.16b, v21.16b
	mov	w21, #4
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_pipe
	b	.Lpos_rem32_labinius_fold_pass_h5_r35_pipe
.Lpos64_s4_labinius_fold_pass_h5_r35_pipe:
	eor	v22.16b, v16.16b, v20.16b
	bit	v20.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v20.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v23.16b, v19.16b, v21.16b
	bit	v21.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v18.16b, v18.16b, v21.16b
	mov	w21, #5
	cmp	x17, #6
	b.eq	.Lpos64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lpos64_labinius_fold_pass_h5_r35_pipe
.Lpos_rem32_labinius_fold_pass_h5_r35_pipe:
	tbz	x16, #2, .Lpos_rem8_labinius_fold_pass_h5_r35_pipe
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q30, [x11, x13]
	eor3	v28.16b, v0.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v0.16b, v24.16b
	eor3	v31.16b, v6.16b, v27.16b, v30.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v6.16b, v30.16b
	ldr	q25, [x10, x8]
	ldr	q29, [x11, x8]
	ldr	q22, [x10, x9]
	ldr	q23, [x11, x9]
	eor	v22.16b, v25.16b, v22.16b
	bit	v25.16b, v12.16b, v22.16b
	eor	v12.16b, v12.16b, v22.16b
	eor	v23.16b, v29.16b, v23.16b
	bit	v29.16b, v13.16b, v23.16b
	eor	v13.16b, v13.16b, v23.16b
	eor3	v20.16b, v1.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v1.16b, v25.16b
	eor3	v21.16b, v7.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v7.16b, v29.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #16]
	ldr	q24, [x10, x12]
	ldr	q30, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v0.16b, v28.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v28.16b, v22.16b
	eor3	v6.16b, v31.16b, v30.16b, v23.16b
	eor	v23.16b, v30.16b, v23.16b
	bit	v30.16b, v31.16b, v23.16b
	ldr	q25, [x10, x8]
	ldr	q29, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v28.16b, v25.16b, v28.16b
	bit	v25.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v1.16b, v20.16b, v24.16b, v25.16b
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v20.16b, v25.16b
	eor3	v7.16b, v21.16b, v30.16b, v29.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v21.16b, v29.16b
	eor3	v31.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v23.16b, v8.16b, v27.16b, v30.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q28, [x10, x12]
	ldr	q22, [x11, x12]
	ldr	q20, [x10, x13]
	ldr	q25, [x11, x13]
	eor3	v21.16b, v0.16b, v28.16b, v20.16b
	eor	v20.16b, v28.16b, v20.16b
	bit	v28.16b, v0.16b, v20.16b
	eor3	v29.16b, v6.16b, v22.16b, v25.16b
	eor	v25.16b, v22.16b, v25.16b
	bit	v22.16b, v6.16b, v25.16b
	ldr	q24, [x10, x8]
	ldr	q30, [x11, x8]
	ldr	q20, [x10, x9]
	ldr	q25, [x11, x9]
	eor	v20.16b, v24.16b, v20.16b
	bit	v24.16b, v12.16b, v20.16b
	eor	v12.16b, v12.16b, v20.16b
	eor	v25.16b, v30.16b, v25.16b
	bit	v30.16b, v13.16b, v25.16b
	eor	v13.16b, v13.16b, v25.16b
	eor3	v20.16b, v1.16b, v28.16b, v24.16b
	eor	v24.16b, v28.16b, v24.16b
	bit	v28.16b, v1.16b, v24.16b
	eor3	v25.16b, v7.16b, v22.16b, v30.16b
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v7.16b, v30.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #32]
	ldr	q24, [x10, x12]
	ldr	q30, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v21.16b, v24.16b, v2.16b
	eor	v2.16b, v24.16b, v2.16b
	bit	v24.16b, v21.16b, v2.16b
	eor3	v6.16b, v29.16b, v30.16b, v8.16b
	eor	v8.16b, v30.16b, v8.16b
	bit	v30.16b, v29.16b, v8.16b
	ldr	q21, [x10, x8]
	ldr	q29, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v21.16b, v1.16b
	bit	v21.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v29.16b, v7.16b
	bit	v29.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v20.16b, v24.16b, v21.16b
	eor	v21.16b, v24.16b, v21.16b
	bit	v24.16b, v20.16b, v21.16b
	eor3	v7.16b, v25.16b, v30.16b, v29.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v25.16b, v29.16b
	eor3	v2.16b, v31.16b, v28.16b, v24.16b
	eor	v24.16b, v28.16b, v24.16b
	bit	v28.16b, v31.16b, v24.16b
	eor3	v8.16b, v23.16b, v22.16b, v30.16b
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v23.16b, v30.16b
	eor3	v20.16b, v3.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v3.16b, v28.16b
	eor3	v21.16b, v9.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v9.16b, v22.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q25, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q31, [x10, x13]
	ldr	q24, [x11, x13]
	eor3	v23.16b, v0.16b, v25.16b, v31.16b
	eor	v31.16b, v25.16b, v31.16b
	bit	v25.16b, v0.16b, v31.16b
	eor3	v30.16b, v6.16b, v29.16b, v24.16b
	eor	v24.16b, v29.16b, v24.16b
	bit	v29.16b, v6.16b, v24.16b
	ldr	q28, [x10, x8]
	ldr	q22, [x11, x8]
	ldr	q31, [x10, x9]
	ldr	q24, [x11, x9]
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v12.16b, v31.16b
	eor	v12.16b, v12.16b, v31.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v13.16b, v24.16b
	eor	v13.16b, v13.16b, v24.16b
	eor3	v31.16b, v1.16b, v25.16b, v28.16b
	eor	v28.16b, v25.16b, v28.16b
	bit	v25.16b, v1.16b, v28.16b
	eor3	v24.16b, v7.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v7.16b, v22.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x15, #48]
	ldr	q28, [x10, x12]
	ldr	q22, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v23.16b, v28.16b, v3.16b
	eor	v3.16b, v28.16b, v3.16b
	bit	v28.16b, v23.16b, v3.16b
	eor3	v6.16b, v30.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v30.16b, v9.16b
	ldr	q23, [x10, x8]
	ldr	q30, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v23.16b, v1.16b
	bit	v23.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v30.16b, v7.16b
	bit	v30.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v31.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v31.16b, v23.16b
	eor3	v7.16b, v24.16b, v22.16b, v30.16b
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v24.16b, v30.16b
	eor3	v31.16b, v2.16b, v25.16b, v28.16b
	eor	v28.16b, v25.16b, v28.16b
	bit	v25.16b, v2.16b, v28.16b
	eor3	v23.16b, v8.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v8.16b, v22.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q30, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v3.16b, v0.16b, v24.16b, v28.16b
	eor	v28.16b, v24.16b, v28.16b
	bit	v24.16b, v0.16b, v28.16b
	eor3	v28.16b, v6.16b, v30.16b, v22.16b
	eor	v22.16b, v30.16b, v22.16b
	bit	v30.16b, v6.16b, v22.16b
	ldr	q22, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v22.16b, v7.16b, v30.16b, v9.16b
	eor	v9.16b, v30.16b, v9.16b
	bit	v30.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v28.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v28.16b, v1.16b
	ldr	q28, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v28.16b, v7.16b
	bit	v28.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v28.16b
	eor	v28.16b, v9.16b, v28.16b
	bit	v9.16b, v2.16b, v28.16b
	eor3	v7.16b, v22.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v22.16b, v8.16b
	eor3	v2.16b, v31.16b, v24.16b, v9.16b
	eor	v9.16b, v24.16b, v9.16b
	bit	v24.16b, v31.16b, v9.16b
	eor3	v8.16b, v23.16b, v30.16b, v3.16b
	eor	v3.16b, v30.16b, v3.16b
	bit	v30.16b, v23.16b, v3.16b
	eor3	v3.16b, v20.16b, v25.16b, v24.16b
	eor	v24.16b, v25.16b, v24.16b
	bit	v25.16b, v20.16b, v24.16b
	eor3	v9.16b, v21.16b, v29.16b, v30.16b
	eor	v30.16b, v29.16b, v30.16b
	bit	v29.16b, v21.16b, v30.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v4.16b, v25.16b
	eor	v4.16b, v4.16b, v25.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v10.16b, v29.16b
	eor	v10.16b, v10.16b, v29.16b
	and	v20.16b, v26.16b, v5.16b
	and	v21.16b, v27.16b, v11.16b
	eor	v5.16b, v5.16b, v26.16b
	eor	v11.16b, v11.16b, v27.16b
	add	x15, x15, #64
	cmp	x21, #3
	b.hs	.Lpos32_s345_labinius_fold_pass_h5_r35_pipe
	cbz	x21, .Lpos32_s0_labinius_fold_pass_h5_r35_pipe
	tbnz	x21, #1, .Lpos32_s2_labinius_fold_pass_h5_r35_pipe
	mov	v15.16b, v20.16b
	mov	v18.16b, v21.16b
	mov	w21, #2
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_pipe
.Lpos32_s0_labinius_fold_pass_h5_r35_pipe:
	mov	v14.16b, v20.16b
	mov	v17.16b, v21.16b
	mov	w21, #1
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_pipe
.Lpos32_s2_labinius_fold_pass_h5_r35_pipe:
	eor	v22.16b, v15.16b, v20.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	eor	v23.16b, v18.16b, v21.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mov	w21, #3
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_pipe
.Lpos32_s345_labinius_fold_pass_h5_r35_pipe:
	b.eq	.Lpos32_s3_labinius_fold_pass_h5_r35_pipe
	tbz	x21, #0, .Lpos32_s4_labinius_fold_pass_h5_r35_pipe
	and	v22.16b, v14.16b, v20.16b
	and	v23.16b, v17.16b, v21.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	and	v20.16b, v15.16b, v22.16b
	and	v21.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v20.16b
	eor	v19.16b, v19.16b, v21.16b
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_pipe
.Lpos32_s3_labinius_fold_pass_h5_r35_pipe:
	mov	v16.16b, v20.16b
	mov	v19.16b, v21.16b
	mov	w21, #4
	b	.Lpos_rem8_labinius_fold_pass_h5_r35_pipe
.Lpos32_s4_labinius_fold_pass_h5_r35_pipe:
	eor	v22.16b, v16.16b, v20.16b
	bit	v20.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v20.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v23.16b, v19.16b, v21.16b
	bit	v21.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v18.16b, v18.16b, v21.16b
	mov	w21, #5
.Lpos_rem8_labinius_fold_pass_h5_r35_pipe:
	movi	v22.16b, #0
	movi	v23.16b, #0
	movi	v24.16b, #0
	movi	v25.16b, #0
	and	x17, x16, #3
	cbz	x17, .Lpos_tail_labinius_fold_pass_h5_r35_pipe
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor	v0.16b, v0.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q30, [x10, x8]
	ldr	q31, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v30.16b, v28.16b
	bit	v30.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v31.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v1.16b, v30.16b
	eor	v1.16b, v1.16b, v30.16b
	eor	v31.16b, v27.16b, v31.16b
	bit	v27.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q29, [x10, x13]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v0.16b, v29.16b
	eor	v0.16b, v0.16b, v29.16b
	ldr	q30, [x11, x12]
	ldr	q31, [x11, x13]
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v6.16b, v31.16b
	eor	v6.16b, v6.16b, v31.16b
	ldr	q29, [x10, x8]
	ldr	q31, [x10, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v12.16b, v31.16b
	eor	v12.16b, v12.16b, v31.16b
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v1.16b, v29.16b
	eor	v1.16b, v1.16b, v29.16b
	ldr	q31, [x11, x8]
	ldr	q29, [x11, x9]
	eor	v29.16b, v31.16b, v29.16b
	bit	v31.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
	add	x15, x15, #16
	cmp	x17, #1
	b.eq	.Lpos_tail_labinius_fold_pass_h5_r35_pipe
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	mov	v24.16b, v22.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	mov	v25.16b, v23.16b
	movi	v22.16b, #0
	movi	v23.16b, #0
	add	x15, x15, #16
	cmp	x17, #2
	b.eq	.Lpos_tail_labinius_fold_pass_h5_r35_pipe
	ldp	x14, x22, [x15, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
.Lpos_tail_labinius_fold_pass_h5_r35_pipe:
	ldp	x14, x22, [x4, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v4.16b, v22.16b
	eor	v4.16b, v4.16b, v22.16b
	mvn	v20.16b, v24.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v25.16b, v10.16b, v23.16b
	eor	v10.16b, v10.16b, v23.16b
	mvn	v21.16b, v25.16b
	stp	q20, q21, [sp, #96]
	lsr	x8, x16, #3
	ubfx	x9, x16, #2, #1
	add	x8, x8, x9
	lsr	x9, x20, #3
	add	x8, x8, x9
	ubfx	x9, x20, #2, #1
	add	x8, x8, x9
	cmp	x8, #6
	b.le	.Lmid_norm_labinius_fold_pass_h5_r35_pipe
	cmp	x21, #3
	b.lo	.Lmid_f012_labinius_fold_pass_h5_r35_pipe
	b.eq	.Lmid_f3_labinius_fold_pass_h5_r35_pipe
	tbnz	x21, #0, .Lmid_flush_do_labinius_fold_pass_h5_r35_pipe
	and	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	and	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
	b	.Lmid_flush_do_labinius_fold_pass_h5_r35_pipe
.Lmid_f012_labinius_fold_pass_h5_r35_pipe:
	cbz	x21, .Lskip_mid_flush_labinius_fold_pass_h5_r35_pipe
	tbz	x21, #1, .Lmid_f1_labinius_fold_pass_h5_r35_pipe
	and	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mov	v15.16b, v22.16b
	and	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mov	v18.16b, v23.16b
	b	.Lmid_f3_labinius_fold_pass_h5_r35_pipe
.Lmid_f1_labinius_fold_pass_h5_r35_pipe:
	movi	v15.16b, #0
	movi	v18.16b, #0
.Lmid_f3_labinius_fold_pass_h5_r35_pipe:
	movi	v16.16b, #0
	movi	v19.16b, #0
.Lmid_flush_do_labinius_fold_pass_h5_r35_pipe:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldp	q24, q25, [x6, #64]
	ldp	q26, q27, [x6, #96]
	ldp	q28, q29, [x6, #128]
	and	v30.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v31.16b, v21.16b, v15.16b
	bit	v21.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	stp	q20, q31, [x6, #0]
	eor	v30.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v30.16b
	eor	v30.16b, v30.16b, v21.16b
	and	v31.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q30, q23, [x6, #32]
	eor	v24.16b, v24.16b, v31.16b
	and	v30.16b, v25.16b, v17.16b
	eor	v25.16b, v25.16b, v17.16b
	stp	q24, q25, [x6, #64]
	eor	v31.16b, v26.16b, v18.16b
	bit	v26.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	eor	v20.16b, v27.16b, v19.16b
	bit	v27.16b, v26.16b, v20.16b
	eor	v20.16b, v20.16b, v26.16b
	stp	q31, q20, [x6, #96]
	and	v30.16b, v28.16b, v27.16b
	eor	v28.16b, v28.16b, v27.16b
	eor	v29.16b, v29.16b, v30.16b
	stp	q28, q29, [x6, #128]
	mov	w21, #0
	b	.Lskip_mid_flush_labinius_fold_pass_h5_r35_pipe
.Lmid_norm_labinius_fold_pass_h5_r35_pipe:
	cmp	x21, #3
	b.eq	.Lskip_mid_flush_labinius_fold_pass_h5_r35_pipe
	b.hi	.Lmid_n45_labinius_fold_pass_h5_r35_pipe
	cbz	x21, .Lskip_mid_flush_labinius_fold_pass_h5_r35_pipe
	tbz	x21, #1, .Lmid_n1_labinius_fold_pass_h5_r35_pipe
	and	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mov	v15.16b, v22.16b
	and	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mov	v18.16b, v23.16b
	mov	w21, #3
	b	.Lskip_mid_flush_labinius_fold_pass_h5_r35_pipe
.Lmid_n1_labinius_fold_pass_h5_r35_pipe:
	movi	v15.16b, #0
	movi	v18.16b, #0
	mov	w21, #3
	b	.Lskip_mid_flush_labinius_fold_pass_h5_r35_pipe
.Lmid_n45_labinius_fold_pass_h5_r35_pipe:
	tbnz	x21, #0, .Lskip_mid_flush_labinius_fold_pass_h5_r35_pipe
	and	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	and	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
	mov	w21, #5
.Lskip_mid_flush_labinius_fold_pass_h5_r35_pipe:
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
	mvn	v12.16b, v12.16b
	mvn	v13.16b, v13.16b
	lsr	x17, x20, #3
	cbz	x17, .Lneg_rem32_labinius_fold_pass_h5_r35_pipe
	.p2align 6
.Lneg64_labinius_fold_pass_h5_r35_pipe:
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v24.16b, v0.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v0.16b, v22.16b
	eor3	v25.16b, v6.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v6.16b, v23.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #16]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor3	v30.16b, v1.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v1.16b, v26.16b
	eor3	v31.16b, v7.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v7.16b, v27.16b
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v0.16b, v24.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v24.16b, v28.16b
	eor3	v6.16b, v25.16b, v23.16b, v29.16b
	eor	v29.16b, v23.16b, v29.16b
	bit	v23.16b, v25.16b, v29.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q24, [x10, x9]
	ldr	q28, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v12.16b, v24.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v13.16b, v28.16b
	eor	v13.16b, v13.16b, v28.16b
	eor3	v1.16b, v30.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v30.16b, v26.16b
	eor3	v7.16b, v31.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v31.16b, v27.16b
	eor3	v25.16b, v2.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v2.16b, v22.16b
	eor3	v29.16b, v8.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v8.16b, v23.16b
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q26, [x11, x13]
	eor3	v31.16b, v0.16b, v24.16b, v30.16b
	eor	v30.16b, v24.16b, v30.16b
	bit	v24.16b, v0.16b, v30.16b
	eor3	v27.16b, v6.16b, v28.16b, v26.16b
	eor	v26.16b, v28.16b, v26.16b
	bit	v28.16b, v6.16b, v26.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q26, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #32]
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v26.16b, v23.16b, v26.16b
	bit	v23.16b, v13.16b, v26.16b
	eor	v13.16b, v13.16b, v26.16b
	eor3	v30.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v26.16b, v7.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v7.16b, v23.16b
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v31.16b, v22.16b, v2.16b
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v31.16b, v2.16b
	eor3	v6.16b, v27.16b, v23.16b, v8.16b
	eor	v8.16b, v23.16b, v8.16b
	bit	v23.16b, v27.16b, v8.16b
	ldr	q31, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v27.16b, v7.16b
	bit	v27.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v22.16b, v31.16b
	eor	v31.16b, v22.16b, v31.16b
	bit	v22.16b, v30.16b, v31.16b
	eor3	v7.16b, v26.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v26.16b, v27.16b
	eor3	v2.16b, v25.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v25.16b, v22.16b
	eor3	v8.16b, v29.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v29.16b, v23.16b
	eor3	v30.16b, v3.16b, v20.16b, v24.16b
	eor	v24.16b, v20.16b, v24.16b
	bit	v20.16b, v3.16b, v24.16b
	eor3	v31.16b, v9.16b, v21.16b, v28.16b
	eor	v28.16b, v21.16b, v28.16b
	bit	v21.16b, v9.16b, v28.16b
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q25, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v29.16b, v0.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v0.16b, v25.16b
	eor3	v23.16b, v6.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v6.16b, v22.16b
	ldr	q24, [x10, x8]
	ldr	q28, [x11, x8]
	ldr	q25, [x10, x9]
	ldr	q22, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #48]
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v12.16b, v25.16b
	eor	v12.16b, v12.16b, v25.16b
	eor	v22.16b, v28.16b, v22.16b
	bit	v28.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v25.16b, v1.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v1.16b, v24.16b
	eor3	v22.16b, v7.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v29.16b, v24.16b, v3.16b
	eor	v3.16b, v24.16b, v3.16b
	bit	v24.16b, v29.16b, v3.16b
	eor3	v6.16b, v23.16b, v28.16b, v9.16b
	eor	v9.16b, v28.16b, v9.16b
	bit	v28.16b, v23.16b, v9.16b
	ldr	q29, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v1.16b, v29.16b, v1.16b
	bit	v29.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v25.16b, v24.16b, v29.16b
	eor	v29.16b, v24.16b, v29.16b
	bit	v24.16b, v25.16b, v29.16b
	eor3	v7.16b, v22.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v22.16b, v23.16b
	eor3	v25.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v29.16b, v8.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v8.16b, v28.16b
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q28, [x11, x13]
	eor3	v3.16b, v0.16b, v22.16b, v24.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v0.16b, v24.16b
	eor3	v24.16b, v6.16b, v23.16b, v28.16b
	eor	v28.16b, v23.16b, v28.16b
	bit	v23.16b, v6.16b, v28.16b
	ldr	q28, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #64]
	eor	v2.16b, v28.16b, v2.16b
	bit	v28.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v1.16b, v28.16b
	eor3	v28.16b, v7.16b, v23.16b, v9.16b
	eor	v9.16b, v23.16b, v9.16b
	bit	v23.16b, v7.16b, v9.16b
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v24.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v24.16b, v1.16b
	ldr	q24, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v7.16b, v24.16b, v7.16b
	bit	v24.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v24.16b
	eor	v24.16b, v9.16b, v24.16b
	bit	v9.16b, v2.16b, v24.16b
	eor3	v7.16b, v28.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v28.16b, v8.16b
	eor3	v2.16b, v25.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v25.16b, v9.16b
	eor3	v8.16b, v29.16b, v23.16b, v3.16b
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v29.16b, v3.16b
	eor3	v3.16b, v30.16b, v26.16b, v22.16b
	eor	v22.16b, v26.16b, v22.16b
	bit	v26.16b, v30.16b, v22.16b
	eor3	v9.16b, v31.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v31.16b, v23.16b
	eor3	v24.16b, v4.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v4.16b, v26.16b
	eor3	v28.16b, v10.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v10.16b, v27.16b
	ldr	q25, [x10, x12]
	ldr	q29, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v31.16b, v0.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v0.16b, v30.16b
	eor3	v23.16b, v6.16b, v29.16b, v22.16b
	eor	v22.16b, v29.16b, v22.16b
	bit	v29.16b, v6.16b, v22.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q22, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #80]
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v30.16b, v1.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v1.16b, v26.16b
	eor3	v22.16b, v7.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v7.16b, v27.16b
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q4, [x10, x13]
	ldr	q10, [x11, x13]
	eor3	v0.16b, v31.16b, v26.16b, v4.16b
	eor	v4.16b, v26.16b, v4.16b
	bit	v26.16b, v31.16b, v4.16b
	eor3	v6.16b, v23.16b, v27.16b, v10.16b
	eor	v10.16b, v27.16b, v10.16b
	bit	v27.16b, v23.16b, v10.16b
	ldr	q31, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v26.16b, v31.16b
	eor	v31.16b, v26.16b, v31.16b
	bit	v26.16b, v30.16b, v31.16b
	eor3	v7.16b, v22.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v22.16b, v23.16b
	eor3	v30.16b, v2.16b, v25.16b, v26.16b
	eor	v26.16b, v25.16b, v26.16b
	bit	v25.16b, v2.16b, v26.16b
	eor3	v31.16b, v8.16b, v29.16b, v27.16b
	eor	v27.16b, v29.16b, v27.16b
	bit	v29.16b, v8.16b, v27.16b
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q26, [x10, x13]
	ldr	q27, [x11, x13]
	eor3	v4.16b, v0.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v0.16b, v26.16b
	eor3	v26.16b, v6.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v6.16b, v27.16b
	ldr	q27, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #96]
	eor	v2.16b, v27.16b, v2.16b
	bit	v27.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v27.16b
	eor	v27.16b, v22.16b, v27.16b
	bit	v22.16b, v1.16b, v27.16b
	eor3	v27.16b, v7.16b, v23.16b, v10.16b
	eor	v10.16b, v23.16b, v10.16b
	bit	v23.16b, v7.16b, v10.16b
	ldr	q10, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v4.16b, v10.16b, v8.16b
	eor	v8.16b, v10.16b, v8.16b
	bit	v10.16b, v4.16b, v8.16b
	ldr	q4, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v26.16b, v4.16b, v1.16b
	eor	v1.16b, v4.16b, v1.16b
	bit	v4.16b, v26.16b, v1.16b
	ldr	q26, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v7.16b, v26.16b, v7.16b
	bit	v26.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v10.16b, v26.16b
	eor	v26.16b, v10.16b, v26.16b
	bit	v10.16b, v2.16b, v26.16b
	eor3	v7.16b, v27.16b, v4.16b, v8.16b
	eor	v8.16b, v4.16b, v8.16b
	bit	v4.16b, v27.16b, v8.16b
	eor3	v2.16b, v30.16b, v22.16b, v10.16b
	eor	v10.16b, v22.16b, v10.16b
	bit	v22.16b, v30.16b, v10.16b
	eor3	v8.16b, v31.16b, v23.16b, v4.16b
	eor	v4.16b, v23.16b, v4.16b
	bit	v23.16b, v31.16b, v4.16b
	eor3	v26.16b, v3.16b, v25.16b, v22.16b
	eor	v22.16b, v25.16b, v22.16b
	bit	v25.16b, v3.16b, v22.16b
	eor3	v27.16b, v9.16b, v29.16b, v23.16b
	eor	v23.16b, v29.16b, v23.16b
	bit	v29.16b, v9.16b, v23.16b
	ldr	q30, [x10, x12]
	ldr	q31, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v10.16b, v0.16b, v30.16b, v22.16b
	eor	v22.16b, v30.16b, v22.16b
	bit	v30.16b, v0.16b, v22.16b
	eor3	v22.16b, v6.16b, v31.16b, v23.16b
	eor	v23.16b, v31.16b, v23.16b
	bit	v31.16b, v6.16b, v23.16b
	ldr	q23, [x10, x8]
	ldr	q4, [x11, x8]
	ldr	q3, [x10, x9]
	ldr	q9, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #112]
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v12.16b, v3.16b
	eor	v12.16b, v12.16b, v3.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v13.16b, v9.16b
	eor	v13.16b, v13.16b, v9.16b
	eor3	v3.16b, v1.16b, v30.16b, v23.16b
	eor	v23.16b, v30.16b, v23.16b
	bit	v30.16b, v1.16b, v23.16b
	eor3	v23.16b, v7.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v7.16b, v4.16b
	ldr	q9, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v10.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v10.16b, v1.16b
	ldr	q4, [x11, x12]
	ldr	q7, [x11, x13]
	eor3	v6.16b, v22.16b, v4.16b, v7.16b
	eor	v7.16b, v4.16b, v7.16b
	bit	v4.16b, v22.16b, v7.16b
	ldr	q22, [x10, x8]
	ldr	q10, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	eor	v1.16b, v22.16b, v1.16b
	bit	v22.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v10.16b, v7.16b
	bit	v10.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v3.16b, v9.16b, v22.16b
	eor	v22.16b, v9.16b, v22.16b
	bit	v9.16b, v3.16b, v22.16b
	eor3	v7.16b, v23.16b, v4.16b, v10.16b
	eor	v10.16b, v4.16b, v10.16b
	bit	v4.16b, v23.16b, v10.16b
	eor3	v22.16b, v2.16b, v30.16b, v9.16b
	eor	v9.16b, v30.16b, v9.16b
	bit	v30.16b, v2.16b, v9.16b
	eor3	v23.16b, v8.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v8.16b, v4.16b
	ldr	q10, [x10, x12]
	ldr	q4, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q2, [x11, x13]
	eor3	v9.16b, v0.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v0.16b, v3.16b
	eor3	v8.16b, v6.16b, v4.16b, v2.16b
	eor	v2.16b, v4.16b, v2.16b
	bit	v4.16b, v6.16b, v2.16b
	ldr	q3, [x10, x8]
	ldr	q2, [x10, x9]
	eor	v2.16b, v3.16b, v2.16b
	bit	v3.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor3	v2.16b, v1.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v1.16b, v3.16b
	ldr	q3, [x11, x8]
	ldr	q1, [x11, x9]
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	add	x19, x19, #128
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v3.16b, v4.16b, v3.16b
	bit	v4.16b, v7.16b, v3.16b
	eor	v7.16b, v7.16b, v3.16b
	ldr	q3, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v9.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v9.16b, v1.16b
	ldr	q9, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v8.16b, v9.16b, v1.16b
	eor	v1.16b, v9.16b, v1.16b
	bit	v9.16b, v8.16b, v1.16b
	ldr	q8, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v2.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v2.16b, v8.16b
	ldr	q2, [x11, x8]
	ldr	q8, [x11, x9]
	eor	v8.16b, v2.16b, v8.16b
	bit	v2.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor	v2.16b, v9.16b, v2.16b
	bit	v9.16b, v7.16b, v2.16b
	eor	v7.16b, v7.16b, v2.16b
	eor3	v2.16b, v22.16b, v10.16b, v3.16b
	eor	v3.16b, v10.16b, v3.16b
	bit	v10.16b, v22.16b, v3.16b
	eor3	v8.16b, v23.16b, v4.16b, v9.16b
	eor	v9.16b, v4.16b, v9.16b
	bit	v4.16b, v23.16b, v9.16b
	eor3	v3.16b, v26.16b, v30.16b, v10.16b
	eor	v10.16b, v30.16b, v10.16b
	bit	v30.16b, v26.16b, v10.16b
	eor3	v9.16b, v27.16b, v31.16b, v4.16b
	eor	v4.16b, v31.16b, v4.16b
	bit	v31.16b, v27.16b, v4.16b
	eor3	v4.16b, v24.16b, v25.16b, v30.16b
	eor	v30.16b, v25.16b, v30.16b
	bit	v25.16b, v24.16b, v30.16b
	eor3	v10.16b, v28.16b, v29.16b, v31.16b
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v28.16b, v31.16b
	eor	v25.16b, v20.16b, v25.16b
	bit	v20.16b, v5.16b, v25.16b
	eor	v5.16b, v5.16b, v25.16b
	eor	v29.16b, v21.16b, v29.16b
	bit	v21.16b, v11.16b, v29.16b
	eor	v11.16b, v11.16b, v29.16b
	sub	x17, x17, #1
	cmp	x21, #3
	b.hs	.Lneg64_s345_labinius_fold_pass_h5_r35_pipe
	cbz	x21, .Lneg64_s0_labinius_fold_pass_h5_r35_pipe
	tbnz	x21, #1, .Lneg64_s2_labinius_fold_pass_h5_r35_pipe
	mov	v15.16b, v20.16b
	mov	v18.16b, v21.16b
	mov	w21, #2
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_pipe
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_pipe
.Lneg64_s0_labinius_fold_pass_h5_r35_pipe:
	mov	v14.16b, v20.16b
	mov	v17.16b, v21.16b
	mov	w21, #1
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_pipe
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_pipe
.Lneg64_s2_labinius_fold_pass_h5_r35_pipe:
	eor	v22.16b, v15.16b, v20.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	mvn	v14.16b, v14.16b
	mvn	v15.16b, v15.16b
	eor	v23.16b, v18.16b, v21.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mvn	v17.16b, v17.16b
	mvn	v18.16b, v18.16b
	mov	w21, #3
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_pipe
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_pipe
.Lneg64_s345_labinius_fold_pass_h5_r35_pipe:
	b.eq	.Lneg64_s3_labinius_fold_pass_h5_r35_pipe
	tbz	x21, #0, .Lneg64_s4_labinius_fold_pass_h5_r35_pipe
	bic	v22.16b, v14.16b, v20.16b
	bic	v23.16b, v17.16b, v21.16b
	eor	v14.16b, v14.16b, v20.16b
	eor	v17.16b, v17.16b, v21.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v20.16b, v15.16b, v22.16b
	and	v21.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v20.16b
	eor	v19.16b, v19.16b, v21.16b
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_pipe
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_pipe
.Lneg64_s3_labinius_fold_pass_h5_r35_pipe:
	mov	v16.16b, v20.16b
	mov	v19.16b, v21.16b
	mov	w21, #4
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_pipe
	b	.Lneg_rem32_labinius_fold_pass_h5_r35_pipe
.Lneg64_s4_labinius_fold_pass_h5_r35_pipe:
	eor	v22.16b, v16.16b, v20.16b
	mvn	v20.16b, v20.16b
	bit	v20.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v20.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v23.16b, v19.16b, v21.16b
	mvn	v21.16b, v21.16b
	bit	v21.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v18.16b, v18.16b, v21.16b
	mov	w21, #5
	cmp	x17, #5
	b.eq	.Lneg64_flush_labinius_fold_pass_h5_r35_pipe
	cbnz	x17, .Lneg64_labinius_fold_pass_h5_r35_pipe
.Lneg_rem32_labinius_fold_pass_h5_r35_pipe:
	tbz	x20, #2, .Lneg_rem8_labinius_fold_pass_h5_r35_pipe
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q20, [x10, x12]
	ldr	q21, [x11, x12]
	ldr	q22, [x10, x13]
	ldr	q23, [x11, x13]
	eor3	v24.16b, v0.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v0.16b, v22.16b
	eor3	v25.16b, v6.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v6.16b, v23.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor3	v30.16b, v1.16b, v20.16b, v26.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v1.16b, v26.16b
	eor3	v31.16b, v7.16b, v21.16b, v27.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v7.16b, v27.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #16]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v0.16b, v24.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v24.16b, v28.16b
	eor3	v6.16b, v25.16b, v23.16b, v29.16b
	eor	v29.16b, v23.16b, v29.16b
	bit	v23.16b, v25.16b, v29.16b
	ldr	q26, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q24, [x10, x9]
	ldr	q28, [x11, x9]
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v12.16b, v24.16b
	eor	v12.16b, v12.16b, v24.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v13.16b, v28.16b
	eor	v13.16b, v13.16b, v28.16b
	eor3	v1.16b, v30.16b, v22.16b, v26.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v30.16b, v26.16b
	eor3	v7.16b, v31.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v31.16b, v27.16b
	eor3	v25.16b, v2.16b, v20.16b, v22.16b
	eor	v22.16b, v20.16b, v22.16b
	bit	v20.16b, v2.16b, v22.16b
	eor3	v29.16b, v8.16b, v21.16b, v23.16b
	eor	v23.16b, v21.16b, v23.16b
	bit	v21.16b, v8.16b, v23.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q30, [x10, x13]
	ldr	q26, [x11, x13]
	eor3	v31.16b, v0.16b, v24.16b, v30.16b
	eor	v30.16b, v24.16b, v30.16b
	bit	v24.16b, v0.16b, v30.16b
	eor3	v27.16b, v6.16b, v28.16b, v26.16b
	eor	v26.16b, v28.16b, v26.16b
	bit	v28.16b, v6.16b, v26.16b
	ldr	q22, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q30, [x10, x9]
	ldr	q26, [x11, x9]
	eor	v30.16b, v22.16b, v30.16b
	bit	v22.16b, v12.16b, v30.16b
	eor	v12.16b, v12.16b, v30.16b
	eor	v26.16b, v23.16b, v26.16b
	bit	v23.16b, v13.16b, v26.16b
	eor	v13.16b, v13.16b, v26.16b
	eor3	v30.16b, v1.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v1.16b, v22.16b
	eor3	v26.16b, v7.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v7.16b, v23.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #32]
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q2, [x10, x13]
	ldr	q8, [x11, x13]
	eor3	v0.16b, v31.16b, v22.16b, v2.16b
	eor	v2.16b, v22.16b, v2.16b
	bit	v22.16b, v31.16b, v2.16b
	eor3	v6.16b, v27.16b, v23.16b, v8.16b
	eor	v8.16b, v23.16b, v8.16b
	bit	v23.16b, v27.16b, v8.16b
	ldr	q31, [x10, x8]
	ldr	q27, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v27.16b, v7.16b
	bit	v27.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v30.16b, v22.16b, v31.16b
	eor	v31.16b, v22.16b, v31.16b
	bit	v22.16b, v30.16b, v31.16b
	eor3	v7.16b, v26.16b, v23.16b, v27.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v26.16b, v27.16b
	eor3	v2.16b, v25.16b, v24.16b, v22.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v25.16b, v22.16b
	eor3	v8.16b, v29.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v29.16b, v23.16b
	eor3	v30.16b, v3.16b, v20.16b, v24.16b
	eor	v24.16b, v20.16b, v24.16b
	bit	v20.16b, v3.16b, v24.16b
	eor3	v31.16b, v9.16b, v21.16b, v28.16b
	eor	v28.16b, v21.16b, v28.16b
	bit	v21.16b, v9.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q25, [x10, x13]
	ldr	q22, [x11, x13]
	eor3	v29.16b, v0.16b, v26.16b, v25.16b
	eor	v25.16b, v26.16b, v25.16b
	bit	v26.16b, v0.16b, v25.16b
	eor3	v23.16b, v6.16b, v27.16b, v22.16b
	eor	v22.16b, v27.16b, v22.16b
	bit	v27.16b, v6.16b, v22.16b
	ldr	q24, [x10, x8]
	ldr	q28, [x11, x8]
	ldr	q25, [x10, x9]
	ldr	q22, [x11, x9]
	eor	v25.16b, v24.16b, v25.16b
	bit	v24.16b, v12.16b, v25.16b
	eor	v12.16b, v12.16b, v25.16b
	eor	v22.16b, v28.16b, v22.16b
	bit	v28.16b, v13.16b, v22.16b
	eor	v13.16b, v13.16b, v22.16b
	eor3	v25.16b, v1.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v1.16b, v24.16b
	eor3	v22.16b, v7.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldp	x14, x22, [x19, #48]
	ldr	q24, [x10, x12]
	ldr	q28, [x11, x12]
	ldr	q3, [x10, x13]
	ldr	q9, [x11, x13]
	eor3	v0.16b, v29.16b, v24.16b, v3.16b
	eor	v3.16b, v24.16b, v3.16b
	bit	v24.16b, v29.16b, v3.16b
	eor3	v6.16b, v23.16b, v28.16b, v9.16b
	eor	v9.16b, v28.16b, v9.16b
	bit	v28.16b, v23.16b, v9.16b
	ldr	q29, [x10, x8]
	ldr	q23, [x11, x8]
	ldr	q1, [x10, x9]
	ldr	q7, [x11, x9]
	eor	v1.16b, v29.16b, v1.16b
	bit	v29.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor	v7.16b, v23.16b, v7.16b
	bit	v23.16b, v13.16b, v7.16b
	eor	v13.16b, v13.16b, v7.16b
	eor3	v1.16b, v25.16b, v24.16b, v29.16b
	eor	v29.16b, v24.16b, v29.16b
	bit	v24.16b, v25.16b, v29.16b
	eor3	v7.16b, v22.16b, v28.16b, v23.16b
	eor	v23.16b, v28.16b, v23.16b
	bit	v28.16b, v22.16b, v23.16b
	eor3	v25.16b, v2.16b, v26.16b, v24.16b
	eor	v24.16b, v26.16b, v24.16b
	bit	v26.16b, v2.16b, v24.16b
	eor3	v29.16b, v8.16b, v27.16b, v28.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v8.16b, v28.16b
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q22, [x10, x12]
	ldr	q23, [x11, x12]
	ldr	q24, [x10, x13]
	ldr	q28, [x11, x13]
	eor3	v3.16b, v0.16b, v22.16b, v24.16b
	eor	v24.16b, v22.16b, v24.16b
	bit	v22.16b, v0.16b, v24.16b
	eor3	v24.16b, v6.16b, v23.16b, v28.16b
	eor	v28.16b, v23.16b, v28.16b
	bit	v23.16b, v6.16b, v28.16b
	ldr	q28, [x10, x8]
	ldr	q9, [x11, x8]
	ldr	q2, [x10, x9]
	ldr	q8, [x11, x9]
	eor	v2.16b, v28.16b, v2.16b
	bit	v28.16b, v12.16b, v2.16b
	eor	v12.16b, v12.16b, v2.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v13.16b, v8.16b
	eor	v13.16b, v13.16b, v8.16b
	eor3	v2.16b, v1.16b, v22.16b, v28.16b
	eor	v28.16b, v22.16b, v28.16b
	bit	v22.16b, v1.16b, v28.16b
	eor3	v28.16b, v7.16b, v23.16b, v9.16b
	eor	v9.16b, v23.16b, v9.16b
	bit	v23.16b, v7.16b, v9.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q9, [x10, x12]
	ldr	q8, [x10, x13]
	eor3	v0.16b, v3.16b, v9.16b, v8.16b
	eor	v8.16b, v9.16b, v8.16b
	bit	v9.16b, v3.16b, v8.16b
	ldr	q3, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v24.16b, v3.16b, v1.16b
	eor	v1.16b, v3.16b, v1.16b
	bit	v3.16b, v24.16b, v1.16b
	ldr	q24, [x10, x8]
	ldr	q8, [x11, x8]
	ldr	q7, [x10, x9]
	ldr	q1, [x11, x9]
	eor	v7.16b, v24.16b, v7.16b
	bit	v24.16b, v12.16b, v7.16b
	eor	v12.16b, v12.16b, v7.16b
	eor	v1.16b, v8.16b, v1.16b
	bit	v8.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor3	v1.16b, v2.16b, v9.16b, v24.16b
	eor	v24.16b, v9.16b, v24.16b
	bit	v9.16b, v2.16b, v24.16b
	eor3	v7.16b, v28.16b, v3.16b, v8.16b
	eor	v8.16b, v3.16b, v8.16b
	bit	v3.16b, v28.16b, v8.16b
	eor3	v2.16b, v25.16b, v22.16b, v9.16b
	eor	v9.16b, v22.16b, v9.16b
	bit	v22.16b, v25.16b, v9.16b
	eor3	v8.16b, v29.16b, v23.16b, v3.16b
	eor	v3.16b, v23.16b, v3.16b
	bit	v23.16b, v29.16b, v3.16b
	eor3	v3.16b, v30.16b, v26.16b, v22.16b
	eor	v22.16b, v26.16b, v22.16b
	bit	v26.16b, v30.16b, v22.16b
	eor3	v9.16b, v31.16b, v27.16b, v23.16b
	eor	v23.16b, v27.16b, v23.16b
	bit	v27.16b, v31.16b, v23.16b
	eor	v26.16b, v20.16b, v26.16b
	bit	v20.16b, v4.16b, v26.16b
	eor	v4.16b, v4.16b, v26.16b
	eor	v27.16b, v21.16b, v27.16b
	bit	v21.16b, v10.16b, v27.16b
	eor	v10.16b, v10.16b, v27.16b
	orr	v24.16b, v20.16b, v5.16b
	orr	v28.16b, v21.16b, v11.16b
	eor	v5.16b, v5.16b, v20.16b
	eor	v11.16b, v11.16b, v21.16b
	mvn	v5.16b, v5.16b
	mvn	v11.16b, v11.16b
	add	x19, x19, #64
	cmp	x21, #3
	b.hs	.Lneg32_s345_labinius_fold_pass_h5_r35_pipe
	cbz	x21, .Lneg32_s0_labinius_fold_pass_h5_r35_pipe
	tbnz	x21, #1, .Lneg32_s2_labinius_fold_pass_h5_r35_pipe
	mov	v15.16b, v24.16b
	mov	v18.16b, v28.16b
	mov	w21, #2
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_pipe
.Lneg32_s0_labinius_fold_pass_h5_r35_pipe:
	mov	v14.16b, v24.16b
	mov	v17.16b, v28.16b
	mov	w21, #1
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_pipe
.Lneg32_s2_labinius_fold_pass_h5_r35_pipe:
	eor	v22.16b, v15.16b, v24.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	mvn	v14.16b, v14.16b
	mvn	v15.16b, v15.16b
	eor	v23.16b, v18.16b, v28.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mvn	v17.16b, v17.16b
	mvn	v18.16b, v18.16b
	mov	w21, #3
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_pipe
.Lneg32_s345_labinius_fold_pass_h5_r35_pipe:
	b.eq	.Lneg32_s3_labinius_fold_pass_h5_r35_pipe
	tbz	x21, #0, .Lneg32_s4_labinius_fold_pass_h5_r35_pipe
	bic	v22.16b, v14.16b, v24.16b
	bic	v23.16b, v17.16b, v28.16b
	eor	v14.16b, v14.16b, v24.16b
	eor	v17.16b, v17.16b, v28.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v24.16b, v15.16b, v22.16b
	and	v28.16b, v18.16b, v23.16b
	eor	v15.16b, v15.16b, v22.16b
	eor	v18.16b, v18.16b, v23.16b
	eor	v16.16b, v16.16b, v24.16b
	eor	v19.16b, v19.16b, v28.16b
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_pipe
.Lneg32_s3_labinius_fold_pass_h5_r35_pipe:
	mov	v16.16b, v24.16b
	mov	v19.16b, v28.16b
	mov	w21, #4
	b	.Lneg_rem8_labinius_fold_pass_h5_r35_pipe
.Lneg32_s4_labinius_fold_pass_h5_r35_pipe:
	eor	v22.16b, v16.16b, v24.16b
	mvn	v24.16b, v24.16b
	bit	v24.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v24.16b
	eor	v15.16b, v15.16b, v24.16b
	eor	v23.16b, v19.16b, v28.16b
	mvn	v28.16b, v28.16b
	bit	v28.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v28.16b
	eor	v18.16b, v18.16b, v28.16b
	mov	w21, #5
.Lneg_rem8_labinius_fold_pass_h5_r35_pipe:
	movi	v22.16b, #0xff
	movi	v23.16b, #0xff
	movi	v24.16b, #0xff
	movi	v25.16b, #0xff
	and	x17, x20, #3
	cbz	x17, .Lneg_tail_labinius_fold_pass_h5_r35_pipe
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
	add	x19, x19, #16
	cmp	x17, #1
	b.eq	.Lneg_tail_labinius_fold_pass_h5_r35_pipe
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	mov	v24.16b, v22.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	mov	v25.16b, v23.16b
	movi	v22.16b, #0xff
	movi	v23.16b, #0xff
	add	x19, x19, #16
	cmp	x17, #2
	b.eq	.Lneg_tail_labinius_fold_pass_h5_r35_pipe
	ldp	x14, x22, [x19, #0]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor3	v30.16b, v0.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor3	v31.16b, v6.16b, v27.16b, v29.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	ldr	q28, [x10, x8]
	ldr	q29, [x10, x9]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v12.16b, v29.16b
	eor	v12.16b, v12.16b, v29.16b
	eor3	v29.16b, v1.16b, v26.16b, v28.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v1.16b, v28.16b
	ldr	q28, [x11, x8]
	ldr	q1, [x11, x9]
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v13.16b, v1.16b
	eor	v13.16b, v13.16b, v1.16b
	eor	v28.16b, v27.16b, v28.16b
	bit	v27.16b, v7.16b, v28.16b
	eor	v7.16b, v7.16b, v28.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	lsr	x9, x22, #48
	ldr	q28, [x10, x12]
	ldr	q1, [x10, x13]
	eor3	v0.16b, v30.16b, v28.16b, v1.16b
	eor	v1.16b, v28.16b, v1.16b
	bit	v28.16b, v30.16b, v1.16b
	ldr	q30, [x11, x12]
	ldr	q1, [x11, x13]
	eor3	v6.16b, v31.16b, v30.16b, v1.16b
	eor	v1.16b, v30.16b, v1.16b
	bit	v30.16b, v31.16b, v1.16b
	ldr	q31, [x10, x8]
	ldr	q1, [x10, x9]
	eor	v1.16b, v31.16b, v1.16b
	bit	v31.16b, v12.16b, v1.16b
	eor	v12.16b, v12.16b, v1.16b
	eor3	v1.16b, v29.16b, v28.16b, v31.16b
	eor	v31.16b, v28.16b, v31.16b
	bit	v28.16b, v29.16b, v31.16b
	ldr	q29, [x11, x8]
	ldr	q31, [x11, x9]
	eor	v31.16b, v29.16b, v31.16b
	bit	v29.16b, v13.16b, v31.16b
	eor	v13.16b, v13.16b, v31.16b
	eor	v29.16b, v30.16b, v29.16b
	bit	v30.16b, v7.16b, v29.16b
	eor	v7.16b, v7.16b, v29.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	mov	v22.16b, v26.16b
	mov	v23.16b, v27.16b
.Lneg_tail_labinius_fold_pass_h5_r35_pipe:
	ldp	x14, x22, [x4, #16]
	and	x12, x14, #0xffff
	ubfx	x13, x14, #16, #16
	ubfx	x8, x14, #32, #16
	lsr	x9, x14, #48
	ldr	q26, [x10, x12]
	ldr	q27, [x11, x12]
	ldr	q28, [x10, x13]
	ldr	q29, [x11, x13]
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v0.16b, v28.16b
	eor	v0.16b, v0.16b, v28.16b
	eor	v29.16b, v27.16b, v29.16b
	bit	v27.16b, v6.16b, v29.16b
	eor	v6.16b, v6.16b, v29.16b
	ldr	q30, [x10, x8]
	ldr	q31, [x11, x8]
	ldr	q28, [x10, x9]
	ldr	q29, [x11, x9]
	eor	v28.16b, v30.16b, v28.16b
	bit	v30.16b, v12.16b, v28.16b
	eor	v12.16b, v12.16b, v28.16b
	eor	v29.16b, v31.16b, v29.16b
	bit	v31.16b, v13.16b, v29.16b
	eor	v13.16b, v13.16b, v29.16b
	eor	v30.16b, v26.16b, v30.16b
	bit	v26.16b, v1.16b, v30.16b
	eor	v1.16b, v1.16b, v30.16b
	eor	v31.16b, v27.16b, v31.16b
	bit	v27.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	and	x12, x22, #0xffff
	ubfx	x13, x22, #16, #16
	ubfx	x8, x22, #32, #16
	ldr	q28, [x10, x12]
	ldr	q29, [x10, x13]
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v0.16b, v29.16b
	eor	v0.16b, v0.16b, v29.16b
	ldr	q30, [x11, x12]
	ldr	q31, [x11, x13]
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v6.16b, v31.16b
	eor	v6.16b, v6.16b, v31.16b
	ldr	q29, [x10, x8]
	ldr	q31, [x11, x8]
	eor	v12.16b, v29.16b, v12.16b
	bit	v29.16b, v0.16b, v12.16b
	eor	v0.16b, v0.16b, v12.16b
	eor	v13.16b, v31.16b, v13.16b
	bit	v31.16b, v6.16b, v13.16b
	eor	v6.16b, v6.16b, v13.16b
	eor	v29.16b, v28.16b, v29.16b
	bit	v28.16b, v1.16b, v29.16b
	eor	v1.16b, v1.16b, v29.16b
	eor	v31.16b, v30.16b, v31.16b
	bit	v30.16b, v7.16b, v31.16b
	eor	v7.16b, v7.16b, v31.16b
	eor	v28.16b, v26.16b, v28.16b
	bit	v26.16b, v2.16b, v28.16b
	eor	v2.16b, v2.16b, v28.16b
	eor	v30.16b, v27.16b, v30.16b
	bit	v27.16b, v8.16b, v30.16b
	eor	v8.16b, v8.16b, v30.16b
	eor	v26.16b, v22.16b, v26.16b
	bit	v22.16b, v3.16b, v26.16b
	eor	v3.16b, v3.16b, v26.16b
	eor	v27.16b, v23.16b, v27.16b
	bit	v23.16b, v9.16b, v27.16b
	eor	v9.16b, v9.16b, v27.16b
	eor	v22.16b, v24.16b, v22.16b
	bit	v24.16b, v4.16b, v22.16b
	eor	v4.16b, v4.16b, v22.16b
	eor	v23.16b, v25.16b, v23.16b
	bit	v25.16b, v10.16b, v23.16b
	eor	v10.16b, v10.16b, v23.16b
	ldp	q20, q21, [sp, #96]
	eor	v20.16b, v24.16b, v20.16b
	bit	v24.16b, v5.16b, v20.16b
	eor	v5.16b, v5.16b, v20.16b
	eor	v21.16b, v25.16b, v21.16b
	bit	v25.16b, v11.16b, v21.16b
	eor	v11.16b, v11.16b, v21.16b
	cmp	x21, #3
	b.lo	.Lntail_s012_labinius_fold_pass_h5_r35_pipe
	b.hi	.Lntail_s45_labinius_fold_pass_h5_r35_pipe
	bic	v20.16b, v14.16b, v24.16b
	bic	v21.16b, v17.16b, v25.16b
	eor	v14.16b, v14.16b, v24.16b
	eor	v17.16b, v17.16b, v25.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v16.16b, v15.16b, v20.16b
	and	v19.16b, v18.16b, v21.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v18.16b, v18.16b, v21.16b
	b	.Lntail_flush_labinius_fold_pass_h5_r35_pipe
.Lntail_s012_labinius_fold_pass_h5_r35_pipe:
	cbz	x21, .Lntail_s0_labinius_fold_pass_h5_r35_pipe
	tbz	x21, #1, .Lntail_s1_labinius_fold_pass_h5_r35_pipe
	eor	v22.16b, v15.16b, v24.16b
	bit	v15.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	mvn	v14.16b, v14.16b
	mvn	v15.16b, v15.16b
	eor	v23.16b, v18.16b, v25.16b
	bit	v18.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	mvn	v17.16b, v17.16b
	mvn	v18.16b, v18.16b
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Lntail_flush_labinius_fold_pass_h5_r35_pipe
.Lntail_s0_labinius_fold_pass_h5_r35_pipe:
	mvn	v14.16b, v24.16b
	mvn	v17.16b, v25.16b
	movi	v15.16b, #0
	movi	v16.16b, #0
	movi	v18.16b, #0
	movi	v19.16b, #0
	b	.Lntail_flush_labinius_fold_pass_h5_r35_pipe
.Lntail_s1_labinius_fold_pass_h5_r35_pipe:
	orr	v22.16b, v14.16b, v24.16b
	eor	v14.16b, v14.16b, v24.16b
	mvn	v15.16b, v22.16b
	orr	v23.16b, v17.16b, v25.16b
	eor	v17.16b, v17.16b, v25.16b
	mvn	v18.16b, v23.16b
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Lntail_flush_labinius_fold_pass_h5_r35_pipe
.Lntail_s45_labinius_fold_pass_h5_r35_pipe:
	tbnz	x21, #0, .Lntail_s5_labinius_fold_pass_h5_r35_pipe
	eor	v22.16b, v16.16b, v24.16b
	mvn	v24.16b, v24.16b
	bit	v24.16b, v14.16b, v22.16b
	eor	v14.16b, v14.16b, v22.16b
	and	v16.16b, v15.16b, v24.16b
	eor	v15.16b, v15.16b, v24.16b
	eor	v23.16b, v19.16b, v25.16b
	mvn	v25.16b, v25.16b
	bit	v25.16b, v17.16b, v23.16b
	eor	v17.16b, v17.16b, v23.16b
	and	v19.16b, v18.16b, v25.16b
	eor	v18.16b, v18.16b, v25.16b
	b	.Lntail_flush_labinius_fold_pass_h5_r35_pipe
.Lntail_s5_labinius_fold_pass_h5_r35_pipe:
	bic	v20.16b, v14.16b, v24.16b
	bic	v21.16b, v17.16b, v25.16b
	eor	v14.16b, v14.16b, v24.16b
	eor	v17.16b, v17.16b, v25.16b
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	and	v24.16b, v15.16b, v20.16b
	and	v25.16b, v18.16b, v21.16b
	eor	v15.16b, v15.16b, v20.16b
	eor	v18.16b, v18.16b, v21.16b
	eor	v16.16b, v16.16b, v24.16b
	eor	v19.16b, v19.16b, v25.16b
.Lntail_flush_labinius_fold_pass_h5_r35_pipe:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldp	q24, q25, [x6, #64]
	ldp	q26, q27, [x6, #96]
	ldp	q28, q29, [x6, #128]
	and	v30.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v31.16b, v21.16b, v15.16b
	bit	v21.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	stp	q20, q31, [x6, #0]
	eor	v30.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v30.16b
	eor	v30.16b, v30.16b, v21.16b
	and	v31.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q30, q23, [x6, #32]
	eor	v24.16b, v24.16b, v31.16b
	and	v30.16b, v25.16b, v17.16b
	eor	v25.16b, v25.16b, v17.16b
	stp	q24, q25, [x6, #64]
	eor	v31.16b, v26.16b, v18.16b
	bit	v26.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	eor	v20.16b, v27.16b, v19.16b
	bit	v27.16b, v26.16b, v20.16b
	eor	v20.16b, v20.16b, v26.16b
	stp	q31, q20, [x6, #96]
	and	v30.16b, v28.16b, v27.16b
	eor	v28.16b, v28.16b, v27.16b
	eor	v29.16b, v29.16b, v30.16b
	stp	q28, q29, [x6, #128]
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
	stp	q0, q1, [x5], #192
	stp	q2, q3, [x5, #-160]
	stp	q4, q5, [x5, #-128]
	stp	q6, q7, [x5, #-96]
	stp	q8, q9, [x5, #-64]
	stp	q10, q11, [x5, #-32]
	add	x0, x0, #32
	add	x4, x4, #32
	add	x6, x6, #160
	subs	x7, x7, #1
	b.ne	.Lpair_labinius_fold_pass_h5_r35_pipe
.Ldone_labinius_fold_pass_h5_r35_pipe:
	ldp	x21, x22, [sp, #80]
	ldp	x19, x20, [sp, #64]
	ldp	d14, d15, [sp, #48]
	ldp	d12, d13, [sp, #32]
	ldp	d10, d11, [sp, #16]
	ldp	d8, d9, [sp], #128
	ret
.Lpos64_flush_labinius_fold_pass_h5_r35_pipe:
	cmp	x21, #3
	b.eq	.Lp64f_3_labinius_fold_pass_h5_r35_pipe
	b.hi	.Lp64f_45_labinius_fold_pass_h5_r35_pipe
	tbz	x21, #1, .Lp64f_1_labinius_fold_pass_h5_r35_pipe
	and	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mov	v15.16b, v22.16b
	and	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mov	v18.16b, v23.16b
	b	.Lp64f_3_labinius_fold_pass_h5_r35_pipe
.Lp64f_1_labinius_fold_pass_h5_r35_pipe:
	movi	v15.16b, #0
	movi	v18.16b, #0
.Lp64f_3_labinius_fold_pass_h5_r35_pipe:
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Lp64f_do_labinius_fold_pass_h5_r35_pipe
.Lp64f_45_labinius_fold_pass_h5_r35_pipe:
	tbnz	x21, #0, .Lp64f_do_labinius_fold_pass_h5_r35_pipe
	and	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	and	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
.Lp64f_do_labinius_fold_pass_h5_r35_pipe:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldp	q24, q25, [x6, #64]
	ldp	q26, q27, [x6, #96]
	ldp	q28, q29, [x6, #128]
	and	v30.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v31.16b, v21.16b, v15.16b
	bit	v21.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	stp	q20, q31, [x6, #0]
	eor	v30.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v30.16b
	eor	v30.16b, v30.16b, v21.16b
	and	v31.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q30, q23, [x6, #32]
	eor	v24.16b, v24.16b, v31.16b
	and	v30.16b, v25.16b, v17.16b
	eor	v25.16b, v25.16b, v17.16b
	stp	q24, q25, [x6, #64]
	eor	v31.16b, v26.16b, v18.16b
	bit	v26.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	eor	v20.16b, v27.16b, v19.16b
	bit	v27.16b, v26.16b, v20.16b
	eor	v20.16b, v20.16b, v26.16b
	stp	q31, q20, [x6, #96]
	and	v30.16b, v28.16b, v27.16b
	eor	v28.16b, v28.16b, v27.16b
	eor	v29.16b, v29.16b, v30.16b
	stp	q28, q29, [x6, #128]
	mov	w21, #0
	b	.Lpos64_labinius_fold_pass_h5_r35_pipe
.Lneg64_flush_labinius_fold_pass_h5_r35_pipe:
	cmp	x21, #3
	b.eq	.Ln64f_3_labinius_fold_pass_h5_r35_pipe
	b.hi	.Ln64f_45_labinius_fold_pass_h5_r35_pipe
	tbz	x21, #1, .Ln64f_1_labinius_fold_pass_h5_r35_pipe
	orr	v22.16b, v14.16b, v15.16b
	eor	v14.16b, v14.16b, v15.16b
	mvn	v15.16b, v22.16b
	orr	v23.16b, v17.16b, v18.16b
	eor	v17.16b, v17.16b, v18.16b
	mvn	v18.16b, v23.16b
	b	.Ln64f_3_labinius_fold_pass_h5_r35_pipe
.Ln64f_1_labinius_fold_pass_h5_r35_pipe:
	mvn	v14.16b, v14.16b
	mvn	v17.16b, v17.16b
	movi	v15.16b, #0
	movi	v18.16b, #0
.Ln64f_3_labinius_fold_pass_h5_r35_pipe:
	movi	v16.16b, #0
	movi	v19.16b, #0
	b	.Ln64f_do_labinius_fold_pass_h5_r35_pipe
.Ln64f_45_labinius_fold_pass_h5_r35_pipe:
	tbnz	x21, #0, .Ln64f_do_labinius_fold_pass_h5_r35_pipe
	bic	v22.16b, v14.16b, v16.16b
	eor	v14.16b, v14.16b, v16.16b
	mvn	v14.16b, v14.16b
	and	v16.16b, v15.16b, v22.16b
	eor	v15.16b, v15.16b, v22.16b
	bic	v23.16b, v17.16b, v19.16b
	eor	v17.16b, v17.16b, v19.16b
	mvn	v17.16b, v17.16b
	and	v19.16b, v18.16b, v23.16b
	eor	v18.16b, v18.16b, v23.16b
.Ln64f_do_labinius_fold_pass_h5_r35_pipe:
	ldp	q20, q21, [x6, #0]
	ldp	q22, q23, [x6, #32]
	ldp	q24, q25, [x6, #64]
	ldp	q26, q27, [x6, #96]
	ldp	q28, q29, [x6, #128]
	and	v30.16b, v20.16b, v14.16b
	eor	v20.16b, v20.16b, v14.16b
	eor	v31.16b, v21.16b, v15.16b
	bit	v21.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	stp	q20, q31, [x6, #0]
	eor	v30.16b, v22.16b, v16.16b
	bit	v22.16b, v21.16b, v30.16b
	eor	v30.16b, v30.16b, v21.16b
	and	v31.16b, v23.16b, v22.16b
	eor	v23.16b, v23.16b, v22.16b
	stp	q30, q23, [x6, #32]
	eor	v24.16b, v24.16b, v31.16b
	and	v30.16b, v25.16b, v17.16b
	eor	v25.16b, v25.16b, v17.16b
	stp	q24, q25, [x6, #64]
	eor	v31.16b, v26.16b, v18.16b
	bit	v26.16b, v30.16b, v31.16b
	eor	v31.16b, v31.16b, v30.16b
	eor	v20.16b, v27.16b, v19.16b
	bit	v27.16b, v26.16b, v20.16b
	eor	v20.16b, v20.16b, v26.16b
	stp	q31, q20, [x6, #96]
	and	v30.16b, v28.16b, v27.16b
	eor	v28.16b, v28.16b, v27.16b
	eor	v29.16b, v29.16b, v30.16b
	stp	q28, q29, [x6, #128]
	mov	w21, #0
	b	.Lneg64_labinius_fold_pass_h5_r35_pipe
	.size	labinius_fold_pass_h5_r35_pipe, .-labinius_fold_pass_h5_r35_pipe
