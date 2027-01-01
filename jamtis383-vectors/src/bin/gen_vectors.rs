//! Deterministic JSON test-vector generator for Jamtis-383 (rev `c4dfbb57`, 2027-01-01).
//! Emits two canonical JSON vector files under `./vectors/`:
//!   1. `jamtis383_appendix_c_official.json` — exact reproduction of tevador's Appendix C vectors.
//!   2. `jamtis383_deterministic_suite.json` — comprehensive wallet/address/enote/Janus/negative suite
//!      seeded from SHA-256 of fixed ASCII labels.

use curve_oracle_fuzz::verified_curves::M383Scalar;
use jamtis383_vectors::enote::*;
use jamtis383_vectors::primitives::{gen_g, gen_h, gen_t};
use jamtis383_vectors::wallet::*;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

fn sha256_label(label: &str) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(label.as_bytes());
    h.finalize().into()
}

fn derive_seed48(label: &str) -> [u8; 48] {
    let a = sha256_label(&format!("{label}:lo"));
    let b = sha256_label(&format!("{label}:hi"));
    let mut out = [0u8; 48];
    out[0..32].copy_from_slice(&a);
    out[32..48].copy_from_slice(&b[0..16]);
    out
}

#[derive(Serialize)]
struct WalletVector {
    label: String,
    seed_derivation: String,
    s_m: String,
    s_ps: String,
    k_ps: String,
    s_vb: String,
    s_gp: String,
    k_gi: String,
    s_fa: String,
    s_fp: String,
    d_fp: String,
    s_vr: String,
    d_ur: String,
    s_ga: String,
    s_ct: String,
    pub_k_ps: String,
    pub_k_s: String,
    pub_d_ur: String,
    pub_d_fp: String,
}

impl WalletVector {
    fn from_wallet(label: &str, seed_derivation: &str, w: &JamtisWallet) -> Self {
        Self {
            label: label.to_string(),
            seed_derivation: seed_derivation.to_string(),
            s_m: hex::encode(w.secrets.s_m.as_bytes()),
            s_ps: hex::encode(w.secrets.s_ps.as_bytes()),
            k_ps: hex::encode(w.secrets.k_ps.to_le_bytes()),
            s_vb: hex::encode(w.secrets.s_vb.as_bytes()),
            s_gp: hex::encode(w.secrets.s_gp.as_bytes()),
            k_gi: hex::encode(w.secrets.k_gi.to_le_bytes()),
            s_fa: hex::encode(w.secrets.s_fa.as_bytes()),
            s_fp: hex::encode(w.secrets.s_fp.as_bytes()),
            d_fp: hex::encode(w.secrets.d_fp.to_le_bytes()),
            s_vr: hex::encode(w.secrets.s_vr.as_bytes()),
            d_ur: hex::encode(w.secrets.d_ur.to_le_bytes()),
            s_ga: hex::encode(w.secrets.s_ga.as_bytes()),
            s_ct: hex::encode(w.secrets.s_ct.as_bytes()),
            pub_k_ps: hex::encode(w.public.k_ps),
            pub_k_s: hex::encode(w.public.k_s),
            pub_d_ur: hex::encode(w.public.d_ur),
            pub_d_fp: hex::encode(w.public.d_fp),
        }
    }
}

#[derive(Serialize)]
struct AddressVector {
    label: String,
    wallet: String,
    network: String,
    index_type: String,
    j_uuid: String,
    j_hex: String,
    s_ap1: String,
    s_ap2: String,
    k_ab: String,
    d_ab: String,
    k1: String,
    d2: String,
    d3: String,
    j_tag: String,
    checksum_hex: String,
    encoded: String,
    visual_prefix: String,
}

impl AddressVector {
    fn from_derived(
        label: &str,
        wallet_label: &str,
        index_type: &str,
        j: AddressIndex,
        addr: &JamtisAddress,
        b: &AddressBlinders,
    ) -> Self {
        Self {
            label: label.to_string(),
            wallet: wallet_label.to_string(),
            network: match addr.network {
                Network::Mainnet => "mainnet".to_string(),
                Network::Stagenet => "stagenet".to_string(),
                Network::Testnet => "testnet".to_string(),
            },
            index_type: index_type.to_string(),
            j_uuid: j.to_uuid_string(),
            j_hex: hex::encode(j.0),
            s_ap1: hex::encode(b.s_ap1.as_bytes()),
            s_ap2: hex::encode(b.s_ap2.as_bytes()),
            k_ab: hex::encode(b.k_ab.to_le_bytes()),
            d_ab: hex::encode(b.d_ab.to_le_bytes()),
            k1: hex::encode(addr.k1),
            d2: hex::encode(addr.d2),
            d3: hex::encode(addr.d3),
            j_tag: hex::encode(addr.j_tag),
            checksum_hex: hex::encode(addr.checksum()),
            encoded: addr.encode(),
            visual_prefix: addr.visual_prefix(),
        }
    }
}

#[derive(Serialize)]
struct EnoteVector {
    label: String,
    mode: String,
    is_coinbase: bool,
    recipient_wallet: String,
    recipient_j_hex: String,
    recipient_address: String,
    input_context: String,
    d_e_secret: Option<String>,
    d_e_public: String,
    amount: u64,
    s_sr1: String,
    s_sr2: String,
    s_sr3: String,
    s_sr_ctx: String,
    k_a: Option<String>,
    c_a: Option<String>,
    k_g_o: String,
    k_t_o: String,
    k_o: String,
    vt: String,
    hidden_vt: bool,
    j_tag_enc: String,
    a_enc: Option<String>,
    recovered_k_g: String,
    recovered_k_t: String,
    key_image: String,
    filter_assist_match: bool,
}

#[derive(Serialize)]
struct JanusVector {
    label: String,
    description: String,
    wallet: String,
    honest_addr_i: String,
    honest_addr_j: String,
    forged_k1: String,
    forged_d2: String,
    forged_d3: String,
    forged_j_tag: String,
    input_context: String,
    d_e_secret: String,
    d_e_public: String,
    amount: u64,
    k_o: String,
    c_a: String,
    vt: String,
    j_tag_enc: String,
    a_enc: String,
    filter_assist_view_tag_matches: bool,
    full_scan_accepted: bool,
}

#[derive(Serialize)]
struct NegativeVector {
    label: String,
    category: String,
    expected_error: String,
    encoded_address: Option<String>,
    hex_input: Option<String>,
}

#[derive(Serialize)]
struct DeterministicSuite {
    spec_source: String,
    spec_revision: String,
    curve_generators: serde_json::Value,
    wallets: Vec<WalletVector>,
    addresses: Vec<AddressVector>,
    enotes: Vec<EnoteVector>,
    janus_attacks: Vec<JanusVector>,
    negative_vectors: Vec<NegativeVector>,
}

fn main() {
    let out_dir = Path::new("vectors");
    fs::create_dir_all(out_dir).expect("create vectors/");

    let generators_json = serde_json::json!({
        "G": hex::encode(gen_g().to_compressed_le().unwrap()),
        "H": hex::encode(gen_h().to_compressed_le().unwrap()),
        "T": hex::encode(gen_t().to_compressed_le().unwrap()),
        "M383_B_u": 12
    });

    // 1. Official Appendix C exact vector export
    let alice_c = JamtisWallet::from_master_secret(
        hex::decode("40be31feca534be6106d3bcdd3887337342c922a856d79909ce9ab92c923fc88")
            .unwrap()
            .try_into()
            .unwrap(),
    );
    let (ac_def, ac_def_b) = alice_c.derive_address(Network::Mainnet, AddressIndex::default_addr());
    let ac_rand_j = AddressIndex(
        hex::decode("1928f296ee6a4c3384b069f6f5801b9b")
            .unwrap()
            .try_into()
            .unwrap(),
    );
    let (ac_rand, ac_rand_b) = alice_c.derive_address(Network::Mainnet, ac_rand_j);
    let cb_ctx = InputContext::coinbase(4_000_000);
    let cb_de = M383Scalar::from_raw_le(
        hex::decode("f0c63657dcb09267c876b176bb060ebda46487844ea36b798afb420f53040e55c12918bea05a88d598a4550214bc9c35")
            .unwrap()
            .try_into()
            .unwrap(),
    );
    let (cb_e, cb_i) = create_external_enote(&ac_def, 600_000_000_000, true, cb_ctx, &cb_de).unwrap();
    let cb_rec = scan_enote(&alice_c, &cb_e, &cb_i.d_e, cb_ctx, ScanMode::External, true).unwrap();

    let appendix_c_doc = serde_json::json!({
        "spec_source": "https://gist.github.com/tevador/8fc1e47ef9bce264a614fad71e335801",
        "spec_revision": "c4dfbb57a337253b42d0bb8ac27e315f74774c97",
        "curve_generators": generators_json,
        "alice_wallet": WalletVector::from_wallet("appendix_c_alice", "Polyseed Appendix C.1", &alice_c),
        "alice_default_address": AddressVector::from_derived("appendix_c_alice_default", "appendix_c_alice", "default_nil_uuid", AddressIndex::default_addr(), &ac_def, &ac_def_b),
        "alice_random_address": AddressVector::from_derived("appendix_c_alice_random", "appendix_c_alice", "random_uuid_v4", ac_rand_j, &ac_rand, &ac_rand_b),
        "coinbase_enote": {
            "block_height": 4000000u64,
            "input_context": hex::encode(cb_ctx.0),
            "d_e_secret": hex::encode(cb_de.to_le_bytes()),
            "d_e_public": hex::encode(cb_i.d_e),
            "amount": 600_000_000_000u64,
            "k_o": hex::encode(cb_e.k_o),
            "vt": hex::encode(cb_e.vt),
            "j_tag_enc": hex::encode(cb_e.j_tag_enc),
            "key_image": hex::encode(cb_rec.key_image)
        }
    });
    fs::write(
        out_dir.join("jamtis383_appendix_c_official.json"),
        serde_json::to_string_pretty(&appendix_c_doc).unwrap() + "\n",
    )
    .unwrap();

    // 2. Comprehensive deterministic suite seeded from SHA-256 of fixed ASCII labels
    let alice_seed = sha256_label("fcmp384-verify:jamtis383:alice:v1");
    let bob_seed = sha256_label("fcmp384-verify:jamtis383:bob:v1");
    let alice = JamtisWallet::from_master_secret(alice_seed);
    let bob = JamtisWallet::from_master_secret(bob_seed);

    let wallets = vec![
        WalletVector::from_wallet("alice", "SHA256(\"fcmp384-verify:jamtis383:alice:v1\")", &alice),
        WalletVector::from_wallet("bob", "SHA256(\"fcmp384-verify:jamtis383:bob:v1\")", &bob),
    ];

    let j_default = AddressIndex::default_addr();
    let j_named = AddressIndex::named("donations").unwrap();
    let j_rand_v4 = AddressIndex::random_v4(sha256_label("fcmp384-verify:jamtis383:rand_v4:1")[..16].try_into().unwrap());
    let j_acct42 = AddressIndex::accounted(42, sha256_label("fcmp384-verify:jamtis383:acct42:1")[..12].try_into().unwrap());
    let j_unrec = AddressIndex([0xfe, 0xed, 0xfa, 0xce, 0xca, 0xfe, 0xba, 0xbe, 0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef]);

    let (a_def_m, a_def_m_b) = alice.derive_address(Network::Mainnet, j_default);
    let (a_nam_m, a_nam_m_b) = alice.derive_address(Network::Mainnet, j_named);
    let (a_rnd_s, a_rnd_s_b) = alice.derive_address(Network::Stagenet, j_rand_v4);
    let (a_acc_t, a_acc_t_b) = alice.derive_address(Network::Testnet, j_acct42);
    let (a_unr_m, a_unr_m_b) = alice.derive_address(Network::Mainnet, j_unrec);
    let (b_def_m, b_def_m_b) = bob.derive_address(Network::Mainnet, j_default);
    let (b_nam_m, b_nam_m_b) = bob.derive_address(Network::Mainnet, j_named);

    let addresses = vec![
        AddressVector::from_derived("alice_mainnet_default", "alice", "default_nil_uuid", j_default, &a_def_m, &a_def_m_b),
        AddressVector::from_derived("alice_mainnet_named_donations", "alice", "named_utf8_uuid_v8", j_named, &a_nam_m, &a_nam_m_b),
        AddressVector::from_derived("alice_stagenet_random_v4", "alice", "random_uuid_v4", j_rand_v4, &a_rnd_s, &a_rnd_s_b),
        AddressVector::from_derived("alice_testnet_account_42", "alice", "accounted_uuid_v8", j_acct42, &a_acc_t, &a_acc_t_b),
        AddressVector::from_derived("alice_mainnet_unrecognized_index", "alice", "unrecognized_arbitrary_16b", j_unrec, &a_unr_m, &a_unr_m_b),
        AddressVector::from_derived("bob_mainnet_default", "bob", "default_nil_uuid", j_default, &b_def_m, &b_def_m_b),
        AddressVector::from_derived("bob_mainnet_named_donations", "bob", "named_utf8_uuid_v8", j_named, &b_nam_m, &b_nam_m_b),
    ];

    // Enote 1: Coinbase to Alice default
    let ctx1 = InputContext::coinbase(5_000_000);
    let de1 = M383Scalar::from_clamped_le(derive_seed48("fcmp384-verify:jamtis383:tx1:de"));
    let (e1, i1) = create_external_enote(&a_def_m, 1_000_000_000_000, true, ctx1, &de1).unwrap();
    let r1 = scan_enote(&alice, &e1, &i1.d_e, ctx1, ScanMode::External, true).unwrap();

    // Enote 2 & 3: Regular 2-out tx (External payment to Bob + Internal change to Alice)
    let ctx2 = InputContext::regular(&r1.key_image);
    let de2 = M383Scalar::from_clamped_le(derive_seed48("fcmp384-verify:jamtis383:tx2:de"));
    let (e2, i2) = create_external_enote(&b_nam_m, 700_000_000_000, false, ctx2, &de2).unwrap();
    let r2 = scan_enote(&bob, &e2, &i2.d_e, ctx2, ScanMode::External, true).unwrap();

    let (e3, i3) = create_internal_enote(&alice, j_rand_v4, true, 299_000_000_000, ctx2, &i2.d_e, None).unwrap();
    let r3 = scan_enote(&alice, &e3, &i3.d_e, ctx2, ScanMode::InternalChange, true).unwrap();

    // Enote 4 & 5: Internal 2-out tx (Internal payment + Hidden internal change with random vt)
    let ctx3 = InputContext::regular(&r3.key_image);
    let de3_sec = M383Scalar::from_clamped_le(derive_seed48("fcmp384-verify:jamtis383:tx3:de"));
    let de3_pub = de3_sec.mul_base();
    let (e4, i4) = create_internal_enote(&alice, j_nam_index(), false, 150_000_000_000, ctx3, &de3_pub, None).unwrap();
    let r4 = scan_enote(&alice, &e4, &i4.d_e, ctx3, ScanMode::InternalPayment, true).unwrap();
    let hidden_vt = [0xde, 0xad];
    let (e5, i5) = create_internal_enote(&alice, j_acct42, true, 148_000_000_000, ctx3, &de3_pub, Some(hidden_vt)).unwrap();
    let r5 = scan_enote(&alice, &e5, &i5.d_e, ctx3, ScanMode::InternalChange, false).unwrap();

    // Enote 6: Legacy 32-byte key-image migration tx ("M" || 32B KI || 16x00)
    let legacy_ki = sha256_label("fcmp384-verify:jamtis383:legacy_ki:1");
    let ctx4 = InputContext::legacy_migration(&legacy_ki);
    let de4 = M383Scalar::from_clamped_le(derive_seed48("fcmp384-verify:jamtis383:tx4:de"));
    let (e6, i6) = create_external_enote(&a_unr_m, 250_000_000_000, false, ctx4, &de4).unwrap();
    let r6 = scan_enote(&alice, &e6, &i6.d_e, ctx4, ScanMode::External, true).unwrap();

    let make_ev = |label: &str,
                   mode: &str,
                   w_label: &str,
                   w: &JamtisWallet,
                   j: AddressIndex,
                   addr_str: &str,
                   ctx: InputContext,
                   de_sec: Option<&M383Scalar>,
                   amount: u64,
                   e: &Enote,
                   inter: &EnoteIntermediates,
                   rec: &RecoveredEnote,
                   hidden_vt: bool| EnoteVector {
        label: label.to_string(),
        mode: mode.to_string(),
        is_coinbase: e.is_coinbase,
        recipient_wallet: w_label.to_string(),
        recipient_j_hex: hex::encode(j.0),
        recipient_address: addr_str.to_string(),
        input_context: hex::encode(ctx.0),
        d_e_secret: de_sec.map(|s| hex::encode(s.to_le_bytes())),
        d_e_public: hex::encode(inter.d_e),
        amount,
        s_sr1: hex::encode(&inter.s_sr1),
        s_sr2: hex::encode(&inter.s_sr2),
        s_sr3: hex::encode(&inter.s_sr3),
        s_sr_ctx: hex::encode(inter.s_sr_ctx),
        k_a: inter.k_a.map(hex::encode),
        c_a: e.c_a.map(hex::encode),
        k_g_o: hex::encode(inter.k_g_o),
        k_t_o: hex::encode(inter.k_t_o),
        k_o: hex::encode(e.k_o),
        vt: hex::encode(e.vt),
        hidden_vt,
        j_tag_enc: hex::encode(e.j_tag_enc),
        a_enc: e.a_enc.map(hex::encode),
        recovered_k_g: hex::encode(rec.k_g.to_le_bytes()),
        recovered_k_t: hex::encode(rec.k_t.to_le_bytes()),
        key_image: hex::encode(rec.key_image),
        filter_assist_match: filter_assist_match(w.secrets.s_fa.as_bytes(), e, &inter.d_e, ctx).is_some(),
    };

    let enotes = vec![
        make_ev("tx1_coinbase_to_alice_default", "external", "alice", &alice, j_default, &a_def_m.encode(), ctx1, Some(&de1), 1_000_000_000_000, &e1, &i1, &r1, false),
        make_ev("tx2_external_payment_to_bob_named", "external", "bob", &bob, j_named, &b_nam_m.encode(), ctx2, Some(&de2), 700_000_000_000, &e2, &i2, &r2, false),
        make_ev("tx2_internal_change_to_alice_rand", "internal_change", "alice", &alice, j_rand_v4, &a_rnd_s.encode(), ctx2, None, 299_000_000_000, &e3, &i3, &r3, false),
        make_ev("tx3_internal_payment_to_alice_named", "internal_payment", "alice", &alice, j_named, &a_nam_m.encode(), ctx3, Some(&de3_sec), 150_000_000_000, &e4, &i4, &r4, false),
        make_ev("tx3_hidden_internal_change_to_alice_acct42", "internal_change", "alice", &alice, j_acct42, &a_acc_t.encode(), ctx3, None, 148_000_000_000, &e5, &i5, &r5, true),
        make_ev("tx4_legacy_migration_to_alice_unrecognized", "external", "alice", &alice, j_unrec, &a_unr_m.encode(), ctx4, Some(&de4), 250_000_000_000, &e6, &i6, &r6, false),
    ];

    // Janus attack vectors (both cross-address mixes on Alice's own wallet)
    let janus_de = M383Scalar::from_clamped_le(derive_seed48("fcmp384-verify:jamtis383:janus:de"));
    let janus_ctx = InputContext::coinbase(6_000_000);
    let janus_a = JamtisAddress {
        network: Network::Mainnet,
        k1: a_def_m.k1,
        d2: a_nam_m.d2,
        d3: a_nam_m.d3,
        j_tag: a_def_m.j_tag,
    };
    let (je_a, ji_a) = create_external_enote(&janus_a, 123_456_789, false, janus_ctx, &janus_de).unwrap();
    let janus_b = JamtisAddress {
        network: Network::Mainnet,
        k1: a_nam_m.k1,
        d2: a_def_m.d2,
        d3: a_def_m.d3,
        j_tag: a_nam_m.j_tag,
    };
    let (je_b, ji_b) = create_external_enote(&janus_b, 987_654_321, false, janus_ctx, &janus_de).unwrap();

    let janus_attacks = vec![
        JanusVector {
            label: "janus_mix_k1i_d2j_d3j_tagi".to_string(),
            description: "Honest Alice addresses A_i (default) and A_j (donations) mixed as (K1^i, D2^j, D3^j, i'). View tag matches FilterAssist, but s_sr^3 mismatch causes full scan rejection.".to_string(),
            wallet: "alice".to_string(),
            honest_addr_i: a_def_m.encode(),
            honest_addr_j: a_nam_m.encode(),
            forged_k1: hex::encode(janus_a.k1),
            forged_d2: hex::encode(janus_a.d2),
            forged_d3: hex::encode(janus_a.d3),
            forged_j_tag: hex::encode(janus_a.j_tag),
            input_context: hex::encode(janus_ctx.0),
            d_e_secret: hex::encode(janus_de.to_le_bytes()),
            d_e_public: hex::encode(ji_a.d_e),
            amount: 123_456_789,
            k_o: hex::encode(je_a.k_o),
            c_a: hex::encode(je_a.c_a.unwrap()),
            vt: hex::encode(je_a.vt),
            j_tag_enc: hex::encode(je_a.j_tag_enc),
            a_enc: hex::encode(je_a.a_enc.unwrap()),
            filter_assist_view_tag_matches: filter_assist_match(alice.secrets.s_fa.as_bytes(), &je_a, &ji_a.d_e, janus_ctx).is_some(),
            full_scan_accepted: scan_enote(&alice, &je_a, &ji_a.d_e, janus_ctx, ScanMode::External, false).is_some(),
        },
        JanusVector {
            label: "janus_mix_k1j_d2i_d3i_tagj".to_string(),
            description: "Symmetric Janus mix (K1^j, D2^i, D3^i, j') from same Alice wallet. Must be rejected by full scan.".to_string(),
            wallet: "alice".to_string(),
            honest_addr_i: a_def_m.encode(),
            honest_addr_j: a_nam_m.encode(),
            forged_k1: hex::encode(janus_b.k1),
            forged_d2: hex::encode(janus_b.d2),
            forged_d3: hex::encode(janus_b.d3),
            forged_j_tag: hex::encode(janus_b.j_tag),
            input_context: hex::encode(janus_ctx.0),
            d_e_secret: hex::encode(janus_de.to_le_bytes()),
            d_e_public: hex::encode(ji_b.d_e),
            amount: 987_654_321,
            k_o: hex::encode(je_b.k_o),
            c_a: hex::encode(je_b.c_a.unwrap()),
            vt: hex::encode(je_b.vt),
            j_tag_enc: hex::encode(je_b.j_tag_enc),
            a_enc: hex::encode(je_b.a_enc.unwrap()),
            filter_assist_view_tag_matches: filter_assist_match(alice.secrets.s_fa.as_bytes(), &je_b, &ji_b.d_e, janus_ctx).is_some(),
            full_scan_accepted: scan_enote(&alice, &je_b, &ji_b.d_e, janus_ctx, ScanMode::External, false).is_some(),
        },
    ];

    // Negative vectors
    let mut corrupted_checksum = a_def_m.encode().into_bytes();
    corrupted_checksum[12] = if corrupted_checksum[12] == b'1' { b'2' } else { b'1' };
    let mut bad_prefix = a_def_m.encode().into_bytes();
    bad_prefix[0] = b'z';
    let mut bad_version = a_def_m.encode().into_bytes();
    bad_version[3] = b'2';
    let mut bad_network = a_def_m.encode().into_bytes();
    bad_network[4] = b'x';
    let mut b58_overflow = a_def_m.encode().into_bytes();
    b58_overflow[5..16].copy_from_slice(b"zzzzzzzzzzz");

    let mut non_canon_x_eq_p = [0xffu8; 48];
    non_canon_x_eq_p[0] = 0x45;
    non_canon_x_eq_p[47] = 0x7f;
    let non_canon_addr = JamtisAddress {
        k1: non_canon_x_eq_p,
        ..a_def_m.clone()
    };
    let zero_k1_addr = JamtisAddress {
        k1: [0u8; 48],
        ..a_def_m.clone()
    };
    let zero_d2_addr = JamtisAddress {
        d2: [0u8; 48],
        ..a_def_m.clone()
    };
    let zero_d3_addr = JamtisAddress {
        d3: [0u8; 48],
        ..a_def_m.clone()
    };

    let negative_vectors = vec![
        NegativeVector {
            label: "corrupted_checksum_char".to_string(),
            category: "address_decode".to_string(),
            expected_error: "ChecksumMismatch".to_string(),
            encoded_address: Some(String::from_utf8(corrupted_checksum).unwrap()),
            hex_input: None,
        },
        NegativeVector {
            label: "wrong_prefix_zmr".to_string(),
            category: "address_decode".to_string(),
            expected_error: "InvalidPrefix".to_string(),
            encoded_address: Some(String::from_utf8(bad_prefix).unwrap()),
            hex_input: None,
        },
        NegativeVector {
            label: "unsupported_version_2".to_string(),
            category: "address_decode".to_string(),
            expected_error: "UnsupportedVersion".to_string(),
            encoded_address: Some(String::from_utf8(bad_version).unwrap()),
            hex_input: None,
        },
        NegativeVector {
            label: "invalid_network_x".to_string(),
            category: "address_decode".to_string(),
            expected_error: "InvalidNetwork".to_string(),
            encoded_address: Some(String::from_utf8(bad_network).unwrap()),
            hex_input: None,
        },
        NegativeVector {
            label: "truncated_address_len_246".to_string(),
            category: "address_decode".to_string(),
            expected_error: "InvalidLength".to_string(),
            encoded_address: Some(a_def_m.encode()[..246].to_string()),
            hex_input: None,
        },
        NegativeVector {
            label: "base58_chunk_overflow_gt_u64_max".to_string(),
            category: "address_decode".to_string(),
            expected_error: "Base58(ChunkOverflow)".to_string(),
            encoded_address: Some(String::from_utf8(b58_overflow).unwrap()),
            hex_input: None,
        },
        NegativeVector {
            label: "non_canonical_helios_k1_x_eq_p".to_string(),
            category: "address_decode".to_string(),
            expected_error: "InvalidSpendKeyPoint".to_string(),
            encoded_address: Some(non_canon_addr.encode()),
            hex_input: Some(hex::encode(non_canon_x_eq_p)),
        },
        NegativeVector {
            label: "off_curve_helios_k1_x_eq_0".to_string(),
            category: "address_decode".to_string(),
            expected_error: "InvalidSpendKeyPoint".to_string(),
            encoded_address: Some(zero_k1_addr.encode()),
            hex_input: Some(hex::encode([0u8; 48])),
        },
        NegativeVector {
            label: "small_order_m383_d2_all_zero".to_string(),
            category: "sender_abort".to_string(),
            expected_error: "SmallOrderAddressKey".to_string(),
            encoded_address: Some(zero_d2_addr.encode()),
            hex_input: Some(hex::encode([0u8; 48])),
        },
        NegativeVector {
            label: "small_order_m383_d3_all_zero".to_string(),
            category: "sender_abort".to_string(),
            expected_error: "SmallOrderAddressKey".to_string(),
            encoded_address: Some(zero_d3_addr.encode()),
            hex_input: Some(hex::encode([0u8; 48])),
        },
    ];

    // Verify all negative address decode vectors fail as expected before emitting
    for nv in &negative_vectors {
        if nv.category == "address_decode" {
            let s = nv.encoded_address.as_ref().unwrap();
            assert!(JamtisAddress::decode(s).is_err(), "negative vector {} unexpectedly decoded!", nv.label);
        }
    }

    let suite = DeterministicSuite {
        spec_source: "https://gist.github.com/tevador/8fc1e47ef9bce264a614fad71e335801".to_string(),
        spec_revision: "c4dfbb57a337253b42d0bb8ac27e315f74774c97".to_string(),
        curve_generators: generators_json,
        wallets,
        addresses,
        enotes,
        janus_attacks,
        negative_vectors,
    };

    fs::write(
        out_dir.join("jamtis383_deterministic_suite.json"),
        serde_json::to_string_pretty(&suite).unwrap() + "\n",
    )
    .unwrap();

    println!("Generated vectors/jamtis383_appendix_c_official.json and vectors/jamtis383_deterministic_suite.json");
}

fn j_nam_index() -> AddressIndex {
    AddressIndex::named("donations").unwrap()
}
