	.arch armv9-a+crc+profile+rng+memtag+sve2-bitperm+i8mm+bf16
	.text
	.align	2
	.p2align 5,,15
	.global	gcc13_wrap
	.type	gcc13_wrap, %function
.p2align 6
gcc13_wrap:
	b	diag_promoted_narrow
	.size	gcc13_wrap, .-gcc13_wrap
	.section	.note.GNU-stack,"",@progbits
