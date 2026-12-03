	.arch armv9-a+crc+profile+rng+memtag+sve2-bitperm+i8mm+bf16
	.text
	.align	2
	.p2align 5,,15
	.global	gcc13_neon
	.type	gcc13_neon, %function
.p2align 6
gcc13_neon:
	mov	w3, 9721
	adrp	x2, .LC0
	fmov	s16, w3
	ldr	q17, [x2, #:lo12:.LC0]
	mov	x2, 41472
	add	x2, x0, x2
	.p2align 5,,15
.L2:
	ldp	q4, q7, [x0]
	ldp	q5, q6, [x0, 32]
	add	x0, x0, 64
	scvtf	v3.2d, v4.2d
	scvtf	v2.2d, v7.2d
	scvtf	v1.2d, v5.2d
	scvtf	v0.2d, v6.2d
	fmul	v3.2d, v3.2d, v17.2d
	fmul	v2.2d, v2.2d, v17.2d
	fmul	v1.2d, v1.2d, v17.2d
	fmul	v0.2d, v0.2d, v17.2d
	fcvtns	v3.2d, v3.2d
	fcvtns	v2.2d, v2.2d
	fcvtns	v1.2d, v1.2d
	fcvtns	v0.2d, v0.2d
	xtn	v3.2s, v3.2d
	xtn	v2.2s, v2.2d
	xtn	v1.2s, v1.2d
	xtn	v0.2s, v0.2d
	smull	v3.2d, v3.2s, v16.s[0]
	smull	v2.2d, v2.2s, v16.s[0]
	smull	v1.2d, v1.2s, v16.s[0]
	smull	v0.2d, v0.2s, v16.s[0]
	sub	v4.2d, v4.2d, v3.2d
	sub	v7.2d, v7.2d, v2.2d
	sub	v5.2d, v5.2d, v1.2d
	sub	v6.2d, v6.2d, v0.2d
	uzp1	v4.4s, v4.4s, v7.4s
	uzp1	v5.4s, v5.4s, v6.4s
	uzp1	v4.8h, v4.8h, v5.8h
	str	q4, [x1], 16
	cmp	x2, x0
	bne	.L2
	ret
	.size	gcc13_neon, .-gcc13_neon
	.section	.rodata.cst16,"aM",@progbits,16
	.align	4
.LC0:
	.word	1860077391
	.word	1058731902
	.word	1860077391
	.word	1058731902
	.section	.note.GNU-stack,"",@progbits
