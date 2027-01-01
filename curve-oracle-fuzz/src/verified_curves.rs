//! Safe, strict, constant-time-backed Helios-383 and M-383 primitives using the Phase 2
//! verified `tevador/modarith` C implementation, enforcing Jamtis-383 canonical encoding rules
//! and `Zeroize` / `ZeroizeOnDrop` on all secret scalars.

use crate::ffi::{
    helios_c_add, helios_c_cmp, helios_c_gen, helios_c_get, helios_c_inf, helios_c_isinf,
    helios_c_mul, helios_c_neg, helios_c_set, m383_c_jamtis_ladder, ModarithPoint,
};
use num_bigint::BigUint;
use num_traits::Zero;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// Canonical big-endian prime `p = 2^383 - 187`.
pub const P_BE: [u8; 48] = [
    0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x45,
];

/// Canonical big-endian Helios-383 group order `q`.
pub const Q_BE: [u8; 48] = [
    0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
    0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xb6, 0x3e, 0xe9, 0x98, 0x29, 0xca, 0xd5, 0xad,
    0x95, 0xc4, 0x13, 0xbf, 0x42, 0x2c, 0x18, 0x41, 0x08, 0x71, 0xb8, 0x07, 0x84, 0x82, 0x19, 0x0f,
];

/// Canonical big-endian M-383 prime subgroup order `l`.
pub const L_BE: [u8; 48] = [
    0x10, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06, 0xc7, 0x96, 0x73, 0xac, 0x36, 0xba, 0x6e,
    0x7a, 0x32, 0x57, 0x6f, 0x7b, 0x1b, 0x24, 0x9e, 0x46, 0xbb, 0xc2, 0x25, 0xbe, 0x90, 0x71, 0xd7,
];

fn is_lt_be(a: &[u8; 48], m: &[u8; 48]) -> bool {
    for i in 0..48 {
        if a[i] < m[i] {
            return true;
        }
        if a[i] > m[i] {
            return false;
        }
    }
    false
}

/// Helios-383 secret scalar in `[0, q)` stored in canonical 48-byte little-endian form.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct HeliosScalar {
    le: [u8; 48],
}

impl HeliosScalar {
    pub fn from_bytes_mod_order(bytes_le: &[u8; 48]) -> Self {
        let q = BigUint::from_bytes_be(&Q_BE);
        let v = BigUint::from_bytes_le(bytes_le) % q;
        let v_bytes = v.to_bytes_le();
        let mut le = [0u8; 48];
        le[..v_bytes.len()].copy_from_slice(&v_bytes);
        Self { le }
    }

    pub fn from_u64(v: u64) -> Self {
        let mut le = [0u8; 48];
        le[..8].copy_from_slice(&v.to_le_bytes());
        Self { le }
    }

    pub fn to_le_bytes(&self) -> [u8; 48] {
        self.le
    }

    pub fn to_be_bytes(&self) -> [u8; 48] {
        let mut be = self.le;
        be.reverse();
        be
    }

    pub fn add(&self, other: &Self) -> Self {
        let q = BigUint::from_bytes_be(&Q_BE);
        let a = BigUint::from_bytes_le(&self.le);
        let b = BigUint::from_bytes_le(&other.le);
        let mut res = (a + b) % q;
        let mut bytes = res.to_bytes_le();
        let mut le = [0u8; 48];
        le[..bytes.len()].copy_from_slice(&bytes);
        bytes.zeroize();
        res = BigUint::zero();
        let _ = res;
        Self { le }
    }

    pub fn mul(&self, other: &Self) -> Self {
        let q = BigUint::from_bytes_be(&Q_BE);
        let a = BigUint::from_bytes_le(&self.le);
        let b = BigUint::from_bytes_le(&other.le);
        let res = (a * b) % q;
        let mut bytes = res.to_bytes_le();
        let mut le = [0u8; 48];
        le[..bytes.len()].copy_from_slice(&bytes);
        bytes.zeroize();
        Self { le }
    }
}

/// Helios-383 curve point backed by verified `modarith` C projective point.
#[derive(Clone, Copy, Debug)]
pub struct HeliosPoint {
    inner: ModarithPoint,
}

impl HeliosPoint {
    pub fn identity() -> Self {
        let mut inner = ModarithPoint::default();
        unsafe { helios_c_inf(&mut inner) };
        Self { inner }
    }

    pub fn generator() -> Self {
        let mut inner = ModarithPoint::default();
        unsafe { helios_c_gen(&mut inner) };
        Self { inner }
    }

    pub fn is_identity(&self) -> bool {
        unsafe { helios_c_isinf(&self.inner) != 0 }
    }

    pub fn add(&self, other: &Self) -> Self {
        let mut out = self.inner;
        unsafe { helios_c_add(&other.inner, &mut out) };
        Self { inner: out }
    }

    pub fn neg(&self) -> Self {
        let mut out = self.inner;
        unsafe { helios_c_neg(&mut out) };
        Self { inner: out }
    }

    pub fn scalar_mul(&self, scalar: &HeliosScalar) -> Self {
        let mut s_be = scalar.to_be_bytes();
        let mut out = self.inner;
        unsafe { helios_c_mul(s_be.as_ptr(), &mut out) };
        s_be.zeroize();
        Self { inner: out }
    }

    /// Strict Jamtis-383 section 3.3.2 Compressed-X 48-byte little-endian encoding.
    /// Returns `None` for the neutral element (which has no encoding).
    pub fn to_compressed_le(&self) -> Option<[u8; 48]> {
        if self.is_identity() {
            return None;
        }
        let mut x_be = [0u8; 48];
        let sign = unsafe { helios_c_get(&self.inner, x_be.as_mut_ptr(), core::ptr::null_mut()) };
        x_be.reverse(); // BE -> LE
        debug_assert_eq!(x_be[47] & 0x80, 0);
        if (sign & 1) != 0 {
            x_be[47] |= 0x80;
        }
        Some(x_be)
    }

    /// Strict Jamtis-383 section 3.3.2 Compressed-X 48-byte little-endian decoding.
    /// Rejects non-canonical `x >= p` and any `x` not on Helios-383.
    pub fn from_compressed_le(bytes: &[u8; 48]) -> Option<Self> {
        let sign = i32::from((bytes[47] & 0x80) != 0);
        let mut x_be = *bytes;
        x_be[47] &= 0x7f;
        x_be.reverse(); // LE -> BE
        if !is_lt_be(&x_be, &P_BE) {
            return None;
        }
        let mut inner = ModarithPoint::default();
        unsafe { helios_c_set(sign, x_be.as_ptr(), core::ptr::null(), &mut inner) };
        if unsafe { helios_c_isinf(&inner) != 0 } {
            return None;
        }
        Some(Self { inner })
    }

    /// Construct directly from affine big-endian `(x, y)` coordinates in `[0, p)`.
    pub fn from_affine_be(x_be: &[u8; 48], y_be: &[u8; 48]) -> Option<Self> {
        if !is_lt_be(x_be, &P_BE) || !is_lt_be(y_be, &P_BE) {
            return None;
        }
        let mut inner = ModarithPoint::default();
        unsafe { helios_c_set(0, x_be.as_ptr(), y_be.as_ptr(), &mut inner) };
        if unsafe { helios_c_isinf(&inner) != 0 } {
            return None;
        }
        Some(Self { inner })
    }
}

impl PartialEq for HeliosPoint {
    fn eq(&self, other: &Self) -> bool {
        unsafe { helios_c_cmp(&self.inner, &other.inner) != 0 }
    }
}
impl Eq for HeliosPoint {}

/// M-383 secret key stored in 48-byte little-endian form (zeroized on drop).
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct M383Scalar {
    le: [u8; 48],
}

impl M383Scalar {
    /// Jamtis-383 section 3.3.1 `KeyClampM(i)`: clears bit 383 and bits 0..2; bit 382 NOT set.
    pub fn from_clamped_le(mut i: [u8; 48]) -> Self {
        i[47] &= 0x7f;
        i[0] &= 0xf8;
        Self { le: i }
    }

    /// Raw 384-bit scalar (e.g. output of Jamtis division `8 * (d1 * (8*d2)^-1 mod l)`).
    pub fn from_raw_le(le: [u8; 48]) -> Self {
        Self { le }
    }

    pub fn to_le_bytes(&self) -> [u8; 48] {
        self.le
    }

    /// Jamtis-383 section 3.3.1: `self / denom = 8 * (self * (8 * denom)^-1 mod l)`.
    pub fn div_mod_l(&self, denom: &Self) -> Option<Self> {
        let l = BigUint::from_bytes_be(&L_BE);
        let d1 = BigUint::from_bytes_le(&self.le);
        let d2 = BigUint::from_bytes_le(&denom.le);
        let eight_d2 = (BigUint::from(8u32) * d2) % &l;
        if eight_d2.is_zero() {
            return None;
        }
        let inv = eight_d2.modpow(&(&l - 2u32), &l);
        let q = (d1 * inv) % &l;
        let scaled = BigUint::from(8u32) * q;
        let mut bytes = scaled.to_bytes_le();
        let mut le = [0u8; 48];
        le[..bytes.len()].copy_from_slice(&bytes);
        bytes.zeroize();
        Some(Self { le })
    }

    /// Compute `self * u` using the Jamtis-383 384-step M-383 Montgomery ladder.
    pub fn mul_point(&self, u_le: &[u8; 48]) -> [u8; 48] {
        let mut out = [0u8; 48];
        unsafe { m383_c_jamtis_ladder(self.le.as_ptr(), u_le.as_ptr(), out.as_mut_ptr()) };
        out
    }

    /// Compute `self * B` where `B` is the M-383 generator `u = 12`.
    pub fn mul_base(&self) -> [u8; 48] {
        let mut base = [0u8; 48];
        base[0] = 12;
        self.mul_point(&base)
    }
}
