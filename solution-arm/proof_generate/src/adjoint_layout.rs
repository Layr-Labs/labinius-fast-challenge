// Four low 128-bit pairs and their four packed 34-bit high parts.
fn pack_adjoint(p: [[u64; 3]; 4]) -> [u64; 11] {
    let [a, b, c, d] = p.map(|x| x[2]);
    [p[0][0], p[0][1], p[1][0], p[1][1], p[2][0], p[2][1], p[3][0], p[3][1],
     a | b << 34, b >> 30 | c << 4 | d << 38, d >> 26]
}

fn adjoint_row(row: &[u8]) -> [u64; 11] {
    assert_eq!(row.len(), 648);
    let mut p = [[0u64; 3]; 4];
    for (k, &v) in row.iter().enumerate() {
        p[k % 4][k / 256] |= (u64::from(v) & 1) << ((k / 4) % 64);
    }
    pack_adjoint(p)
}

// Apply v^(-j) sigma^(-1) to the j-th class, v = T^81 and sigma(T) = T^82.
fn adjoint_twisted_row(row: &[u8]) -> [u64; 11] {
    assert_eq!(row.len(), 648);
    let mut p = [[0u64; 3]; 4];
    for (k, &v) in row.iter().enumerate() {
        if v & 1 == 0 { continue; }
        let j = k % 4;
        let at = (163 * (k / 4) + 243 - 81 * j) % 243;
        let plane = &mut p[j];
        let mut flip = |e: usize| plane[e / 64] ^= 1 << (e % 64);
        if at < 162 { flip(at); }
        else { flip(at - 162); flip(at - 81); }
    }
    pack_adjoint(p)
}
