include!("phi24_lattice_core.rs");
const N:usize=648;
const PUBLIC_ELEMENTS:usize=4096;
/// The A2 codec's public image was removed when the E8 image replaced it (the submission size
/// limit holds one 12 MB image); with `E8_CODEC` off, digits are encoded at build time.
const PACKED:&[u8]=&[];
fn asset_digit(index:usize)->i8{let j=index*6;let k=j/8;let shift=j%8;let a=PACKED[k]as u16;let b=PACKED.get(k+1).copied().unwrap_or(0)as u16;let v=((a|(b<<8))>>shift)&63;if v>=32{(v as i16-64)as i8}else{v as i8}}
fn congruent(a:&[u128],r:&[[i8;6]])->bool{for(e,poly)in a.chunks_exact(N).enumerate(){for j in 0..81{let mut product=[0i64;9];for d in 0..6{let(u,v)=WEIGHTS[0][d];for k in 0..8{let x=r[e*N+j+81*k][d]as i64;product[k]+=x*u;product[k+1]+=x*v;}}let top=product[8];product[0]-=top;product[4]+=top;for k in 0..8{if product[k].rem_euclid(M)as u128!=poly[j+81*k]%(M as u128){return false;}}}}true}
pub fn build_digits(a:&[u128],elements:usize)->Vec<[i8;6]>{if E8_CODEC{return build_digits_e8(a,elements);}assert_eq!(a.len(),elements*N);let mut out=vec![[0i8;6];a.len()];if elements<=PUBLIC_ELEMENTS&&!PACKED.is_empty(){for d in 0..6{for e in 0..elements{for m in 0..N{out[e*N+m][d]=asset_digit((d*PUBLIC_ELEMENTS+e)*N+m);}}}if congruent(a,&out){return out;}}
for e in 0..elements{for j in 0..81{let q:[i64;8]=std::array::from_fn(|k|{let x=(a[e*N+j+81*k]%(M as u128))as i64;if x>=M/2{x-M}else{x}});let(mut r,_)=encode(q,&BASES[0],0);if r.iter().any(|v|v.abs()>32){r=encode_parent_beam(q,&BASES[0],4096,4000000).0;}verify_octet(0,q,r);for d in 0..6{for k in 0..8{assert!(r[8*d+k].abs()<=32,"generic Phi24 digit bound");out[e*N+j+81*k][d]=r[8*d+k]as i8;}}}}assert!(congruent(a,&out));out}
#[cfg(test)]mod codec_guards{use super::*;#[test]fn basis_rows_have_zero_polynomial_image(){for row in BASES[0].rows{verify_octet(0,[0;8],row);}}#[test]fn arbitrary_octets_match_independent_polynomial_oracle(){let mut state=0x243648u64;for case in 0..160{let a:Vec<u128>=(0..N).map(|j|{state^=state<<13;state^=state>>7;state^=state<<17;match case{0=>0,1=>(M-1)as u128,2=>if j%2==0{0}else{(M/2)as u128},_=>state as u128}}).collect();let r=build_digits(&a,1);assert!(r.iter().flatten().all(|x|x.unsigned_abs()<=32));assert!(congruent(&a,&r));}}}
include!("phi24_e8_core.rs");
/// The build switch of the E8 octet codec.
pub(crate) const E8_CODEC: bool = true;
/// Node budget per octet of the E8 closest-vector search (public data, build time).
include!("phi24_e8_rows.rs");
/// The offline E8 digit image of the public matrix (`generate_e8_asset`, beam 4096:4000000).
const PACKED_E8: &[u8] = include_bytes!("phi24-digits6e8.bin");
/// The runtime search for other matrices (tests): beam width and node budget.
const E8_RUNTIME_BEAM: (usize, usize) = (64, 100_000);
fn e8_basis() -> &'static E8Basis {
    static B: std::sync::OnceLock<E8Basis> = std::sync::OnceLock::new();
    B.get_or_init(|| { let mut b = E8Basis::new(E8_ROWS.to_vec()); b.lll(0.99); b })
}
/// E8-metric digits of `a`, every octet checked against the weights.
pub fn build_digits_e8(a: &[u128], elements: usize) -> Vec<[i8; 6]> {
    assert_eq!(a.len(), elements * N);
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(16);
    if elements <= PUBLIC_ELEMENTS && !PACKED_E8.is_empty() {
        let mut out = vec![[0i8; 6]; a.len()];
        for d in 0..6 { for e in 0..elements { for m in 0..N {
            let index = (d * PUBLIC_ELEMENTS + e) * N + m;
            let (j, k) = (index * 6, index * 6 / 8);
            let v = ((PACKED_E8[k] as u16 | (PACKED_E8.get(k + 1).copied().unwrap_or(0) as u16) << 8) >> (j % 8)) & 63;
            out[e * N + m][d] = if v >= 32 { (v as i16 - 64) as i8 } else { v as i8 };
        } } }
        if congruent(a, &out) { return out; }
    }
    let out = e8_encode_all(a, elements, e8_basis(), E8_RUNTIME_BEAM.0, E8_RUNTIME_BEAM.1, threads);
    assert!(congruent(a, &out));
    out
}
/// Offline: the packed E8 digit image of the public matrix `a` (`PUBLIC_ELEMENTS` elements).
pub fn generate_e8_asset(a: &[u128], elements: usize, width: usize, budget: usize) -> Vec<u8> {
    assert_eq!(elements, PUBLIC_ELEMENTS);
    let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let out = e8_encode_all(a, elements, e8_basis(), width, budget, threads);
    assert!(congruent(a, &out));
    pack6(&out, elements)
}
#[cfg(test)]
mod e8_offline {
    use super::*;
    fn xs(s: &mut u64) -> u64 { *s ^= *s << 13; *s ^= *s >> 7; *s ^= *s << 17; *s }
    /// Shaping quality of `e8_encode` at several node limits on uniform targets.
    pub(super) fn quality(b: &E8Basis, limits: &[usize], samples: usize) {
        let n = 48.0;
        let logdet: f64 = b.r.iter().map(|x| x.ln()).sum::<f64>() / 2.0;
        let vol2 = (2.0 * logdet / n).exp();
        for &limit in limits {
            let mut s = 0x1234_5678u64;
            let (mut dist, mut sq, mut max) = (0.0f64, 0.0f64, 0i64);
            let t = std::time::Instant::now();
            for _ in 0..samples {
                let q: [i64; 8] = core::array::from_fn(|_| (xs(&mut s) % M as u64) as i64 - M / 2);
                let r = e8_encode(q, b, limit);
                verify_octet(0, q, r);
                dist += e8_dist(&r) as f64;
                sq += r.iter().map(|&v| (v * v) as f64).sum::<f64>();
                max = max.max(r.iter().map(|v| v.abs()).max().unwrap());
            }
            eprintln!("limit {limit:>8}: G {:.4}  E[d^2] {:.2}  max|d| {max}  {:.0} us/octet", dist / samples as f64 / n / vol2, sq / samples as f64 / n, t.elapsed().as_secs_f64() * 1e6 / samples as f64);
        }
    }
    /// `cargo test --release e8_bkz -- --ignored --nocapture` (Q3_ROWS=path writes the basis).
    #[test]
    #[ignore]
    fn e8_bkz() {
        let mut b = E8Basis::new(BASES[0].rows.to_vec());
        eprintln!("A2 basis in the E8 metric: Babai G {:.4}, GS ratio {:.1}", b.babai_g(), b.gs_ratio());
        b.lll(0.99);
        eprintln!("LLL: Babai G {:.4}, GS ratio {:.1}", b.babai_g(), b.gs_ratio());
        let betas: Vec<usize> = std::env::var("Q3_BETAS").ok().map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![10, 16, 20]);
        for beta in betas {
            let t = std::time::Instant::now();
            b.bkz(beta, 8, 2_000_000);
            eprintln!("BKZ-{beta}: Babai G {:.4}, GS ratio {:.1} ({:.1?})", b.babai_g(), b.gs_ratio(), t.elapsed());
        }
        if let Ok(path) = std::env::var("Q3_ROWS") {
            let text: Vec<String> = b.rows.iter().map(|r| format!("{:?}", r)).collect();
            std::fs::write(path, text.join("\n")).unwrap();
        }
        let limits: Vec<usize> = std::env::var("Q3_LIMITS").ok().map(|v| v.split(',').map(|x| x.parse().unwrap()).collect()).unwrap_or(vec![0, 10000]);
        quality(&b, &limits, 2000);
        let beams: Vec<(usize, usize)> = std::env::var("Q3_BEAMS").ok().map(|v| v.split(',').map(|x| { let (w, g) = x.split_once(':').unwrap(); (w.parse().unwrap(), g.parse().unwrap()) }).collect()).unwrap_or(vec![]);
        let logdet: f64 = b.r.iter().map(|x| x.ln()).sum::<f64>() / 2.0;
        let vol2 = (2.0 * logdet / 48.0).exp();
        for (width, budget) in beams {
            let mut s = 0x1234_5678u64;
            let (mut dist, mut sq, mut max) = (0.0f64, 0.0f64, 0i64);
            let samples = 500;
            let t = std::time::Instant::now();
            for _ in 0..samples {
                let q: [i64; 8] = core::array::from_fn(|_| (xs(&mut s) % M as u64) as i64 - M / 2);
                let (r, _) = e8_beam(q, &b, width, budget);
                verify_octet(0, q, r);
                dist += e8_dist(&r) as f64;
                sq += r.iter().map(|&v| (v * v) as f64).sum::<f64>();
                max = max.max(r.iter().map(|v| v.abs()).max().unwrap());
            }
            eprintln!("beam {width}:{budget}: G {:.4}  E[d^2] {:.2}  max|d| {max}  {:.0} us/octet", dist / samples as f64 / 48.0 / vol2, sq / samples as f64 / 48.0, t.elapsed().as_secs_f64() * 1e6 / samples as f64);
        }
    }
}
