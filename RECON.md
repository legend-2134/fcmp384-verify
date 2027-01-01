# Phase 1: Live Upstream Recon (`RECON.md`)

Fetched on `2027-01-01T11:32:09-04:00` directly from live GitHub APIs and git clones. Zero parameters were guessed from memory.

---

## 1. Upstream Sources & Exact Revisions

| Artifact | URL | Exact SHA / Revision | Updated / Notes |
|---|---|---|---|
| MRL #170 ("Adopt 384-bit Elliptic Curves with FCMP++") | `https://github.com/monero-project/research-lab/issues/170` | 44 comments (saved to `specs/mrl170_full.md`) | Last comment #44 (`2026-12-15`) links Jamtis-383 gist |
| MRL Meeting logs | `https://github.com/monero-project/meta/issues/{1508,1511,1516}` | Saved to `specs/meta{1508,1511,1516}_*.json` | Dec 16, 23, 30, 2026 MRL meetings |
| `tevador/modarith` | `https://github.com/tevador/modarith` | `0a576c4f14796a852fd61a5e4451f7ca241dc950` (`main`) | Contains BOTH C (`curve.py`, `pseudo.py`, `weierstrass.c`, `rfc7748.c`) and Rust (`curve_rust.py`, `pseudo_rust.py`, `weierstrass.rs`, `rfc7748.rs`) codegen for `HELIOS383` and `M383` (`6101e88`), plus `modsubf` overflow fixes (`5e9af48`, `0a576c4`) |
| `tevador` New Elliptic Curves gist | `https://gist.github.com/tevador/78a590c417eb40005f2264957035363a` | `ee57d8931a726ba3d3e790d1e4bf46516fd8f1c5` (`2026-12-18T13:31:08Z`) | Saved verbatim to `specs/monero-curves-383.md` — defines **M-383**, **Helios-383**, and **Selene-383** |
| `tevador` Jamtis-383 gist | `https://gist.github.com/tevador/8fc1e47ef9bce264a614fad71e335801` | `c4dfbb57a337253b42d0bb8ac27e315f74774c97` (`2027-01-01T14:24:33Z`) | Saved verbatim to `specs/jamtis-383-snapshot.md` — includes full equations, Appendix A DSTs, Appendix B UUIDs, and **Appendix C official test vectors** |
| `monero-oxide/monero-oxide` | `https://github.com/monero-oxide/monero-oxide` | Branches: `main` (`3c0222e319c9`), `fcmp++` (`676a83a1cdcc`) | No public 383-bit curve branch/crate exists yet |
| Public Go / third-party Rust 383 repos | GitHub search + `tevador` / `kayabaNerve` repos | None published as of `2027-01-01` | Therefore Phase 2 cross-checks **3 independent implementations** for Helios-383 and M-383: `tevador/modarith` C codegen, `tevador/modarith` Rust codegen, and our first-principles BigInt oracle (plus Selene-383 via `modarith` Montgomery C/Rust codegen + BigInt oracle) |

---

## 2. Exact Curve Parameters (Verbatim from `monero-curves-383.md` & `jamtis-383-snapshot.md`)

### Primes
- Base field prime of M-383 & Helios-383 (and order of Selene-383):
  - `p = 2^383 - 187` (`p mod 8 = 5`, 383 bits)
  - `p = 0x7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff45`
- Order of Helios-383 (and base field prime of Selene-383):
  - `q = 2^383 - 1808448902127852714856929094364657048653495778980745045745` (`q mod 4 = 3`, 383 bits)
  - `q = 0x7fffffffffffffffffffffffffffffffffffffffffffffffb63ee99829cad5ad95c413bf422c18410871b8078482190f`
- Prime-order subgroup order of M-383 (`#M-383 = 8 * l`):
  - `l = 2^380 + 166236275931373516105219794935542153308039234455761613271` (381 bits; note `8 * l` is **384 bits**: `0x8000...363cb39d...8eb8`)
  - `l = 0x10000000000000000000000000000000000000000000000006c79673ac36ba6e7a32576f7b1b249e46bbc225be9071d7`

### Curve Equations & Base Points
1. **Helios-383** over `GF(p)`, order `q`, cofactor `1`:
   - `y^2 = x^3 - 3x + b_p (mod p)`
   - `b_p = 0x31a22a46e82b5459d6db167cb8fa8285635d87cfc0cd201a805e9dd0a902eeb5ea0cb6d3899e561f8ee3d981197a258b`
   - `G = (1, 9219993570598605963940414879701997506360610319180006971942603280051773030618377619254596143639626760199251948344214)` (`y` even)
   - Encoding (Jamtis-383 § 3.3.2 "Compressed-X"): 48-byte little-endian `x` in `[0, p)` with bit 383 = `y & 1` (parity of canonical `y in [0, p)`). Strict decode rejects `x >= p` or off-curve `x`. Neutral element `O` has no encoding.
   - Hash-to-curve `H_p(x)`: RFC 9380 `hash_to_curve` with `H_64()` (BLAKE2b-512 with personalization `"Monero\0..."`), DST = `"Helios-383_XMD:BLAKE2b-512_SSWU_RO_"`, `L = 64`, SSWU map with `Z = 11`.
   - Additional Jamtis generators (`jamtis-383.md` § 3.3.2):
     - `G = 010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000`
     - `H = H_p("Monero Generator H") = 32dbe8630be1708f3b2bd3d97c16c6ad59404a6cec6c326036cd31b4a122e3ab729ff041097ef4d6a22ad2c3456ae051`
     - `T = H_p("Monero Generator T") = 3c11d93dcdeab5cba42582799922245fa9eb243fac0fea8df5506f1a32d78d4ec874cef82fb0620a26681d31a3f5f376`
2. **Selene-383** over `GF(q)`, order `p`, cofactor `1`:
   - `y^2 = x^3 - 3x + b_q (mod q)`
   - `b_q = 0x3395a9535f30e5b3bcc8f3711c301f0863ce8ffc0fd8f8baecf318df1a21fe0bf20f413e8251ec46e8d62e407ecd8710`
   - `G = (1, 9579052193408989620536044190543067836496346106681859092681360524796279277925868183223164494291400973087263863013102)` (`y` even)
   - Encoding: 48-byte little-endian `x` in `[0, q)` with bit 383 = `y & 1`.
3. **M-383** over `GF(p)`, order `8 * l`, cofactor `8`:
   - `y^2 = x^3 + A x^2 + x (mod p)`, `A = 2065150 = 0x1f82fe`, `A24 = (A - 2) / 4 = 516287`
   - `B`: `u = 12` (`y = 4737623401891753997660546300375902576839617167257703725630389791524463565757299203154901655432096558642117242906494`)
   - Encoding: 48-byte little-endian `u` in `[0, p)`. No point validation on decode; ladder MUST ignore bit 383 of `u` (`u[47] &= 0x7f`), clamp 3 LSBs of scalar (`k[0] &= 0xf8`), run **384 ladder steps**, and output all-zero 48 bytes if the result is the neutral element.
   - **Jamtis-383 clamping vs RFC 7748 clamping**:
     - RFC 7748 (`modarith/rfc7748.{c,rs}`): clears bits 0..2, clears bit 383, **sets bit 382 = 1**, and runs **383** ladder steps (`Nbits = 383`).
     - Jamtis-383 (`KeyClampM`): `i[47] &= 0x7f; i[0] &= 0xf8;` — bit 382 is **NOT** clamped to 1 (required for inverted keys!). Division mod `l` is `d1 / d2 = 8 * (d1 * (8 * d2)^-1 mod l)` over the integers, which can reach `8 * l - 8 > 2^383` (384 bits), requiring **384** ladder steps.

---

## 3. Critical Spec Evolution & Initial Code/Spec Findings

1. **Jamtis-383 spec evolved between MRL #170 comment #44 (`2026-12-15`) and latest gist rev `c4dfbb57` (`2027-01-01`)**:
   - Comment #44 originally described AES-128 and a 3-byte view tag.
   - Latest gist rev `c4dfbb57` specifies **AES-192** (`s_ct = H_24(...)`, 24-byte key, § 3.4 & § 5.3) and a **2-byte (16-bit) view tag** (`vt = H_2(...)`, § 7 & § 7.1.2 & § 7.9.2), with **BLAKE2b** personalized with `"Monero"` padded with zeros to 16 bytes (§ 3.2), and **247-char addresses** (`"xmr1"` + network char `m`/`s`/`t` + 22-char base58 128-bit checksum + 220-char base58 160-byte payload).
   - Our `jamtis383-vectors` crate will strictly follow verbatim rev `c4dfbb57` AND verify 100% bit-for-bit equality against **Appendix C** (Alice & Bob keys, addresses, coinbase enote, external payment + change, internal payment + change)!
2. **Preliminary `tevador/modarith` issues spotted during Phase 1 inspection (to prove & fuzz in Phase 2)**:
   - `weierstrass.rs:287-297` (`ecnaffine`): missing `return;` when `modis0(&P.z)` — mutates point at infinity `(0, 1, 0)` into off-curve point `(0, 0, 1)`!
   - `weierstrass.c:559` & `weierstrass.rs:538-540` (`ecnmul2`): `while (w[i]==0) i--;` has no `i > 0` bound; when `e == 0 && f == 0`, causes stack-buffer-underflow UB in C and integer-underflow / OOB panic in Rust!
   - `weierstrass.rs:32` (`teq`) and `weierstrass.rs:444` (`dnaf`): non-wrapping subtraction panics in Rust debug builds (`0usize - 1`, `0u8 - 1u8`).
   - `rfc7748.{c,rs}` for M-383: uses RFC 7748 bit-382 clamping and only 383 ladder steps (`Nbits = 383`), which is incompatible with Jamtis-383 inverted keys (`d1 / d2` can be 384 bits and need not have bit 382 set).
   - `weierstrass.{c,rs}` (`ecnset`): calls `modimp` without checking `x < p`, so non-canonical 48-byte encodings (`x >= p`) are silently reduced mod `p` rather than rejected (violating Jamtis-383 § 3.3.2 strict canonical decoding if used directly without a caller check).
3. **Spec ambiguities / edge cases to document in Phase 3 & Phase 4**:
   - Jamtis-383 § 3.3.1: `KeyDeriveM` clears bit 383 and bits 0..2, leaving 380 random bits. If `d_ab == 0` (probability `2^-380`) or `d_ur == 0`, `(8 * d_ur)^-1 mod l` has no inverse (spec does not mention rejecting 0, though probability is negligible).
   - Jamtis-383 § 3.3.2 / § 7.6 / § 7.7: `D_2`, `D_3` in addresses are M-383 points with "no point validation on decode"; sender aborts if `d_e * D_2 == 0` or `d_e * D_3 == 0` (§ 7.6, § 7.7). Note that for an address with a *non-canonical* `D_2`/`D_3` (e.g., `u >= p` or bit 383 set), the address checksum binds the literal bytes, while the ladder masks bit 383 and reduces `u mod p` — worth explicitly testing in negative/edge vectors.
   - Jamtis-383 § 7.1.1 & § 8.1: `K_o` and `C_a` are Helios-383 points; § 3.3.2 mandates strict canonical decoding (`x < p`, on-curve, non-infinity) and § 4.1 implies coinbase `C_a = G + a*H` — note what happens if `a = 0` or `k_g^o, k_t^o` combine with `K_1` to produce infinity (negligible, but strict decoder must reject invalid `K_o`/`C_a` bytes).
   - Jamtis-383 § 3.5: Monero base58 chunking for 16 bytes (checksum = 2 full 8-byte chunks = 22 chars) and 160 bytes (payload = 20 full 8-byte chunks = 220 chars) — both are exact multiples of 8 bytes (no partial trailing chunk!). Spec explicitly mandates rejecting any 11-char chunk decoding to `> 2^64 - 1`.
