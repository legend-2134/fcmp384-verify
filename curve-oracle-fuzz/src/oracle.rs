//! First-principles arbitrary-precision BigInt reference oracle for Helios-383, Selene-383,
//! and M-383. Shares zero code with `modarith` C or Rust implementations.
//!
//! All constants are taken verbatim from `specs/monero-curves-383.md` and `specs/jamtis-383-snapshot.md`.

use num_bigint::BigUint;
use num_traits::{One, Zero};

pub const P_HEX: &str =
    "7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff45";
pub const Q_HEX: &str =
    "7fffffffffffffffffffffffffffffffffffffffffffffffb63ee99829cad5ad95c413bf422c18410871b8078482190f";
pub const L_HEX: &str =
    "010000000000000000000000000000000000000000000000006c79673ac36ba6e7a32576f7b1b249e46bbc225be9071d7";

pub const HELIOS_B_HEX: &str =
    "31a22a46e82b5459d6db167cb8fa8285635d87cfc0cd201a805e9dd0a902eeb5ea0cb6d3899e561f8ee3d981197a258b";
pub const SELENE_B_HEX: &str =
    "3395a9535f30e5b3bcc8f3711c301f0863ce8ffc0fd8f8baecf318df1a21fe0bf20f413e8251ec46e8d62e407ecd8710";

pub const M383_A: u64 = 2_065_150;
pub const M383_GEN_U: u64 = 12;

pub fn big_from_hex(h: &str) -> BigUint {
    let mut s = h.to_string();
    if s.len() % 2 == 1 {
        s.insert(0, '0');
    }
    BigUint::from_bytes_be(&hex::decode(s).expect("valid hex"))
}

pub fn big_to_be48(x: &BigUint) -> [u8; 48] {
    let bytes = x.to_bytes_be();
    assert!(bytes.len() <= 48, "BigUint exceeds 48 bytes");
    let mut out = [0u8; 48];
    out[48 - bytes.len()..].copy_from_slice(&bytes);
    out
}

pub fn big_to_le48(x: &BigUint) -> [u8; 48] {
    let bytes = x.to_bytes_le();
    assert!(bytes.len() <= 48, "BigUint exceeds 48 bytes");
    let mut out = [0u8; 48];
    out[..bytes.len()].copy_from_slice(&bytes);
    out
}

pub fn prime_p() -> BigUint {
    big_from_hex(P_HEX)
}

pub fn prime_q() -> BigUint {
    big_from_hex(Q_HEX)
}

pub fn prime_l() -> BigUint {
    big_from_hex(L_HEX)
}

pub fn mod_add(a: &BigUint, b: &BigUint, m: &BigUint) -> BigUint {
    (a + b) % m
}

pub fn mod_sub(a: &BigUint, b: &BigUint, m: &BigUint) -> BigUint {
    let a = a % m;
    let b = b % m;
    if a >= b {
        a - b
    } else {
        m - (b - a)
    }
}

pub fn mod_neg(a: &BigUint, m: &BigUint) -> BigUint {
    let a = a % m;
    if a.is_zero() {
        BigUint::zero()
    } else {
        m - a
    }
}

pub fn mod_mul(a: &BigUint, b: &BigUint, m: &BigUint) -> BigUint {
    (a * b) % m
}

pub fn mod_sqr(a: &BigUint, m: &BigUint) -> BigUint {
    (a * a) % m
}

/// Multiplicative inverse mod prime `m` via Fermat's little theorem; returns 0 for input 0.
pub fn mod_inv(a: &BigUint, m: &BigUint) -> BigUint {
    let a = a % m;
    if a.is_zero() {
        BigUint::zero()
    } else {
        a.modpow(&(m - 2u32), m)
    }
}

/// True iff `a` is a quadratic residue mod prime `m` (including 0).
pub fn mod_is_qr(a: &BigUint, m: &BigUint) -> bool {
    let a = a % m;
    if a.is_zero() {
        return true;
    }
    let exp = (m - 1u32) >> 1;
    a.modpow(&exp, m) == BigUint::one()
}

/// Exact square root mod prime `m` supporting `m = 3 mod 4` and `m = 5 mod 8`.
pub fn mod_sqrt(a: &BigUint, m: &BigUint) -> Option<BigUint> {
    let a = a % m;
    if a.is_zero() {
        return Some(BigUint::zero());
    }
    if !mod_is_qr(&a, m) {
        return None;
    }
    let rem8: u32 = (&a.modpow(&BigUint::zero(), m) + (m % 8u32) - 1u32)
        .try_into()
        .unwrap();
    if rem8 == 3 || rem8 == 7 {
        let exp = (m + 1u32) >> 2;
        let r = a.modpow(&exp, m);
        debug_assert_eq!(mod_sqr(&r, m), a);
        Some(r)
    } else if rem8 == 5 {
        let exp = (m + 3u32) >> 3;
        let r = a.modpow(&exp, m);
        if mod_sqr(&r, m) == a {
            Some(r)
        } else {
            let i = BigUint::from(2u32).modpow(&((m - 1u32) >> 2), m);
            let r2 = mod_mul(&r, &i, m);
            debug_assert_eq!(mod_sqr(&r2, m), a);
            Some(r2)
        }
    } else {
        panic!("unsupported prime mod 8 = {rem8}");
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AffinePoint {
    Infinity,
    Point(BigUint, BigUint),
}

#[derive(Clone, Debug)]
pub struct ShortWeierstrass {
    pub p: BigUint,
    pub a: BigUint, // p - 3
    pub b: BigUint,
    pub order: BigUint,
    pub gx: BigUint,
    pub gy: BigUint,
}

impl ShortWeierstrass {
    pub fn helios383() -> Self {
        let p = prime_p();
        let q = prime_q();
        let a = &p - 3u32;
        let b = big_from_hex(HELIOS_B_HEX);
        let gx = BigUint::one();
        let rhs = (BigUint::one() + &a + &b) % &p;
        let mut gy = mod_sqrt(&rhs, &p).expect("G on Helios-383");
        if gy.bit(0) {
            gy = &p - gy;
        }
        Self {
            p,
            a,
            b,
            order: q,
            gx,
            gy,
        }
    }

    pub fn selene383() -> Self {
        let p = prime_q();
        let order = prime_p();
        let a = &p - 3u32;
        let b = big_from_hex(SELENE_B_HEX);
        let gx = BigUint::one();
        let rhs = (BigUint::one() + &a + &b) % &p;
        let mut gy = mod_sqrt(&rhs, &p).expect("G on Selene-383");
        if gy.bit(0) {
            gy = &p - gy;
        }
        Self {
            p,
            a,
            b,
            order,
            gx,
            gy,
        }
    }

    pub fn generator(&self) -> AffinePoint {
        AffinePoint::Point(self.gx.clone(), self.gy.clone())
    }

    pub fn is_on_curve(&self, pt: &AffinePoint) -> bool {
        match pt {
            AffinePoint::Infinity => true,
            AffinePoint::Point(x, y) => {
                if x >= &self.p || y >= &self.p {
                    return false;
                }
                let lhs = mod_sqr(y, &self.p);
                let x2 = mod_sqr(x, &self.p);
                let x3 = mod_mul(&x2, x, &self.p);
                let ax = mod_mul(&self.a, x, &self.p);
                let rhs = mod_add(&mod_add(&x3, &ax, &self.p), &self.b, &self.p);
                lhs == rhs
            }
        }
    }

    pub fn neg(&self, pt: &AffinePoint) -> AffinePoint {
        match pt {
            AffinePoint::Infinity => AffinePoint::Infinity,
            AffinePoint::Point(x, y) => AffinePoint::Point(x.clone(), mod_neg(y, &self.p)),
        }
    }

    pub fn dbl(&self, pt: &AffinePoint) -> AffinePoint {
        match pt {
            AffinePoint::Infinity => AffinePoint::Infinity,
            AffinePoint::Point(x, y) => {
                if y.is_zero() {
                    return AffinePoint::Infinity;
                }
                // lambda = (3*x^2 + a) / (2*y)
                let num = mod_add(
                    &mod_mul(&BigUint::from(3u32), &mod_sqr(x, &self.p), &self.p),
                    &self.a,
                    &self.p,
                );
                let den = mod_mul(&BigUint::from(2u32), y, &self.p);
                let lam = mod_mul(&num, &mod_inv(&den, &self.p), &self.p);
                let x3 = mod_sub(
                    &mod_sqr(&lam, &self.p),
                    &mod_mul(&BigUint::from(2u32), x, &self.p),
                    &self.p,
                );
                let y3 = mod_sub(&mod_mul(&lam, &mod_sub(x, &x3, &self.p), &self.p), y, &self.p);
                AffinePoint::Point(x3, y3)
            }
        }
    }

    pub fn add(&self, p1: &AffinePoint, p2: &AffinePoint) -> AffinePoint {
        match (p1, p2) {
            (AffinePoint::Infinity, q) => q.clone(),
            (p, AffinePoint::Infinity) => p.clone(),
            (AffinePoint::Point(x1, y1), AffinePoint::Point(x2, y2)) => {
                if x1 == x2 {
                    if y1 == y2 {
                        self.dbl(p1)
                    } else {
                        AffinePoint::Infinity
                    }
                } else {
                    let num = mod_sub(y2, y1, &self.p);
                    let den = mod_sub(x2, x1, &self.p);
                    let lam = mod_mul(&num, &mod_inv(&den, &self.p), &self.p);
                    let x3 = mod_sub(
                        &mod_sub(&mod_sqr(&lam, &self.p), x1, &self.p),
                        x2,
                        &self.p,
                    );
                    let y3 = mod_sub(
                        &mod_mul(&lam, &mod_sub(x1, &x3, &self.p), &self.p),
                        y1,
                        &self.p,
                    );
                    AffinePoint::Point(x3, y3)
                }
            }
        }
    }

    pub fn sub(&self, p1: &AffinePoint, p2: &AffinePoint) -> AffinePoint {
        self.add(p1, &self.neg(p2))
    }

    pub fn scalar_mul(&self, scalar: &BigUint, pt: &AffinePoint) -> AffinePoint {
        let mut acc = AffinePoint::Infinity;
        let mut base = pt.clone();
        let bits = scalar.bits();
        for i in 0..bits {
            if scalar.bit(i) {
                acc = self.add(&acc, &base);
            }
            base = self.dbl(&base);
        }
        acc
    }

    pub fn mul2(
        &self,
        e: &BigUint,
        p: &AffinePoint,
        f: &BigUint,
        q: &AffinePoint,
    ) -> AffinePoint {
        let ep = self.scalar_mul(e, p);
        let fq = self.scalar_mul(f, q);
        self.add(&ep, &fq)
    }

    /// Decompress from x (mod p) and y-parity `sign` (0=even, 1=odd).
    /// If `strict` is true, rejects `x >= p`.
    pub fn decompress(&self, x: &BigUint, sign: bool, strict: bool) -> Option<AffinePoint> {
        if strict && x >= &self.p {
            return None;
        }
        let x = x % &self.p;
        let x2 = mod_sqr(&x, &self.p);
        let x3 = mod_mul(&x2, &x, &self.p);
        let ax = mod_mul(&self.a, &x, &self.p);
        let rhs = mod_add(&mod_add(&x3, &ax, &self.p), &self.b, &self.p);
        let mut y = mod_sqrt(&rhs, &self.p)?;
        if y.bit(0) != sign {
            y = mod_neg(&y, &self.p);
        }
        Some(AffinePoint::Point(x, y))
    }

    /// Jamtis-383 section 3.3.2 Compressed-X 48-byte LE encoding (bit 383 = y parity).
    pub fn encode_compressed_le(&self, pt: &AffinePoint) -> Option<[u8; 48]> {
        match pt {
            AffinePoint::Infinity => None,
            AffinePoint::Point(x, y) => {
                let mut out = big_to_le48(x);
                debug_assert_eq!(out[47] & 0x80, 0);
                if y.bit(0) {
                    out[47] |= 0x80;
                }
                Some(out)
            }
        }
    }

    /// Jamtis-383 section 3.3.2 strict Compressed-X decode.
    pub fn decode_compressed_le(&self, bytes: &[u8; 48]) -> Option<AffinePoint> {
        let sign = (bytes[47] & 0x80) != 0;
        let mut x_bytes = *bytes;
        x_bytes[47] &= 0x7f;
        let x = BigUint::from_bytes_le(&x_bytes);
        self.decompress(&x, sign, true)
    }
}

/// Independent textbook Montgomery u-coordinate ladder on M-383:
/// `y^2 = x^3 + A*x^2 + x (mod p)` using direct projective doubling/differential-add
/// formulas (independent of `A24 = (A-2)/4` ladder).
pub fn m383_oracle_ladder(scalar_bits_le: &[u8; 48], u_le: &[u8; 48], n_steps: usize) -> [u8; 48] {
    let p = prime_p();
    let a = BigUint::from(M383_A);
    let four = BigUint::from(4u32);

    let mut u_masked = *u_le;
    u_masked[47] &= 0x7f; // ignore bit 383
    let u = BigUint::from_bytes_le(&u_masked) % &p;

    let mut x2 = BigUint::one();
    let mut z2 = BigUint::zero();
    let mut x3 = u.clone();
    let mut z3 = BigUint::one();

    for i in (0..n_steps).rev() {
        let bit = ((scalar_bits_le[i / 8] >> (i % 8)) & 1) != 0;
        if bit {
            core::mem::swap(&mut x2, &mut x3);
            core::mem::swap(&mut z2, &mut z3);
        }

        // Textbook Montgomery formulas (Montgomery 1987):
        // X_{2n} = (X_n^2 - Z_n^2)^2
        // Z_{2n} = 4 * X_n * Z_n * (X_n^2 + A*X_n*Z_n + Z_n^2)
        // X_{m+n} = 4 * (X_m*X_n - Z_m*Z_n)^2
        // Z_{m+n} = 4 * u * (X_m*Z_n - Z_m*X_n)^2
        let x2_sq = mod_sqr(&x2, &p);
        let z2_sq = mod_sqr(&z2, &p);
        let x2_z2 = mod_mul(&x2, &z2, &p);

        let new_x2 = mod_sqr(&mod_sub(&x2_sq, &z2_sq, &p), &p);
        let inner = mod_add(
            &mod_add(&x2_sq, &mod_mul(&a, &x2_z2, &p), &p),
            &z2_sq,
            &p,
        );
        let new_z2 = mod_mul(&mod_mul(&four, &x2_z2, &p), &inner, &p);

        let t1 = mod_sub(&mod_mul(&x2, &x3, &p), &mod_mul(&z2, &z3, &p), &p);
        let t2 = mod_sub(&mod_mul(&x2, &z3, &p), &mod_mul(&z2, &x3, &p), &p);
        let new_x3 = mod_mul(&four, &mod_sqr(&t1, &p), &p);
        let new_z3 = mod_mul(&mod_mul(&four, &u, &p), &mod_sqr(&t2, &p), &p);

        x2 = new_x2;
        z2 = new_z2;
        x3 = new_x3;
        z3 = new_z3;

        if bit {
            core::mem::swap(&mut x2, &mut x3);
            core::mem::swap(&mut z2, &mut z3);
        }
    }

    let res = mod_mul(&x2, &mod_inv(&z2, &p), &p);
    big_to_le48(&res)
}

pub fn m383_oracle_rfc7748(bk_le: &[u8; 48], bu_le: &[u8; 48]) -> [u8; 48] {
    let mut ck = *bk_le;
    ck[0] &= 0xf8;
    ck[47] &= 0x7f;
    ck[47] |= 0x40;
    m383_oracle_ladder(&ck, bu_le, 383)
}

pub fn m383_oracle_jamtis(bk_le: &[u8; 48], bu_le: &[u8; 48]) -> [u8; 48] {
    let mut ck = *bk_le;
    ck[0] &= 0xf8;
    m383_oracle_ladder(&ck, bu_le, 384)
}

/// Jamtis-383 section 3.3.1: `KeyClampM(i)`
pub fn key_clamp_m(mut i: [u8; 48]) -> [u8; 48] {
    i[47] &= 0x7f;
    i[0] &= 0xf8;
    i
}

/// Jamtis-383 section 3.3.1: `d1 / d2 = 8 * (d1 * (8 * d2)^-1 mod l)` as 48-byte LE integer.
pub fn m383_jamtis_div(d1_le: &[u8; 48], d2_le: &[u8; 48]) -> Option<[u8; 48]> {
    let l = prime_l();
    let d1 = BigUint::from_bytes_le(d1_le);
    let d2 = BigUint::from_bytes_le(d2_le);
    let eight_d2 = (BigUint::from(8u32) * &d2) % &l;
    if eight_d2.is_zero() {
        return None;
    }
    let inv = mod_inv(&eight_d2, &l);
    let q_mod_l = (d1 * inv) % &l;
    let res = BigUint::from(8u32) * q_mod_l;
    Some(big_to_le48(&res))
}
