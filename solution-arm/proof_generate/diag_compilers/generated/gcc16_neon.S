	.arch armv9-a+rng+crc+i8mm+bf16+sve2-bitperm+memtag+profile
	.text
	.align	2
	.p2align 5,,15
	.global	gcc16_neon
	.type	gcc16_neon, %function
.p2align 6
gcc16_neon:
	mov	w3, 9721
	adrp	x2, .LC1
	fmov	s30, w3
	ldr	q31, [x2, #:lo12:.LC1]
	mov	x2, 41472
	add	x2, x0, x2
	.p2align 5,,15
.L2:
	ldp	q2, q1, [x0]
	ldp	q0, q26, [x0, 32]
	add	x0, x0, 64
	scvtf	v25.2d, v2.2d
	scvtf	v29.2d, v1.2d
	scvtf	v28.2d, v0.2d
	scvtf	v27.2d, v26.2d
	fmul	v25.2d, v25.2d, v31.2d
	fmul	v29.2d, v29.2d, v31.2d
	fmul	v28.2d, v28.2d, v31.2d
	fmul	v27.2d, v27.2d, v31.2d
	fcvtns	v25.2d, v25.2d
	fcvtns	v29.2d, v29.2d
	fcvtns	v28.2d, v28.2d
	fcvtns	v27.2d, v27.2d
	xtn	v25.2s, v25.2d
	xtn	v29.2s, v29.2d
	xtn	v28.2s, v28.2d
	xtn	v27.2s, v27.2d
	smull	v25.2d, v25.2s, v30.s[0]
	smull	v29.2d, v29.2s, v30.s[0]
	smull	v28.2d, v28.2s, v30.s[0]
	smull	v27.2d, v27.2s, v30.s[0]
	sub	v25.2d, v2.2d, v25.2d
	sub	v29.2d, v1.2d, v29.2d
	sub	v28.2d, v0.2d, v28.2d
	sub	v27.2d, v26.2d, v27.2d
	uzp1	v29.4s, v25.4s, v29.4s
	uzp1	v27.4s, v28.4s, v27.4s
	uzp1	v27.8h, v29.8h, v27.8h
	str	q27, [x1], 16
	cmp	x2, x0
	bne	.L2
	ret
	.size	gcc16_neon, .-gcc16_neon
	.section	.rodata
	.align	4
	.set	.LANCHOR0,. + 0
.LC0:
	.word	1860077391
	.word	1058731902
	.zero	8
.LC1:
	.word	1860077391
	.word	1058731902
	.word	1860077391
	.word	1058731902
	.section	.note.GNU-stack,"",@progbits

