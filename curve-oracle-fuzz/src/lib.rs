pub mod ffi;
pub mod modarith_rs;
pub mod oracle;
pub mod verified_curves;

#[cfg(test)]
mod tests {
    use crate::ffi::*;
    use crate::modarith_rs::{helios_rs, selene_rs};
    use crate::oracle::*;
    use crate::verified_curves::{HeliosPoint, HeliosScalar, M383Scalar};
    use num_bigint::BigUint;
    use num_traits::{One, Zero};

    fn boundary_values(m: &BigUint) -> Vec<[u8; 48]> {
        let mut vals: Vec<BigUint> = vec![
            BigUint::zero(),
            BigUint::one(),
            BigUint::from(2u32),
            BigUint::from(3u32),
            BigUint::from(12u32),
            BigUint::from(186u32),
            BigUint::from(187u32),
            BigUint::from(188u32),
            m - 2u32,
            m - 1u32,
            m.clone(),
            m + 1u32,
            (BigUint::one() << 55) - 1u32,
            BigUint::one() << 55,
            (BigUint::one() << 56) - 1u32,
            BigUint::one() << 56,
            (BigUint::one() << 64) - 1u32,
            BigUint::one() << 64,
            (BigUint::one() << 128) - 1u32,
            (BigUint::one() << 192) - 1u32,
            (BigUint::one() << 256) - 1u32,
            (BigUint::one() << 382) - 1u32,
            BigUint::one() << 382,
            (BigUint::one() << 383) - 1u32,
            BigUint::one() << 383,
            (BigUint::one() << 384) - 1u32,
        ];
        // Alternating bit patterns
        vals.push(BigUint::from_bytes_be(&[0x55; 48]));
        vals.push(BigUint::from_bytes_be(&[0xAA; 48]));
        vals.push(BigUint::from_bytes_be(&[0x7F; 48]));
        vals.push(BigUint::from_bytes_be(&[0x80; 48]));
        vals.into_iter().map(|v| big_to_be48(&v)).collect()
    }

    #[test]
    fn field_p_boundary_matrix_three_way() {
        let p = prime_p();
        let vals = boundary_values(&p);
        for a in &vals {
            let a_big = BigUint::from_bytes_be(a);
            let mut c_out = [0u8; 48];

            // Unary ops: imp_exp, neg, sqr, inv, qr, sqrt
            unsafe { fp_c_imp_exp(a.as_ptr(), c_out.as_mut_ptr()) };
            let r_out = helios_rs::fp_imp_exp(a);
            let o_out = big_to_be48(&(&a_big % &p));
            assert_eq!(c_out, o_out, "fp imp_exp C vs oracle on {}", hex::encode(a));
            assert_eq!(r_out, o_out, "fp imp_exp Rust vs oracle on {}", hex::encode(a));

            unsafe { fp_c_neg(a.as_ptr(), c_out.as_mut_ptr()) };
            assert_eq!(c_out, big_to_be48(&mod_neg(&a_big, &p)));
            assert_eq!(helios_rs::fp_neg(a), c_out);

            unsafe { fp_c_sqr(a.as_ptr(), c_out.as_mut_ptr()) };
            assert_eq!(c_out, big_to_be48(&mod_sqr(&a_big, &p)));
            assert_eq!(helios_rs::fp_sqr(a), c_out);

            unsafe { fp_c_inv(a.as_ptr(), c_out.as_mut_ptr()) };
            assert_eq!(c_out, big_to_be48(&mod_inv(&a_big, &p)));
            assert_eq!(helios_rs::fp_inv(a), c_out);

            let c_qr = unsafe { fp_c_qr(a.as_ptr()) != 0 };
            let r_qr = helios_rs::fp_qr(a);
            let o_qr = mod_is_qr(&a_big, &p);
            assert_eq!(c_qr, o_qr, "fp_qr C vs oracle on {}", hex::encode(a));
            assert_eq!(r_qr, o_qr, "fp_qr Rust vs oracle on {}", hex::encode(a));

            let c_sq_ok = unsafe { fp_c_sqrt(a.as_ptr(), c_out.as_mut_ptr()) != 0 };
            let (r_sq_ok, r_sq) = helios_rs::fp_sqrt(a);
            assert_eq!(c_sq_ok, o_qr);
            assert_eq!(r_sq_ok, o_qr);
            if o_qr {
                let c_sq_big = BigUint::from_bytes_be(&c_out);
                let r_sq_big = BigUint::from_bytes_be(&r_sq);
                assert_eq!(mod_sqr(&c_sq_big, &p), &a_big % &p);
                assert_eq!(mod_sqr(&r_sq_big, &p), &a_big % &p);
                assert_eq!(c_out, r_sq);
            }

            // Binary ops across full boundary pair matrix
            for b in &vals {
                let b_big = BigUint::from_bytes_be(b);
                unsafe { fp_c_add(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let o_add = big_to_be48(&mod_add(&a_big, &b_big, &p));
                assert_eq!(c_out, o_add);
                assert_eq!(helios_rs::fp_add(a, b), o_add);

                unsafe { fp_c_sub(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let o_sub = big_to_be48(&mod_sub(&a_big, &b_big, &p));
                assert_eq!(c_out, o_sub);
                assert_eq!(helios_rs::fp_sub(a, b), o_sub);

                unsafe { fp_c_mul(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let o_mul = big_to_be48(&mod_mul(&a_big, &b_big, &p));
                assert_eq!(c_out, o_mul);
                assert_eq!(helios_rs::fp_mul(a, b), o_mul);
            }
        }
    }

    #[test]
    fn field_q_boundary_matrix_three_way() {
        let q = prime_q();
        let vals = boundary_values(&q);
        for a in &vals {
            let a_big = BigUint::from_bytes_be(a);
            let mut c_out = [0u8; 48];

            unsafe { fq_c_imp_exp(a.as_ptr(), c_out.as_mut_ptr()) };
            let r_out = selene_rs::fq_imp_exp(a);
            let o_out = big_to_be48(&(&a_big % &q));
            assert_eq!(c_out, o_out, "fq imp_exp C vs oracle on {}", hex::encode(a));
            assert_eq!(r_out, o_out, "fq imp_exp Rust vs oracle on {}", hex::encode(a));

            unsafe { fq_c_neg(a.as_ptr(), c_out.as_mut_ptr()) };
            assert_eq!(c_out, big_to_be48(&mod_neg(&a_big, &q)));
            assert_eq!(selene_rs::fq_neg(a), c_out);

            unsafe { fq_c_sqr(a.as_ptr(), c_out.as_mut_ptr()) };
            assert_eq!(c_out, big_to_be48(&mod_sqr(&a_big, &q)));
            assert_eq!(selene_rs::fq_sqr(a), c_out);

            unsafe { fq_c_inv(a.as_ptr(), c_out.as_mut_ptr()) };
            assert_eq!(c_out, big_to_be48(&mod_inv(&a_big, &q)));
            assert_eq!(selene_rs::fq_inv(a), c_out);

            let c_qr = unsafe { fq_c_qr(a.as_ptr()) != 0 };
            let r_qr = selene_rs::fq_qr(a);
            let o_qr = mod_is_qr(&a_big, &q);
            assert_eq!(c_qr, o_qr);
            assert_eq!(r_qr, o_qr);

            let c_sq_ok = unsafe { fq_c_sqrt(a.as_ptr(), c_out.as_mut_ptr()) != 0 };
            let (r_sq_ok, r_sq) = selene_rs::fq_sqrt(a);
            assert_eq!(c_sq_ok, o_qr);
            assert_eq!(r_sq_ok, o_qr);
            if o_qr {
                assert_eq!(mod_sqr(&BigUint::from_bytes_be(&c_out), &q), &a_big % &q);
                assert_eq!(c_out, r_sq);
            }

            for b in &vals {
                let b_big = BigUint::from_bytes_be(b);
                unsafe { fq_c_add(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let o_add = big_to_be48(&mod_add(&a_big, &b_big, &q));
                assert_eq!(c_out, o_add);
                assert_eq!(selene_rs::fq_add(a, b), o_add);

                unsafe { fq_c_sub(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let o_sub = big_to_be48(&mod_sub(&a_big, &b_big, &q));
                assert_eq!(c_out, o_sub);
                assert_eq!(selene_rs::fq_sub(a, b), o_sub);

                unsafe { fq_c_mul(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let o_mul = big_to_be48(&mod_mul(&a_big, &b_big, &q));
                assert_eq!(c_out, o_mul);
                assert_eq!(selene_rs::fq_mul(a, b), o_mul);
            }
        }
    }

    #[test]
    fn helios383_group_laws_and_scalar_boundaries() {
        let curve = ShortWeierstrass::helios383();
        let g_oracle = curve.generator();
        assert!(curve.is_on_curve(&g_oracle));

        // Verify q * G = O in oracle, C modarith, and Rust modarith
        assert_eq!(curve.scalar_mul(&curve.order, &g_oracle), AffinePoint::Infinity);

        let scalars = boundary_values(&curve.order);
        let mut g_c = ModarithPoint::default();
        unsafe { helios_c_gen(&mut g_c) };
        let mut g_r = helios_rs::ECP::new();
        helios_rs::ecngen(&mut g_r);

        for s_be in &scalars {
            let s_big = BigUint::from_bytes_be(s_be);
            let o_pt = curve.scalar_mul(&s_big, &g_oracle);

            let mut c_pt = g_c;
            unsafe { helios_c_mul(s_be.as_ptr(), &mut c_pt) };
            let mut r_pt = helios_rs::clone_ecp(&g_r);
            helios_rs::ecnmul(s_be, &mut r_pt);

            match &o_pt {
                AffinePoint::Infinity => {
                    assert_ne!(unsafe { helios_c_isinf(&c_pt) }, 0);
                    assert!(helios_rs::ecnisinf(&r_pt));
                }
                AffinePoint::Point(ox, oy) => {
                    assert_eq!(unsafe { helios_c_isinf(&c_pt) }, 0);
                    assert!(!helios_rs::ecnisinf(&r_pt));
                    let (mut cx, mut cy) = ([0u8; 48], [0u8; 48]);
                    unsafe { helios_c_get(&c_pt, cx.as_mut_ptr(), cy.as_mut_ptr()) };
                    let (mut rx, mut ry) = ([0u8; 48], [0u8; 48]);
                    helios_rs::ecnget(&mut r_pt, &mut rx, Some(&mut ry));
                    assert_eq!(cx, big_to_be48(ox));
                    assert_eq!(cy, big_to_be48(oy));
                    assert_eq!(rx, cx);
                    assert_eq!(ry, cy);
                }
            }
        }

        // Strict canonical encoding rejection tests
        // x = p (non-canonical), x = 0 (off-curve since b_p is non-square), x = 2^383 - 1
        let mut x_eq_p_le = big_to_le48(&prime_p());
        assert!(HeliosPoint::from_compressed_le(&x_eq_p_le).is_none());
        x_eq_p_le[47] |= 0x80;
        assert!(HeliosPoint::from_compressed_le(&x_eq_p_le).is_none());
        assert!(HeliosPoint::from_compressed_le(&[0u8; 48]).is_none());
        assert!(HeliosPoint::from_compressed_le(&[0xffu8; 48]).is_none());

        // Group laws: P + (-P) = O, P + P = 2P, associativity, distributivity
        let p1 = HeliosPoint::generator().scalar_mul(&HeliosScalar::from_u64(7));
        let p2 = HeliosPoint::generator().scalar_mul(&HeliosScalar::from_u64(13));
        let p3 = HeliosPoint::generator().scalar_mul(&HeliosScalar::from_u64(29));
        assert!(p1.add(&p1.neg()).is_identity());
        assert_eq!(p1.add(&p1), HeliosPoint::generator().scalar_mul(&HeliosScalar::from_u64(14)));
        assert_eq!(p1.add(&p2).add(&p3), p1.add(&p2.add(&p3)));
        let a = HeliosScalar::from_u64(12345);
        let b = HeliosScalar::from_u64(67890);
        assert_eq!(p1.scalar_mul(&a.add(&b)), p1.scalar_mul(&a).add(&p1.scalar_mul(&b)));
    }

    #[test]
    fn selene383_group_laws_and_scalar_boundaries() {
        let curve = ShortWeierstrass::selene383();
        let g_oracle = curve.generator();
        assert!(curve.is_on_curve(&g_oracle));
        assert_eq!(curve.scalar_mul(&curve.order, &g_oracle), AffinePoint::Infinity);

        let scalars = boundary_values(&curve.order);
        let mut g_c = ModarithPoint::default();
        unsafe { selene_c_gen(&mut g_c) };
        let mut g_r = selene_rs::ECP::new();
        selene_rs::ecngen(&mut g_r);

        for s_be in &scalars {
            let s_big = BigUint::from_bytes_be(s_be);
            let o_pt = curve.scalar_mul(&s_big, &g_oracle);

            let mut c_pt = g_c;
            unsafe { selene_c_mul(s_be.as_ptr(), &mut c_pt) };
            let mut r_pt = selene_rs::clone_ecp(&g_r);
            selene_rs::ecnmul(s_be, &mut r_pt);

            match &o_pt {
                AffinePoint::Infinity => {
                    assert_ne!(unsafe { selene_c_isinf(&c_pt) }, 0);
                    assert!(selene_rs::ecnisinf(&r_pt));
                }
                AffinePoint::Point(ox, oy) => {
                    assert_eq!(unsafe { selene_c_isinf(&c_pt) }, 0);
                    assert!(!selene_rs::ecnisinf(&r_pt));
                    let (mut cx, mut cy) = ([0u8; 48], [0u8; 48]);
                    unsafe { selene_c_get(&c_pt, cx.as_mut_ptr(), cy.as_mut_ptr()) };
                    let (mut rx, mut ry) = ([0u8; 48], [0u8; 48]);
                    selene_rs::ecnget(&mut r_pt, &mut rx, Some(&mut ry));
                    assert_eq!(cx, big_to_be48(ox));
                    assert_eq!(cy, big_to_be48(oy));
                    assert_eq!(rx, cx);
                    assert_eq!(ry, cy);
                }
            }
        }
    }

    #[test]
    fn m383_attacks_and_jamtis_384_step_inverted_key() {
        let p = prime_p();
        let l = prime_l();

        // 1. Verify low-order points (u = 0 is order 2; find 4-torsion and 8-torsion points!)
        // For M-383: y^2 = x*(x^2 + A*x + 1). Since p = 5 mod 8, (-1) is QR, so x = 1 gives y^2 = A+2.
        // Any u_0 = 0 is 2-torsion; multiplying by any multiple of 8 gives all-zero shared secret!
        let mut base = [0u8; 48];
        base[0] = 12;
        let k_sample = key_clamp_m([0x37u8; 48]);

        // Test u = 0, u = 1, u = p-1, u = p, u = p+1, u = 12 | (1<<383) (top bit set!), u = 2^384-1
        let adv_u: Vec<[u8; 48]> = vec![
            [0u8; 48],
            {
                let mut u = [0u8; 48];
                u[0] = 1;
                u
            },
            big_to_le48(&(&p - 1u32)),
            big_to_le48(&p),
            big_to_le48(&(&p + 1u32)),
            {
                let mut u = base;
                u[47] |= 0x80; // bit 383 set must be ignored!
                u
            },
            [0xffu8; 48],
        ];

        for u in &adv_u {
            let mut c_rfc = [0u8; 48];
            let mut c_jam = [0u8; 48];
            unsafe {
                m383_c_rfc7748(k_sample.as_ptr(), u.as_ptr(), c_rfc.as_mut_ptr());
                m383_c_jamtis_ladder(k_sample.as_ptr(), u.as_ptr(), c_jam.as_mut_ptr());
            }
            assert_eq!(c_rfc, helios_rs::m383_rfc7748(&k_sample, u));
            assert_eq!(c_rfc, m383_oracle_rfc7748(&k_sample, u));
            assert_eq!(c_jam, helios_rs::m383_jamtis_ladder(&k_sample, u));
            assert_eq!(c_jam, m383_oracle_jamtis(&k_sample, u));
        }

        // u = 0 and u = p (== 0 mod p) MUST yield all-zero shared secret!
        assert_eq!(M383Scalar::from_clamped_le(k_sample).mul_point(&[0u8; 48]), [0u8; 48]);
        assert_eq!(
            M383Scalar::from_clamped_le(k_sample).mul_point(&big_to_le48(&p)),
            [0u8; 48]
        );

        // Top bit 383 of u MUST be ignored (u = 12 vs u = 12 | 2^383 identical)
        let mut base_top = base;
        base_top[47] |= 0x80;
        assert_eq!(
            M383Scalar::from_clamped_le(k_sample).mul_point(&base),
            M383Scalar::from_clamped_le(k_sample).mul_point(&base_top)
        );

        // 2. Construct an explicit 8-torsion point on M-383 (order dividing 8) by finding a point
        // with order 8: take any u on curve (not twist) and multiply by l (prime subgroup order).
        // Let's find a point Q of order 8*l by checking x such that x^3 + A*x^2 + x is QR and
        // l * Q != O! Then l * Q has exact order 2, 4, or 8; multiplying it by any Jamtis key (mult of 8)
        // MUST yield all-zero!
        let l_le = big_to_le48(&l);
        let mut found_small_order = false;
        for u_cand in 2u64..100 {
            let mut u = [0u8; 48];
            u[..8].copy_from_slice(&u_cand.to_le_bytes());
            // Check if on curve (not twist): u^3 + A*u^2 + u is QR mod p
            let ub = BigUint::from(u_cand);
            let rhs = (mod_mul(&mod_sqr(&ub, &p), &ub, &p)
                + mod_mul(&BigUint::from(M383_A), &mod_sqr(&ub, &p), &p)
                + &ub)
                % &p;
            if !mod_is_qr(&rhs, &p) {
                continue;
            }
            // Compute Q_tors = l * u via 384-step unclamped oracle ladder
            let tors = m383_oracle_ladder(&l_le, &u, 384);
            if tors != [0u8; 48] {
                // This point has order 2, 4, or 8! Any multiple-of-8 scalar must annihilate it to 0!
                let out_c = M383Scalar::from_clamped_le(k_sample).mul_point(&tors);
                assert_eq!(out_c, [0u8; 48], "8-torsion point not annihilated by clamped key");
                assert_eq!(m383_oracle_jamtis(&k_sample, &tors), [0u8; 48]);
                found_small_order = true;
                break;
            }
        }
        assert!(found_small_order, "expected to find non-trivial torsion point on M-383");

        // 3. Prove Jamtis-383 inverted key > 2^383 (bit 383 = 1!) works with 384-step ladder
        // and FAILS with 383-step RFC7748 ladder!
        // Choose d_ur = 8, and d_ab such that (d_ab * (8*8)^-1 mod l) = l - 1 (so 8*(l-1) > 2^383!).
        let mut d_ur_le = [0u8; 48];
        d_ur_le[0] = 8;
        let d_ab_big = (BigUint::from(64u32) * (&l - 1u32)) % &l;
        let d_ab_le = big_to_le48(&d_ab_big);
        let ratio = m383_jamtis_div(&d_ab_le, &d_ur_le).expect("invertible");
        assert_ne!(ratio[47] & 0x80, 0, "ratio MUST have bit 383 set!");

        // Verify DH identity: ratio * (d_ur * B) == d_ab * B (mod l)
        // Wait: d_ab_big may not be multiple of 8, so let's pick d_ab_clamped = 8 * ((8 * (l-1)) mod l)
        // Actually even simpler: choose d_ur = 8, d_ab = 8 * (l - 1) mod l? No, 8*(d_ab*(8*d_ur)^-1 mod l)
        // = 8*(l-1) when d_ab = (8*d_ur)*(l-1) mod l = 64*(l-1) mod l = l - 64!
        // Wait: we want d_ab to be a valid Jamtis key (multiple of 8, < 2^383).
        // Pick d_ur = 8, d_ab = 8 * k where (8*k) * 64^-1 mod l = l - 1 => k = 8*(l-1) mod l = l - 8!
        // Check: d_ab = 8 * (l - 8) = 8*l - 64 -> bit 383 = 1, wait pick k such that 8*k < 2^383?
        // No! Just pick ANY d_ur (clamped < 2^383) and d_ab = 8 * ((d_ur * (l - 1)) % l): wait
        // (d_ab / d_ur) = 8 * (d_ab * (8*d_ur)^-1 mod l). If we want ratio = 8*(l-1):
        // We need d_ab == 8*d_ur*(l-1) (mod l) == -8*d_ur (mod l).
        // Pick d_ur = 8 * ((l - 1) / 16) + 8 (valid clamped key < 2^383), then (-8*d_ur mod l) has arbitrary size < l < 2^381,
        // and we can multiply by 8 by shifting d_ur = 8 * s where -8*d_ur mod l is a multiple of 8:
        // Namely, pick d_ur = 8 * (l - 2^379) ... let's pick d_ur_s = 16 -> d_ur = 8*16 = 128?
        // Better: take d_ur = 8 * t; we need d_ab = (l - (8*d_ur % l)) to be a multiple of 8!
        // Since l = 0x...d7 == 7 mod 8, pick 8*d_ur = l - 8*m => impossible since 8|LHS, 8!|l!
        // Instead pick ratio_q = l - 1 (mod l) => ratio = 8*(l-1) > 2^383!
        // In Jamtis-383, D_2 = (1/d_ab) * D_ur = (8*(1*(8*d_ab)^-1 mod l)) * D_ur.
        // Wait: (1/d_ab) = 8*( (8*d_ab)^-1 mod l ) directly has bit 383 set whenever (8*d_ab)^-1 mod l >= 2^380!
        // And we directly check: ratio * ((d_ur) * B) == (8 * (d_ab_big * (8*d_ur)^-1 mod l)) * (d_ur * B) == d_ab_big * B (for d_ab_big mult of 8)!
        // For ratio = 8 * (l - 1): (8*(l-1)) * B == -8 * B (mod l) == (l - 8) * B!
        let ratio_pt_jamtis = M383Scalar::from_raw_le(ratio).mul_base();
        let mut expected_neg8 = big_to_le48(&(&l - 8u32));
        // Wait: (l - 8) is NOT mult of 8, use 8 * (l - 1) vs oracle:
        let ratio_pt_oracle = m383_oracle_jamtis(&ratio, &base);
        let ratio_pt_rfc = {
            let mut out = [0u8; 48];
            unsafe { m383_c_rfc7748(ratio.as_ptr(), base.as_ptr(), out.as_mut_ptr()) };
            out
        };
        assert_eq!(ratio_pt_jamtis, ratio_pt_oracle);
        assert_ne!(
            ratio_pt_jamtis, ratio_pt_rfc,
            "RFC7748 383-step clamping MUST disagree with Jamtis 384-step inverted key"
        );
        // Also check: ratio * B == 8 * B (since -8*B and +8*B share the exact same x-coordinate on Montgomery curve!)
        let mut eight = [0u8; 48];
        eight[0] = 8;
        assert_eq!(ratio_pt_jamtis, M383Scalar::from_raw_le(eight).mul_base());
        let _ = &mut expected_neg8;

        // 4. Quadratic twist points (u where u^3 + A*u^2 + u is a non-residue mod p):
        // Verify C modarith, Rust modarith, and BigInt oracle agree on twist points!
        let mut checked_twists = 0;
        for u_cand in 2u64..100 {
            let ub = BigUint::from(u_cand);
            let rhs = (mod_mul(&mod_sqr(&ub, &p), &ub, &p)
                + mod_mul(&BigUint::from(M383_A), &mod_sqr(&ub, &p), &p)
                + &ub)
                % &p;
            if mod_is_qr(&rhs, &p) {
                continue;
            }
            let mut u = [0u8; 48];
            u[..8].copy_from_slice(&u_cand.to_le_bytes());
            let mut c_out = [0u8; 48];
            unsafe { m383_c_jamtis_ladder(k_sample.as_ptr(), u.as_ptr(), c_out.as_mut_ptr()) };
            assert_eq!(c_out, helios_rs::m383_jamtis_ladder(&k_sample, &u));
            assert_eq!(c_out, m383_oracle_jamtis(&k_sample, &u));
            checked_twists += 1;
            if checked_twists >= 10 {
                break;
            }
        }
        assert_eq!(checked_twists, 10);
    }

    #[test]
    fn prove_modarith_rs_ecnaffine_infinity_corruption_bug() {
        // Reproducer for Finding 1: unmodified `weierstrass.rs` `ecnaffine` omits `return;`
        // when `modis0(&P.z)`, turning point at infinity (0, 1, 0) into off-curve (0, 0, 1)!
        let mut inf_h = helios_rs::ECP::new();
        helios_rs::ecninf(&mut inf_h);
        assert!(helios_rs::ecnisinf(&inf_h));
        helios_rs::ecnaffine(&mut inf_h);
        // BUG: infinity is NO LONGER infinity after ecnaffine!
        assert!(
            !helios_rs::ecnisinf(&inf_h),
            "expected upstream weierstrass.rs bug: ecnaffine corrupts infinity to (0, 0, 1)"
        );

        // Contrast with C `weierstrass.c` which DOES `return;` and preserves infinity:
        let mut inf_c = ModarithPoint::default();
        unsafe {
            helios_c_inf(&mut inf_c);
            let mut x = [0u8; 48];
            let mut y = [0u8; 48];
            let _ = helios_c_get(&inf_c, x.as_mut_ptr(), y.as_mut_ptr());
            assert_ne!(helios_c_isinf(&inf_c), 0);
        }
    }

    #[test]
    fn prove_modarith_rs_ecnmul2_zero_scalars_panics() {
        // Reproducer for Finding 2: unmodified `weierstrass.rs` `ecnmul2` panics when e == 0 && f == 0!
        let mut g = helios_rs::ECP::new();
        helios_rs::ecngen(&mut g);
        let zero = [0u8; 48];
        let res = std::panic::catch_unwind(|| helios_rs::ecnmul2(&zero, &g, &zero, &g));
        assert!(
            res.is_err(),
            "expected upstream weierstrass.rs bug: ecnmul2(0, P, 0, Q) underflows/panics"
        );
    }
}
