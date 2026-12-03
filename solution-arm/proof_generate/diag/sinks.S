.arch armv8.6-a+sve2+i8mm
.text
.p2align 6
.space 16
.global sink_reference
.type sink_reference, %function
sink_reference:
stp d15, d14, [sp, #-64]!
stp d13, d12, [sp, #16]
stp d11, d10, [sp, #32]
stp d9, d8, [sp, #48]
mov w8, #648
mov x9, x5
nop
mov w10, #41472
mrs x13, fpsr
msr fpsr, xzr
ldr q5, [x9]
ldp q0, q1, [x1]
ldp q2, q3, [x1, #32]
ldr q4, [x1, #64]
ldp q8, q9, [x2, #0]
ldp q10, q11, [x2, #32]
mov x11, x0
ldr q6, [x11]
ldr q7, [x11, #10368]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
movi v12.16b, #0
movi v13.16b, #0
movi v14.16b, #0
movi v15.16b, #0
movi v16.16b, #0
movi v17.16b, #0
movi v18.16b, #0
movi v19.16b, #0
movi v20.16b, #0
movi v21.16b, #0
movi v22.16b, #0
movi v23.16b, #0
movi v24.16b, #0
movi v25.16b, #0
movi v26.16b, #0
movi v27.16b, #0
2:
subs x12, x3, #4
b.mi 5f
sink_reference_hot:
3:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
sdot z25.d, z7.h, z4.h[0]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
ldp q0, q1, [x1, #80]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
sdot z27.d, z29.h, z4.h[0]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #112]
sdot z24.d, z30.h, z4.h[1]
sdot z25.d, z31.h, z4.h[1]
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
sdot z26.d, z6.h, z4.h[1]
sdot z27.d, z7.h, z4.h[1]
ldr q4, [x1, #144]
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z8.d, z28.h, z0.h[0]
sdot z9.d, z29.h, z0.h[0]
sdot z12.d, z28.h, z1.h[0]
sdot z13.d, z29.h, z1.h[0]
sdot z16.d, z28.h, z2.h[0]
sdot z17.d, z29.h, z2.h[0]
sdot z20.d, z28.h, z3.h[0]
sdot z21.d, z29.h, z3.h[0]
sdot z24.d, z28.h, z4.h[0]
sdot z25.d, z29.h, z4.h[0]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z10.d, z30.h, z0.h[0]
sdot z11.d, z31.h, z0.h[0]
sdot z14.d, z30.h, z1.h[0]
sdot z15.d, z31.h, z1.h[0]
sdot z8.d, z6.h, z0.h[1]
sdot z9.d, z7.h, z0.h[1]
sdot z12.d, z6.h, z1.h[1]
sdot z13.d, z7.h, z1.h[1]
sdot z10.d, z28.h, z0.h[1]
sdot z11.d, z29.h, z0.h[1]
sdot z14.d, z28.h, z1.h[1]
sdot z15.d, z29.h, z1.h[1]
ldp q0, q1, [x1, #160]
sdot z18.d, z30.h, z2.h[0]
sdot z19.d, z31.h, z2.h[0]
sdot z22.d, z30.h, z3.h[0]
sdot z23.d, z31.h, z3.h[0]
sdot z26.d, z30.h, z4.h[0]
sdot z27.d, z31.h, z4.h[0]
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z16.d, z6.h, z2.h[1]
sdot z17.d, z7.h, z2.h[1]
sdot z20.d, z6.h, z3.h[1]
sdot z21.d, z7.h, z3.h[1]
sdot z18.d, z28.h, z2.h[1]
sdot z19.d, z29.h, z2.h[1]
sdot z22.d, z28.h, z3.h[1]
sdot z23.d, z29.h, z3.h[1]
ldp q2, q3, [x1, #192]
sdot z24.d, z6.h, z4.h[1]
sdot z25.d, z7.h, z4.h[1]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z26.d, z28.h, z4.h[1]
sdot z27.d, z29.h, z4.h[1]
ldr q4, [x1, #224]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z8.d, z30.h, z0.h[0]
sdot z9.d, z31.h, z0.h[0]
sdot z12.d, z30.h, z1.h[0]
sdot z13.d, z31.h, z1.h[0]
sdot z16.d, z30.h, z2.h[0]
sdot z17.d, z31.h, z2.h[0]
sdot z20.d, z30.h, z3.h[0]
sdot z21.d, z31.h, z3.h[0]
sdot z24.d, z30.h, z4.h[0]
sdot z25.d, z31.h, z4.h[0]
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #240
sdot z10.d, z6.h, z0.h[0]
sdot z11.d, z7.h, z0.h[0]
sdot z14.d, z6.h, z1.h[0]
sdot z15.d, z7.h, z1.h[0]
sdot z8.d, z28.h, z0.h[1]
sdot z9.d, z29.h, z0.h[1]
sdot z12.d, z28.h, z1.h[1]
sdot z13.d, z29.h, z1.h[1]
sdot z10.d, z30.h, z0.h[1]
sdot z11.d, z31.h, z0.h[1]
sdot z14.d, z30.h, z1.h[1]
sdot z15.d, z31.h, z1.h[1]
ldp q0, q1, [x1]
sdot z18.d, z6.h, z2.h[0]
sdot z19.d, z7.h, z2.h[0]
sdot z22.d, z6.h, z3.h[0]
sdot z23.d, z7.h, z3.h[0]
sdot z26.d, z6.h, z4.h[0]
sdot z27.d, z7.h, z4.h[0]
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z16.d, z28.h, z2.h[1]
sdot z17.d, z29.h, z2.h[1]
sdot z20.d, z28.h, z3.h[1]
sdot z21.d, z29.h, z3.h[1]
sdot z18.d, z30.h, z2.h[1]
sdot z19.d, z31.h, z2.h[1]
sdot z22.d, z30.h, z3.h[1]
sdot z23.d, z31.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z24.d, z28.h, z4.h[1]
sdot z25.d, z29.h, z4.h[1]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z26.d, z30.h, z4.h[1]
sdot z27.d, z31.h, z4.h[1]
ldr q4, [x1, #64]
subs x12, x12, #3
b.pl 3b
sink_reference_end_hot:
cmn x12, #3
b.ne 5f
4:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
sdot z25.d, z7.h, z4.h[0]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
sdot z27.d, z29.h, z4.h[0]
add x1, x1, #80
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
sdot z25.d, z31.h, z4.h[1]
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sqxtn v12.2s, v12.2d
sqxtn2 v12.4s, v13.2d
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
sqxtn v16.2s, v16.2d
sqxtn2 v16.4s, v17.2d
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sqxtn v20.2s, v20.2d
sqxtn2 v20.4s, v21.2d
sqxtn v14.2s, v14.2d
sqxtn2 v14.4s, v15.2d
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
sqxtn v24.2s, v24.2d
sqxtn2 v24.4s, v25.2d
sqxtn v18.2s, v18.2d
sqxtn2 v18.4s, v19.2d
sdot z26.d, z6.h, z4.h[1]
sdot z27.d, z7.h, z4.h[1]
sqxtn v22.2s, v22.2d
sqxtn2 v22.4s, v23.2d
stp q8, q9, [x2, #0]
stp q10, q11, [x2, #32]
sqxtn v26.2s, v26.2d
sqxtn2 v26.4s, v27.2d
subs x8, x8, #1
b.eq 6f
add x0, x0, #16
add x2, x2, #64
ldp q0, q1, [x1]
ldp q8, q9, [x2, #0]
ldr q6, [x0]
ldr q7, [x0, #10368]
ldp q2, q3, [x1, #32]
ldp q10, q11, [x2, #32]
ldr q28, [x0, #20736]
ldr q29, [x0, #31104]
ldr q4, [x1, #64]
add x11, x0, x10
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
movi v13.16b, #0
movi v15.16b, #0
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
movi v17.16b, #0
movi v19.16b, #0
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
movi v12.16b, #0
movi v14.16b, #0
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
movi v21.16b, #0
movi v23.16b, #0
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
movi v16.16b, #0
movi v18.16b, #0
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
movi v25.16b, #0
movi v27.16b, #0
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
movi v20.16b, #0
movi v22.16b, #0
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
movi v24.16b, #0
movi v26.16b, #0
add x4, x4, #16
b 2b
5:
adds x12, x12, #3
b.eq 4b
7:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
sdot z25.d, z7.h, z4.h[0]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
sdot z27.d, z29.h, z4.h[0]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
sdot z25.d, z31.h, z4.h[1]
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #80
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
ldp q0, q1, [x1]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z26.d, z6.h, z4.h[1]
sdot z27.d, z7.h, z4.h[1]
ldr q4, [x1, #64]
mov v6.16b, v28.16b
mov v7.16b, v29.16b
mov v28.16b, v30.16b
mov v29.16b, v31.16b
subs x12, x12, #1
b.ne 7b
b 4b
6:
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
mrs x0, fpsr
msr fpsr, x13
ubfx x0, x0, #27, #1
ldp d9, d8, [sp, #48]
ldp d11, d10, [sp, #32]
ldp d13, d12, [sp, #16]
ldp d15, d14, [sp], #64
ret
.size sink_reference, .-sink_reference
.p2align 6
.space 16
.global sink_duplicate
.type sink_duplicate, %function
sink_duplicate:
stp d15, d14, [sp, #-64]!
stp d13, d12, [sp, #16]
stp d11, d10, [sp, #32]
stp d9, d8, [sp, #48]
mov w8, #648
mov x9, x5
nop
mov w10, #41472
mrs x13, fpsr
msr fpsr, xzr
ldr q5, [x9]
ldp q0, q1, [x1]
ldp q2, q3, [x1, #32]
ldr q4, [x1, #64]
ldp q8, q9, [x2, #0]
ldp q10, q11, [x2, #32]
mov x11, x0
ldr q6, [x11]
ldr q7, [x11, #10368]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
movi v12.16b, #0
movi v13.16b, #0
movi v14.16b, #0
movi v15.16b, #0
movi v16.16b, #0
movi v17.16b, #0
movi v18.16b, #0
movi v19.16b, #0
movi v20.16b, #0
movi v21.16b, #0
movi v22.16b, #0
movi v23.16b, #0
movi v24.16b, #0
movi v25.16b, #0
movi v26.16b, #0
movi v27.16b, #0
2:
subs x12, x3, #4
b.mi 5f
sink_duplicate_hot:
3:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
sdot z25.d, z7.h, z4.h[0]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
ldp q0, q1, [x1, #80]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
sdot z27.d, z29.h, z4.h[0]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #112]
sdot z24.d, z30.h, z4.h[1]
sdot z25.d, z31.h, z4.h[1]
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
sdot z26.d, z6.h, z4.h[1]
sdot z27.d, z7.h, z4.h[1]
ldr q4, [x1, #144]
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z8.d, z28.h, z0.h[0]
sdot z9.d, z29.h, z0.h[0]
sdot z12.d, z28.h, z1.h[0]
sdot z13.d, z29.h, z1.h[0]
sdot z16.d, z28.h, z2.h[0]
sdot z17.d, z29.h, z2.h[0]
sdot z20.d, z28.h, z3.h[0]
sdot z21.d, z29.h, z3.h[0]
sdot z24.d, z28.h, z4.h[0]
sdot z25.d, z29.h, z4.h[0]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z10.d, z30.h, z0.h[0]
sdot z11.d, z31.h, z0.h[0]
sdot z14.d, z30.h, z1.h[0]
sdot z15.d, z31.h, z1.h[0]
sdot z8.d, z6.h, z0.h[1]
sdot z9.d, z7.h, z0.h[1]
sdot z12.d, z6.h, z1.h[1]
sdot z13.d, z7.h, z1.h[1]
sdot z10.d, z28.h, z0.h[1]
sdot z11.d, z29.h, z0.h[1]
sdot z14.d, z28.h, z1.h[1]
sdot z15.d, z29.h, z1.h[1]
ldp q0, q1, [x1, #160]
sdot z18.d, z30.h, z2.h[0]
sdot z19.d, z31.h, z2.h[0]
sdot z22.d, z30.h, z3.h[0]
sdot z23.d, z31.h, z3.h[0]
sdot z26.d, z30.h, z4.h[0]
sdot z27.d, z31.h, z4.h[0]
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z16.d, z6.h, z2.h[1]
sdot z17.d, z7.h, z2.h[1]
sdot z20.d, z6.h, z3.h[1]
sdot z21.d, z7.h, z3.h[1]
sdot z18.d, z28.h, z2.h[1]
sdot z19.d, z29.h, z2.h[1]
sdot z22.d, z28.h, z3.h[1]
sdot z23.d, z29.h, z3.h[1]
ldp q2, q3, [x1, #192]
sdot z24.d, z6.h, z4.h[1]
sdot z25.d, z7.h, z4.h[1]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z26.d, z28.h, z4.h[1]
sdot z27.d, z29.h, z4.h[1]
ldr q4, [x1, #224]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z8.d, z30.h, z0.h[0]
sdot z9.d, z31.h, z0.h[0]
sdot z12.d, z30.h, z1.h[0]
sdot z13.d, z31.h, z1.h[0]
sdot z16.d, z30.h, z2.h[0]
sdot z17.d, z31.h, z2.h[0]
sdot z20.d, z30.h, z3.h[0]
sdot z21.d, z31.h, z3.h[0]
sdot z24.d, z30.h, z4.h[0]
sdot z25.d, z31.h, z4.h[0]
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #240
sdot z10.d, z6.h, z0.h[0]
sdot z11.d, z7.h, z0.h[0]
sdot z14.d, z6.h, z1.h[0]
sdot z15.d, z7.h, z1.h[0]
sdot z8.d, z28.h, z0.h[1]
sdot z9.d, z29.h, z0.h[1]
sdot z12.d, z28.h, z1.h[1]
sdot z13.d, z29.h, z1.h[1]
sdot z10.d, z30.h, z0.h[1]
sdot z11.d, z31.h, z0.h[1]
sdot z14.d, z30.h, z1.h[1]
sdot z15.d, z31.h, z1.h[1]
ldp q0, q1, [x1]
sdot z18.d, z6.h, z2.h[0]
sdot z19.d, z7.h, z2.h[0]
sdot z22.d, z6.h, z3.h[0]
sdot z23.d, z7.h, z3.h[0]
sdot z26.d, z6.h, z4.h[0]
sdot z27.d, z7.h, z4.h[0]
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z16.d, z28.h, z2.h[1]
sdot z17.d, z29.h, z2.h[1]
sdot z20.d, z28.h, z3.h[1]
sdot z21.d, z29.h, z3.h[1]
sdot z18.d, z30.h, z2.h[1]
sdot z19.d, z31.h, z2.h[1]
sdot z22.d, z30.h, z3.h[1]
sdot z23.d, z31.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z24.d, z28.h, z4.h[1]
sdot z25.d, z29.h, z4.h[1]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z26.d, z30.h, z4.h[1]
sdot z27.d, z31.h, z4.h[1]
ldr q4, [x1, #64]
subs x12, x12, #3
b.pl 3b
sink_duplicate_end_hot:
cmn x12, #3
b.ne 5f
4:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
sdot z25.d, z7.h, z4.h[0]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
sdot z27.d, z29.h, z4.h[0]
add x1, x1, #80
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
sdot z25.d, z31.h, z4.h[1]
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sqxtn v12.2s, v12.2d
sqxtn2 v12.4s, v13.2d
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
sqxtn v16.2s, v16.2d
sqxtn2 v16.4s, v17.2d
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sqxtn v20.2s, v20.2d
sqxtn2 v20.4s, v21.2d
sqxtn v14.2s, v14.2d
sqxtn2 v14.4s, v15.2d
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
sqxtn v24.2s, v24.2d
sqxtn2 v24.4s, v25.2d
sqxtn v18.2s, v18.2d
sqxtn2 v18.4s, v19.2d
sdot z26.d, z6.h, z4.h[1]
sdot z27.d, z7.h, z4.h[1]
sqxtn v22.2s, v22.2d
sqxtn2 v22.4s, v23.2d
stp q8, q9, [x2, #0]
stp q10, q11, [x2, #32]
sqxtn v26.2s, v26.2d
sqxtn2 v26.4s, v27.2d
subs x8, x8, #1
b.eq 6f
add x0, x0, #16
add x2, x2, #64
ldp q0, q1, [x1]
ldp q8, q9, [x2, #0]
ldr q6, [x0]
ldr q7, [x0, #10368]
ldp q2, q3, [x1, #32]
ldp q10, q11, [x2, #32]
ldr q28, [x0, #20736]
ldr q29, [x0, #31104]
ldr q4, [x1, #64]
add x11, x0, x10
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
movi v13.16b, #0
movi v15.16b, #0
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
movi v17.16b, #0
movi v19.16b, #0
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
movi v12.16b, #0
movi v14.16b, #0
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
movi v21.16b, #0
movi v23.16b, #0
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
movi v16.16b, #0
movi v18.16b, #0
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
movi v25.16b, #0
movi v27.16b, #0
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
movi v20.16b, #0
movi v22.16b, #0
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
movi v24.16b, #0
movi v26.16b, #0
add x4, x4, #16
b 2b
5:
adds x12, x12, #3
b.eq 4b
7:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
sdot z25.d, z7.h, z4.h[0]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
sdot z27.d, z29.h, z4.h[0]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
sdot z25.d, z31.h, z4.h[1]
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #80
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
ldp q0, q1, [x1]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z26.d, z6.h, z4.h[1]
sdot z27.d, z7.h, z4.h[1]
ldr q4, [x1, #64]
mov v6.16b, v28.16b
mov v7.16b, v29.16b
mov v28.16b, v30.16b
mov v29.16b, v31.16b
subs x12, x12, #1
b.ne 7b
b 4b
6:
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
mrs x0, fpsr
msr fpsr, x13
ubfx x0, x0, #27, #1
ldp d9, d8, [sp, #48]
ldp d11, d10, [sp, #32]
ldp d13, d12, [sp, #16]
ldp d15, d14, [sp], #64
ret
.size sink_duplicate, .-sink_duplicate
.p2align 6
.space 16
.global sink_sign
.type sink_sign, %function
sink_sign:
stp d15, d14, [sp, #-64]!
stp d13, d12, [sp, #16]
stp d11, d10, [sp, #32]
stp d9, d8, [sp, #48]
mov w8, #648
mov x9, x5
nop
mov w10, #41472
mrs x13, fpsr
msr fpsr, xzr
ldr q5, [x9]
ldp q0, q1, [x1]
ldp q2, q3, [x1, #32]
ldr q4, [x1, #64]
ldp q8, q9, [x2, #0]
ldp q10, q11, [x2, #32]
mov x11, x0
ldr q6, [x11]
ldr q7, [x11, #10368]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
movi v12.16b, #0
movi v13.16b, #0
movi v14.16b, #0
movi v15.16b, #0
movi v16.16b, #0
movi v17.16b, #0
movi v18.16b, #0
movi v19.16b, #0
movi v20.16b, #0
movi v21.16b, #0
movi v22.16b, #0
movi v23.16b, #0
movi v24.16b, #0
movi v25.16b, #0
movi v26.16b, #0
movi v27.16b, #0
2:
subs x12, x3, #4
b.mi 5f
sink_sign_hot:
3:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
eor z6.h, z6.h, #0x8000
sdot z25.d, z7.h, z4.h[0]
eor z7.h, z7.h, #0x8000
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
ldp q0, q1, [x1, #80]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
eor z28.h, z28.h, #0x8000
sdot z27.d, z29.h, z4.h[0]
eor z29.h, z29.h, #0x8000
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #112]
sdot z24.d, z30.h, z4.h[1]
eor z30.h, z30.h, #0x8000
sdot z25.d, z31.h, z4.h[1]
eor z31.h, z31.h, #0x8000
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
sdot z26.d, z6.h, z4.h[1]
eor z6.h, z6.h, #0x8000
sdot z27.d, z7.h, z4.h[1]
eor z7.h, z7.h, #0x8000
ldr q4, [x1, #144]
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z8.d, z28.h, z0.h[0]
sdot z9.d, z29.h, z0.h[0]
sdot z12.d, z28.h, z1.h[0]
sdot z13.d, z29.h, z1.h[0]
sdot z16.d, z28.h, z2.h[0]
sdot z17.d, z29.h, z2.h[0]
sdot z20.d, z28.h, z3.h[0]
sdot z21.d, z29.h, z3.h[0]
sdot z24.d, z28.h, z4.h[0]
eor z28.h, z28.h, #0x8000
sdot z25.d, z29.h, z4.h[0]
eor z29.h, z29.h, #0x8000
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z10.d, z30.h, z0.h[0]
sdot z11.d, z31.h, z0.h[0]
sdot z14.d, z30.h, z1.h[0]
sdot z15.d, z31.h, z1.h[0]
sdot z8.d, z6.h, z0.h[1]
sdot z9.d, z7.h, z0.h[1]
sdot z12.d, z6.h, z1.h[1]
sdot z13.d, z7.h, z1.h[1]
sdot z10.d, z28.h, z0.h[1]
sdot z11.d, z29.h, z0.h[1]
sdot z14.d, z28.h, z1.h[1]
sdot z15.d, z29.h, z1.h[1]
ldp q0, q1, [x1, #160]
sdot z18.d, z30.h, z2.h[0]
sdot z19.d, z31.h, z2.h[0]
sdot z22.d, z30.h, z3.h[0]
sdot z23.d, z31.h, z3.h[0]
sdot z26.d, z30.h, z4.h[0]
eor z30.h, z30.h, #0x8000
sdot z27.d, z31.h, z4.h[0]
eor z31.h, z31.h, #0x8000
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z16.d, z6.h, z2.h[1]
sdot z17.d, z7.h, z2.h[1]
sdot z20.d, z6.h, z3.h[1]
sdot z21.d, z7.h, z3.h[1]
sdot z18.d, z28.h, z2.h[1]
sdot z19.d, z29.h, z2.h[1]
sdot z22.d, z28.h, z3.h[1]
sdot z23.d, z29.h, z3.h[1]
ldp q2, q3, [x1, #192]
sdot z24.d, z6.h, z4.h[1]
eor z6.h, z6.h, #0x8000
sdot z25.d, z7.h, z4.h[1]
eor z7.h, z7.h, #0x8000
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z26.d, z28.h, z4.h[1]
eor z28.h, z28.h, #0x8000
sdot z27.d, z29.h, z4.h[1]
eor z29.h, z29.h, #0x8000
ldr q4, [x1, #224]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z8.d, z30.h, z0.h[0]
sdot z9.d, z31.h, z0.h[0]
sdot z12.d, z30.h, z1.h[0]
sdot z13.d, z31.h, z1.h[0]
sdot z16.d, z30.h, z2.h[0]
sdot z17.d, z31.h, z2.h[0]
sdot z20.d, z30.h, z3.h[0]
sdot z21.d, z31.h, z3.h[0]
sdot z24.d, z30.h, z4.h[0]
eor z30.h, z30.h, #0x8000
sdot z25.d, z31.h, z4.h[0]
eor z31.h, z31.h, #0x8000
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #240
sdot z10.d, z6.h, z0.h[0]
sdot z11.d, z7.h, z0.h[0]
sdot z14.d, z6.h, z1.h[0]
sdot z15.d, z7.h, z1.h[0]
sdot z8.d, z28.h, z0.h[1]
sdot z9.d, z29.h, z0.h[1]
sdot z12.d, z28.h, z1.h[1]
sdot z13.d, z29.h, z1.h[1]
sdot z10.d, z30.h, z0.h[1]
sdot z11.d, z31.h, z0.h[1]
sdot z14.d, z30.h, z1.h[1]
sdot z15.d, z31.h, z1.h[1]
ldp q0, q1, [x1]
sdot z18.d, z6.h, z2.h[0]
sdot z19.d, z7.h, z2.h[0]
sdot z22.d, z6.h, z3.h[0]
sdot z23.d, z7.h, z3.h[0]
sdot z26.d, z6.h, z4.h[0]
eor z6.h, z6.h, #0x8000
sdot z27.d, z7.h, z4.h[0]
eor z7.h, z7.h, #0x8000
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z16.d, z28.h, z2.h[1]
sdot z17.d, z29.h, z2.h[1]
sdot z20.d, z28.h, z3.h[1]
sdot z21.d, z29.h, z3.h[1]
sdot z18.d, z30.h, z2.h[1]
sdot z19.d, z31.h, z2.h[1]
sdot z22.d, z30.h, z3.h[1]
sdot z23.d, z31.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z24.d, z28.h, z4.h[1]
eor z28.h, z28.h, #0x8000
sdot z25.d, z29.h, z4.h[1]
eor z29.h, z29.h, #0x8000
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z26.d, z30.h, z4.h[1]
eor z30.h, z30.h, #0x8000
sdot z27.d, z31.h, z4.h[1]
eor z31.h, z31.h, #0x8000
ldr q4, [x1, #64]
subs x12, x12, #3
b.pl 3b
sink_sign_end_hot:
cmn x12, #3
b.ne 5f
4:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
eor z6.h, z6.h, #0x8000
sdot z25.d, z7.h, z4.h[0]
eor z7.h, z7.h, #0x8000
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
eor z28.h, z28.h, #0x8000
sdot z27.d, z29.h, z4.h[0]
eor z29.h, z29.h, #0x8000
add x1, x1, #80
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
eor z30.h, z30.h, #0x8000
sdot z25.d, z31.h, z4.h[1]
eor z31.h, z31.h, #0x8000
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sqxtn v12.2s, v12.2d
sqxtn2 v12.4s, v13.2d
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
sqxtn v16.2s, v16.2d
sqxtn2 v16.4s, v17.2d
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sqxtn v20.2s, v20.2d
sqxtn2 v20.4s, v21.2d
sqxtn v14.2s, v14.2d
sqxtn2 v14.4s, v15.2d
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
sqxtn v24.2s, v24.2d
sqxtn2 v24.4s, v25.2d
sqxtn v18.2s, v18.2d
sqxtn2 v18.4s, v19.2d
sdot z26.d, z6.h, z4.h[1]
eor z6.h, z6.h, #0x8000
sdot z27.d, z7.h, z4.h[1]
eor z7.h, z7.h, #0x8000
sqxtn v22.2s, v22.2d
sqxtn2 v22.4s, v23.2d
stp q8, q9, [x2, #0]
stp q10, q11, [x2, #32]
sqxtn v26.2s, v26.2d
sqxtn2 v26.4s, v27.2d
subs x8, x8, #1
b.eq 6f
add x0, x0, #16
add x2, x2, #64
ldp q0, q1, [x1]
ldp q8, q9, [x2, #0]
ldr q6, [x0]
ldr q7, [x0, #10368]
ldp q2, q3, [x1, #32]
ldp q10, q11, [x2, #32]
ldr q28, [x0, #20736]
ldr q29, [x0, #31104]
ldr q4, [x1, #64]
add x11, x0, x10
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
movi v13.16b, #0
movi v15.16b, #0
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
movi v17.16b, #0
movi v19.16b, #0
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
movi v12.16b, #0
movi v14.16b, #0
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
movi v21.16b, #0
movi v23.16b, #0
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
movi v16.16b, #0
movi v18.16b, #0
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
movi v25.16b, #0
movi v27.16b, #0
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
movi v20.16b, #0
movi v22.16b, #0
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
movi v24.16b, #0
movi v26.16b, #0
add x4, x4, #16
b 2b
5:
adds x12, x12, #3
b.eq 4b
7:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
eor z6.h, z6.h, #0x8000
sdot z25.d, z7.h, z4.h[0]
eor z7.h, z7.h, #0x8000
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
eor z28.h, z28.h, #0x8000
sdot z27.d, z29.h, z4.h[0]
eor z29.h, z29.h, #0x8000
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
eor z30.h, z30.h, #0x8000
sdot z25.d, z31.h, z4.h[1]
eor z31.h, z31.h, #0x8000
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #80
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
ldp q0, q1, [x1]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z26.d, z6.h, z4.h[1]
eor z6.h, z6.h, #0x8000
sdot z27.d, z7.h, z4.h[1]
eor z7.h, z7.h, #0x8000
ldr q4, [x1, #64]
mov v6.16b, v28.16b
mov v7.16b, v29.16b
mov v28.16b, v30.16b
mov v29.16b, v31.16b
subs x12, x12, #1
b.ne 7b
b 4b
6:
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
mrs x0, fpsr
msr fpsr, x13
ubfx x0, x0, #27, #1
ldp d9, d8, [sp, #48]
ldp d11, d10, [sp, #32]
ldp d13, d12, [sp, #16]
ldp d15, d14, [sp], #64
ret
.size sink_sign, .-sink_sign
.p2align 6
.space 16
.global sink_key
.type sink_key, %function
sink_key:
stp d15, d14, [sp, #-64]!
stp d13, d12, [sp, #16]
stp d11, d10, [sp, #32]
stp d9, d8, [sp, #48]
mov w8, #648
mov x9, x5
nop
mov w10, #41472
mrs x13, fpsr
msr fpsr, xzr
ldr q5, [x1, #80]
ldp q0, q1, [x1, #0]
ldp q2, q3, [x1, #32]
ldr q4, [x1, #64]
ldp q8, q9, [x2, #0]
ldp q10, q11, [x2, #32]
mov x11, x0
ldr q6, [x11]
ldr q7, [x11, #10368]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
movi v12.16b, #0
movi v13.16b, #0
movi v14.16b, #0
movi v15.16b, #0
movi v16.16b, #0
movi v17.16b, #0
movi v18.16b, #0
movi v19.16b, #0
movi v20.16b, #0
movi v21.16b, #0
movi v22.16b, #0
movi v23.16b, #0
movi v24.16b, #0
movi v25.16b, #0
movi v26.16b, #0
movi v27.16b, #0
2:
subs x12, x3, #4
b.mi 5f
sink_key_hot:
3:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
sdot z25.d, z7.h, z4.h[0]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
sdot z27.d, z29.h, z4.h[0]
ldp q0, q1, [x1, #96]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #128]
sdot z24.d, z30.h, z4.h[1]
sdot z25.d, z31.h, z4.h[1]
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
sdot z26.d, z6.h, z4.h[1]
sdot z27.d, z7.h, z4.h[1]
ldr q4, [x1, #160]
ldr q5, [x1, #176]
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z8.d, z28.h, z0.h[0]
sdot z9.d, z29.h, z0.h[0]
sdot z12.d, z28.h, z1.h[0]
sdot z13.d, z29.h, z1.h[0]
sdot z16.d, z28.h, z2.h[0]
sdot z17.d, z29.h, z2.h[0]
sdot z20.d, z28.h, z3.h[0]
sdot z21.d, z29.h, z3.h[0]
sdot z24.d, z28.h, z4.h[0]
sdot z25.d, z29.h, z4.h[0]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z10.d, z30.h, z0.h[0]
sdot z11.d, z31.h, z0.h[0]
sdot z14.d, z30.h, z1.h[0]
sdot z15.d, z31.h, z1.h[0]
sdot z8.d, z6.h, z0.h[1]
sdot z9.d, z7.h, z0.h[1]
sdot z12.d, z6.h, z1.h[1]
sdot z13.d, z7.h, z1.h[1]
sdot z10.d, z28.h, z0.h[1]
sdot z11.d, z29.h, z0.h[1]
sdot z14.d, z28.h, z1.h[1]
sdot z15.d, z29.h, z1.h[1]
sdot z18.d, z30.h, z2.h[0]
sdot z19.d, z31.h, z2.h[0]
sdot z22.d, z30.h, z3.h[0]
sdot z23.d, z31.h, z3.h[0]
sdot z26.d, z30.h, z4.h[0]
sdot z27.d, z31.h, z4.h[0]
ldp q0, q1, [x1, #192]
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z16.d, z6.h, z2.h[1]
sdot z17.d, z7.h, z2.h[1]
sdot z20.d, z6.h, z3.h[1]
sdot z21.d, z7.h, z3.h[1]
sdot z18.d, z28.h, z2.h[1]
sdot z19.d, z29.h, z2.h[1]
sdot z22.d, z28.h, z3.h[1]
sdot z23.d, z29.h, z3.h[1]
ldp q2, q3, [x1, #224]
sdot z24.d, z6.h, z4.h[1]
sdot z25.d, z7.h, z4.h[1]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z26.d, z28.h, z4.h[1]
sdot z27.d, z29.h, z4.h[1]
ldr q4, [x1, #256]
ldr q5, [x1, #272]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z8.d, z30.h, z0.h[0]
sdot z9.d, z31.h, z0.h[0]
sdot z12.d, z30.h, z1.h[0]
sdot z13.d, z31.h, z1.h[0]
sdot z16.d, z30.h, z2.h[0]
sdot z17.d, z31.h, z2.h[0]
sdot z20.d, z30.h, z3.h[0]
sdot z21.d, z31.h, z3.h[0]
sdot z24.d, z30.h, z4.h[0]
sdot z25.d, z31.h, z4.h[0]
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #288
sdot z10.d, z6.h, z0.h[0]
sdot z11.d, z7.h, z0.h[0]
sdot z14.d, z6.h, z1.h[0]
sdot z15.d, z7.h, z1.h[0]
sdot z8.d, z28.h, z0.h[1]
sdot z9.d, z29.h, z0.h[1]
sdot z12.d, z28.h, z1.h[1]
sdot z13.d, z29.h, z1.h[1]
sdot z10.d, z30.h, z0.h[1]
sdot z11.d, z31.h, z0.h[1]
sdot z14.d, z30.h, z1.h[1]
sdot z15.d, z31.h, z1.h[1]
sdot z18.d, z6.h, z2.h[0]
sdot z19.d, z7.h, z2.h[0]
sdot z22.d, z6.h, z3.h[0]
sdot z23.d, z7.h, z3.h[0]
sdot z26.d, z6.h, z4.h[0]
sdot z27.d, z7.h, z4.h[0]
ldp q0, q1, [x1, #0]
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z16.d, z28.h, z2.h[1]
sdot z17.d, z29.h, z2.h[1]
sdot z20.d, z28.h, z3.h[1]
sdot z21.d, z29.h, z3.h[1]
sdot z18.d, z30.h, z2.h[1]
sdot z19.d, z31.h, z2.h[1]
sdot z22.d, z30.h, z3.h[1]
sdot z23.d, z31.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z24.d, z28.h, z4.h[1]
sdot z25.d, z29.h, z4.h[1]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z26.d, z30.h, z4.h[1]
sdot z27.d, z31.h, z4.h[1]
ldr q4, [x1, #64]
ldr q5, [x1, #80]
subs x12, x12, #3
b.pl 3b
sink_key_end_hot:
cmn x12, #3
b.ne 5f
4:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
sdot z25.d, z7.h, z4.h[0]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
sdot z27.d, z29.h, z4.h[0]
add x1, x1, #96
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
sdot z25.d, z31.h, z4.h[1]
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sqxtn v12.2s, v12.2d
sqxtn2 v12.4s, v13.2d
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
sqxtn v16.2s, v16.2d
sqxtn2 v16.4s, v17.2d
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sqxtn v20.2s, v20.2d
sqxtn2 v20.4s, v21.2d
sqxtn v14.2s, v14.2d
sqxtn2 v14.4s, v15.2d
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
sqxtn v24.2s, v24.2d
sqxtn2 v24.4s, v25.2d
sqxtn v18.2s, v18.2d
sqxtn2 v18.4s, v19.2d
sdot z26.d, z6.h, z4.h[1]
sdot z27.d, z7.h, z4.h[1]
sqxtn v22.2s, v22.2d
sqxtn2 v22.4s, v23.2d
stp q8, q9, [x2, #0]
stp q10, q11, [x2, #32]
sqxtn v26.2s, v26.2d
sqxtn2 v26.4s, v27.2d
subs x8, x8, #1
b.eq 6f
add x0, x0, #16
add x2, x2, #64
ldp q0, q1, [x1, #0]
ldp q8, q9, [x2, #0]
ldr q6, [x0]
ldr q7, [x0, #10368]
ldp q2, q3, [x1, #32]
ldp q10, q11, [x2, #32]
ldr q28, [x0, #20736]
ldr q29, [x0, #31104]
ldr q4, [x1, #64]
add x11, x0, x10
ldr q5, [x9]
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
movi v13.16b, #0
movi v15.16b, #0
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
movi v17.16b, #0
movi v19.16b, #0
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
movi v12.16b, #0
movi v14.16b, #0
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
movi v21.16b, #0
movi v23.16b, #0
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
movi v16.16b, #0
movi v18.16b, #0
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
movi v25.16b, #0
movi v27.16b, #0
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
movi v20.16b, #0
movi v22.16b, #0
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
movi v24.16b, #0
movi v26.16b, #0
add x4, x4, #16
ldr q5, [x1, #80]
b 2b
5:
adds x12, x12, #3
b.eq 4b
7:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z8.d, z6.h, z0.h[0]
sdot z9.d, z7.h, z0.h[0]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
sdot z25.d, z7.h, z4.h[0]
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z10.d, z28.h, z0.h[0]
sdot z11.d, z29.h, z0.h[0]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
sdot z27.d, z29.h, z4.h[0]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z8.d, z30.h, z0.h[1]
sdot z9.d, z31.h, z0.h[1]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
sdot z25.d, z31.h, z4.h[1]
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #96
sdot z10.d, z6.h, z0.h[1]
sdot z11.d, z7.h, z0.h[1]
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
ldp q0, q1, [x1, #0]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z26.d, z6.h, z4.h[1]
sdot z27.d, z7.h, z4.h[1]
ldr q4, [x1, #64]
ldr q5, [x1, #80]
mov v6.16b, v28.16b
mov v7.16b, v29.16b
mov v28.16b, v30.16b
mov v29.16b, v31.16b
subs x12, x12, #1
b.ne 7b
b 4b
6:
ldr q5, [x9]
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
mrs x0, fpsr
msr fpsr, x13
ubfx x0, x0, #27, #1
ldp d9, d8, [sp, #48]
ldp d11, d10, [sp, #32]
ldp d13, d12, [sp, #16]
ldp d15, d14, [sp], #64
ret
.size sink_key, .-sink_key
.p2align 6
.space 16
.global sink_hybrid
.type sink_hybrid, %function
sink_hybrid:
stp d15, d14, [sp, #-64]!
stp d13, d12, [sp, #16]
stp d11, d10, [sp, #32]
stp d9, d8, [sp, #48]
mov w8, #648
mov x9, x5
nop
mov w10, #41472
mrs x13, fpsr
msr fpsr, xzr
ldr q5, [x1, #80]
ldp q0, q1, [x1, #0]
ldp q2, q3, [x1, #32]
ldr q4, [x1, #64]
ldp q8, q9, [x2, #0]
ldp q10, q11, [x2, #32]
mov x11, x0
ldr q6, [x11]
ldr q7, [x11, #10368]
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
movi v12.16b, #0
movi v13.16b, #0
movi v14.16b, #0
movi v15.16b, #0
movi v16.16b, #0
movi v17.16b, #0
movi v18.16b, #0
movi v19.16b, #0
movi v20.16b, #0
movi v21.16b, #0
movi v22.16b, #0
movi v23.16b, #0
movi v24.16b, #0
movi v25.16b, #0
movi v26.16b, #0
movi v27.16b, #0
2:
subs x12, x3, #4
b.mi 5f
sink_hybrid_hot:
3:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
eor z6.h, z6.h, #0x8000
usmmla v8.4s, v6.16b, v0.16b
sdot z25.d, z7.h, z4.h[0]
eor z7.h, z7.h, #0x8000
usmmla v9.4s, v7.16b, v0.16b
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
eor z28.h, z28.h, #0x8000
usmmla v10.4s, v28.16b, v0.16b
sdot z27.d, z29.h, z4.h[0]
eor z29.h, z29.h, #0x8000
usmmla v11.4s, v29.16b, v0.16b
ldp q0, q1, [x1, #96]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #128]
sdot z24.d, z30.h, z4.h[1]
eor z30.h, z30.h, #0x8000
usmmla v8.4s, v30.16b, v5.16b
sdot z25.d, z31.h, z4.h[1]
eor z31.h, z31.h, #0x8000
usmmla v9.4s, v31.16b, v5.16b
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
sdot z26.d, z6.h, z4.h[1]
eor z6.h, z6.h, #0x8000
usmmla v10.4s, v6.16b, v5.16b
sdot z27.d, z7.h, z4.h[1]
eor z7.h, z7.h, #0x8000
usmmla v11.4s, v7.16b, v5.16b
ldr q4, [x1, #160]
ldr q5, [x1, #176]
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z12.d, z28.h, z1.h[0]
sdot z13.d, z29.h, z1.h[0]
sdot z16.d, z28.h, z2.h[0]
sdot z17.d, z29.h, z2.h[0]
sdot z20.d, z28.h, z3.h[0]
sdot z21.d, z29.h, z3.h[0]
sdot z24.d, z28.h, z4.h[0]
eor z28.h, z28.h, #0x8000
usmmla v8.4s, v28.16b, v0.16b
sdot z25.d, z29.h, z4.h[0]
eor z29.h, z29.h, #0x8000
usmmla v9.4s, v29.16b, v0.16b
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z14.d, z30.h, z1.h[0]
sdot z15.d, z31.h, z1.h[0]
sdot z12.d, z6.h, z1.h[1]
sdot z13.d, z7.h, z1.h[1]
sdot z14.d, z28.h, z1.h[1]
sdot z15.d, z29.h, z1.h[1]
sdot z18.d, z30.h, z2.h[0]
sdot z19.d, z31.h, z2.h[0]
sdot z22.d, z30.h, z3.h[0]
sdot z23.d, z31.h, z3.h[0]
sdot z26.d, z30.h, z4.h[0]
eor z30.h, z30.h, #0x8000
usmmla v10.4s, v30.16b, v0.16b
sdot z27.d, z31.h, z4.h[0]
eor z31.h, z31.h, #0x8000
usmmla v11.4s, v31.16b, v0.16b
ldp q0, q1, [x1, #192]
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z16.d, z6.h, z2.h[1]
sdot z17.d, z7.h, z2.h[1]
sdot z20.d, z6.h, z3.h[1]
sdot z21.d, z7.h, z3.h[1]
sdot z18.d, z28.h, z2.h[1]
sdot z19.d, z29.h, z2.h[1]
sdot z22.d, z28.h, z3.h[1]
sdot z23.d, z29.h, z3.h[1]
ldp q2, q3, [x1, #224]
sdot z24.d, z6.h, z4.h[1]
eor z6.h, z6.h, #0x8000
usmmla v8.4s, v6.16b, v5.16b
sdot z25.d, z7.h, z4.h[1]
eor z7.h, z7.h, #0x8000
usmmla v9.4s, v7.16b, v5.16b
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z26.d, z28.h, z4.h[1]
eor z28.h, z28.h, #0x8000
usmmla v10.4s, v28.16b, v5.16b
sdot z27.d, z29.h, z4.h[1]
eor z29.h, z29.h, #0x8000
usmmla v11.4s, v29.16b, v5.16b
ldr q4, [x1, #256]
ldr q5, [x1, #272]
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z12.d, z30.h, z1.h[0]
sdot z13.d, z31.h, z1.h[0]
sdot z16.d, z30.h, z2.h[0]
sdot z17.d, z31.h, z2.h[0]
sdot z20.d, z30.h, z3.h[0]
sdot z21.d, z31.h, z3.h[0]
sdot z24.d, z30.h, z4.h[0]
eor z30.h, z30.h, #0x8000
usmmla v8.4s, v30.16b, v0.16b
sdot z25.d, z31.h, z4.h[0]
eor z31.h, z31.h, #0x8000
usmmla v9.4s, v31.16b, v0.16b
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #288
sdot z14.d, z6.h, z1.h[0]
sdot z15.d, z7.h, z1.h[0]
sdot z12.d, z28.h, z1.h[1]
sdot z13.d, z29.h, z1.h[1]
sdot z14.d, z30.h, z1.h[1]
sdot z15.d, z31.h, z1.h[1]
sdot z18.d, z6.h, z2.h[0]
sdot z19.d, z7.h, z2.h[0]
sdot z22.d, z6.h, z3.h[0]
sdot z23.d, z7.h, z3.h[0]
sdot z26.d, z6.h, z4.h[0]
eor z6.h, z6.h, #0x8000
usmmla v10.4s, v6.16b, v0.16b
sdot z27.d, z7.h, z4.h[0]
eor z7.h, z7.h, #0x8000
usmmla v11.4s, v7.16b, v0.16b
ldp q0, q1, [x1, #0]
ldr q6, [x11]
ldr q7, [x11, #10368]
sdot z16.d, z28.h, z2.h[1]
sdot z17.d, z29.h, z2.h[1]
sdot z20.d, z28.h, z3.h[1]
sdot z21.d, z29.h, z3.h[1]
sdot z18.d, z30.h, z2.h[1]
sdot z19.d, z31.h, z2.h[1]
sdot z22.d, z30.h, z3.h[1]
sdot z23.d, z31.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z24.d, z28.h, z4.h[1]
eor z28.h, z28.h, #0x8000
usmmla v8.4s, v28.16b, v5.16b
sdot z25.d, z29.h, z4.h[1]
eor z29.h, z29.h, #0x8000
usmmla v9.4s, v29.16b, v5.16b
ldr q28, [x11, #20736]
ldr q29, [x11, #31104]
add x11, x11, x10
sdot z26.d, z30.h, z4.h[1]
eor z30.h, z30.h, #0x8000
usmmla v10.4s, v30.16b, v5.16b
sdot z27.d, z31.h, z4.h[1]
eor z31.h, z31.h, #0x8000
usmmla v11.4s, v31.16b, v5.16b
ldr q4, [x1, #64]
ldr q5, [x1, #80]
subs x12, x12, #3
b.pl 3b
sink_hybrid_end_hot:
cmn x12, #3
b.ne 5f
4:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
eor z6.h, z6.h, #0x8000
usmmla v8.4s, v6.16b, v0.16b
sdot z25.d, z7.h, z4.h[0]
eor z7.h, z7.h, #0x8000
usmmla v9.4s, v7.16b, v0.16b
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
eor z28.h, z28.h, #0x8000
usmmla v10.4s, v28.16b, v0.16b
sdot z27.d, z29.h, z4.h[0]
eor z29.h, z29.h, #0x8000
usmmla v11.4s, v29.16b, v0.16b
add x1, x1, #96
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
eor z30.h, z30.h, #0x8000
usmmla v8.4s, v30.16b, v5.16b
sdot z25.d, z31.h, z4.h[1]
eor z31.h, z31.h, #0x8000
usmmla v9.4s, v31.16b, v5.16b
sqxtn v12.2s, v12.2d
sqxtn2 v12.4s, v13.2d
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
sqxtn v16.2s, v16.2d
sqxtn2 v16.4s, v17.2d
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sqxtn v20.2s, v20.2d
sqxtn2 v20.4s, v21.2d
sqxtn v14.2s, v14.2d
sqxtn2 v14.4s, v15.2d
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
sqxtn v24.2s, v24.2d
sqxtn2 v24.4s, v25.2d
sqxtn v18.2s, v18.2d
sqxtn2 v18.4s, v19.2d
sdot z26.d, z6.h, z4.h[1]
eor z6.h, z6.h, #0x8000
usmmla v10.4s, v6.16b, v5.16b
sdot z27.d, z7.h, z4.h[1]
eor z7.h, z7.h, #0x8000
usmmla v11.4s, v7.16b, v5.16b
sqxtn v22.2s, v22.2d
sqxtn2 v22.4s, v23.2d
stp q8, q9, [x2, #0]
stp q10, q11, [x2, #32]
sqxtn v26.2s, v26.2d
sqxtn2 v26.4s, v27.2d
subs x8, x8, #1
b.eq 6f
add x0, x0, #16
add x2, x2, #64
ldp q0, q1, [x1, #0]
ldp q8, q9, [x2, #0]
ldr q6, [x0]
ldr q7, [x0, #10368]
ldp q2, q3, [x1, #32]
ldp q10, q11, [x2, #32]
ldr q28, [x0, #20736]
ldr q29, [x0, #31104]
ldr q4, [x1, #64]
add x11, x0, x10
ldr q5, [x9]
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
movi v13.16b, #0
movi v15.16b, #0
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
movi v17.16b, #0
movi v19.16b, #0
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
movi v12.16b, #0
movi v14.16b, #0
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
movi v21.16b, #0
movi v23.16b, #0
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
movi v16.16b, #0
movi v18.16b, #0
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
movi v25.16b, #0
movi v27.16b, #0
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
movi v20.16b, #0
movi v22.16b, #0
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
movi v24.16b, #0
movi v26.16b, #0
add x4, x4, #16
ldr q5, [x1, #80]
b 2b
5:
adds x12, x12, #3
b.eq 4b
7:
ldr q30, [x11]
ldr q31, [x11, #10368]
sdot z12.d, z6.h, z1.h[0]
sdot z13.d, z7.h, z1.h[0]
sdot z16.d, z6.h, z2.h[0]
sdot z17.d, z7.h, z2.h[0]
sdot z20.d, z6.h, z3.h[0]
sdot z21.d, z7.h, z3.h[0]
sdot z24.d, z6.h, z4.h[0]
eor z6.h, z6.h, #0x8000
usmmla v8.4s, v6.16b, v0.16b
sdot z25.d, z7.h, z4.h[0]
eor z7.h, z7.h, #0x8000
usmmla v9.4s, v7.16b, v0.16b
ldr q6, [x11, #20736]
ldr q7, [x11, #31104]
add x11, x11, x10
sdot z14.d, z28.h, z1.h[0]
sdot z15.d, z29.h, z1.h[0]
sdot z18.d, z28.h, z2.h[0]
sdot z19.d, z29.h, z2.h[0]
sdot z22.d, z28.h, z3.h[0]
sdot z23.d, z29.h, z3.h[0]
sdot z26.d, z28.h, z4.h[0]
eor z28.h, z28.h, #0x8000
usmmla v10.4s, v28.16b, v0.16b
sdot z27.d, z29.h, z4.h[0]
eor z29.h, z29.h, #0x8000
usmmla v11.4s, v29.16b, v0.16b
ldr q28, [x11]
ldr q29, [x11, #10368]
sdot z12.d, z30.h, z1.h[1]
sdot z13.d, z31.h, z1.h[1]
sdot z16.d, z30.h, z2.h[1]
sdot z17.d, z31.h, z2.h[1]
sdot z20.d, z30.h, z3.h[1]
sdot z21.d, z31.h, z3.h[1]
sdot z24.d, z30.h, z4.h[1]
eor z30.h, z30.h, #0x8000
usmmla v8.4s, v30.16b, v5.16b
sdot z25.d, z31.h, z4.h[1]
eor z31.h, z31.h, #0x8000
usmmla v9.4s, v31.16b, v5.16b
ldr q30, [x11, #20736]
ldr q31, [x11, #31104]
add x11, x11, x10
add x1, x1, #96
sdot z14.d, z6.h, z1.h[1]
sdot z15.d, z7.h, z1.h[1]
ldp q0, q1, [x1, #0]
sdot z18.d, z6.h, z2.h[1]
sdot z19.d, z7.h, z2.h[1]
sdot z22.d, z6.h, z3.h[1]
sdot z23.d, z7.h, z3.h[1]
ldp q2, q3, [x1, #32]
sdot z26.d, z6.h, z4.h[1]
eor z6.h, z6.h, #0x8000
usmmla v10.4s, v6.16b, v5.16b
sdot z27.d, z7.h, z4.h[1]
eor z7.h, z7.h, #0x8000
usmmla v11.4s, v7.16b, v5.16b
ldr q4, [x1, #64]
ldr q5, [x1, #80]
mov v6.16b, v28.16b
mov v7.16b, v29.16b
mov v28.16b, v30.16b
mov v29.16b, v31.16b
subs x12, x12, #1
b.ne 7b
b 4b
6:
ldr q5, [x9]
sqrdmulh v13.4s, v12.4s, v5.s[1]
sqrdmulh v15.4s, v14.4s, v5.s[1]
sqrdmulh v17.4s, v16.4s, v5.s[1]
sqrdmulh v19.4s, v18.4s, v5.s[1]
sqrdmulh v21.4s, v20.4s, v5.s[1]
sqrdmulh v23.4s, v22.4s, v5.s[1]
sqrdmulh v25.4s, v24.4s, v5.s[1]
sqrdmulh v27.4s, v26.4s, v5.s[1]
mls v12.4s, v13.4s, v5.s[2]
mls v14.4s, v15.4s, v5.s[2]
mls v16.4s, v17.4s, v5.s[2]
mls v18.4s, v19.4s, v5.s[2]
uzp1 v30.8h, v12.8h, v14.8h
str q30, [x4, #0]
mls v20.4s, v21.4s, v5.s[2]
mls v22.4s, v23.4s, v5.s[2]
uzp1 v31.8h, v16.8h, v18.8h
str q31, [x4, #10368]
mls v24.4s, v25.4s, v5.s[2]
mls v26.4s, v27.4s, v5.s[2]
uzp1 v30.8h, v20.8h, v22.8h
str q30, [x4, #20736]
uzp1 v31.8h, v24.8h, v26.8h
str q31, [x4, #31104]
mrs x0, fpsr
msr fpsr, x13
ubfx x0, x0, #27, #1
ldp d9, d8, [sp, #48]
ldp d11, d10, [sp, #32]
ldp d13, d12, [sp, #16]
ldp d15, d14, [sp], #64
ret
.size sink_hybrid, .-sink_hybrid
.section .note.GNU-stack,"",%progbits
