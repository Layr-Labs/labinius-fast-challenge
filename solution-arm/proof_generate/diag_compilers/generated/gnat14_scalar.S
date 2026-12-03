	.arch armv9-a+rng+crc+i8mm+bf16+sve2-bitperm+memtag+profile
	.text
	.align	3
	.p2align 5,,15
	.global	narrow_14__TsumsBIP
	.type	narrow_14__TsumsBIP, %function
narrow_14__TsumsBIP:
.LFB2:
	.cfi_startproc
	ret
	.cfi_endproc
.LFE2:
	.size	narrow_14__TsumsBIP, .-narrow_14__TsumsBIP
	.align	3
	.p2align 5,,15
	.global	narrow_14__TresiduesBIP
	.type	narrow_14__TresiduesBIP, %function
narrow_14__TresiduesBIP:
.LFB3:
	.cfi_startproc
	ret
	.cfi_endproc
.LFE3:
	.size	narrow_14__TresiduesBIP, .-narrow_14__TresiduesBIP
	.align	3
	.p2align 5,,15
	.global	gnat14_scalar
	.type	gnat14_scalar, %function
.p2align 6
gnat14_scalar:
.LFB4:
	.cfi_startproc
	mov	x9, 42857
	mov	x4, 0
	movk	x9, 0x6f43, lsl 16
	mov	x6, 9721
	movk	x9, 0xbf37, lsl 32
	mov	x8, 4860
	movk	x9, 0xd7b, lsl 48
	mov	x11, -4860
	mov	w10, -9721
	mov	x7, 5184
	b	.L7
	.p2align 2,,3
.L10:
	add	w3, w3, w10
	and	w3, w3, 65535
	strh	w3, [x1, x4, lsl 1]
	add	x4, x4, 1
	cmp	x4, x7
	beq	.L9
.L7:
	ldr	x3, [x0, x4, lsl 3]
	smulh	x2, x3, x9
	asr	x2, x2, 9
	sub	x2, x2, x3, asr 63
	msub	x2, x2, x6, x3
	and	w3, w2, 65535
	cmp	x2, x8
	bgt	.L10
	add	w5, w3, w6
	cmp	x2, x11
	and	w2, w5, 65535
	csel	w3, w2, w3, lt
	strh	w3, [x1, x4, lsl 1]
	add	x4, x4, 1
	cmp	x4, x7
	bne	.L7
.L9:
	ret
	.cfi_endproc
.LFE4:
	.size	gnat14_scalar, .-gnat14_scalar
	.global	narrow_14_E
	.data
	.align	1
	.type	narrow_14_E, %object
	.size	narrow_14_E, 2
narrow_14_E:
	.zero	2
	.section	.note.GNU-stack,"",@progbits
