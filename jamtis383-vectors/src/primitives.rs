//! Core Jamtis-383 cryptographic primitives (rev `c4dfbb57`, 2027-01-01):
//! - H_b(x): BLAKE2b sequential mode with Personalization = "Monero\0..." (16 bytes)
//! - H_p(x): RFC 9380 hash_to_curve on Helios-383 (XMD:BLAKE2b-512, SSWU, Z=11)
//! - KeyDeriveW / KeyDeriveM / KeyClampM
//! - BlockEnc / BlockDec: AES-192 single-block permutation

use aes::cipher::{generic_array::GenericArray, BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes192;
use blake2::Blake2bVarCore;
use curve_oracle_fuzz::oracle::{big_to_be48, mod_add, mod_inv, mod_is_qr, mod_mul, mod_neg, mod_sqr, mod_sqrt, prime_p, HELIOS_B_HEX, big_from_hex};
use curve_oracle_fuzz::verified_curves::{HeliosPoint, HeliosScalar, M383Scalar};
use num_bigint::BigUint;
use num_traits::Zero;
use std::sync::OnceLock;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// 16-byte BLAKE2b personalization string: ASCII "Monero" zero-padded to 16 bytes (section 3.2).
pub const BLAKE2B_PERSON: [u8; 16] = *b"Monero\0\0\0\0\0\0\0\0\0\0";

/// RFC 9380 DST for Helios-383 hash-to-curve (section 3.3.2).
pub const HELIOS_H2C_DST: &[u8] = b"Helios-383_XMD:BLAKE2b-512_SSWU_RO_";

/// Fixed-size zeroized secret byte array.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct SecretBytes<const N: usize>(pub [u8; N]);

impl<const N: usize> SecretBytes<N> {
    pub fn as_bytes(&self) -> &[u8; N] {
        &self.0
    }
}

/// BLAKE2b hash `H_b(x)` with Monero personalization (section 3.2).
pub fn h_b<const B: usize>(parts: &[&[u8]]) -> [u8; B] {
    use blake2::digest::core_api::UpdateCore;
    use blake2::digest::block_buffer::BlockBuffer;
    use blake2::digest::core_api::{BlockSizeUser, VariableOutputCore};

    let mut core = Blake2bVarCore::new_with_params(&[], &BLAKE2B_PERSON, 0, B);
    let mut buffer = BlockBuffer::<
        <Blake2bVarCore as BlockSizeUser>::BlockSize,
        <Blake2bVarCore as blake2::digest::core_api::BufferKindUser>::BufferKind,
    >::default();
    for p in parts {
        buffer.digest_blocks(p, |blocks| core.update_blocks(blocks));
    }
    let mut full = blake2::digest::Output::<Blake2bVarCore>::default();
    core.finalize_variable_core(&mut buffer, &mut full);
    let mut out = [0u8; B];
    out.copy_from_slice(&full[..B]);
    out
}

/// `KeyDeriveW(x) = BytesToInt384(H_48(x)) mod q` (section 3.3.2).
pub fn key_derive_w(parts: &[&[u8]]) -> HeliosScalar {
    let mut raw = h_b::<48>(parts);
    let scalar = HeliosScalar::from_bytes_mod_order(&raw);
    raw.zeroize();
    scalar
}

/// `KeyDeriveM(x) = KeyClampM(BytesToInt384(H_48(x)))` (section 3.3.1).
pub fn key_derive_m(parts: &[&[u8]]) -> M383Scalar {
    let mut raw = h_b::<48>(parts);
    let scalar = M383Scalar::from_clamped_le(raw);
    raw.zeroize();
    scalar
}

/// `BlockEnc(s, x)`: AES-192 encryption of a single 16-byte block (section 3.4).
pub fn block_enc(key: &[u8; 24], plaintext: &[u8; 16]) -> [u8; 16] {
    let cipher = Aes192::new(GenericArray::from_slice(key));
    let mut block = *GenericArray::from_slice(plaintext);
    cipher.encrypt_block(&mut block);
    let mut out = [0u8; 16];
    out.copy_from_slice(&block);
    out
}

/// `BlockDec(s, x)`: AES-192 decryption of a single 16-byte block (section 3.4).
pub fn block_dec(key: &[u8; 24], ciphertext: &[u8; 16]) -> [u8; 16] {
    let cipher = Aes192::new(GenericArray::from_slice(key));
    let mut block = *GenericArray::from_slice(ciphertext);
    cipher.decrypt_block(&mut block);
    let mut out = [0u8; 16];
    out.copy_from_slice(&block);
    out
}

/// RFC 9380 `map_to_curve_simple_swu` on Helios-383 (`A = -3`, `B = b_p`, `Z = 11`).
fn map_to_curve_sswu(u: &BigUint) -> HeliosPoint {
    let p = prime_p();
    let a = &p - 3u32;
    let b = big_from_hex(HELIOS_B_HEX);
    let z = BigUint::from(11u32);

    let u2 = mod_sqr(u, &p);
    let zu2 = mod_mul(&z, &u2, &p);
    let tv1 = mod_inv(&mod_add(&mod_sqr(&zu2, &p), &zu2, &p), &p);

    let x1 = if tv1.is_zero() {
        mod_mul(&b, &mod_inv(&mod_mul(&z, &a, &p), &p), &p)
    } else {
        let neg_b_over_a = mod_mul(&mod_neg(&b, &p), &mod_inv(&a, &p), &p);
        mod_mul(&neg_b_over_a, &mod_add(&BigUint::from(1u32), &tv1, &p), &p)
    };

    let gx1 = mod_add(
        &mod_add(&mod_mul(&mod_sqr(&x1, &p), &x1, &p), &mod_mul(&a, &x1, &p), &p),
        &b,
        &p,
    );
    let x2 = mod_mul(&zu2, &x1, &p);
    let gx2 = mod_add(
        &mod_add(&mod_mul(&mod_sqr(&x2, &p), &x2, &p), &mod_mul(&a, &x2, &p), &p),
        &b,
        &p,
    );

    let (x, mut y) = if mod_is_qr(&gx1, &p) {
        (x1, mod_sqrt(&gx1, &p).expect("gx1 is QR"))
    } else {
        (x2, mod_sqrt(&gx2, &p).expect("gx2 is QR"))
    };

    // RFC 9380 sgn0(u) == sgn0(y)
    if u.bit(0) != y.bit(0) {
        y = mod_neg(&y, &p);
    }

    let x_be = big_to_be48(&x);
    let y_be = big_to_be48(&y);
    HeliosPoint::from_affine_be(&x_be, &y_be).expect("SSWU output is on Helios-383")
}

/// `H_p(x)`: RFC 9380 `hash_to_curve` on Helios-383 (section 3.3.2).
pub fn hash_to_curve_helios(msg: &[u8]) -> HeliosPoint {
    let p = prime_p();
    let z_pad = [0u8; 128];
    let len_be = 128u16.to_be_bytes();
    let dst_len = [HELIOS_H2C_DST.len() as u8];

    let b0 = h_b::<64>(&[&z_pad, msg, &len_be, &[0u8], HELIOS_H2C_DST, &dst_len]);
    let b1 = h_b::<64>(&[&b0, &[1u8], HELIOS_H2C_DST, &dst_len]);
    let mut b0_xor_b1 = [0u8; 64];
    for i in 0..64 {
        b0_xor_b1[i] = b0[i] ^ b1[i];
    }
    let b2 = h_b::<64>(&[&b0_xor_b1, &[2u8], HELIOS_H2C_DST, &dst_len]);

    let u0 = BigUint::from_bytes_be(&b1) % &p;
    let u1 = BigUint::from_bytes_be(&b2) % &p;

    let q0 = map_to_curve_sswu(&u0);
    let q1 = map_to_curve_sswu(&u1);
    q0.add(&q1)
}

pub fn gen_g() -> HeliosPoint {
    HeliosPoint::generator()
}

pub fn gen_h() -> HeliosPoint {
    static H: OnceLock<HeliosPoint> = OnceLock::new();
    *H.get_or_init(|| hash_to_curve_helios(b"Monero Generator H"))
}

pub fn gen_t() -> HeliosPoint {
    static T: OnceLock<HeliosPoint> = OnceLock::new();
    *T.get_or_init(|| hash_to_curve_helios(b"Monero Generator T"))
}
