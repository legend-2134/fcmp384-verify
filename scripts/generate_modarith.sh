#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
UPSTREAM="${MODARITH_DIR:-$ROOT/upstream/modarith}"
OUT_C="$ROOT/curve-oracle-fuzz/generated/c"
OUT_RS="$ROOT/curve-oracle-fuzz/generated/rs"

if [ ! -d "$UPSTREAM" ]; then
  echo "Clone tevador/modarith@0a576c4 into $UPSTREAM (or set MODARITH_DIR) first." >&2
  exit 1
fi

mkdir -p "$OUT_C" "$OUT_RS"

echo "=== 1. Generate HELIOS383 C (unmodified tevador/modarith curve.py 64 HELIOS383) ==="
rm -rf /tmp/gen_h_c && cp -r "$UPSTREAM" /tmp/gen_h_c
(cd /tmp/gen_h_c && python3 curve.py 64 HELIOS383)
cp /tmp/gen_h_c/weierstrass.c "$OUT_C/weierstrass_helios383.c"
cp /tmp/gen_h_c/curve.h "$OUT_C/curve_helios383.h"
cp /tmp/gen_h_c/field.c "$OUT_C/field_p.c"
cp /tmp/gen_h_c/group.c "$OUT_C/group_q.c"

echo "=== 2. Generate HELIOS383 Rust (unmodified tevador/modarith curve_rust.py 64 HELIOS383) ==="
rm -rf /tmp/gen_h_rs && cp -r "$UPSTREAM" /tmp/gen_h_rs
(cd /tmp/gen_h_rs && python3 curve_rust.py 64 HELIOS383)
cp /tmp/gen_h_rs/weierstrass.rs "$OUT_RS/weierstrass_helios383.rs"
cp /tmp/gen_h_rs/field.rs "$OUT_RS/field_p.rs"
cp /tmp/gen_h_rs/group.rs "$OUT_RS/group_q.rs"

echo "=== 3. Generate M383 C & Rust (unmodified tevador/modarith pseudo.py / pseudo_rust.py 64 M383) ==="
rm -rf /tmp/gen_m && cp -r "$UPSTREAM" /tmp/gen_m
(cd /tmp/gen_m && (python3 pseudo.py 64 M383 || test $? -ge 3) && (python3 pseudo_rust.py 64 M383 || test $? -ge 3))
cp /tmp/gen_m/field.c "$OUT_C/field_m383.c"
cp /tmp/gen_m/field.rs "$OUT_RS/field_m383.rs"
cp "$UPSTREAM/rfc7748.c" "$OUT_C/rfc7748_upstream.c"
cp "$UPSTREAM/rfc7748.rs" "$OUT_RS/rfc7748_upstream.rs"

echo "=== 4. Generate SELENE383 C & Rust (via modarith monty/curve scripts with monero-curves-383.md params) ==="
rm -rf /tmp/gen_s && cp -r "$UPSTREAM" /tmp/gen_s
python3 - <<'PY'
selene_def = """
if curve=="SELENE383" :
    p=2**383-1808448902127852714856929094364657048653495778980745045745
    q=2**383-187
    cof=0
    A=-3
    prime_type=MONTY
    curve_type=WEIERSTRASS
    B=0x3395a9535f30e5b3bcc8f3711c301f0863ce8ffc0fd8f8baecf318df1a21fe0bf20f413e8251ec46e8d62e407ecd8710
    X=1
"""
for fn in ("/tmp/gen_s/curve.py", "/tmp/gen_s/curve_rust.py"):
    s = open(fn).read()
    assert 'if curve=="HELIOS383" :' in s
    s = s.replace('if curve=="HELIOS383" :', selene_def + '\nif curve=="HELIOS383" :', 1)
    open(fn, "w").write(s)

monty_def = """
if prime=="SELENE383" :
    p=2**383-1808448902127852714856929094364657048653495778980745045745
"""
for fn in ("/tmp/gen_s/monty.py", "/tmp/gen_s/monty_rust.py"):
    s = open(fn).read()
    assert 'if prime=="NIST256" :' in s
    s = s.replace('if prime=="NIST256" :', monty_def + '\nif prime=="NIST256" :', 1)
    open(fn, "w").write(s)
PY
cp -r /tmp/gen_s /tmp/gen_s_rs
(cd /tmp/gen_s && python3 curve.py 64 SELENE383)
cp /tmp/gen_s/weierstrass.c "$OUT_C/weierstrass_selene383.c"
cp /tmp/gen_s/curve.h "$OUT_C/curve_selene383.h"
cp /tmp/gen_s/field.c "$OUT_C/field_q.c"

(cd /tmp/gen_s_rs && python3 curve_rust.py 64 SELENE383)
cp /tmp/gen_s_rs/weierstrass.rs "$OUT_RS/weierstrass_selene383.rs"
cp /tmp/gen_s_rs/field.rs "$OUT_RS/field_q.rs"

rm -rf /tmp/gen_h_c /tmp/gen_h_rs /tmp/gen_m /tmp/gen_s /tmp/gen_s_rs
ls -la "$OUT_C" "$OUT_RS"
