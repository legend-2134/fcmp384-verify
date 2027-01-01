#!/usr/bin/env python3
"""
Independent Python cross-verifier for Jamtis-383 JSON test vectors.
Uses zero shared Rust/C code:
  - OpenSSL BLAKE2b via Python stdlib `hashlib.blake2b`
  - OpenSSL AES-192 via `cryptography.hazmat.primitives.ciphers`
  - Pure-Python arbitrary-precision `int` math for Helios-383, RFC 9380 SSWU, and M-383
  - Independent Monero chunked base58 encoder/decoder
"""

import hashlib
import json
import os
import sys
from cryptography.hazmat.primitives.ciphers import Cipher, algorithms, modes

# ===== Verbatim curve constants (monero-curves-383.md & jamtis-383-snapshot.md) =====
P = 2**383 - 187
Q = 2**383 - 1808448902127852714856929094364657048653495778980745045745
L = 2**380 + 166236275931373516105219794935542153308039234455761613271
A_W = (P - 3) % P
B_P = 0x31A22A46E82B5459D6DB167CB8FA8285635D87CFC0CD201A805E9DD0A902EEB5EA0CB6D3899E561F8EE3D981197A258B
A_M = 2065150
H2C_DST = b"Helios-383_XMD:BLAKE2b-512_SSWU_RO_"
B58_ALPHABET = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz"
B58_MAP = {c: i for i, c in enumerate(B58_ALPHABET)}


def h_b(b: int, *parts: bytes) -> bytes:
    h = hashlib.blake2b(digest_size=b, person=b"Monero")
    for part in parts:
        h.update(part)
    return h.digest()


def inv0(x: int, m: int = P) -> int:
    x %= m
    return 0 if x == 0 else pow(x, m - 2, m)


def is_qr(x: int, m: int = P) -> bool:
    x %= m
    return True if x == 0 else pow(x, (m - 1) // 2, m) == 1


def sqrt_p(x: int) -> int:
    x %= P
    if x == 0:
        return 0
    r = pow(x, (P + 3) // 8, P)
    if (r * r) % P == x:
        return r
    i = pow(2, (P - 1) // 4, P)
    r = (r * i) % P
    assert (r * r) % P == x
    return r


# ===== Helios-383 pure-Python affine arithmetic =====
def helios_add(p1, p2):
    if p1 is None:
        return p2
    if p2 is None:
        return p1
    x1, y1 = p1
    x2, y2 = p2
    if x1 == x2:
        if y1 != y2 or y1 == 0:
            return None
        lam = ((3 * x1 * x1 + A_W) * pow(2 * y1, P - 2, P)) % P
    else:
        lam = ((y2 - y1) * pow((x2 - x1) % P, P - 2, P)) % P
    x3 = (lam * lam - x1 - x2) % P
    y3 = (lam * (x1 - x3) - y1) % P
    return (x3, y3)


def helios_mul(k: int, pt):
    acc = None
    base = pt
    while k > 0:
        if k & 1:
            acc = helios_add(acc, base)
        base = helios_add(base, base)
        k >>= 1
    return acc


def helios_enc(pt) -> bytes:
    assert pt is not None
    x, y = pt
    out = bytearray(x.to_bytes(48, "little"))
    if y & 1:
        out[47] |= 0x80
    return bytes(out)


def helios_dec(b: bytes):
    assert len(b) == 48
    sign = (b[47] >> 7) & 1
    xb = bytearray(b)
    xb[47] &= 0x7F
    x = int.from_bytes(xb, "little")
    if x >= P:
        return None
    rhs = (pow(x, 3, P) + A_W * x + B_P) % P
    if not is_qr(rhs):
        return None
    y = sqrt_p(rhs)
    if (y & 1) != sign:
        y = (-y) % P
    return (x, y)


def map_sswu(u: int):
    z = 11
    u2 = (u * u) % P
    zu2 = (z * u2) % P
    tv1 = inv0((zu2 * zu2 + zu2) % P)
    if tv1 == 0:
        x1 = (B_P * inv0((z * A_W) % P)) % P
    else:
        x1 = ((-B_P) * inv0(A_W) * (1 + tv1)) % P
    gx1 = (pow(x1, 3, P) + A_W * x1 + B_P) % P
    x2 = (zu2 * x1) % P
    gx2 = (pow(x2, 3, P) + A_W * x2 + B_P) % P
    if is_qr(gx1):
        x, y = x1, sqrt_p(gx1)
    else:
        x, y = x2, sqrt_p(gx2)
    if (u & 1) != (y & 1):
        y = (-y) % P
    return (x, y)


def hash_to_curve(msg: bytes):
    dst_prime = H2C_DST + bytes([len(H2C_DST)])
    b0 = h_b(64, b"\x00" * 128, msg, (128).to_bytes(2, "big"), b"\x00", dst_prime)
    b1 = h_b(64, b0, b"\x01", dst_prime)
    b0_xor_b1 = bytes(x ^ y for x, y in zip(b0, b1))
    b2 = h_b(64, b0_xor_b1, b"\x02", dst_prime)
    u0 = int.from_bytes(b1, "big") % P
    u1 = int.from_bytes(b2, "big") % P
    return helios_add(map_sswu(u0), map_sswu(u1))


GEN_G = helios_dec(bytes.fromhex("01" + "00" * 47))
GEN_H = hash_to_curve(b"Monero Generator H")
GEN_T = hash_to_curve(b"Monero Generator T")


# ===== M-383 Jamtis 384-step Montgomery ladder =====
def key_clamp_m(b: bytes) -> bytes:
    x = bytearray(b)
    x[47] &= 0x7F
    x[0] &= 0xF8
    return bytes(x)


def key_derive_m(*parts: bytes) -> bytes:
    return key_clamp_m(h_b(48, *parts))


def key_derive_w(*parts: bytes) -> int:
    return int.from_bytes(h_b(48, *parts), "little") % Q


def m383_div(d1_le: bytes, d2_le: bytes) -> bytes:
    d1 = int.from_bytes(d1_le, "little")
    d2 = int.from_bytes(d2_le, "little")
    eight_d2 = (8 * d2) % L
    assert eight_d2 != 0
    res = 8 * ((d1 * pow(eight_d2, L - 2, L)) % L)
    return res.to_bytes(48, "little")


def m383_mul(k_le: bytes, u_le: bytes) -> bytes:
    k = int.from_bytes(k_le, "little") & (~7)
    ub = bytearray(u_le)
    ub[47] &= 0x7F
    u = int.from_bytes(ub, "little") % P
    x2, z2 = 1, 0
    x3, z3 = u, 1
    for i in range(383, -1, -1):
        bit = (k >> i) & 1
        if bit:
            x2, x3 = x3, x2
            z2, z3 = z3, z2
        x2_sq = (x2 * x2) % P
        z2_sq = (z2 * z2) % P
        x2z2 = (x2 * z2) % P
        nx2 = pow((x2_sq - z2_sq) % P, 2, P)
        nz2 = (4 * x2z2 * (x2_sq + A_M * x2z2 + z2_sq)) % P
        t1 = (x2 * x3 - z2 * z3) % P
        t2 = (x2 * z3 - z2 * x3) % P
        nx3 = (4 * t1 * t1) % P
        nz3 = (4 * u * t2 * t2) % P
        x2, z2, x3, z3 = nx2, nz2, nx3, nz3
        if bit:
            x2, x3 = x3, x2
            z2, z3 = z3, z2
    return ((x2 * inv0(z2)) % P).to_bytes(48, "little")


M383_BASE = (12).to_bytes(48, "little")


# ===== AES-192 & Monero Base58 =====
def aes192_enc(key: bytes, pt: bytes) -> bytes:
    enc = Cipher(algorithms.AES(key), modes.ECB()).encryptor()
    return enc.update(pt) + enc.finalize()


def aes192_dec(key: bytes, ct: bytes) -> bytes:
    dec = Cipher(algorithms.AES(key), modes.ECB()).decryptor()
    return dec.update(ct) + dec.finalize()


def b58_enc_8(data: bytes) -> str:
    assert len(data) % 8 == 0
    out = []
    for i in range(0, len(data), 8):
        v = int.from_bytes(data[i : i + 8], "big")
        chars = []
        for _ in range(11):
            v, r = divmod(v, 58)
            chars.append(B58_ALPHABET[r])
        assert v == 0
        out.append("".join(reversed(chars)))
    return "".join(out)


def b58_dec_8(s: str):
    if len(s) % 11 != 0:
        return None
    out = bytearray()
    for i in range(0, len(s), 11):
        v = 0
        for ch in s[i : i + 11]:
            if ch not in B58_MAP:
                return None
            v = v * 58 + B58_MAP[ch]
        if v >= 2**64:
            return None
        out.extend(v.to_bytes(8, "big"))
    return bytes(out)


def decode_address(s: str):
    if len(s) != 247 or not s.startswith("xmr1"):
        return None
    net = s[4]
    if net not in ("m", "s", "t"):
        return None
    cs = b58_dec_8(s[5:27])
    payload = b58_dec_8(s[27:247])
    if cs is None or payload is None:
        return None
    exp_cs = h_b(16, b"Jamtis address checksum", b"1", net.encode("ascii"), payload)
    if cs != exp_cs:
        return None
    k1 = payload[0:48]
    if helios_dec(k1) is None:
        return None
    return (net, k1, payload[48:96], payload[96:144], payload[144:160])


def derive_wallet(s_m: bytes):
    s_ps = h_b(32, b"Jamtis prove-spend secret", s_m)
    k_ps = key_derive_w(b"Jamtis prove-spend key", s_ps)
    s_vb = h_b(32, b"Jamtis view-balance secret", s_m)
    K_ps = helios_enc(helios_mul(k_ps, GEN_T))
    s_gp = h_b(32, b"Jamtis generate-image preimage secret", s_vb)
    k_gi = key_derive_w(b"Jamtis generate-image key", s_gp, K_ps)
    K_s = helios_enc(helios_add(helios_mul(k_gi, GEN_G), helios_dec(K_ps)))
    s_fa = h_b(32, b"Jamtis filter-assist secret", s_vb)
    s_fp = h_b(32, b"Jamtis filter-payments secret", s_fa)
    d_fp = key_derive_m(b"Jamtis filter-payments key", s_fp)
    s_vr = h_b(32, b"Jamtis view-received secret", s_vb)
    d_ur = key_derive_m(b"Jamtis unlock-received key", s_vr)
    s_ga = h_b(32, b"Jamtis generate-address secret", s_vr)
    s_ct = h_b(24, b"Jamtis cipher-tag secret", s_ga)
    D_ur = m383_mul(d_ur, M383_BASE)
    D_fp = m383_mul(d_fp, D_ur)
    return {
        "s_m": s_m, "s_ps": s_ps, "k_ps": k_ps, "s_vb": s_vb,
        "s_gp": s_gp, "k_gi": k_gi, "s_fa": s_fa, "s_fp": s_fp,
        "d_fp": d_fp, "s_vr": s_vr, "d_ur": d_ur, "s_ga": s_ga, "s_ct": s_ct,
        "pub_k_ps": K_ps, "pub_k_s": K_s, "pub_d_ur": D_ur, "pub_d_fp": D_fp,
    }


def derive_addr_blinders(w, j_bytes: bytes):
    s_ap1 = h_b(32, b"Jamtis address index preimage 1", w["s_ga"], j_bytes)
    s_ap2 = h_b(32, b"Jamtis address index preimage 2", s_ap1, j_bytes, w["pub_k_s"], w["pub_d_ur"], w["pub_d_fp"])
    k_ab = key_derive_w(b"Jamtis address K blinder", s_ap2, w["pub_k_s"])
    d_ab = key_derive_m(b"Jamtis address D inverse blinder", s_ap2, w["pub_d_ur"], w["pub_d_fp"])
    return s_ap1, s_ap2, k_ab, d_ab


def check_wallet(wv):
    w = derive_wallet(bytes.fromhex(wv["s_m"]))
    for k in ("s_ps", "s_vb", "s_gp", "s_fa", "s_fp", "d_fp", "s_vr", "d_ur", "s_ga", "s_ct", "pub_k_ps", "pub_k_s", "pub_d_ur", "pub_d_fp"):
        assert w[k].hex() == wv[k], f"wallet {wv['label']} mismatch on {k}"
    assert w["k_ps"].to_bytes(48, "little").hex() == wv["k_ps"]
    assert w["k_gi"].to_bytes(48, "little").hex() == wv["k_gi"]
    return w


def check_address(av, wallets_by_label):
    w = wallets_by_label[av["wallet"]]
    j_bytes = bytes.fromhex(av["j_hex"])
    s_ap1, s_ap2, k_ab, d_ab = derive_addr_blinders(w, j_bytes)
    assert s_ap1.hex() == av["s_ap1"]
    assert s_ap2.hex() == av["s_ap2"]
    assert k_ab.to_bytes(48, "little").hex() == av["k_ab"]
    assert d_ab.hex() == av["d_ab"]
    k1 = helios_enc(helios_mul(k_ab, helios_dec(w["pub_k_s"])))
    inv_d_ab = m383_div((1).to_bytes(48, "little"), d_ab)
    d2 = m383_mul(inv_d_ab, w["pub_d_ur"])
    d3 = m383_mul(inv_d_ab, w["pub_d_fp"])
    j_tag = aes192_enc(w["s_ct"], j_bytes)
    assert k1.hex() == av["k1"]
    assert d2.hex() == av["d2"]
    assert d3.hex() == av["d3"]
    assert j_tag.hex() == av["j_tag"]
    net_c = {"mainnet": "m", "stagenet": "s", "testnet": "t"}[av["network"]]
    payload = k1 + d2 + d3 + j_tag
    cs = h_b(16, b"Jamtis address checksum", b"1", net_c.encode("ascii"), payload)
    assert cs.hex() == av["checksum_hex"]
    encoded = "xmr1" + net_c + b58_enc_8(cs) + b58_enc_8(payload)
    assert encoded == av["encoded"]
    assert encoded[:30] == av["visual_prefix"]
    assert decode_address(encoded) == (net_c, k1, d2, d3, j_tag)


def scan_enote_py(w, mode, is_cb, k_o, vt, c_a, j_tag_enc, a_enc, cb_amount, d_e, ctx, check_vt):
    if helios_dec(k_o) is None:
        return None
    if not is_cb and helios_dec(c_a) is None:
        return None
    if mode == "external":
        sr1 = m383_mul(w["d_fp"], d_e)
        if sr1 == b"\x00" * 48:
            return None
        sr2 = sr1
    elif mode == "internal_payment":
        sr1, sr2, sr3 = w["s_fp"], w["s_vr"], w["s_vr"]
    elif mode == "internal_change":
        sr1, sr2, sr3 = w["s_fa"], w["s_vb"], w["s_vb"]
    else:
        raise ValueError(mode)

    if check_vt:
        vt_p = h_b(2, b"Jamtis view tag", sr1, ctx, k_o)
        if vt_p != vt:
            return None
    mj = h_b(16, b"Jamtis encryption mask j'", sr2, ctx, k_o)
    j_tag = bytes(x ^ y for x, y in zip(j_tag_enc, mj))
    j_bytes = aes192_dec(w["s_ct"], j_tag)
    _, _, k_ab, d_ab = derive_addr_blinders(w, j_bytes)
    k1_pt = helios_mul(k_ab, helios_dec(w["pub_k_s"]))
    k1 = helios_enc(k1_pt)
    if mode == "external":
        ratio = m383_div(d_ab, w["d_ur"])
        sr3 = m383_mul(ratio, d_e)
    sr_ctx = h_b(32, b"Jamtis sender-receiver secret", sr1, sr3, d_e, ctx)

    if is_cb:
        amt = cb_amount
        ca_p = helios_enc(helios_add(GEN_G, helios_mul(amt, GEN_H)))
        k_a = None
    else:
        ma = h_b(8, b"Jamtis encryption mask a", sr_ctx, k_o)
        amt = int.from_bytes(bytes(x ^ y for x, y in zip(a_enc, ma)), "little")
        k_a = key_derive_w(b"Jamtis commitment mask", sr_ctx, amt.to_bytes(8, "little"), k1)
        ca_p = helios_enc(helios_add(helios_mul(k_a, GEN_G), helios_mul(amt, GEN_H)))
        if ca_p != c_a:
            return None

    k_g_o = key_derive_w(b"Jamtis key extension G", sr_ctx, ca_p, k1)
    k_t_o = key_derive_w(b"Jamtis key extension T", sr_ctx, ca_p, k1)
    ko_p = helios_enc(helios_add(helios_add(k1_pt, helios_mul(k_g_o, GEN_G)), helios_mul(k_t_o, GEN_T)))
    if ko_p != k_o:
        return None
    k_g = (k_ab * w["k_gi"] + k_g_o) % Q
    k_t = (k_ab * w["k_ps"] + k_t_o) % Q
    # Completeness check: k_g*G + k_t*T == K_o
    assert helios_enc(helios_add(helios_mul(k_g, GEN_G), helios_mul(k_t, GEN_T))) == k_o
    ki = helios_enc(helios_mul(k_g, hash_to_curve(b"Key image base" + k_o)))
    return {
        "j_bytes": j_bytes, "amount": amt, "sr1": sr1, "sr2": sr2, "sr3": sr3,
        "sr_ctx": sr_ctx, "k_a": k_a, "k_g_o": k_g_o, "k_t_o": k_t_o,
        "k_g": k_g, "k_t": k_t, "key_image": ki,
    }


def main():
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    vdir = os.path.join(root, "vectors")

    # 1. Verify Appendix C official JSON
    with open(os.path.join(vdir, "jamtis383_appendix_c_official.json")) as f:
        ac = json.load(f)
    assert ac["curve_generators"]["G"] == helios_enc(GEN_G).hex()
    assert ac["curve_generators"]["H"] == helios_enc(GEN_H).hex()
    assert ac["curve_generators"]["T"] == helios_enc(GEN_T).hex()
    w_ac = {"appendix_c_alice": check_wallet(ac["alice_wallet"])}
    check_address(ac["alice_default_address"], w_ac)
    check_address(ac["alice_random_address"], w_ac)
    cb = ac["coinbase_enote"]
    cb_rec = scan_enote_py(
        w_ac["appendix_c_alice"], "external", True,
        bytes.fromhex(cb["k_o"]), bytes.fromhex(cb["vt"]), None,
        bytes.fromhex(cb["j_tag_enc"]), None, cb["amount"],
        bytes.fromhex(cb["d_e_public"]), bytes.fromhex(cb["input_context"]), True,
    )
    assert cb_rec is not None and cb_rec["key_image"].hex() == cb["key_image"]
    print("[PASS] Verified jamtis383_appendix_c_official.json independently in pure Python + OpenSSL!")

    # 2. Verify full deterministic suite JSON
    with open(os.path.join(vdir, "jamtis383_deterministic_suite.json")) as f:
        suite = json.load(f)

    wallets = {}
    for wv in suite["wallets"]:
        # Also re-derive seed from SHA-256 label!
        label_str = wv["seed_derivation"].split('"')[1]
        assert hashlib.sha256(label_str.encode("ascii")).hexdigest() == wv["s_m"]
        wallets[wv["label"]] = check_wallet(wv)
    print(f"[PASS] Verified {len(wallets)} wallet hierarchies independently")

    for av in suite["addresses"]:
        check_address(av, wallets)
    print(f"[PASS] Verified {len(suite['addresses'])} addresses (all networks & UUID types) independently")

    for ev in suite["enotes"]:
        w = wallets[ev["recipient_wallet"]]
        rec = scan_enote_py(
            w,
            ev["mode"],
            ev["is_coinbase"],
            bytes.fromhex(ev["k_o"]),
            bytes.fromhex(ev["vt"]),
            bytes.fromhex(ev["c_a"]) if ev["c_a"] else None,
            bytes.fromhex(ev["j_tag_enc"]),
            bytes.fromhex(ev["a_enc"]) if ev["a_enc"] else None,
            ev["amount"] if ev["is_coinbase"] else None,
            bytes.fromhex(ev["d_e_public"]),
            bytes.fromhex(ev["input_context"]),
            not ev["hidden_vt"],
        )
        assert rec is not None, f"enote {ev['label']} failed independent Python scan!"
        assert rec["j_bytes"].hex() == ev["recipient_j_hex"]
        assert rec["amount"] == ev["amount"]
        assert rec["sr1"].hex() == ev["s_sr1"]
        assert rec["sr2"].hex() == ev["s_sr2"]
        assert rec["sr3"].hex() == ev["s_sr3"]
        assert rec["sr_ctx"].hex() == ev["s_sr_ctx"]
        if ev["k_a"] is not None:
            assert rec["k_a"].to_bytes(48, "little").hex() == ev["k_a"]
        assert rec["k_g_o"].to_bytes(48, "little").hex() == ev["k_g_o"]
        assert rec["k_t_o"].to_bytes(48, "little").hex() == ev["k_t_o"]
        assert rec["k_g"].to_bytes(48, "little").hex() == ev["recovered_k_g"]
        assert rec["k_t"].to_bytes(48, "little").hex() == ev["recovered_k_t"]
        assert rec["key_image"].hex() == ev["key_image"]
    print(f"[PASS] Verified {len(suite['enotes'])} enotes (coinbase/external/internal/hidden/migration) independently")

    for jv in suite["janus_attacks"]:
        w = wallets[jv["wallet"]]
        # Verify view tag matches (FilterAssist)
        sr1 = m383_mul(w["d_fp"], bytes.fromhex(jv["d_e_public"]))
        vt_p = h_b(2, b"Jamtis view tag", sr1, bytes.fromhex(jv["input_context"]), bytes.fromhex(jv["k_o"]))
        assert (vt_p.hex() == jv["vt"]) == jv["filter_assist_view_tag_matches"]
        # Verify full scan REJECTS!
        rec = scan_enote_py(
            w, "external", False,
            bytes.fromhex(jv["k_o"]), bytes.fromhex(jv["vt"]),
            bytes.fromhex(jv["c_a"]), bytes.fromhex(jv["j_tag_enc"]),
            bytes.fromhex(jv["a_enc"]), None,
            bytes.fromhex(jv["d_e_public"]), bytes.fromhex(jv["input_context"]), False,
        )
        assert rec is None and jv["full_scan_accepted"] is False
    print(f"[PASS] Verified {len(suite['janus_attacks'])} Janus attack vectors independently rejected")

    for nv in suite["negative_vectors"]:
        if nv["category"] == "address_decode":
            assert decode_address(nv["encoded_address"]) is None, f"negative vector {nv['label']} unexpectedly decoded!"
        elif nv["category"] == "sender_abort":
            dec = decode_address(nv["encoded_address"])
            assert dec is not None
            _, _, d2, d3, _ = dec
            de_test = key_clamp_m(b"\x42" * 48)
            assert m383_mul(de_test, d2) == b"\x00" * 48 or m383_mul(de_test, d3) == b"\x00" * 48
    print(f"[PASS] Verified {len(suite['negative_vectors'])} negative / malformed vectors independently rejected")
    print("=== INDEPENDENT PYTHON + OPENSSL CROSS-VERIFICATION PASSED 100% ===")


if __name__ == "__main__":
    main()
