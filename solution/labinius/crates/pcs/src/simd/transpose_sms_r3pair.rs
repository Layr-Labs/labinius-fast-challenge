#[repr(C, align(64))]
pub(crate) struct SmsR3PairIndex32 {
    pub(crate) r0: [[u16; 32]; 27],
    pub(crate) r12: [[[u8; 32]; 2]; 27],
}
#[allow(dead_code)]
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_r3pair_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
) {
    // Emit rows 0..27 as 16-bit byte-split indices and paired rows 27..81 as compact 8-bit
    // 6-bit indices (256-bit YMM pairing), shrinking SmsR3PairIndex32 from 5184 B to 3456 B.
    slice_b128_cols16_sms_r3pair_compact_into(cols, out);
}
/// Source-column prefetch distance (in B128 elements past each column pointer) used by the
/// formerly non-prefetching paired emitters: 32 B128 = 512 B = four 128 B column chunks ahead.
/// One group's sink work lasts microseconds, far longer than a DRAM miss, so four groups of
/// lead hide the latency while halving the in-flight table footprint (16 streams x 512 B = 8 KB
/// instead of 16 KB) that competes with the accumulators and key image in a shared L1.
const R3PAIR_PF_DEFAULT: usize = 32;
/// Extra distance added to the callers' own prefetch distance in the `_pf` wrappers (one knob).
const R3PAIR_PF_EXTRA: usize = 0;
/// Paired-first emitter, routed through the prefetching variant (identical output: prefetches
/// change no data, see `paired_direct_pq_matches_standalone_interleave`).
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_r3pair_pair_first_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
) {
    slice_b128_cols16_sms_r3pair_compact_pair_first_pf_into(cols, out, R3PAIR_PF_DEFAULT);
}
/// Paired-first emitter with the caller's prefetch distance plus `R3PAIR_PF_EXTRA`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_r3pair_pf_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    out: &mut SmsR3PairIndex32,
    pf_b128: usize,
) {
    slice_b128_cols16_sms_r3pair_compact_pair_first_pf_into(cols, out, pf_b128 + R3PAIR_PF_EXTRA);
}
/// Paired-second emitter, routed through the prefetching variant (identical output).
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_r3pair_pair_second_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    prev: &mut SmsR3PairIndex32,
    out: &mut SmsR3PairIndex32,
) {
    slice_b128_cols16_sms_r3pair_compact_pair_second_pf_into(cols, prev, out, R3PAIR_PF_DEFAULT);
}
/// Paired-second emitter with the caller's prefetch distance plus `R3PAIR_PF_EXTRA`.
#[inline]
#[target_feature(enable = "avx512f,avx512bw,avx512vl,avx512vbmi,gfni")]
pub(crate) unsafe fn slice_b128_cols16_r3pair_pair_second_pf_into(
    cols: &[*const crate::fields::scalar::B128; 16],
    prev: &mut SmsR3PairIndex32,
    out: &mut SmsR3PairIndex32,
    pf_b128: usize,
) {
    slice_b128_cols16_sms_r3pair_compact_pair_second_pf_into(cols, prev, out, pf_b128 + R3PAIR_PF_EXTRA);
}
#[cfg(test)]
mod r3pair_index_guard {
    use super::*;
    /// The fused r3pair emitter equals the base constructor followed by the former separate
    /// pairing pass, on one-hot, constant and random columns including zero-padded short groups.
    #[test]
    fn fused_pairing_matches_separate_pass() {
        unsafe {
            let mut state = 0x3c6e_f372_fe94_f82bu128;
            for fixture in 0..520 {
                let mut columns = [[crate::fields::scalar::B128(0); 8]; 16];
                let live = if fixture % 7 == 0 { 1 + fixture % 16 } else { 16 };
                for col in 0..live {
                    for w in 0..8 {
                        columns[col][w].0 = if fixture < 512 {
                            if w == fixture % 8 { 1u128 << (fixture / 4) } else { 0 }
                        } else {
                            state ^= state << 13;
                            state ^= state >> 7;
                            state ^= state << 17;
                            match fixture { 512 => 0, 513 => u128::MAX, _ => state }
                        };
                    }
                }
                let ptrs = core::array::from_fn(|i| columns[i].as_ptr());
                let mut want = SmsBinaryIndex32 { rows: [[0x5a5a; 32]; 81] };
                slice_b128_cols16_sms_into(&ptrs, &mut want);
                let mask = _mm512_set1_epi16(0x15);
                let swap = _mm512_set1_epi64(0x0201080420108040);
                for i in 0..27 {
                    let a = _mm512_load_si512(want.rows[i + 27].as_ptr().cast());
                    let b = _mm512_load_si512(want.rows[i + 54].as_ptr().cast());
                    let q = _mm512_ternarylogic_epi64::<0xe4>(a, b, mask);
                    let v = _mm512_ternarylogic_epi64::<0xe4>(b, a, mask);
                    _mm512_store_si512(want.rows[i + 27].as_mut_ptr().cast(), _mm512_gf2p8affine_epi64_epi8::<0>(v, swap));
                    _mm512_store_si512(want.rows[i + 54].as_mut_ptr().cast(), q);
                }
                let mut got = SmsR3PairIndex32 { r0: [[0xa5a5; 32]; 27], r12: [[[0xa5; 32]; 2]; 27] };
                slice_b128_cols16_r3pair_into(&ptrs, &mut got);
                assert!(got.r0 == want.rows[..27], "fixture={fixture} r0");
                for r in 0..27 {
                    for lane in 0..32 {
                        assert_eq!(got.r12[r][0][lane] as u16, want.rows[27 + r][lane], "fixture={fixture} r={r} b=0 lane={lane}");
                        assert_eq!(got.r12[r][1][lane] as u16, want.rows[54 + r][lane], "fixture={fixture} r={r} b=1 lane={lane}");
                    }
                }
            }
        }
    }
    #[test]
    fn paired_direct_pq_matches_standalone_interleave() {
        unsafe {
            let mut state = 0x9e37_79b9_7f4a_7c15u128;
            for fixture in 0..520 {
                let mut cols_a = [[crate::fields::scalar::B128(0); 8]; 16];
                let mut cols_b = [[crate::fields::scalar::B128(0); 8]; 16];
                for col in 0..16 {
                    for w in 0..8 {
                        if fixture < 512 {
                            cols_a[col][w].0 = if w == fixture % 8 { 1u128 << (fixture / 4) } else { 0 };
                            let fb = (fixture + 137) % 512;
                            cols_b[col][w].0 = if w == fb % 8 { 1u128 << (fb / 4) } else { 0 };
                        } else {
                            state ^= state << 13; state ^= state >> 7; state ^= state << 17;
                            cols_a[col][w].0 = if fixture == 512 { 0 } else if fixture == 513 { u128::MAX } else { state };
                            state ^= state << 13; state ^= state >> 7; state ^= state << 17;
                            cols_b[col][w].0 = if fixture == 512 { u128::MAX } else if fixture == 513 { 0 } else { state };
                        }
                    }
                }
                let ptrs_a = core::array::from_fn(|i| cols_a[i].as_ptr());
                let ptrs_b = core::array::from_fn(|i| cols_b[i].as_ptr());
                let mut ref_a = SmsR3PairIndex32 { r0: [[0; 32]; 27], r12: [[[0; 32]; 2]; 27] };
                let mut ref_b = SmsR3PairIndex32 { r0: [[0; 32]; 27], r12: [[[0; 32]; 2]; 27] };
                slice_b128_cols16_r3pair_into(&ptrs_a, &mut ref_a);
                slice_b128_cols16_r3pair_into(&ptrs_b, &mut ref_b);
                let mut got_a = SmsR3PairIndex32 { r0: [[0xa5a5; 32]; 27], r12: [[[0xa5; 32]; 2]; 27] };
                let mut got_b = SmsR3PairIndex32 { r0: [[0x5a5a; 32]; 27], r12: [[[0x5a; 32]; 2]; 27] };
                if fixture & 1 == 0 {
                    slice_b128_cols16_r3pair_pair_first_into(&ptrs_a, &mut got_a);
                    slice_b128_cols16_r3pair_pair_second_into(&ptrs_b, &mut got_a, &mut got_b);
                } else {
                    slice_b128_cols16_r3pair_pf_into(&ptrs_a, &mut got_a, 0);
                    slice_b128_cols16_r3pair_pair_second_pf_into(&ptrs_b, &mut got_a, &mut got_b, 0);
                }
                assert!(got_a.r0 == ref_a.r0, "fixture={fixture} r0_a");
                assert!(got_b.r0 == ref_b.r0, "fixture={fixture} r0_b");
                for s in 0..27 {
                    let pa = got_a.r12[s].as_ptr() as *const u8;
                    let pb = got_b.r12[s].as_ptr() as *const u8;
                    for g in 0..4 {
                        for i in 0..8 {
                            assert_eq!(*pa.add(16 * g + i), ref_a.r12[s][0][8 * g + i], "fix={fixture} s={s} pA g={g} i={i}");
                            assert_eq!(*pa.add(16 * g + 8 + i), ref_b.r12[s][0][8 * g + i], "fix={fixture} s={s} pB g={g} i={i}");
                            assert_eq!(*pb.add(16 * g + i), ref_a.r12[s][1][8 * g + i], "fix={fixture} s={s} qA g={g} i={i}");
                            assert_eq!(*pb.add(16 * g + 8 + i), ref_b.r12[s][1][8 * g + i], "fix={fixture} s={s} qB g={g} i={i}");
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn exhaustive_gfni_and_pair_tags() {
        unsafe {
            for base in (0..256).step_by(64) {
                let x: [u8; 64] = core::array::from_fn(|i| (base + i) as u8);
                let v = _mm512_loadu_si512(x.as_ptr().cast());
                let y =
                    _mm512_gf2p8affine_epi64_epi8::<0>(v, _mm512_set1_epi64(0x0201080420108040));
                let got: [u8; 64] = core::mem::transmute(y);
                for i in 0..64 {
                    assert_eq!(got[i], ((x[i] & 0x55) << 1) | ((x[i] & 0xaa) >> 1));
                }
            }
            for a in 0..64u16 {
                for b in 0..64u16 {
                    let av = _mm512_set1_epi16(a as i16);
                    let bv = _mm512_set1_epi16(b as i16);
                    let m = _mm512_set1_epi16(0x15);
                    let q = _mm512_ternarylogic_epi64::<0xe4>(av, bv, m);
                    let v = _mm512_ternarylogic_epi64::<0xe4>(bv, av, m);
                    let pv = _mm512_gf2p8affine_epi64_epi8::<0>(
                        v,
                        _mm512_set1_epi64(0x0201080420108040),
                    );
                    let pp: [u16; 32] = core::mem::transmute(pv);
                    let qq: [u16; 32] = core::mem::transmute(q);
                    assert!(pp
                        .iter()
                        .all(|&x| x == ((a >> 1) & 0x15) | ((b & 0x15) << 1)));
                    assert!(qq.iter().all(|&x| x == (a & 0x15) | (b & 0x2a)));
                }
            }
        }
    }
}
