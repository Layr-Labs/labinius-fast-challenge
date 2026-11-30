# Fixed public Phi24 parameters

The packed file `labinius/crates/pcs/src/simd/phi24-digits5.bin` contains only an encoding of the fixed public Ajtai matrix. It never contains a witness table, a commitment, an opening, or an instance seed. The matrix comes from the unchanged public seed in `proof_generate/src/rq.rs`, with Q=35039150080 and 4096 ring elements of 648 coefficients.

Let M=55*65536 and Y=X^81. Then Y^8-Y^4+1=0. The five weights are `[(1, 0), (1185, 2863), (-10729, 5760), (515, -2208), (969888, -1002439)]` interpreted as u+vY. Each octet has an exact 40-dimensional modular-kernel encoding. The BKZ-reduced integer basis, weighted Gram-Schmidt data and deterministic beam encoder are in `phi24_lattice_core.rs`. The fixed balancing scales are `992, 975, 1012, 1005, 1018`. Four index-derived BLAKE3 rotations by powers of Y are searched with beam width 512 (upgrading to 12 rotations, beam width 4096 if any digit exceeds 31) and reversed before storage. None of these values depend on the fresh input table.

Data order is bank, ring element, coefficient. Each signed coefficient uses six little-endian packed bits (two's complement); the shipped maximum absolute coefficient is 26. Packed SHA256: `2fa2b5000f5d64977cbdc7689b68c8c59862bff3b73937fa1945da82ec25946b` (9,953,280 bytes). Public key construction verifies every coefficient congruence modulo M. Its ordinary P=9721 stream supplies the other CRT residue. For other matrices, the codec performs an actual generic lattice encoding and checks the result.

The asset can be regenerated offline from source. From `solution/`, set `RUSTFLAGS="-C target-cpu=native"` and run:

```sh
cargo run --locked --offline --release --manifest-path proof_generate/Cargo.toml --bin labinius-rebuild-phi24-public -- regenerated.bin
```

Add `--smoke` before the output filename to encode four rings. Full regeneration is offline and never invoked by the prover or timed harness. Output equality across different floating-point compiler implementations should be checked; every encoding must independently pass congruence, range, moment and proof validation.

The public first/second moments and 7.75-sigma recovery certificate are recomputed at key build (`CHUNK_PAIRS=80`, `min_limit=3370 >= 1024`, `repair_margin=7.750612 >= 7.75`). Exact per-coefficient source-word bounds are proved from the actual assembly and all possible prefix lookup domains, then checked against every public MAC stripe. The class20 bitmap uses 20 u64 words per public polynomial, four bit classes interleaved by word index. Its variable shifts and phase permutation consume the original input words without a GFNI transpose. The bit63 carry case is handled explicitly.

A matching parity short-circuits a correction only under the guarded existing recovery model. Mismatches, noncentered residues and cuts below 1024 retain the full exact dot. Trusted verification, transcript, instance shape and proof encoding are unchanged. Performance must be established with the complete unchanged five-run harness.
