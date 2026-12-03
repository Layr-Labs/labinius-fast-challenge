	.arch armv9-a+crc+profile+rng+memtag+sve2-bitperm+i8mm+bf16
	.text
	.align	2
	.p2align 5,,15
	.global	gcc12_packed
	.type	gcc12_packed, %function
.p2align 6
gcc12_packed:
	mov	w3, 9721
	adrp	x2, .LC0
	dup	v4.4h, w3
	ldr	q7, [x2, #:lo12:.LC0]
	mov	x2, 41472
	add	x2, x0, x2
	.p2align 5,,15
.L2:
	ldp	q1, q2, [x0]
	ldp	q6, q16, [x0, 32]
	add	x0, x0, 64
	scvtf	v0.2d, v1.2d
	scvtf	v5.2d, v2.2d
	uzp1	v1.4s, v1.4s, v2.4s
	scvtf	v3.2d, v16.2d
	scvtf	v2.2d, v6.2d
	uzp1	v6.4s, v6.4s, v16.4s
	fmul	v0.2d, v0.2d, v7.2d
	fmul	v5.2d, v5.2d, v7.2d
	fmul	v3.2d, v3.2d, v7.2d
	fmul	v2.2d, v2.2d, v7.2d
	fcvtns	v0.2d, v0.2d
	fcvtns	v5.2d, v5.2d
	uzp1	v1.8h, v1.8h, v6.8h
	fcvtns	v3.2d, v3.2d
	fcvtns	v2.2d, v2.2d
	uzp1	v0.4s, v0.4s, v5.4s
	uzp1	v2.4s, v2.4s, v3.4s
	uzp1	v0.8h, v0.8h, v2.8h
	mls	v1.8h, v0.8h, v4.h[0]
	str	q1, [x1], 16
	cmp	x2, x0
	bne	.L2
	ret
	.size	gcc12_packed, .-gcc12_packed
	.section	.rodata.cst16,"aM",@progbits,16
	.align	4
.LC0:
	.word	1860077391
	.word	1058731902
	.word	1860077391
	.word	1058731902
	.section	.note.GNU-stack,"",@progbits
