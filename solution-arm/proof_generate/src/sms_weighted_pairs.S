// Two adjacent quarters share one set of witness indices. Each table bank uses
// eleven registers. The remaining ten hold the butterfly and the three indices
// carried into the second quarter. All addressing below uses the packed
// eight-byte slots written by indices_contiguous_inline.
.macro sms_load_slot dest, base, disp
    ld1b {{\dest\().h}}, p7/z, [\base, #\disp, mul vl]
.endm

.macro sms_load_banks offset
    ldp q10, q11, [{lut0}, #(\offset + 0)]
    ldp q12, q13, [{lut0}, #(\offset + 32)]
    ldp q14, q15, [{lut0}, #(\offset + 64)]
    ldp q16, q17, [{lut0}, #(\offset + 96)]
    ldp q18, q19, [{lut0}, #(\offset + 128)]
    ldr q20, [{lut0}, #(\offset + 160)]
    ldp q21, q22, [{lut1}, #(\offset + 0)]
    ldp q23, q24, [{lut1}, #(\offset + 32)]
    ldp q25, q26, [{lut1}, #(\offset + 64)]
    ldp q27, q28, [{lut1}, #(\offset + 96)]
    ldp q29, q30, [{lut1}, #(\offset + 128)]
    ldr q31, [{lut1}, #(\offset + 160)]
.endm

.macro sms_weighted_slot j, b0, d0, b1, d1, b2, d2, b3, d3, b4, d4, b5, d5
    sms_load_slot z0, \b3, \d3
    sms_load_slot z1, \b5, \d5
    sms_load_slot z2, \b4, \d4
    sms_load_slot z3, \b2, \d2
    sms_load_slot z4, \b1, \d1
    sms_load_slot z5, \b0, \d0
    tbl z6.h, {{z13.h}}, z3.h
    tbl z7.h, {{z16.h}}, z1.h
    add v8.8h, v6.8h, v7.8h
    tbl z9.h, {{z20.h}}, z1.h
    tbl z6.h, {{z17.h}}, z3.h
    add v7.8h, v6.8h, v9.8h
    tbl z1.h, {{z15.h}}, z2.h
    tbl z6.h, {{z19.h}}, z2.h
    tbl z9.h, {{z14.h}}, z0.h
    add v2.8h, v9.8h, v1.8h
    tbl z9.h, {{z18.h}}, z0.h
    add v1.8h, v9.8h, v6.8h
    tbl z0.h, {{z12.h}}, z4.h
    tbl z9.h, {{z10.h, z11.h}}, z5.h
    sub v6.8h, v2.8h, v8.8h
    add v2.8h, v2.8h, v8.8h
    add v8.8h, v9.8h, v0.8h
    sub v9.8h, v9.8h, v0.8h
    add v0.8h, v9.8h, v6.8h
    str q0, [{x}, #(16 * \j + 1728)]
    sub v0.8h, v9.8h, v6.8h
    add v6.8h, v8.8h, v2.8h
    str q6, [{x}, #(16 * \j + 0)]
    sub v6.8h, v8.8h, v2.8h
    add v2.8h, v1.8h, v7.8h
    sub v1.8h, v1.8h, v7.8h
    sub v7.8h, v6.8h, v2.8h
    add v6.8h, v8.8h, v2.8h
    str q6, [{x}, #(16 * \j + 432)]
    str q7, [{x}, #(16 * \j + 864)]
    sub v8.8h, v0.8h, v1.8h
    add v2.8h, v9.8h, v1.8h
    sms_load_slot z1, \b5, \d5
    str q8, [{x}, #(16 * \j + 1296)]
    str q2, [{x}, #(16 * \j + 2160)]
    tbl z6.h, {{z21.h, z22.h}}, z5.h
    tbl z7.h, {{z23.h}}, z4.h
    sms_load_slot z0, \b3, \d3
    sms_load_slot z9, \b4, \d4
    tbl z8.h, {{z24.h}}, z3.h
    tbl z2.h, {{z28.h}}, z3.h
    tbl z5.h, {{z27.h}}, z1.h
    add v4.8h, v8.8h, v5.8h
    tbl z3.h, {{z31.h}}, z1.h
    add v8.8h, v2.8h, v3.8h
    tbl z5.h, {{z26.h}}, z9.h
    tbl z1.h, {{z30.h}}, z9.h
    tbl z2.h, {{z25.h}}, z0.h
    add v3.8h, v2.8h, v5.8h
    tbl z9.h, {{z29.h}}, z0.h
    add v2.8h, v9.8h, v1.8h
    sub v5.8h, v6.8h, v7.8h
    add v0.8h, v6.8h, v7.8h
    add v9.8h, v3.8h, v4.8h
    sub v1.8h, v3.8h, v4.8h
    add v6.8h, v0.8h, v9.8h
    str q6, [{x}, #(16 * \j + 2592)]
    sub v7.8h, v0.8h, v9.8h
    add v3.8h, v5.8h, v1.8h
    str q3, [{x}, #(16 * \j + 4320)]
    sub v4.8h, v5.8h, v1.8h
    add v6.8h, v2.8h, v8.8h
    sub v9.8h, v2.8h, v8.8h
    sub v3.8h, v4.8h, v9.8h
    add v1.8h, v5.8h, v9.8h
    str q3, [{x}, #(16 * \j + 3888)]
    str q1, [{x}, #(16 * \j + 4752)]
    add v2.8h, v0.8h, v6.8h
    sub v8.8h, v7.8h, v6.8h
    str q2, [{x}, #(16 * \j + 3024)]
    str q8, [{x}, #(16 * \j + 3456)]
.endm

    ptrue p7.h
    mov {pairs}, #2
2:
    sms_load_banks 0
    sms_weighted_slot 0, {i0}, 0, {i4}, 6, {i3}, -2, {i7}, 1, {i2}, -5, {i9}, -1
    sms_weighted_slot 1, {i0}, 4, {i5}, -6, {i3}, 2, {i7}, 5, {i2}, -1, {i9}, 2
    sms_weighted_slot 2, {i1}, -8, {i5}, -2, {i3}, 6, {i8}, -7, {i2}, 3, {i9}, 3
    sms_weighted_slot 3, {i1}, -4, {i5}, 2, {i4}, -6, {i8}, -3, {i2}, 7, {i9}, 6
    sms_weighted_slot 4, {i1}, 0, {i5}, 6, {i4}, -2, {i4}, 3, {i3}, -5, {i9}, 7
    sms_weighted_slot 5, {i1}, 4, {i6}, -6, {i0}, 1, {i4}, 7, {i3}, -1, {i10}, -6
    sms_weighted_slot 6, {i2}, -8, {i6}, -2, {i0}, 5, {i5}, -5, {i3}, 3, {i10}, -5
    sms_weighted_slot 7, {i2}, -4, {i6}, 2, {i1}, -7, {i5}, -1, {i3}, 7, {i10}, -2
    sms_weighted_slot 8, {i2}, 0, {i6}, 6, {i1}, -3, {i5}, 3, {i4}, -5, {i10}, -1
    sms_load_banks 192
    sms_weighted_slot 9, {i2}, 4, {i7}, -6, {i1}, 1, {i5}, 7, {i4}, -1, {i8}, 4
    sms_weighted_slot 10, {i3}, -8, {i7}, -2, {i1}, 5, {i6}, -5, {i4}, 0, {i8}, 5
    sms_weighted_slot 11, {i3}, -4, {i7}, 2, {i2}, -7, {i6}, -1, {i4}, 4, {i9}, -8
    sms_weighted_slot 12, {i3}, 0, {i7}, 6, {i2}, -3, {i6}, 3, {i5}, -8, {i9}, -7
    sms_weighted_slot 13, {i3}, 4, {i8}, -6, {i2}, 1, {i6}, 7, {i5}, -4, {i9}, -4
    sms_weighted_slot 14, {i4}, -8, {i8}, -2, {i2}, 5, {i7}, -5, {i5}, 0, {i9}, -3
    sms_weighted_slot 15, {i4}, -4, {i4}, 1, {i3}, -7, {i7}, -1, {i5}, 4, {i9}, 0
    sms_weighted_slot 16, {i0}, 2, {i4}, 5, {i3}, -3, {i7}, 3, {i6}, -8, {i9}, 1
    sms_weighted_slot 17, {i0}, 6, {i5}, -7, {i3}, 1, {i7}, 7, {i6}, -4, {i9}, 4
    sms_load_banks 384
    sms_weighted_slot 18, {i1}, -6, {i5}, -3, {i3}, 5, {i8}, -5, {i6}, 0, {i9}, 5
    sms_weighted_slot 19, {i1}, -2, {i5}, 1, {i4}, -7, {i8}, -1, {i6}, 4, {i10}, -8
    sms_weighted_slot 20, {i1}, 2, {i5}, 5, {i4}, -3, {i8}, 0, {i7}, -8, {i10}, -7
    sms_weighted_slot 21, {i1}, 6, {i6}, -7, {i0}, 3, {i8}, 2, {i7}, -4, {i10}, -4
    sms_weighted_slot 22, {i2}, -6, {i6}, -3, {i0}, 7, {i8}, 6, {i7}, 0, {i10}, -3
    sms_weighted_slot 23, {i2}, -2, {i6}, 1, {i1}, -5, {i8}, 7, {i7}, 4, {i10}, 0
    sms_weighted_slot 24, {i2}, 2, {i6}, 5, {i1}, -1, {i9}, -6, {i8}, -8, {i10}, 1
    sms_weighted_slot 25, {i2}, 6, {i7}, -7, {i1}, 3, {i9}, -5, {i8}, -4, {i8}, 1
    sms_weighted_slot 26, {i3}, -6, {i7}, -3, {i1}, 7, {i9}, -2, {i4}, 2, {i8}, 3
    add {x}, {x}, #1, lsl #12
    add {x}, {x}, #1088
    add {lut0}, {lut0}, #1152
    add {lut1}, {lut1}, #1152
    subs {pairs}, {pairs}, #1
    b.ne 2b

.purgem sms_weighted_slot
.purgem sms_load_banks
.purgem sms_load_slot
