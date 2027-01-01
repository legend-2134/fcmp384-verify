pub mod base58;
pub mod enote;
pub mod primitives;
pub mod wallet;

#[cfg(test)]
mod tests {
    use crate::base58::{decode_blocks_8, Base58Error};
    use crate::enote::*;
    use crate::primitives::{gen_g, gen_h, gen_t};
    use crate::wallet::*;
    use curve_oracle_fuzz::verified_curves::M383Scalar;

    fn hex32(s: &str) -> [u8; 32] {
        hex::decode(s).unwrap().try_into().unwrap()
    }
    fn hex48(s: &str) -> [u8; 48] {
        hex::decode(s).unwrap().try_into().unwrap()
    }
    fn hex16(s: &str) -> [u8; 16] {
        hex::decode(s).unwrap().try_into().unwrap()
    }

    #[test]
    fn generators_match_spec_section_3_3_2_bit_for_bit() {
        assert_eq!(
            hex::encode(gen_g().to_compressed_le().unwrap()),
            "010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
        );
        assert_eq!(
            hex::encode(gen_h().to_compressed_le().unwrap()),
            "32dbe8630be1708f3b2bd3d97c16c6ad59404a6cec6c326036cd31b4a122e3ab729ff041097ef4d6a22ad2c3456ae051"
        );
        assert_eq!(
            hex::encode(gen_t().to_compressed_le().unwrap()),
            "3c11d93dcdeab5cba42582799922245fa9eb243fac0fea8df5506f1a32d78d4ec874cef82fb0620a26681d31a3f5f376"
        );
    }

    #[test]
    fn named_address_donations_matches_appendix_b2() {
        let j = AddressIndex::named("donations").unwrap();
        assert_eq!(j.to_uuid_string(), "646f6e61-7469-86f6-8e73-000000000000");
    }

    #[test]
    fn appendix_c_full_chain_matches_tevador_bit_for_bit() {
        // ===== C.1 Alice's wallet keys =====
        let alice = JamtisWallet::from_master_secret(hex32(
            "40be31feca534be6106d3bcdd3887337342c922a856d79909ce9ab92c923fc88",
        ));
        assert_eq!(hex::encode(alice.secrets.s_ps.as_bytes()), "2407b82827e59f52990b34fdadcf4514da8dc2fcabbdcf886972edf63f7506c8");
        assert_eq!(hex::encode(alice.secrets.k_ps.to_le_bytes()), "27046ec37de7054db2bb0ec0d12ce8cd5bcd8c0f74cc88c03a997cee55f2082fa22bd6ed6c5ca30a697a7d9e017cfc22");
        assert_eq!(hex::encode(alice.secrets.s_vb.as_bytes()), "1533b7f8d841dbcea4a8a5ee788c12fa19dac124d933197a0f49ebfbb11301d4");
        assert_eq!(hex::encode(alice.secrets.s_gp.as_bytes()), "d9a26c740d3a227ca42a865fec9b1fbcb76c10c9eaf59e6e356f8ef716c9aba5");
        assert_eq!(hex::encode(alice.secrets.k_gi.to_le_bytes()), "48a158c74f4b99322ac41f83c6b1802079d487334a9fd279e1bf06961430c0215c83b7fb03fc58d80f916ed438d18725");
        assert_eq!(hex::encode(alice.secrets.s_fa.as_bytes()), "2a8bb2f629133c19977c43d3742fca7f015d675f401b4d4f9dac95b77c3a0c7a");
        assert_eq!(hex::encode(alice.secrets.s_fp.as_bytes()), "4f9a0a29968d8542ca7fa4b1f9509d53196a31b7da332212b44a1f23b73ba7f7");
        assert_eq!(hex::encode(alice.secrets.d_fp.to_le_bytes()), "808d0324e5897bc550ab93a175a3d4090dab38d7cd4a38fbe6aa73f4efcdb2d70de0a297203d48b7001ccb251602de6f");
        assert_eq!(hex::encode(alice.secrets.s_vr.as_bytes()), "04d3ecedccb5066c324e815ba431f87de6bd26272cfdd982d94d4e8b6f982f54");
        assert_eq!(hex::encode(alice.secrets.d_ur.to_le_bytes()), "c8cc23a99fccfb4ce305174b705afa1e0fa76dfccd259092d6fcf0ade4510ea02534127e8b9c2571f2702d5299062559");
        assert_eq!(hex::encode(alice.secrets.s_ga.as_bytes()), "d10266ee2b5634c093aa78356ef59980c4e135ed86fb69e0888dccd49350dd4c");
        assert_eq!(hex::encode(alice.secrets.s_ct.as_bytes()), "a672633fd6bb07ad3c73d95daa409d51a1493ce020177438");
        assert_eq!(hex::encode(alice.public.k_ps), "f97ef06ac57897236ff46f573174849f7b1222e9b16b5e5bae4c1d4eefc68cc119d15c79e3dba0a2c79390c102b1af5d");
        assert_eq!(hex::encode(alice.public.k_s), "c12a679cbf50077a5ad2a86625f3e90419663724c1ed8148aefa35eb5b14d2a6bc903e709207a9d70b35be2118f7f58d");
        assert_eq!(hex::encode(alice.public.d_ur), "70a7f9ac7caba5c97cfd547b9f798bcdcce9acd257140f2f2ce596f1624f8d86d6367c917e7d2d65cbac3cc7ef471b54");
        assert_eq!(hex::encode(alice.public.d_fp), "73e9969e628a68a36c0288b0ec92182a57e7d3e1d639ee1023fa76de5aca4a47efcf0f34e72ac0311d9245b7f9e53203");

        // ===== C.2.1 Alice's default address =====
        let (alice_def, alice_def_b) = alice.derive_address(Network::Mainnet, AddressIndex::default_addr());
        assert_eq!(hex::encode(alice_def_b.s_ap1.as_bytes()), "a42bb6d74f1eca0230d12e6ec2c526f5f1e4fdcb502cefee300294e992af28a8");
        assert_eq!(hex::encode(alice_def_b.s_ap2.as_bytes()), "b9d32298f97d6f2b15bd3aae147782876db71720027a63aae7c15ab97b05dd6c");
        assert_eq!(hex::encode(alice_def_b.k_ab.to_le_bytes()), "6375d28e11e82267e4b226152bb00e22408ba292eea2c9e16332b010e27059b28c8abec20776fc8420fa0ca9a11a4002");
        assert_eq!(hex::encode(alice_def_b.d_ab.to_le_bytes()), "f0426b1b95246016e3fdb194785fbd9e1d437f14a7f17a61d5db0c3b0890f1497916ed26002b68591f1a3e1c87380f33");
        assert_eq!(hex::encode(alice_def.k1), "7284c83a6ccc61840fbf5e103d3c3a69b0d518b2764b6aa9b1658564188eed13fa1c34e6c74a9d900d2d022c64344885");
        assert_eq!(hex::encode(alice_def.d2), "1e6191cd9a88fa153980afbb175917f87bf8bb879c78d6b145337074876531ce0a3654f4869b37dd7714054da46fda68");
        assert_eq!(hex::encode(alice_def.d3), "36ba818fe68c7211386740c6e370d7899c8f15920f8c60cbb15cfe0ee40696af934af21339d972c4cbf3950be08b8136");
        assert_eq!(hex::encode(alice_def.j_tag), "d9680bc1863c0a8fe1af8135b3bae304");
        let alice_def_str = alice_def.encode();
        assert_eq!(
            alice_def_str,
            "xmr1mFBEqPPqcyRtYYUdZNDYtvzL9yXixju7i33dmhq7Wm9kUWaVm6mGdeKJWfyCRRVcKX8iqPAH6KBmA73CpftS4gyTS65jddmhEidaAcrBovkRu83MjgSGRamm2QCaLUU3xEPSM2i59PmnJtn8LvD3udyKbpjA9wFeXW6mQLASBcXkr7N8YTBpRdPmNPbxWfeTBjeUtArRdvc9kjFLT5b7avpARAdiMdN7erDrQNpEekS6Zp2BBzs"
        );
        assert_eq!(JamtisAddress::decode(&alice_def_str).unwrap(), alice_def);
        assert_eq!(alice.recognizes_address(&alice_def), Some(AddressIndex::default_addr()));

        // ===== C.2.2 Alice's random address =====
        let j_rand = AddressIndex(hex16("1928f296ee6a4c3384b069f6f5801b9b"));
        let (alice_rand, alice_rand_b) = alice.derive_address(Network::Mainnet, j_rand);
        assert_eq!(hex::encode(alice_rand_b.s_ap1.as_bytes()), "e269d640d3deb8aab963708de6602c118460da28f5883bb6ecd0f120ae692ef1");
        assert_eq!(hex::encode(alice_rand_b.s_ap2.as_bytes()), "3fb9a829989491466a5c956003d6f99651710bc06d187cbadbffaa0a81ef4e06");
        assert_eq!(hex::encode(alice_rand_b.k_ab.to_le_bytes()), "398b97572360c8468902d56a9f881a1f2ec7a3332b67c1a637cbf3447e6771fbdb8727b1e75e4af692afac235c693665");
        assert_eq!(hex::encode(alice_rand_b.d_ab.to_le_bytes()), "80507128775c10b3931cd7224fe3af9b00319c3564dc8bb962999440f657ca1ce889e0f48ac94c853745063d8c0b1848");
        assert_eq!(
            alice_rand.encode(),
            "xmr1mU7e3NDwPdv5bUA9zRAPA96JrC5uxHBgePW6FWLTmXUjEfNRHm13rzjF4ghSzvw6kWhbSnEc4VyZw3Vw4KEx3sV6J4bseQ8v6hge3JZSe7qtnC7RabRTscpqocFEdTK34GCtUbuNTWM3E5tdYNjkf9hkebChJaBSQ71WeeFqJ9jESsppsUrzE65H3VxYGaw9LNoNpvTAkFmHFwBooXK1QBDH7gxqv4YWykaa5LFCj28op67K471"
        );

        // ===== C.2.3 Bob's default address =====
        let bob_addr_str = "xmr1m18qfXxev1uZGpuTuR9kD4aWxzbhZVPDY1DnTE3rNwkGFBgfk283DMdj8NEDSuAiDf2DoKcarRpo8C5AsQRkGcUgBJm5A7hXRGs1GAEXjmCX3wCiMzHcBy4t969r1Key9NqLFbAhwGxUrwErETaS8fG9254Xkzt5EnUh7v8KtExSrJUEBRsWkiZoCpdk1ruPPrV953cLaZMhRoxNJHECByzHja3XcRCJkbRTpG8cSfHUCvCbAiK";
        let bob_addr = JamtisAddress::decode(bob_addr_str).unwrap();
        assert_eq!(hex::encode(bob_addr.k1), "b326c2afbd4e07e64c6db1f3750ce3e03fe00305e0be48422c09d5e30fcb16054c849ed69f62f45118ee860005eaf874");
        assert_eq!(hex::encode(bob_addr.d2), "6a2de2f456d931105aa182c58bd972eff74950822b9809f934e15e0207c22224cc45ef882204df3350761ec2392a243f");
        assert_eq!(hex::encode(bob_addr.d3), "b7e4c0b74294b5d92bcbf8a1b52c626094b187c26c3133470524dcf2a97a3647750d7e27dded48564ee0149d1648cb3f");
        assert_eq!(hex::encode(bob_addr.j_tag), "90a6ec9af1d255cd9969599b1fc41300");

        // ===== C.3.1 Coinbase enote (0.6 XMR to Alice's default address) =====
        let cb_ctx = InputContext::coinbase(4_000_000);
        assert_eq!(
            hex::encode(cb_ctx.0),
            "4300093d000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
        );
        let cb_de = M383Scalar::from_raw_le(hex48(
            "f0c63657dcb09267c876b176bb060ebda46487844ea36b798afb420f53040e55c12918bea05a88d598a4550214bc9c35",
        ));
        let (cb_enote, cb_inter) =
            create_external_enote(&alice_def, 600_000_000_000, true, cb_ctx, &cb_de).unwrap();
        assert_eq!(hex::encode(cb_inter.d_e), "4c01a78b78c4687cfd8962b23653b56d01c877a4fd2bbb9db7eb3485dca94a175ae0dc5088e8ba596a4661eb17e1b23d");
        assert_eq!(hex::encode(&cb_inter.s_sr1), "c146616458571ece7f614ded6ba2b7d1e8ac20015cdcc461058d690b79a6fd6f1a80aa56607d99b7ff0e9b47570e2c7f");
        assert_eq!(hex::encode(&cb_inter.s_sr3), "8cfd67f3afd00b313cbb24b5d3aa1a3a250c0742d90e144770e5d9e7541a8db5db69e2999f66d264e61e95c28d9f2130");
        assert_eq!(hex::encode(cb_inter.s_sr_ctx), "9bf9db08b72613a9c0f5122eef02736bb7ab5fa84cc762921dc0b7b76fb6c672");
        assert_eq!(hex::encode(cb_inter.k_g_o), "fb97d0f793f7fbd95f4b006f029eb947326cfcd2ea91df4b3a5fb7cbcaf3eec11f6336ca14164e7cf63d8fe6db29d50c");
        assert_eq!(hex::encode(cb_inter.k_t_o), "6e9601dc5d2d1c1c58a43f20f9adb6fdd178bef81ecbb2dff63b389ff4f2d1745b14875d24f28485843b1297c1326e37");
        assert_eq!(hex::encode(cb_enote.k_o), "b8923f1acf30da6fe9411fc7b8dd6c80f61ddded12987e549b0fe3e8a702bc60070145bc092440ba0254894c4de27b28");
        assert_eq!(hex::encode(cb_enote.vt), "467d");
        assert_eq!(hex::encode(cb_enote.j_tag_enc), "12404ccef08ec9505c2e23c60bd5da87");

        // Alice scans the coinbase enote and recovers exact key image!
        let cb_rec = scan_enote(&alice, &cb_enote, &cb_inter.d_e, cb_ctx, ScanMode::External, true).unwrap();
        assert_eq!(cb_rec.amount, 600_000_000_000);
        assert_eq!(cb_rec.j_bytes, [0u8; 16]);
        assert_eq!(
            hex::encode(cb_rec.key_image),
            "0718ce391bccc1735afed6212734a8ff0efb6bdf3bce9b85d0fcbacef181e1c79f7d2329996a38e25d589cde244cd666"
        );
        assert_eq!(
            filter_assist_match(alice.secrets.s_fa.as_bytes(), &cb_enote, &cb_inter.d_e, cb_ctx),
            Some(ScanMode::External)
        );

        // ===== C.3.2 External payment (0.4 XMR to Bob + 0.199 XMR internal change to Alice) =====
        let tx2_ctx = InputContext::regular(&cb_rec.key_image);
        let tx2_de = M383Scalar::from_raw_le(hex48(
            "785bcde5a4cf7f18c158964922381528f941549599111fe25a9e8eb188f9875076a8e69e9d866cf76591e8c5f305660e",
        ));
        let (ext_out0, ext_inter0) =
            create_external_enote(&bob_addr, 400_000_000_000, false, tx2_ctx, &tx2_de).unwrap();
        assert_eq!(hex::encode(ext_inter0.d_e), "245832c0583541635c00bd08d1699afa90d76ad5b927dcfbe0bf8208e5982d57b646f12d9889ff18ba430c2945126024");
        assert_eq!(hex::encode(ext_out0.c_a.unwrap()), "b0410776f11a988201e60a4da2f79bc9ed972810b2fbd1dc9466afc4f00b6fc462fdee9d4b2e9d5594c9e523848031c9");
        assert_eq!(hex::encode(ext_out0.k_o), "a206d225e52f634c5fc45c41798ab405725f8c0fc3a6959186c41509b16fdca8f4867d40e0507d12ab8c6fc39857e8f9");
        assert_eq!(hex::encode(ext_out0.vt), "d0d5");
        assert_eq!(hex::encode(ext_out0.j_tag_enc), "4d3a5ecf442ec66654a8b01e45be62ab");
        assert_eq!(hex::encode(ext_out0.a_enc.unwrap()), "b8775a3e1164f559");

        let j_chg1 = AddressIndex(hex16("398365345d7c45e097966d5766ba014b"));
        let (chg_out1, chg_inter1) = create_internal_enote(
            &alice,
            j_chg1,
            true,
            199_000_000_000,
            tx2_ctx,
            &ext_inter0.d_e,
            None,
        )
        .unwrap();
        assert_eq!(hex::encode(chg_inter1.s_sr_ctx), "b921011f50c821f1acb7408cf10ede58d4089ceb7351026a3ff45bc12408cd58");
        assert_eq!(hex::encode(chg_out1.c_a.unwrap()), "b03f666e9edc9de15ded378376446d034a0e5717217f5a5d69441194a0ab683dea458d4935b0f9a969db28916966302a");
        assert_eq!(hex::encode(chg_out1.k_o), "a583552bedd16a4cd42d76fe33515de5d9a37aeb757714e6b4f585f3e3c5e3c16462646101641a0122ab87a46b22b662");
        assert_eq!(hex::encode(chg_out1.vt), "53ff");
        assert_eq!(hex::encode(chg_out1.j_tag_enc), "28e637da378bf85c54ab83d0bb0c1273");
        assert_eq!(hex::encode(chg_out1.a_enc.unwrap()), "eccf1194165367de");

        let chg_rec = scan_enote(
            &alice,
            &chg_out1,
            &ext_inter0.d_e,
            tx2_ctx,
            ScanMode::InternalChange,
            true,
        )
        .unwrap();
        assert_eq!(chg_rec.amount, 199_000_000_000);
        assert_eq!(chg_rec.j_bytes, j_chg1.0);
        assert_eq!(
            hex::encode(chg_rec.key_image),
            "87a4df9c17b79e267abf254c5a53033e2159b9543c0e87664e29dca4c9a85c272857542073435a8aebf00fc7806de71f"
        );

        // ===== C.3.3 Internal payment (0.1 XMR to Alice's random addr + 0.098 XMR hidden change) =====
        let tx3_ctx = InputContext::regular(&chg_rec.key_image);
        let tx3_de_sec = M383Scalar::from_raw_le(hex48(
            "703eefa5c238d8ea48f76599653ccb66b4aa503af31a32b6d4063a411e416aff5926bb6b66bbae17a02076c5d3f72e0a",
        ));
        let tx3_de = tx3_de_sec.mul_base();
        assert_eq!(hex::encode(tx3_de), "67f8ba7160523a1006bce2fa8334d427e6fd468b63a8de3387d68fc7c9441b395fb90142e2d42191e3d79c63efddd443");

        let (int_pay0, _) = create_internal_enote(
            &alice,
            j_rand,
            false,
            100_000_000_000,
            tx3_ctx,
            &tx3_de,
            None,
        )
        .unwrap();
        assert_eq!(hex::encode(int_pay0.c_a.unwrap()), "ce47b2218d064ea15a2dfeb65e01a41dafa5723283dc4cc67f5faa00b328c495bfdc1ffbf12ebae9ad7a5fcbfb3fb1e7");
        assert_eq!(hex::encode(int_pay0.k_o), "359c76bdb416ea7c9572fa441860418dd3443c5af2cdcaf5ddab09e3cf801d86f1ac7741a47ea02ed4a8cd0cc0f7764a");
        assert_eq!(hex::encode(int_pay0.vt), "2bec");
        assert_eq!(hex::encode(int_pay0.j_tag_enc), "dff8a370638bf668c14e659583b6c315");
        assert_eq!(hex::encode(int_pay0.a_enc.unwrap()), "94d076ceec8dcbb9");

        let j_chg2 = AddressIndex(hex16("fe16f7959a7b4d4fa6161075b2d13b45"));
        let (int_chg1, _) = create_internal_enote(
            &alice,
            j_chg2,
            true,
            98_000_000_000,
            tx3_ctx,
            &tx3_de,
            Some([0xAB, 0xCD]), // hidden random view tag per section 7.4.4!
        )
        .unwrap();
        assert_eq!(hex::encode(int_chg1.c_a.unwrap()), "d838aa83c7594e7b87e46a5c0130a29fef851196b3490edea61df2caf961937a5cec565cde780785c6ae08a00e367a2e");
        assert_eq!(hex::encode(int_chg1.k_o), "a2c024c89d9f75a9053fb60c9ede2bc9c292a72a7bdfac01e7b74526b7315468925ae572a039898ea5c785517f053cc2");
        assert_eq!(hex::encode(int_chg1.j_tag_enc), "5916de3365ff3bfd887fcf29c9ae9cde");
        assert_eq!(hex::encode(int_chg1.a_enc.unwrap()), "615cc8cbac471512");

        // Section 8.2 transaction scan recovers BOTH internal payment AND hidden change!
        let scanned = scan_transaction(&alice, &[(&int_pay0, &tx3_de), (&int_chg1, &tx3_de)], tx3_ctx);
        assert_eq!(scanned.len(), 2);
        assert_eq!(scanned[0].0, 0);
        assert_eq!(scanned[0].1, ScanMode::InternalPayment);
        assert_eq!(scanned[0].2.amount, 100_000_000_000);
        assert_eq!(scanned[1].0, 1);
        assert_eq!(scanned[1].1, ScanMode::InternalChange);
        assert_eq!(scanned[1].2.amount, 98_000_000_000);
    }

    #[test]
    fn janus_attacks_and_malformed_inputs_rejected() {
        let alice = JamtisWallet::from_master_secret([0x11u8; 32]);
        let (addr_i, _) = alice.derive_address(Network::Mainnet, AddressIndex::default_addr());
        let (addr_j, _) = alice.derive_address(Network::Mainnet, AddressIndex::named("donations").unwrap());

        let ctx = InputContext::coinbase(100);
        let d_e_sec = M383Scalar::from_clamped_le([0x42u8; 48]);

        // Janus attack 1: (K_1^i, D_2^j, D_3^j, i') — both addresses belong to Alice!
        let janus_1 = JamtisAddress {
            network: Network::Mainnet,
            k1: addr_i.k1,
            d2: addr_j.d2,
            d3: addr_j.d3,
            j_tag: addr_i.j_tag,
        };
        assert!(alice.recognizes_address(&janus_1).is_none());
        let (j1_enote, j1_inter) = create_external_enote(&janus_1, 5000, false, ctx, &d_e_sec).unwrap();
        // View tag DOES match FilterAssist (because D_3^j is Alice's!),
        // yet full enote scan MUST REJECT because s_sr^3 uses d_ab^i != d_ab^j!
        assert_eq!(
            filter_assist_match(alice.secrets.s_fa.as_bytes(), &j1_enote, &j1_inter.d_e, ctx),
            Some(ScanMode::External)
        );
        assert!(scan_enote(&alice, &j1_enote, &j1_inter.d_e, ctx, ScanMode::External, true).is_none());
        assert!(scan_enote(&alice, &j1_enote, &j1_inter.d_e, ctx, ScanMode::External, false).is_none());

        // Janus attack 2: (K_1^j, D_2^i, D_3^i, j')
        let janus_2 = JamtisAddress {
            network: Network::Mainnet,
            k1: addr_j.k1,
            d2: addr_i.d2,
            d3: addr_i.d3,
            j_tag: addr_j.j_tag,
        };
        let (j2_enote, j2_inter) = create_external_enote(&janus_2, 5000, false, ctx, &d_e_sec).unwrap();
        assert!(scan_enote(&alice, &j2_enote, &j2_inter.d_e, ctx, ScanMode::External, true).is_none());

        // Base58 11-char chunk overflow (> 2^64 - 1): "zzzzzzzzzzz"
        assert_eq!(decode_blocks_8("zzzzzzzzzzz"), Err(Base58Error::ChunkOverflow));

        // Corrupted checksum
        let mut bad_cs = addr_i.encode().into_bytes();
        bad_cs[10] = if bad_cs[10] == b'A' { b'B' } else { b'A' };
        assert_eq!(
            JamtisAddress::decode(std::str::from_utf8(&bad_cs).unwrap()),
            Err(AddressError::ChecksumMismatch)
        );

        // Non-canonical Helios-383 spend key K_1 = p (valid checksum, invalid K_1!)
        let mut non_canon_k1 = [0xffu8; 48];
        non_canon_k1[0] = 0x45;
        non_canon_k1[47] = 0x7f; // x == p
        let bad_addr = JamtisAddress {
            network: Network::Mainnet,
            k1: non_canon_k1,
            d2: addr_i.d2,
            d3: addr_i.d3,
            j_tag: addr_i.j_tag,
        };
        assert_eq!(
            JamtisAddress::decode(&bad_addr.encode()),
            Err(AddressError::InvalidSpendKeyPoint)
        );

        // Small-order M-383 D_2 = 0 -> sender MUST abort
        let zero_d2 = JamtisAddress {
            d2: [0u8; 48],
            ..addr_i.clone()
        };
        assert_eq!(
            create_external_enote(&zero_d2, 5000, false, ctx, &d_e_sec).err(),
            Some(EnoteError::SmallOrderAddressKey)
        );

        // Small-order M-383 D_e = 0 -> scanner MUST abort
        let (good_enote, good_inter) = create_external_enote(&addr_i, 5000, false, ctx, &d_e_sec).unwrap();
        assert!(scan_enote(&alice, &good_enote, &[0u8; 48], ctx, ScanMode::External, true).is_none());

        // Burning-bug replay: same enote & D_e under different input_context -> MUST reject!
        let replay_ctx = InputContext::coinbase(101);
        assert!(scan_enote(&alice, &good_enote, &good_inter.d_e, replay_ctx, ScanMode::External, true).is_none());
    }
}
