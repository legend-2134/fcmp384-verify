//! Jamtis-383 wallet key hierarchy (section 5) and address derivation/encoding (section 6 & Appendix B).

use crate::base58::{decode_blocks_8, encode_blocks_8, Base58Error};
use crate::primitives::{block_dec, block_enc, gen_g, gen_t, h_b, key_derive_m, key_derive_w, SecretBytes};
use curve_oracle_fuzz::verified_curves::{HeliosPoint, HeliosScalar, M383Scalar};
use zeroize::{Zeroize, ZeroizeOnDrop};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Network {
    Mainnet,
    Stagenet,
    Testnet,
}

impl Network {
    pub fn as_char(self) -> char {
        match self {
            Network::Mainnet => 'm',
            Network::Stagenet => 's',
            Network::Testnet => 't',
        }
    }

    pub fn from_char(c: u8) -> Option<Self> {
        match c {
            b'm' => Some(Network::Mainnet),
            b's' => Some(Network::Stagenet),
            b't' => Some(Network::Testnet),
            _ => None,
        }
    }
}

/// Complete Master wallet secret hierarchy (section 5.2-5.4). All secrets zeroized on drop.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct WalletSecrets {
    pub s_m: SecretBytes<32>,
    pub s_ps: SecretBytes<32>,
    pub k_ps: HeliosScalar,
    pub s_vb: SecretBytes<32>,
    pub s_gp: SecretBytes<32>,
    pub k_gi: HeliosScalar,
    pub s_fa: SecretBytes<32>,
    pub s_fp: SecretBytes<32>,
    pub d_fp: M383Scalar,
    pub s_vr: SecretBytes<32>,
    pub d_ur: M383Scalar,
    pub s_ga: SecretBytes<32>,
    pub s_ct: SecretBytes<24>,
}

/// Wallet public keys (section 5.5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WalletPublicKeys {
    pub k_ps: [u8; 48],
    pub k_s: [u8; 48],
    pub d_ur: [u8; 48],
    pub d_fp: [u8; 48],
}

/// Address index `j` (16-byte UUID, section 6.1 & Appendix B).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddressIndex(pub [u8; 16]);

impl AddressIndex {
    /// Appendix B.1: Default address (Nil UUID).
    pub fn default_addr() -> Self {
        Self([0u8; 16])
    }

    /// Appendix B.2: Named address (1..=15 non-zero UTF-8 bytes, UUID v8 with bits 66..67 = 0b00).
    pub fn named(name: &str) -> Option<Self> {
        let b = name.as_bytes();
        if b.is_empty() || b.len() > 15 || b.contains(&0) {
            return None;
        }
        let mut padded = [0u8; 15];
        padded[..b.len()].copy_from_slice(b);
        let mut u = [0u8; 16];
        // First 6 bytes -> bytes 0..6 (custom_a)
        u[0..6].copy_from_slice(&padded[0..6]);
        // Version 8 nibble (0x8) + upper 4 bits of byte 6 -> byte 6
        // Wait: verify exact bit packing against Appendix B.2 example "donations"!
        // "donations" = 64 6f 6e 61 74 69 6f 6e 73
        // Example in spec: j = 646f6e61-7469-86f6-8e73-000000000000
        // Byte 6 = 0x86 (high nibble 8, low nibble = high nibble of 7th byte 0x6f = 6)
        // Byte 7 = 0xf6 (high nibble = low nibble of 7th byte 0x6f = f, low nibble = high nibble of 8th byte 0x6e = 6)
        // Byte 8 = 0x8e (high nibble = 0b1000 = RFC9562 variant 0b10 + named specifier 0b00 = 8, low nibble = low nibble of 8th byte 0x6e = e)
        // Byte 9..16 = remaining 7 bytes (padded[8..15], starting with 0x73 = 's')!
        u[6] = 0x80 | (padded[6] >> 4);
        u[7] = ((padded[6] & 0x0f) << 4) | (padded[7] >> 4);
        u[8] = 0x80 | (padded[7] & 0x0f);
        u[9..16].copy_from_slice(&padded[8..15]);
        Some(Self(u))
    }

    /// Appendix B.3: Random UUID v4 from 16 raw bytes (sets version=4 and variant=0b10).
    pub fn random_v4(mut raw: [u8; 16]) -> Self {
        raw[6] = (raw[6] & 0x0f) | 0x40;
        raw[8] = (raw[8] & 0x3f) | 0x80;
        Self(raw)
    }

    /// Appendix B.4: Accounted address (UUID v8 with bits 66..67 = 0b10 => byte 8 high nibble = 0xa).
    pub fn accounted(account_idx: u32, rand12: [u8; 12]) -> Self {
        let mut u = [0u8; 16];
        u[0..4].copy_from_slice(&account_idx.to_be_bytes());
        u[4..16].copy_from_slice(&rand12);
        u[6] = (u[6] & 0x0f) | 0x80;
        u[8] = (u[8] & 0x0f) | 0xa0;
        Self(u)
    }

    pub fn to_uuid_string(&self) -> String {
        let b = &self.0;
        format!(
            "{}-{}-{}-{}-{}",
            hex::encode(&b[0..4]),
            hex::encode(&b[4..6]),
            hex::encode(&b[6..8]),
            hex::encode(&b[8..10]),
            hex::encode(&b[10..16]),
        )
    }
}

/// Per-address blinders (section 6.1.1). Zeroized on drop.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct AddressBlinders {
    pub s_ap1: SecretBytes<32>,
    pub s_ap2: SecretBytes<32>,
    pub k_ab: HeliosScalar,
    pub d_ab: M383Scalar,
}

/// Decoded Jamtis-383 address (section 6.1-6.2).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JamtisAddress {
    pub network: Network,
    pub k1: [u8; 48],
    pub d2: [u8; 48],
    pub d3: [u8; 48],
    pub j_tag: [u8; 16],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressError {
    InvalidLength(usize),
    InvalidPrefix,
    UnsupportedVersion(u8),
    InvalidNetwork(u8),
    Base58(Base58Error),
    ChecksumMismatch,
    InvalidSpendKeyPoint,
}

impl JamtisAddress {
    pub const ENCODED_LEN: usize = 247;

    /// Compute 128-bit address checksum (section 6.2.3).
    pub fn checksum(&self) -> [u8; 16] {
        let ver = [b'1'];
        let net = [self.network.as_char() as u8];
        h_b::<16>(&[
            b"Jamtis address checksum",
            &ver,
            &net,
            &self.k1,
            &self.d2,
            &self.d3,
            &self.j_tag,
        ])
    }

    /// Encode to 247-character string (`"xmr1"` + net + 22-char checksum + 220-char payload).
    pub fn encode(&self) -> String {
        let checksum = self.checksum();
        let checksum_b58 = encode_blocks_8(&checksum).expect("16 is multiple of 8");

        let mut payload = [0u8; 160];
        payload[0..48].copy_from_slice(&self.k1);
        payload[48..96].copy_from_slice(&self.d2);
        payload[96..144].copy_from_slice(&self.d3);
        payload[144..160].copy_from_slice(&self.j_tag);
        let payload_b58 = encode_blocks_8(&payload).expect("160 is multiple of 8");

        let mut out = String::with_capacity(Self::ENCODED_LEN);
        out.push_str("xmr1");
        out.push(self.network.as_char());
        out.push_str(&checksum_b58);
        out.push_str(&payload_b58);
        debug_assert_eq!(out.len(), Self::ENCODED_LEN);
        out
    }

    /// Strict decoder per sections 3.3.2, 3.5, and 6.2.
    pub fn decode(s: &str) -> Result<Self, AddressError> {
        let b = s.as_bytes();
        if b.len() != Self::ENCODED_LEN {
            return Err(AddressError::InvalidLength(b.len()));
        }
        if &b[0..3] != b"xmr" {
            return Err(AddressError::InvalidPrefix);
        }
        if b[3] != b'1' {
            return Err(AddressError::UnsupportedVersion(b[3]));
        }
        let network = Network::from_char(b[4]).ok_or(AddressError::InvalidNetwork(b[4]))?;

        let checksum_bytes = decode_blocks_8(&s[5..27]).map_err(AddressError::Base58)?;
        let payload_bytes = decode_blocks_8(&s[27..247]).map_err(AddressError::Base58)?;
        debug_assert_eq!(checksum_bytes.len(), 16);
        debug_assert_eq!(payload_bytes.len(), 160);

        let mut k1 = [0u8; 48];
        let mut d2 = [0u8; 48];
        let mut d3 = [0u8; 48];
        let mut j_tag = [0u8; 16];
        k1.copy_from_slice(&payload_bytes[0..48]);
        d2.copy_from_slice(&payload_bytes[48..96]);
        d3.copy_from_slice(&payload_bytes[96..144]);
        j_tag.copy_from_slice(&payload_bytes[144..160]);

        let addr = Self {
            network,
            k1,
            d2,
            d3,
            j_tag,
        };
        if addr.checksum() != checksum_bytes.as_slice() {
            return Err(AddressError::ChecksumMismatch);
        }

        // Strict canonical Helios-383 point validation for K_1 (section 3.3.2)
        if HeliosPoint::from_compressed_le(&k1).is_none() {
            return Err(AddressError::InvalidSpendKeyPoint);
        }
        // Section 3.3.1: No point validation on M-383 D_2 / D_3 during decode.
        Ok(addr)
    }

    /// Recommended 30-char visual prefix (section 2.1.1).
    pub fn visual_prefix(&self) -> String {
        let enc = self.encode();
        enc[..30].to_string()
    }
}

/// Complete Jamtis-383 Master wallet.
pub struct JamtisWallet {
    pub secrets: WalletSecrets,
    pub public: WalletPublicKeys,
}

impl JamtisWallet {
    /// Derive complete key hierarchy from 32-byte master secret `s_m` (section 5.2-5.5).
    pub fn from_master_secret(s_m: [u8; 32]) -> Self {
        let s_ps = SecretBytes(h_b::<32>(&[b"Jamtis prove-spend secret", &s_m]));
        let k_ps = key_derive_w(&[b"Jamtis prove-spend key", s_ps.as_bytes()]);
        let s_vb = SecretBytes(h_b::<32>(&[b"Jamtis view-balance secret", &s_m]));

        let k_ps_pt = gen_t().scalar_mul(&k_ps);
        let k_ps_bytes = k_ps_pt
            .to_compressed_le()
            .expect("K_ps is non-identity for valid k_ps");

        let s_gp = SecretBytes(h_b::<32>(&[
            b"Jamtis generate-image preimage secret",
            s_vb.as_bytes(),
        ]));
        let k_gi = key_derive_w(&[b"Jamtis generate-image key", s_gp.as_bytes(), &k_ps_bytes]);

        let k_s_pt = gen_g().scalar_mul(&k_gi).add(&k_ps_pt);
        let k_s_bytes = k_s_pt
            .to_compressed_le()
            .expect("K_s is non-identity for valid keys");

        let s_fa = SecretBytes(h_b::<32>(&[b"Jamtis filter-assist secret", s_vb.as_bytes()]));
        let s_fp = SecretBytes(h_b::<32>(&[
            b"Jamtis filter-payments secret",
            s_fa.as_bytes(),
        ]));
        let d_fp = key_derive_m(&[b"Jamtis filter-payments key", s_fp.as_bytes()]);

        let s_vr = SecretBytes(h_b::<32>(&[b"Jamtis view-received secret", s_vb.as_bytes()]));
        let d_ur = key_derive_m(&[b"Jamtis unlock-received key", s_vr.as_bytes()]);
        let s_ga = SecretBytes(h_b::<32>(&[
            b"Jamtis generate-address secret",
            s_vr.as_bytes(),
        ]));
        let s_ct = SecretBytes(h_b::<24>(&[b"Jamtis cipher-tag secret", s_ga.as_bytes()]));

        let d_ur_pub = d_ur.mul_base();
        let d_fp_pub = d_fp.mul_point(&d_ur_pub);

        Self {
            secrets: WalletSecrets {
                s_m: SecretBytes(s_m),
                s_ps,
                k_ps,
                s_vb,
                s_gp,
                k_gi,
                s_fa,
                s_fp,
                d_fp,
                s_vr,
                d_ur,
                s_ga,
                s_ct,
            },
            public: WalletPublicKeys {
                k_ps: k_ps_bytes,
                k_s: k_s_bytes,
                d_ur: d_ur_pub,
                d_fp: d_fp_pub,
            },
        }
    }

    /// Derive address blinders `(s_ap1, s_ap2, k_ab, d_ab)` for index `j` (section 6.1.1).
    pub fn derive_address_blinders(&self, j: AddressIndex) -> AddressBlinders {
        let s_ap1 = SecretBytes(h_b::<32>(&[
            b"Jamtis address index preimage 1",
            self.secrets.s_ga.as_bytes(),
            &j.0,
        ]));
        let s_ap2 = SecretBytes(h_b::<32>(&[
            b"Jamtis address index preimage 2",
            s_ap1.as_bytes(),
            &j.0,
            &self.public.k_s,
            &self.public.d_ur,
            &self.public.d_fp,
        ]));
        let k_ab = key_derive_w(&[
            b"Jamtis address K blinder",
            s_ap2.as_bytes(),
            &self.public.k_s,
        ]);
        let d_ab = key_derive_m(&[
            b"Jamtis address D inverse blinder",
            s_ap2.as_bytes(),
            &self.public.d_ur,
            &self.public.d_fp,
        ]);
        AddressBlinders {
            s_ap1,
            s_ap2,
            k_ab,
            d_ab,
        }
    }

    /// Derive Jamtis address and its blinders for index `j` (section 6.1).
    pub fn derive_address(&self, network: Network, j: AddressIndex) -> (JamtisAddress, AddressBlinders) {
        let blinders = self.derive_address_blinders(j);
        let k_s_pt = HeliosPoint::from_compressed_le(&self.public.k_s).expect("valid K_s");
        let k1 = k_s_pt
            .scalar_mul(&blinders.k_ab)
            .to_compressed_le()
            .expect("K_1 non-identity");

        // D_2^j = (1 / d_ab^j) D_ur, D_3^j = (1 / d_ab^j) D_fp
        // where 1 / d_ab = 8 * (1 * (8 * d_ab)^-1 mod l)
        let mut one_le = [0u8; 48];
        one_le[0] = 1;
        let one_scalar = M383Scalar::from_raw_le(one_le);
        let inv_d_ab = one_scalar
            .div_mod_l(&blinders.d_ab)
            .expect("d_ab invertible mod l");
        let d2 = inv_d_ab.mul_point(&self.public.d_ur);
        let d3 = inv_d_ab.mul_point(&self.public.d_fp);
        let j_tag = block_enc(self.secrets.s_ct.as_bytes(), &j.0);

        (
            JamtisAddress {
                network,
                k1,
                d2,
                d3,
                j_tag,
            },
            blinders,
        )
    }

    /// Section 7.3: Check if an address belongs to this wallet by decrypting `j'` and verifying
    /// exact match on all three public keys `(K_1, D_2, D_3)`.
    pub fn recognizes_address(&self, addr: &JamtisAddress) -> Option<AddressIndex> {
        let j = AddressIndex(block_dec(self.secrets.s_ct.as_bytes(), &addr.j_tag));
        let (expected, _) = self.derive_address(addr.network, j);
        if expected.k1 == addr.k1 && expected.d2 == addr.d2 && expected.d3 == addr.d3 {
            Some(j)
        } else {
            None
        }
    }
}
