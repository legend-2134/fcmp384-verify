# fcmp384-verify

> **Disclosure:** Built with coding-agent assistance (**Google Antigravity / Gemini**). All math checks, bug reproducers, and Jamtis-383 test vectors are independently verified via a first-principles `num-bigint` oracle, pure Python + OpenSSL (`scripts/verify_jamtis_vectors.py`), and Linux GCC 12.2 ASan + LSan + UBSan.

Standalone differential fuzzing harness for Monero's proposed 383-bit elliptic curves (**Helios-383**, **Selene-383**, **M-383**) and canonical JSON test-vector suite for the **Jamtis-383** addressing protocol draft.

## Upstream Revisions Verified

| Artifact | Source | Exact SHA / Revision |
|---|---|---|
| `tevador/modarith` | `https://github.com/tevador/modarith` | `0a576c4f14796a852fd61a5e4451f7ca241dc950` |
| New elliptic curves for Monero | `https://gist.github.com/tevador/78a590c417eb40005f2264957035363a` | `ee57d8931a726ba3d3e790d1e4bf46516fd8f1c5` (`2026-12-18`) |
| Jamtis-383 specification | `https://gist.github.com/tevador/8fc1e47ef9bce264a614fad71e335801` | `c4dfbb57a337253b42d0bb8ac27e315f74774c97` (`2027-01-01`, snapshot in `specs/jamtis-383-snapshot.md`) |

## Quick Reproduce

1. **Run unit tests + 1,100,000-case 3-way differential fuzzer** (`modarith` C vs `modarith` Rust vs first-principles BigInt oracle):
   ```sh
   cargo test --workspace --release && cargo run --release -p curve-oracle-fuzz --bin diff_fuzz
   ```
2. **Reproduce both confirmed `tevador/modarith@0a576c4` bugs** (C ASan/UBSan `ecnmul2(0,0)` stack-buffer-underflow + Rust `ecnaffine` infinity corruption):
   ```sh
   gcc -std=c11 -O1 -g -fno-omit-frame-pointer -fsanitize=address,undefined -Wall -Wextra -Werror \
     -Icurve-oracle-fuzz/csrc -Icurve-oracle-fuzz/csrc/inc_helios \
     findings/repro_modarith_c_mul2_zero_oob.c curve-oracle-fuzz/csrc/helios383_c.c -o /tmp/repro_mul2_oob && /tmp/repro_mul2_oob
   cargo run --release -p curve-oracle-fuzz --example repro_ecnaffine_inf
   ```
3. **Independently cross-verify all Jamtis-383 JSON test vectors in Python + OpenSSL** (zero shared Rust/C code; requires `python3-cryptography`):
   ```sh
   python3 scripts/verify_jamtis_vectors.py
   ```

*(To also run the 65,000-iteration C ASan+LSan+UBSan fuzzer: compile `curve-oracle-fuzz/csrc/{asan_fuzz.c,helios383_c.c,selene383_c.c}` with `-fsanitize=address,undefined -Wall -Wextra -Werror` or use `docker/Dockerfile`.)*

## Summary of Findings & Deliverables

### 1. Confirmed Bugs in `tevador/modarith@0a576c4` (Template Source Files)

| # | Upstream Template Location | Issue | Reproducer |
|---|---|---|---|
| 1 | `weierstrass.c:559` (`ecnXXXmul2`), `weierstrass.rs:538-540` (`ecnmul2`) | `while (w[i]==0) i--;` lacks an `i > 0` guard. With `e = 0, f = 0`, reads `w[-1]` (C ASan/UBSan stack-buffer-underflow) and panics in `--release` Rust (`usize` wrap). Fix: `while (i > 0 && w[i] == 0) i--;`. | `findings/repro_modarith_c_mul2_zero_oob.c` (captured trace in `findings/repro_mul2_asan_output.txt`), `prove_modarith_rs_ecnmul2_zero_scalars_panics` |
| 2 | `weierstrass.rs:287-297` (`ecnaffine`) | Missing `return;` inside `if modis0(&P.z)` (present in `weierstrass.c:303`). Calling `ecnaffine` or `ecnget` on infinity `(0, 1, 0)` silently mutates it into off-curve `(0, 0, 1)` with `ecnisinf == false`. | `cargo run --release -p curve-oracle-fuzz --example repro_ecnaffine_inf` |

### 2. Integration Hazards for Monero / Jamtis-383 Callers Wrapping `modarith`

| # | Upstream Template Location | Hazard |
|---|---|---|
| 3 | `rfc7748.c:146-152,197`, `rfc7748.rs:119-125,181` | `clamp()` sets bit 382 = 1 and the ladder loops 383 steps. Jamtis-383 section 3.3.1 forbids setting bit 382 and requires **384 steps** because `8 * l > 2^383`, so inverted keys `8*(d1*(8*d2)^-1 mod l)` can have bit 383 set. |
| 4 | `weierstrass.c:415-426` (`ecnXXXset`), `weierstrass.rs:396-406` (`ecnset`) | Silently reduces non-canonical `x >= p` via `modimp`. Jamtis-383 section 3.3.2 requires rejecting `x >= p` before decoding. |

### 3. Jamtis-383 Reference & JSON Test Vectors (`vectors/`)

| File | Contents |
|---|---|
| `vectors/jamtis383_appendix_c_official.json` | Exact bit-for-bit reproduction of `tevador`'s Appendix C vectors (Alice keys, default & random 247-char addresses, coinbase enote & key image) |
| `vectors/jamtis383_deterministic_suite.json` | Deterministic SHA-256-seeded suite: 2 wallet hierarchies, 7 addresses (mainnet/stagenet/testnet + Default/Named/UUIDv4/Accounted/Unrecognized), 6 enotes (coinbase, external, internal, hidden internal change, legacy migration), 2 Janus-attack rejection vectors, and 10 malformed/negative address & sender-abort vectors |

See [REPORT.md](REPORT.md) and [findings/FINDINGS_SUMMARY.md](findings/FINDINGS_SUMMARY.md) for full test counts, spec notes, and details.
