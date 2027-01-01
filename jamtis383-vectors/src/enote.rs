//! Jamtis-383 enote construction (section 7), scanning (section 8.1-8.2),
//! spend-key & key-image recovery (section 8.3), and Janus attack construction.

use crate::primitives::{
    block_dec, gen_g, gen_h, gen_t, h_b, hash_to_curve_helios, key_derive_w, SecretBytes,
};
use crate::wallet::{AddressIndex, JamtisAddress, JamtisWallet};
use curve_oracle_fuzz::verified_curves::{HeliosPoint, HeliosScalar, M383Scalar};
use zeroize::{Zeroize, ZeroizeOnDrop};

/// 49-byte transaction `input_context` (section 7.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputContext(pub [u8; 49]);

impl InputContext {
    pub fn coinbase(block_height: u64) -> Self {
        let mut out = [0u8; 49];
        out[0] = b'C';
        out[1..9].copy_from_slice(&block_height.to_le_bytes());
        Self(out)
    }

    pub fn regular(first_spent_key_image: &[u8; 48]) -> Self {
        let mut out = [0u8; 49];
        out[0] = b'R';
        out[1..49].copy_from_slice(first_spent_key_image);
        Self(out)
    }

    pub fn legacy_migration(first_legacy_key_image: &[u8; 32]) -> Self {
        let mut out = [0u8; 49];
        out[0] = b'M';
        out[1..33].copy_from_slice(first_legacy_key_image);
        Self(out)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScanMode {
    External,
    InternalPayment,
    InternalChange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnoteType {
    Payment,
    Change,
}

/// On-chain Jamtis-383 enote (either coinbase or regular).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enote {
    pub is_coinbase: bool,
    pub k_o: [u8; 48],
    pub vt: [u8; 2],
    pub c_a: Option<[u8; 48]>,
    pub j_tag_enc: [u8; 16],
    pub a_enc: Option<[u8; 8]>,
    pub coinbase_amount: Option<u64>,
}

/// Intermediate values produced during enote creation (for deterministic vector export).
#[derive(Clone)]
pub struct EnoteIntermediates {
    pub d_e: [u8; 48],
    pub s_sr1: Vec<u8>,
    pub s_sr2: Vec<u8>,
    pub s_sr3: Vec<u8>,
    pub s_sr_ctx: [u8; 32],
    pub k_a: Option<[u8; 48]>,
    pub k_g_o: [u8; 48],
    pub k_t_o: [u8; 48],
}

/// Recovered secret spend opening for a scanned enote (zeroized on drop).
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct RecoveredEnote {
    pub j_bytes: [u8; 16],
    pub amount: u64,
    pub is_change: bool,
    pub k_a: Option<HeliosScalar>,
    pub k_g_o: HeliosScalar,
    pub k_t_o: HeliosScalar,
    pub k_g: HeliosScalar,
    pub k_t: HeliosScalar,
    pub key_image: [u8; 48],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnoteError {
    InvalidAddressPoint,
    SmallOrderAddressKey,
    IdentityOutputPoint,
}

fn xor16(a: &[u8; 16], b: &[u8; 16]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = a[i] ^ b[i];
    }
    out
}

fn xor8(a: &[u8; 8], b: &[u8; 8]) -> [u8; 8] {
    let mut out = [0u8; 8];
    for i in 0..8 {
        out[i] = a[i] ^ b[i];
    }
    out
}

#[allow(clippy::too_many_arguments)]
fn build_enote_from_secrets(
    is_coinbase: bool,
    k1_bytes: &[u8; 48],
    j_tag: &[u8; 16],
    amount: u64,
    input_context: InputContext,
    d_e: &[u8; 48],
    s_sr1: &[u8],
    s_sr2: &[u8],
    s_sr3: &[u8],
    hidden_vt_override: Option<[u8; 2]>,
) -> Result<(Enote, EnoteIntermediates), EnoteError> {
    let k1_pt = HeliosPoint::from_compressed_le(k1_bytes).ok_or(EnoteError::InvalidAddressPoint)?;
    let s_sr_ctx = SecretBytes(h_b::<32>(&[
        b"Jamtis sender-receiver secret",
        s_sr1,
        s_sr3,
        d_e,
        &input_context.0,
    ]));

    let a_bytes = amount.to_le_bytes();
    let (k_a_opt, c_a_bytes, c_a_onchain) = if is_coinbase {
        let c_a_pt = gen_g().add(&gen_h().scalar_mul(&HeliosScalar::from_u64(amount)));
        let c_a = c_a_pt
            .to_compressed_le()
            .ok_or(EnoteError::IdentityOutputPoint)?;
        (None, c_a, None)
    } else {
        let k_a = key_derive_w(&[
            b"Jamtis commitment mask",
            s_sr_ctx.as_bytes(),
            &a_bytes,
            k1_bytes,
        ]);
        let c_a_pt = gen_g()
            .scalar_mul(&k_a)
            .add(&gen_h().scalar_mul(&HeliosScalar::from_u64(amount)));
        let c_a = c_a_pt
            .to_compressed_le()
            .ok_or(EnoteError::IdentityOutputPoint)?;
        (Some(k_a), c_a, Some(c_a))
    };

    let k_g_o = key_derive_w(&[
        b"Jamtis key extension G",
        s_sr_ctx.as_bytes(),
        &c_a_bytes,
        k1_bytes,
    ]);
    let k_t_o = key_derive_w(&[
        b"Jamtis key extension T",
        s_sr_ctx.as_bytes(),
        &c_a_bytes,
        k1_bytes,
    ]);

    let k_o_pt = k1_pt
        .add(&gen_g().scalar_mul(&k_g_o))
        .add(&gen_t().scalar_mul(&k_t_o));
    let k_o = k_o_pt
        .to_compressed_le()
        .ok_or(EnoteError::IdentityOutputPoint)?;

    let vt = match hidden_vt_override {
        Some(rand_vt) => rand_vt,
        None => h_b::<2>(&[b"Jamtis view tag", s_sr1, &input_context.0, &k_o]),
    };

    let m_j_tag = h_b::<16>(&[b"Jamtis encryption mask j'", s_sr2, &input_context.0, &k_o]);
    let j_tag_enc = xor16(j_tag, &m_j_tag);

    let a_enc = if is_coinbase {
        None
    } else {
        let m_a = h_b::<8>(&[
            b"Jamtis encryption mask a",
            s_sr_ctx.as_bytes(),
            &k_o,
        ]);
        Some(xor8(&a_bytes, &m_a))
    };

    let enote = Enote {
        is_coinbase,
        k_o,
        vt,
        c_a: c_a_onchain,
        j_tag_enc,
        a_enc,
        coinbase_amount: if is_coinbase { Some(amount) } else { None },
    };

    let inter = EnoteIntermediates {
        d_e: *d_e,
        s_sr1: s_sr1.to_vec(),
        s_sr2: s_sr2.to_vec(),
        s_sr3: s_sr3.to_vec(),
        s_sr_ctx: *s_sr_ctx.as_bytes(),
        k_a: k_a_opt.as_ref().map(|k| k.to_le_bytes()),
        k_g_o: k_g_o.to_le_bytes(),
        k_t_o: k_t_o.to_le_bytes(),
    };

    Ok((enote, inter))
}

/// Create an external enote (coinbase or regular) to `recipient` using ephemeral secret `d_e_secret`.
/// Section 7.6 & 7.7: aborts with `SmallOrderAddressKey` if `d_e * D_2 == 0` or `d_e * D_3 == 0`.
pub fn create_external_enote(
    recipient: &JamtisAddress,
    amount: u64,
    is_coinbase: bool,
    input_context: InputContext,
    d_e_secret: &M383Scalar,
) -> Result<(Enote, EnoteIntermediates), EnoteError> {
    let d_e = d_e_secret.mul_point(&recipient.d2);
    if d_e == [0u8; 48] {
        return Err(EnoteError::SmallOrderAddressKey);
    }
    let s_sr1 = SecretBytes(d_e_secret.mul_point(&recipient.d3));
    if s_sr1.as_bytes() == &[0u8; 48] {
        return Err(EnoteError::SmallOrderAddressKey);
    }
    let s_sr3 = SecretBytes(d_e_secret.mul_base());

    build_enote_from_secrets(
        is_coinbase,
        &recipient.k1,
        &recipient.j_tag,
        amount,
        input_context,
        &d_e,
        s_sr1.as_bytes(),
        s_sr1.as_bytes(),
        s_sr3.as_bytes(),
        None,
    )
}

/// Create an internal payment or change enote to our own wallet address (section 7.7).
pub fn create_internal_enote(
    wallet: &JamtisWallet,
    j: AddressIndex,
    is_change: bool,
    amount: u64,
    input_context: InputContext,
    d_e: &[u8; 48],
    hidden_vt_override: Option<[u8; 2]>,
) -> Result<(Enote, EnoteIntermediates), EnoteError> {
    let (addr, _) = wallet.derive_address(crate::wallet::Network::Mainnet, j);
    let (s_sr1, s_sr23): (&[u8], &[u8]) = if is_change {
        (wallet.secrets.s_fa.as_bytes(), wallet.secrets.s_vb.as_bytes())
    } else {
        (wallet.secrets.s_fp.as_bytes(), wallet.secrets.s_vr.as_bytes())
    };

    build_enote_from_secrets(
        false,
        &addr.k1,
        &addr.j_tag,
        amount,
        input_context,
        d_e,
        s_sr1,
        s_sr23,
        s_sr23,
        hidden_vt_override,
    )
}

/// Compute key image `K_o^link = k_g * H_p("Key image base" || K_o)` (section 4.2 & 8.3).
pub fn compute_key_image(k_g: &HeliosScalar, k_o: &[u8; 48]) -> [u8; 48] {
    let mut msg = Vec::with_capacity(14 + 48);
    msg.extend_from_slice(b"Key image base");
    msg.extend_from_slice(k_o);
    let base = hash_to_curve_helios(&msg);
    base.scalar_mul(k_g)
        .to_compressed_le()
        .expect("key image non-identity")
}

/// FilterAssist view-tag check (section 8.2.1): uses ONLY `s_fa` (plus derived `s_fp`, `d_fp`).
pub fn filter_assist_match(
    s_fa: &[u8; 32],
    enote: &Enote,
    d_e: &[u8; 48],
    input_context: InputContext,
) -> Option<ScanMode> {
    let s_fp = SecretBytes(h_b::<32>(&[b"Jamtis filter-payments secret", s_fa]));
    let d_fp = crate::primitives::key_derive_m(&[b"Jamtis filter-payments key", s_fp.as_bytes()]);

    // 1. External mode
    let ext_sr1 = SecretBytes(d_fp.mul_point(d_e));
    if ext_sr1.as_bytes() != &[0u8; 48] {
        let vt = h_b::<2>(&[b"Jamtis view tag", ext_sr1.as_bytes(), &input_context.0, &enote.k_o]);
        if vt == enote.vt {
            return Some(ScanMode::External);
        }
    }
    if enote.is_coinbase {
        return None;
    }

    // 2. Internal payment mode
    let vt_ip = h_b::<2>(&[b"Jamtis view tag", s_fp.as_bytes(), &input_context.0, &enote.k_o]);
    if vt_ip == enote.vt {
        return Some(ScanMode::InternalPayment);
    }

    // 3. Internal change mode
    let vt_ic = h_b::<2>(&[b"Jamtis view tag", s_fa, &input_context.0, &enote.k_o]);
    if vt_ic == enote.vt {
        return Some(ScanMode::InternalChange);
    }

    None
}

/// Full enote scan per section 8.1 steps 1-25, plus spend-key and key-image recovery (section 8.3).
pub fn scan_enote(
    wallet: &JamtisWallet,
    enote: &Enote,
    d_e: &[u8; 48],
    input_context: InputContext,
    mode: ScanMode,
    check_vt: bool,
) -> Option<RecoveredEnote> {
    // Coinbase enotes are only scanned in external mode
    if enote.is_coinbase && mode != ScanMode::External {
        return None;
    }
    // Strict canonical Helios-383 decoding of public K_o (and C_a if non-coinbase)
    let _k_o_pt = HeliosPoint::from_compressed_le(&enote.k_o)?;
    if !enote.is_coinbase {
        let c_a = enote.c_a?;
        let _c_a_pt = HeliosPoint::from_compressed_le(&c_a)?;
    }

    // Steps 1-4: derive s_sr^1 and s_sr^2
    let mut s_sr1_buf = Vec::new();
    let mut s_sr2_buf = Vec::new();
    let mut s_sr3_buf = Vec::new();

    match mode {
        ScanMode::InternalPayment => {
            s_sr1_buf.extend_from_slice(wallet.secrets.s_fp.as_bytes());
            s_sr2_buf.extend_from_slice(wallet.secrets.s_vr.as_bytes());
            s_sr3_buf.extend_from_slice(wallet.secrets.s_vr.as_bytes());
        }
        ScanMode::InternalChange => {
            s_sr1_buf.extend_from_slice(wallet.secrets.s_fa.as_bytes());
            s_sr2_buf.extend_from_slice(wallet.secrets.s_vb.as_bytes());
            s_sr3_buf.extend_from_slice(wallet.secrets.s_vb.as_bytes());
        }
        ScanMode::External => {
            let sr1 = wallet.secrets.d_fp.mul_point(d_e);
            if sr1 == [0u8; 48] {
                return None; // Step 4: small-order D_e abort
            }
            s_sr1_buf.extend_from_slice(&sr1);
            s_sr2_buf.extend_from_slice(&sr1);
        }
    }

    // Steps 5-7: view tag check
    if check_vt {
        let vt_prime = h_b::<2>(&[b"Jamtis view tag", &s_sr1_buf, &input_context.0, &enote.k_o]);
        if vt_prime != enote.vt {
            s_sr1_buf.zeroize();
            s_sr2_buf.zeroize();
            s_sr3_buf.zeroize();
            return None;
        }
    }

    // Steps 8-10: recover j' and decrypt j
    let m_j_tag = h_b::<16>(&[
        b"Jamtis encryption mask j'",
        &s_sr2_buf,
        &input_context.0,
        &enote.k_o,
    ]);
    let j_tag = xor16(&enote.j_tag_enc, &m_j_tag);
    let j = AddressIndex(block_dec(wallet.secrets.s_ct.as_bytes(), &j_tag));

    // Steps 11-12: derive address blinders and K_1^j
    let blinders = wallet.derive_address_blinders(j);
    let k_s_pt = HeliosPoint::from_compressed_le(&wallet.public.k_s)?;
    let k1_pt = k_s_pt.scalar_mul(&blinders.k_ab);
    let k1_bytes = k1_pt.to_compressed_le()?;

    // Step 13: external s_sr^3 = (d_ab^j / d_ur) * D_e
    if mode == ScanMode::External {
        let ratio = blinders.d_ab.div_mod_l(&wallet.secrets.d_ur)?;
        let sr3 = ratio.mul_point(d_e);
        s_sr3_buf.extend_from_slice(&sr3);
    }

    // Step 14: sender-receiver context secret
    let s_sr_ctx = SecretBytes(h_b::<32>(&[
        b"Jamtis sender-receiver secret",
        &s_sr1_buf,
        &s_sr3_buf,
        d_e,
        &input_context.0,
    ]));

    s_sr1_buf.zeroize();
    s_sr2_buf.zeroize();
    s_sr3_buf.zeroize();

    // Steps 15-20: amount & commitment check
    let (amount, k_a_opt, c_a_prime_bytes) = if enote.is_coinbase {
        let a = enote.coinbase_amount?;
        let c_a_pt = gen_g().add(&gen_h().scalar_mul(&HeliosScalar::from_u64(a)));
        (a, None, c_a_pt.to_compressed_le()?)
    } else {
        let a_enc = enote.a_enc?;
        let expected_c_a = enote.c_a?;
        let m_a = h_b::<8>(&[
            b"Jamtis encryption mask a",
            s_sr_ctx.as_bytes(),
            &enote.k_o,
        ]);
        let a = u64::from_le_bytes(xor8(&a_enc, &m_a));
        let k_a = key_derive_w(&[
            b"Jamtis commitment mask",
            s_sr_ctx.as_bytes(),
            &a.to_le_bytes(),
            &k1_bytes,
        ]);
        let c_a_pt = gen_g()
            .scalar_mul(&k_a)
            .add(&gen_h().scalar_mul(&HeliosScalar::from_u64(a)));
        let c_a_prime = c_a_pt.to_compressed_le()?;
        if c_a_prime != expected_c_a {
            return None; // Step 20 abort
        }
        (a, Some(k_a), c_a_prime)
    };

    // Steps 21-24: output key check
    let k_g_o = key_derive_w(&[
        b"Jamtis key extension G",
        s_sr_ctx.as_bytes(),
        &c_a_prime_bytes,
        &k1_bytes,
    ]);
    let k_t_o = key_derive_w(&[
        b"Jamtis key extension T",
        s_sr_ctx.as_bytes(),
        &c_a_prime_bytes,
        &k1_bytes,
    ]);
    let k_o_prime = k1_pt
        .add(&gen_g().scalar_mul(&k_g_o))
        .add(&gen_t().scalar_mul(&k_t_o))
        .to_compressed_le()?;
    if k_o_prime != enote.k_o {
        return None; // Step 24 abort
    }

    // Section 8.3: recover full spend keys and key image
    let k_g = blinders.k_ab.mul(&wallet.secrets.k_gi).add(&k_g_o);
    let k_t = blinders.k_ab.mul(&wallet.secrets.k_ps).add(&k_t_o);
    let key_image = compute_key_image(&k_g, &enote.k_o);

    // Sanity invariant (section 9.1.1 completeness): k_g*G + k_t*T == K_o
    debug_assert_eq!(
        gen_g()
            .scalar_mul(&k_g)
            .add(&gen_t().scalar_mul(&k_t))
            .to_compressed_le(),
        Some(enote.k_o)
    );

    Some(RecoveredEnote {
        j_bytes: j.0,
        amount,
        is_change: mode == ScanMode::InternalChange,
        k_a: k_a_opt,
        k_g_o,
        k_t_o,
        k_g,
        k_t,
        key_image,
    })
}

/// Full transaction scan per section 8.2 (handles hidden internal enotes with randomized view tags).
pub fn scan_transaction(
    wallet: &JamtisWallet,
    enotes: &[(&Enote, &[u8; 48])],
    input_context: InputContext,
) -> Vec<(usize, ScanMode, RecoveredEnote)> {
    let mut found = Vec::new();

    // Step 1: external scan with check_vt = true
    for (idx, (enote, d_e)) in enotes.iter().enumerate() {
        if let Some(rec) = scan_enote(wallet, enote, d_e, input_context, ScanMode::External, true) {
            found.push((idx, ScanMode::External, rec));
        }
    }

    // Step 2: check internal view tags across all enotes
    let mut any_internal_vt_match = false;
    for (enote, _) in enotes {
        if enote.is_coinbase {
            continue;
        }
        let vt_ip = h_b::<2>(&[
            b"Jamtis view tag",
            wallet.secrets.s_fp.as_bytes(),
            &input_context.0,
            &enote.k_o,
        ]);
        let vt_ic = h_b::<2>(&[
            b"Jamtis view tag",
            wallet.secrets.s_fa.as_bytes(),
            &input_context.0,
            &enote.k_o,
        ]);
        if vt_ip == enote.vt || vt_ic == enote.vt {
            any_internal_vt_match = true;
            break;
        }
    }

    // Steps 3-4: if any internal view tag matched, scan all enotes internally with check_vt = false
    if any_internal_vt_match {
        for (idx, (enote, d_e)) in enotes.iter().enumerate() {
            if enote.is_coinbase {
                continue;
            }
            for mode in [ScanMode::InternalPayment, ScanMode::InternalChange] {
                if let Some(rec) = scan_enote(wallet, enote, d_e, input_context, mode, false) {
                    found.push((idx, mode, rec));
                }
            }
        }
    }

    found
}
