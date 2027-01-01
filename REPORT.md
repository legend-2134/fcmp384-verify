# FCMP++384 Curve Differential Fuzzer & Jamtis-383 Test-Vector Report

## 1. Plain-English Executive Summary

We built a standalone verification suite in `./fcmp384-verify/` to test Monero's proposed 383-bit elliptic curves (**Helios-383**, **Selene-383**, and **M-383**) and the live **Jamtis-383** addressing protocol draft before they enter consensus or wallet code.

1. **Multi-implementation curve differential fuzzer (`curve-oracle-fuzz`)**:
   - Generated unmodified 64-bit C and Rust code directly from `tevador/modarith` (`0a576c4`) using `mmcloughlin/addchain` for **Helios-383**, **Selene-383**, and **M-383**.
   - Wrote a completely independent arbitrary-precision reference math oracle (`num-bigint`) directly from the curve equations in `monero-curves-383.md`.
   - Ran **1,100,000 differential test cases** across all three implementations (`GF(p)`, `GF(q)`, Helios-383, Selene-383, and M-383) plus an exhaustive boundary and attack test suite — **zero math discrepancies** on valid operations, and **65,000 Linux ASan + LSan + UBSan iterations** with **zero sanitizer findings** on guarded code.
   - Found and proved **2 real upstream bugs** in `tevador/modarith` (`0a576c4`) plus **2 integration hazards** that would silently break Monero/Jamtis callers if `modarith` were used directly without guards:
     - **Bug 1 (C memory safety / Rust panic)**: `ecnXXXmul2(0, P, 0, Q)` reads out-of-bounds before `w[0]` (proven with a minimal Linux ASan + UBSan stack-buffer-underflow reproducer in C and a release-mode panic reproducer in Rust).
     - **Bug 2 (Rust correctness)**: `weierstrass.rs` `ecnaffine` is missing `return;` when `Z == 0`, silently corrupting the point at infinity `(0, 1, 0)` into the off-curve point `(0, 0, 1)`.
     - **Hazard 3 (M-383 clamping/width)**: `modarith`'s `rfc7748.{c,rs}` forces bit 382 = 1 and runs only 383 ladder steps, which breaks Jamtis-383 inverted keys (which need unclamped bit 382 and 384 steps because `8 * l > 2^383`).
     - **Hazard 4 (Non-canonical point acceptance)**: `ecnset` silently reduces `x >= p` instead of rejecting non-canonical encodings as Jamtis-383 § 3.3.2 requires.

2. **Jamtis-383 reference crate & canonical JSON test vectors (`jamtis383-vectors`)**:
   - Implemented the live Jamtis-383 specification (`rev c4dfbb57`, updated `2027-01-01`: BLAKE2b personalized with `"Monero"`, RFC 9380 SSWU `hash_to_curve`, AES-192 address-tag encryption, 2-byte view tags, 247-character Monero base58 addresses with 128-bit checksum, inverted-key Janus protection, FilterAssist, hidden internal enotes, and legacy migration `input_context`).
   - Verified **100% bit-for-bit equality** against every key, address, enote, and key image in `tevador`'s official **Appendix C** test vectors.
   - Emitted two canonical JSON vector suites (`vectors/jamtis383_appendix_c_official.json` and `vectors/jamtis383_deterministic_suite.json`) and cross-verified every single field using a **100% independent Python + OpenSSL verifier** (`scripts/verify_jamtis_vectors.py`) with zero shared Rust/C code.

---

## 2. Upstream Revisions Verified & Exact Test Counts

### Upstream Sources
| Source | URL | Exact SHA / Revision |
|---|---|---|
| `tevador/modarith` | `https://github.com/tevador/modarith` | `0a576c4f14796a852fd61a5e4451f7ca241dc950` |
| New Elliptic Curves for Monero gist | `https://gist.github.com/tevador/78a590c417eb40005f2264957035363a` | `ee57d8931a726ba3d3e790d1e4bf46516fd8f1c5` (`2026-12-18`) |
| Jamtis-383 gist | `https://gist.github.com/tevador/8fc1e47ef9bce264a614fad71e335801` | `c4dfbb57a337253b42d0bb8ac27e315f74774c97` (`2027-01-01`, snapshot in `specs/jamtis-383-snapshot.md`) |
| MRL #170 + Meta #1508/#1511/#1516 | `https://github.com/monero-project/research-lab/issues/170` | 44 comments fetched `2027-01-01` |

### Verification Matrix
| Suite | Command / Environment | Cases / Vectors | Result |
|---|---|---|---|
| `curve-oracle-fuzz` unit + adversarial battery | `cargo test --release -p curve-oracle-fuzz` | 7 test suites (30x30 `GF(p)` & `GF(q)` boundary matrices = 1,800+ pair ops, Helios-383 & Selene-383 scalar/group boundaries, M-383 8-torsion/twist/384-step inverted-key attacks, 2 upstream bug reproducers) | **PASS (7/7)** |
| `curve-oracle-fuzz` 3-way differential fuzzer (`diff_fuzz`) | `cargo run --release -p curve-oracle-fuzz --bin diff_fuzz` (C `modarith` vs Rust `modarith` vs BigInt oracle) | **1,100,000** ops (`400k GF(p)` + `400k GF(q)` + `100k Helios-383` + `100k Selene-383` + `100k M-383`) in 51.30s | **PASS (1,100,000/1,100,000)** |
| Linux GCC 12.2 ASan + LSan + UBSan C fuzzer | `gcc -std=c11 -O1 -g -fno-omit-frame-pointer -fsanitize=address,undefined -Wall -Wextra -Werror` (`csrc/asan_fuzz.c`) | **65,000** iterations (`20k GF(p)` + `20k GF(q)` + `10k Helios-383` + `10k Selene-383` + `5k M-383` DH = 20k ladders) | **PASS (0 ASan/LSan/UBSan findings)** |
| `jamtis383-vectors` Rust unit tests | `cargo test --release -p jamtis383-vectors` | 4 test suites (generators `G`/`H`/`T`, Appendix B.2 named UUID, full Appendix C chain bit-for-bit, Janus + malformed negative checks) | **PASS (4/4)** |
| Workspace Clippy | `cargo clippy --workspace --all-targets -- -D warnings` | Both crates + binaries + tests | **PASS (0 warnings)** |
| Independent Python + OpenSSL cross-verifier | `python3 scripts/verify_jamtis_vectors.py` (Docker `fcmp384-verify:bookworm`, OpenSSL BLAKE2b + AES-192 + pure Python `int`) | Appendix C JSON + Deterministic Suite JSON (**2** wallets, **7** addresses across mainnet/stagenet/testnet & all UUID types, **6** enotes, **2** Janus attacks, **10** negative vectors) | **PASS (100% bit-for-bit match)** |

---

## 3. Findings & Spec Gaps

### A. Confirmed Implementation Bugs & Integration Hazards in `tevador/modarith` (`0a576c4`)

Full details and reproducers are saved in `./findings/FINDINGS_SUMMARY.md`, `./findings/repro_modarith_c_mul2_zero_oob.c`, and `./findings/repro_mul2_asan_output.txt`.

1. **Bug 1 — Stack-buffer-underflow (C) / Release panic (Rust) in `ecnmul2` when `e == 0 && f == 0`**:
   - Files: `weierstrass.c:559` (`ecnXXXmul2`, lines 545-569), `weierstrass.rs:538-540` (`ecnmul2`, lines 520-554) in `tevador/modarith@0a576c4`.
   - `while (w[i] == 0) i--;` lacks an `i > 0` guard. With all-zero scalars `e = 0, f = 0`, `w[0..392]` is all zero, causing:
     - C (Linux GCC 12.2 ASan + UBSan): `runtime error: index -1 out of bounds for type 'signed char [392]'` and `ERROR: AddressSanitizer: stack-buffer-underflow` reading 1 byte before `w[0]`.
     - Rust (`--release`): `usize` wrap to `usize::MAX` -> immediate index-out-of-bounds panic.
   - Fix: `while (i > 0 && w[i] == 0) i--;` / `while i > 0 && w[i] == 0 { i -= 1; }`.

2. **Bug 2 — Missing `return;` in `weierstrass.rs` `ecnaffine` corrupts point at infinity**:
   - File: `weierstrass.rs:287-297` (`ecnaffine`) in `tevador/modarith@0a576c4` (compare with `weierstrass.c:297-309`, which does `return;` at line 303).
   - Calling `ecnaffine(&mut P)` or `ecnget(&mut P, ...)` on infinity `(0, 1, 0)` falls through, sets `P.z = 1` and `P.y = 1 * modinv(0) = 0`, mutating `O` into `(0, 0, 1)` — which is NOT infinity (`ecnisinf(&P) == false`) and NOT on Helios-383 or Selene-383.
   - Fix: add `return;` inside `if modis0(&P.z) { ... }`.

3. **Integration Hazard 3 — `rfc7748.{c,rs}` M-383 clamping & 383-step loop incompatible with Jamtis-383**:
   - Files: `rfc7748.c:146-152,197`, `rfc7748.rs:119-125,181` in `tevador/modarith@0a576c4`.
   - `rfc7748` clamps bit 382 to `1` and loops `for (i = 382; i >= 0; i--)`. Jamtis-383 § 3.3.1 forbids clamping bit 382 and requires **384** ladder steps because `8 * l = 0x8000...363cb39d...8eb8 > 2^383`, so valid inverted scalars `8 * (d_1 * (8 * d_2)^-1 mod l)` can have bit 383 set.

4. **Integration Hazard 4 — `ecnset` silently reduces non-canonical `x >= p`**:
   - Files: `weierstrass.c:415-426` (`ecnXXXset`), `weierstrass.rs:396-406` (`ecnset`) in `tevador/modarith@0a576c4`.
   - `ecnset` imports `x` via `modimp` without checking `x < p`, silently accepting `x in [p, 2^383)` (e.g. `x = p + 1` decodes as `G`). Jamtis-383 § 3.3.2 requires strict rejection of `x >= p`, so Monero/Jamtis wrappers must enforce `x < p` before calling `ecnset`.

### B. Spec Evolution & Edge Cases Noted in Jamtis-383 (`specs/jamtis-383-snapshot.md`, rev `c4dfbb57`)

1. **Draft evolution vs MRL #170 comment #44 (`2026-12-15`)**:
   - MRL #170 comment #44 mentioned AES-128 and 3-byte view tags, whereas latest gist `c4dfbb57` (`2027-01-01`) uses **AES-192** (`specs/jamtis-383-snapshot.md:335`: *"application of the AES-192 permutation using the 24-byte secret key `s`"*) and **2-byte (16-bit) view tags** (`specs/jamtis-383-snapshot.md:639`: *"Jamtis uses a 16-bit view tag"*). Implementers reading #170 should make sure to code against the current gist revision.
2. **Negligible-probability zero-blinder / zero-key edge case in § 3.3.1 & § 6.1.1**:
   - `specs/jamtis-383-snapshot.md:305` defines division mod `l` as `8 * (d_1 * (8 * d_2)^-1 mod l)` without specifying behavior if `d_2 == 0 (mod l)` (probability `~2^-380`, since `KeyClampM` does not set bit 382). Implementations should return an explicit error rather than dividing by zero or producing a zero scalar via Fermat inversion `0^(l-2) = 0`.
3. **Non-canonical `D_2`/`D_3` in Jamtis addresses (§ 3.3.1 vs § 7.6-7.7)**:
   - `specs/jamtis-383-snapshot.md:284` states *"No point validation is performed when decoding"* for M-383 elements, while `specs/jamtis-383-snapshot.md:747` clarifies that `D_e` in `s_sr^ctx` uses *"the literal byte string included in the transaction, even if its encoding is non-canonical or the point has a torsion component."* Similarly, an address encoding `D_2` or `D_3` with bit 383 set or `u >= p` has a valid checksum (checksum binds literal bytes) and is accepted on decode, with the sender's ladder masking bit 383 and reducing `u mod p` (and aborting if `d_e * D_2 == 0` or `d_e * D_3 == 0`). Worth noting explicitly for address-equality comparisons (compare raw bytes or encoded strings, not reduced `u`).
4. **FilterAssist false-positive behavior under Janus attack**:
   - Under a Janus mix `(K_1^i, D_2^j, D_3^j, i')` of two addresses from the same wallet, `s_sr^1 = d_fp * D_e` matches `d_e * D_3^j`, so **FilterAssist** (`§ 8.2.1`) will match the view tag and forward the transaction to the higher tier, where full enote scan (`§ 8.1`) rejects it via the `s_sr^3` mismatch (`d_ab^i != d_ab^j`). This is consistent with § 8.2.1 ("The higher tier recomputes... and does not rely on the results of the FilterAssist scan") and is explicitly captured in our `janus_attacks` JSON vectors.

---

## 4. Ready-to-Share Summary for `monero-project/research-lab#170` (Local Draft — NOT Posted)

> **Independent Verification: Helios-383 / Selene-383 / M-383 Differential Fuzzing & Jamtis-383 Test Vectors**
>
> We built an independent verification suite cross-checking `tevador/modarith` (`0a576c4`, both 64-bit C and Rust codegen), a first-principles arbitrary-precision BigInt oracle, and `tevador`'s Jamtis-383 draft (`rev c4dfbb57`):
>
> - **Differential fuzzing (`GF(p)`, `GF(q)`, Helios-383, Selene-383, M-383)**: **1,100,000** 3-way differential ops (C `modarith` vs Rust `modarith` vs BigInt oracle) + boundary/attack battery (8-torsion, twist points, `u >= p`, 384-step Jamtis inverted keys `> 2^383`) — **0 math discrepancies**.
> - **Linux ASan + LSan + UBSan (`gcc -fsanitize=address,undefined -Wall -Wextra -Werror`)**: **65,000** iterations across all three curves — **0 findings** on guarded code.
> - **Two upstream bugs found in `tevador/modarith` (`0a576c4`)** (with minimal reproducers):
>   1. `weierstrass.c:559` / `weierstrass.rs:538-540` (`ecnmul2`): `while (w[i] == 0) i--;` lacks an `i > 0` check; passing `e = 0, f = 0` triggers a stack-buffer-underflow in C (confirmed via ASan + UBSan) and a release-mode OOB panic in Rust. Fix: `while (i > 0 && w[i] == 0) i--;`.
>   2. `weierstrass.rs:287-297` (`ecnaffine`): missing `return;` inside `if modis0(&P.z)` (present in `weierstrass.c:303`). Calling `ecnaffine`/`ecnget` on infinity `(0, 1, 0)` mutates it into the invalid off-curve point `(0, 0, 1)`.
> - **Two integration notes for Monero/Jamtis callers wrapping `modarith`**:
>   1. `rfc7748.{c,rs}` clamps bit 382 to 1 and runs 383 ladder steps; Jamtis-383 inverted keys `8*(d1*(8*d2)^-1 mod l)` can exceed `2^383` (`8*l > 2^383`) and require unclamped bit 382 + 384 steps (§ 3.3.1).
>   2. `ecnset` silently reduces `x >= p`; Jamtis-383 strict canonical decoding (§ 3.3.2) requires rejecting `x >= p` before calling `ecnset`.
> - **Jamtis-383 reference + JSON test vectors**: Implemented `rev c4dfbb57` (BLAKE2b `"Monero"`, RFC 9380 SSWU `H_p`, AES-192, 2-byte view tags, 247-char base58 + 128-bit checksum). Confirmed **100% bit-for-bit match** on all Appendix C vectors, emitted deterministic JSON suites (including mainnet/stagenet/testnet, all Appendix B UUID formats, hidden internal enotes, legacy migration `input_context`, Janus attacks, and 10 malformed/negative vectors), and cross-verified every vector independently in pure Python + OpenSSL.
