	.arch armv9-a+rng+crc+i8mm+bf16+sve2-bitperm+memtag+profile
	.text
	.align	2
	.p2align 5,,15
	.global	gcc16_scalar
	.type	gcc16_scalar, %function
.p2align 6
gcc16_scalar:
	mov	x10, 42857
	mov	x4, 0
	movk	x10, 0x6f43, lsl 16
	mov	x5, 9721
	movk	x10, 0xbf37, lsl 32
	mov	x9, -4860
	movk	x10, 0xd7b, lsl 48
	mov	x8, 4860
	mov	x7, 5184
	.p2align 5,,15
.L2:
	ldr	x3, [x0, x4, lsl 3]
	smulh	x2, x3, x10
	asr	x2, x2, 9
	sub	x2, x2, x3, asr 63
	msub	x2, x2, x5, x3
	cmp	x2, x9
	cset	w3, lt
	cmp	x2, x8
	cset	w6, gt
	sub	w3, w3, w6
	madd	w2, w3, w5, w2
	strh	w2, [x1, x4, lsl 1]
	add	x4, x4, 1
	cmp	x4, x7
	bne	.L2
	ret
	.size	gcc16_scalar, .-gcc16_scalar
	.section	.note.GNU-stack,"",@progbits

