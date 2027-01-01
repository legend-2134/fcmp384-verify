# Confirmed Implementation Findings in `tevador/modarith` (`0a576c4`)

All findings below are verified against our first-principles BigInt oracle (`curve-oracle-fuzz/src/oracle.rs`) and/or Linux GCC 12.2 ASan + UBSan.

---

## Finding 1 (Memory Safety / Crash): Stack-Buffer-Underflow in `weierstrass.c` & Release Panic in `weierstrass.rs` (`ecnmul2` with `e == 0 && f == 0`)

- **Upstream Locations**:
  - `weierstrass.c:559` (`ecnXXXmul2`, lines 545-569) in `tevador/modarith@0a576c4`
  - `weierstrass.rs:538-540` (`ecnmul2`, lines 520-554) in `tevador/modarith@0a576c4`
- **Root Cause**:
  ```c
  i = 8*Nbytes + 7;
  while (w[i] == 0) i--; // missing `i > 0` bound!
  ```
  When both scalars `e` and `f` are all-zero (`0x00 * 48`), every element of `w[0..392]` is `0`.
  - In C: `i` decrements past `0` to `-1`, triggering UBSan (`index -1 out of bounds for type 'signed char [392]'`) and ASan (`stack-buffer-underflow` read before `w[0]`). If stack bytes below `w` happen to be non-zero, `ecnmul2` also computes garbage points instead of infinity.
  - In Rust (even in `--release`): `i: usize` wraps to `usize::MAX`, panicking on `w[usize::MAX]` index-out-of-bounds.
- **Exact Reproducers**:
  - C + ASan/UBSan: `findings/repro_modarith_c_mul2_zero_oob.c` (raw output captured in `findings/repro_mul2_asan_output.txt`)
  - Rust: `cargo test --release -p curve-oracle-fuzz prove_modarith_rs_ecnmul2_zero_scalars_panics`
- **Fix**: Change loop guard to `while (i > 0 && w[i] == 0) i--;` (and `while i > 0 && w[i] == 0 { i -= 1; }` in Rust).

---

## Finding 2 (Correctness): Missing `return;` in `weierstrass.rs` `ecnaffine` Corrupts Point at Infinity

- **Upstream Location**: `weierstrass.rs:287-297` (`ecnaffine`) in `tevador/modarith@0a576c4`
- **Root Cause**: Unlike `weierstrass.c:297-309` (which executes `return;` at line 303 inside `if (modis0(P->z))`), `weierstrass.rs:289-292` omits `return;`:
  ```rust
  if modis0(&P.z) {
      modzer(&mut P.x);
      modone(&mut P.y);
      // MISSING `return;`!
  }
  modcpy(&P.z, &mut i); modinv(None, &mut i); // i = 0
  modone(&mut P.z);                           // P.z = 1
  modmul(&i, &mut P.x);                       // P.x = 0
  modmul(&i, &mut P.y);                       // P.y = 0 (NOT 1!)
  ```
  Calling `ecnaffine(&mut P)` or `ecnget(&mut P, ...)` on infinity `(0, 1, 0)` silently mutates `P` into `(0, 0, 1)` — which is **not** infinity (`ecnisinf(&P) == false`) and **not** on Helios-383 or Selene-383 (since `b_p` and `b_q` are non-squares). Subsequent additions with this corrupted point produce silent wrong results.
- **Exact Reproducer**:
  - Rust: `cargo test --release -p curve-oracle-fuzz prove_modarith_rs_ecnaffine_infinity_corruption_bug`
- **Fix**: Add `return;` inside `if modis0(&P.z) { ... }`.

---

## Finding 3 (Protocol Integration Hazard): `rfc7748.{c,rs}` M-383 Clamping & 383-Step Loop Incompatible with Jamtis-383 Inverted Keys

- **Upstream Locations**:
  - `rfc7748.c:146-152, 197` in `tevador/modarith@0a576c4`
  - `rfc7748.rs:119-125, 181` in `tevador/modarith@0a576c4`
- **Root Cause**:
  1. `clamp()` forces bit 382 to `1` (`bk[47] |= 0x40`), whereas Jamtis-383 § 3.3.1 explicitly forbids setting bit 382 (`KeyClampM` only clears bit 383 and bits 0..2).
  2. The Montgomery ladder runs `for (i = Nbits - 1; i >= 0; i--)` (`383` steps, ignoring bit 383). Because M-383 subgroup order is `l = 2^380 + 166236275931373516105219794935542153308039234455761613271`, `8 * l = 0x800000000000000000000000000000000000000000000000363cb39d61b5d373d192bb7bd8d924f235de112df4838eb8 > 2^383` (384 bits!). An inverted Jamtis scalar `8 * (d_1 * (8 * d_2)^-1 mod l)` can have bit 383 set, requiring **384 ladder steps** as mandated by Jamtis-383 § 3.3.1.
- **Exact Reproducer**:
  - `cargo test --release -p curve-oracle-fuzz m383_attacks_and_jamtis_384_step_inverted_key` constructs an exact 384-bit inverted scalar `ratio = 8 * (l - 1)` (bit 383 = 1) where the 384-step Jamtis ladder matches the BigInt oracle and `8 * B` (`-8 * B` has the same x-coordinate), while `rfc7748` returns an unrelated point.

---

## Finding 4 (Protocol Integration Hazard): `ecnset` Silently Reduces Non-Canonical `x >= p`

- **Upstream Locations**: `weierstrass.c:415-426` (`ecnXXXset`), `weierstrass.rs:396-406` (`ecnset`) in `tevador/modarith@0a576c4`
- **Root Cause**: `ecnset` passes raw big-endian bytes straight to `modimp` without checking `x < p` (or `x < q` for Selene-383). Non-canonical encodings in `[p, 2^383)` (e.g., `x = p + 1` which reduces to `x = 1 = G.x`) are silently accepted instead of rejected.
- **Impact**: Jamtis-383 § 3.3.2 requires strict canonical decoding (`x in [0, p)`). Any Monero/Jamtis caller wrapping `modarith` MUST enforce canonical range checking `x < p` before calling `ecnset` (enforced in `curve_oracle_fuzz::verified_curves::HeliosPoint::from_compressed_le`).
