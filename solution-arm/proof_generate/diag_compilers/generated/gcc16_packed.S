	.arch armv9-a+rng+crc+i8mm+bf16+sve2-bitperm+memtag+profile
	.text
	.align	2
	.p2align 5,,15
	.global	gcc16_packed
	.type	gcc16_packed, %function
.p2align 6
gcc16_packed:
	mov	w3, 9721
	adrp	x2, .LC1
	dup	v7.4h, w3
	ldr	q31, [x2, #:lo12:.LC1]
	mov	x2, 41472
	add	x2, x0, x2
	.p2align 5,,15
.L2:
	ldp	q30, q29, [x0]
	ldp	q28, q27, [x0, 32]
	add	x0, x0, 64
	uzp1	v26.4s, v30.4s, v29.4s
	scvtf	v30.2d, v30.2d
	uzp1	v25.4s, v28.4s, v27.4s
	scvtf	v29.2d, v29.2d
	scvtf	v28.2d, v28.2d
	scvtf	v27.2d, v27.2d
	uzp1	v25.8h, v26.8h, v25.8h
	fmul	v30.2d, v30.2d, v31.2d
	fmul	v29.2d, v29.2d, v31.2d
	fmul	v28.2d, v28.2d, v31.2d
	fmul	v27.2d, v27.2d, v31.2d
	fcvtns	v30.2d, v30.2d
	fcvtns	v29.2d, v29.2d
	fcvtns	v28.2d, v28.2d
	fcvtns	v27.2d, v27.2d
	uzp1	v29.4s, v30.4s, v29.4s
	uzp1	v27.4s, v28.4s, v27.4s
	uzp1	v27.8h, v29.8h, v27.8h
	mls	v25.8h, v27.8h, v7.h[0]
	str	q25, [x1], 16
	cmp	x2, x0
	bne	.L2
	ret
	.size	gcc16_packed, .-gcc16_packed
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

