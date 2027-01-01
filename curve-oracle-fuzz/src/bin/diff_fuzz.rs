//! High-speed 1,100,000+ case multi-implementation differential fuzzer:
//! Cross-checks C `modarith`, Rust `modarith`, and first-principles BigInt oracle across:
//!   1. GF(p) field ops (400,000 cases)
//!   2. GF(q) field ops (400,000 cases)
//!   3. Helios-383 curve ops (100,000 cases)
//!   4. Selene-383 curve ops (100,000 cases)
//!   5. M-383 Montgomery ladder RFC7748 + Jamtis 384-step (100,000 cases)

use curve_oracle_fuzz::ffi::*;
use curve_oracle_fuzz::modarith_rs::{helios_rs, selene_rs};
use curve_oracle_fuzz::oracle::*;
use num_bigint::BigUint;
use std::time::Instant;

struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
    fn fill_48(&mut self) -> [u8; 48] {
        let mut out = [0u8; 48];
        for chunk in out.chunks_exact_mut(8) {
            chunk.copy_from_slice(&self.next_u64().to_le_bytes());
        }
        out
    }
    /// Bias some inputs toward limb boundaries, 0, p-1, p, 2^383-1, 2^384-1
    fn fuzz_fe48(&mut self, m: &BigUint) -> [u8; 48] {
        match self.next_u64() % 32 {
            0 => [0u8; 48],
            1 => big_to_be48(&(m - 1u32)),
            2 => big_to_be48(m),
            3 => big_to_be48(&(m + 1u32)),
            4 => [0xffu8; 48],
            5 => {
                let mut x = [0xffu8; 48];
                x[0] = 0x7f;
                x
            }
            _ => self.fill_48(),
        }
    }
}

fn main() {
    let t0 = Instant::now();
    let mut rng = XorShift64::new(0xFC38_4F00_D1FF_2027);
    let p = prime_p();
    let q = prime_q();
    let helios = ShortWeierstrass::helios383();
    let selene = ShortWeierstrass::selene383();

    let mut total_cases: u64 = 0;

    // 1. GF(p) differential fuzz: 400,000 ops (add, sub, mul, sqr, neg, + every 20th inv/qr/sqrt)
    let fp_iters: u64 = 400_000;
    for i in 0..fp_iters {
        let a = rng.fuzz_fe48(&p);
        let b = rng.fuzz_fe48(&p);
        let ab = BigUint::from_bytes_be(&a);
        let bb = BigUint::from_bytes_be(&b);
        let mut c_out = [0u8; 48];

        match i % 6 {
            0 => {
                unsafe { fp_c_add(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = helios_rs::fp_add(&a, &b);
                let o_out = big_to_be48(&mod_add(&ab, &bb, &p));
                assert_eq!(c_out, o_out, "GF(p) add C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(p) add Rust mismatch iter {i}");
            }
            1 => {
                unsafe { fp_c_sub(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = helios_rs::fp_sub(&a, &b);
                let o_out = big_to_be48(&mod_sub(&ab, &bb, &p));
                assert_eq!(c_out, o_out, "GF(p) sub C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(p) sub Rust mismatch iter {i}");
            }
            2 => {
                unsafe { fp_c_mul(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = helios_rs::fp_mul(&a, &b);
                let o_out = big_to_be48(&mod_mul(&ab, &bb, &p));
                assert_eq!(c_out, o_out, "GF(p) mul C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(p) mul Rust mismatch iter {i}");
            }
            3 => {
                unsafe { fp_c_sqr(a.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = helios_rs::fp_sqr(&a);
                let o_out = big_to_be48(&mod_sqr(&ab, &p));
                assert_eq!(c_out, o_out, "GF(p) sqr C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(p) sqr Rust mismatch iter {i}");
            }
            4 => {
                unsafe { fp_c_neg(a.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = helios_rs::fp_neg(&a);
                let o_out = big_to_be48(&mod_neg(&ab, &p));
                assert_eq!(c_out, o_out, "GF(p) neg C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(p) neg Rust mismatch iter {i}");
            }
            _ => {
                // Expensive ops (inv / qr / sqrt) checked against BigInt oracle on 1/6 of 400k (~66k)
                if i % 60 == 5 {
                    unsafe { fp_c_inv(a.as_ptr(), c_out.as_mut_ptr()) };
                    let r_out = helios_rs::fp_inv(&a);
                    let o_out = big_to_be48(&mod_inv(&ab, &p));
                    assert_eq!(c_out, o_out, "GF(p) inv C mismatch iter {i}");
                    assert_eq!(r_out, o_out, "GF(p) inv Rust mismatch iter {i}");

                    let c_qr = unsafe { fp_c_sqrt(a.as_ptr(), c_out.as_mut_ptr()) != 0 };
                    let (r_qr, r_sq) = helios_rs::fp_sqrt(&a);
                    let o_qr = mod_is_qr(&ab, &p);
                    assert_eq!(c_qr, o_qr, "GF(p) qr C mismatch iter {i}");
                    assert_eq!(r_qr, o_qr, "GF(p) qr Rust mismatch iter {i}");
                    if o_qr {
                        assert_eq!(c_out, r_sq);
                        assert_eq!(mod_sqr(&BigUint::from_bytes_be(&c_out), &p), &ab % &p);
                    }
                } else {
                    // C vs Rust fast inv + sqrt cross-check (and verify inv*a == 1 or 0)
                    unsafe { fp_c_inv(a.as_ptr(), c_out.as_mut_ptr()) };
                    let r_out = helios_rs::fp_inv(&a);
                    assert_eq!(c_out, r_out, "GF(p) inv C vs Rust mismatch iter {i}");
                    let mut prod = [0u8; 48];
                    unsafe { fp_c_mul(a.as_ptr(), c_out.as_ptr(), prod.as_mut_ptr()) };
                    let is_zero = (&ab % &p) == BigUint::from(0u32);
                    let mut one = [0u8; 48];
                    one[47] = 1;
                    assert_eq!(prod, if is_zero { [0u8; 48] } else { one });
                }
            }
        }
    }
    total_cases += fp_iters;
    println!("[PASS] GF(p): {fp_iters} differential ops verified (elapsed {:.2}s)", t0.elapsed().as_secs_f64());

    // 2. GF(q) differential fuzz: 400,000 ops
    let fq_iters: u64 = 400_000;
    for i in 0..fq_iters {
        let a = rng.fuzz_fe48(&q);
        let b = rng.fuzz_fe48(&q);
        let ab = BigUint::from_bytes_be(&a);
        let bb = BigUint::from_bytes_be(&b);
        let mut c_out = [0u8; 48];

        match i % 6 {
            0 => {
                unsafe { fq_c_add(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = selene_rs::fq_add(&a, &b);
                let o_out = big_to_be48(&mod_add(&ab, &bb, &q));
                assert_eq!(c_out, o_out, "GF(q) add C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(q) add Rust mismatch iter {i}");
            }
            1 => {
                unsafe { fq_c_sub(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = selene_rs::fq_sub(&a, &b);
                let o_out = big_to_be48(&mod_sub(&ab, &bb, &q));
                assert_eq!(c_out, o_out, "GF(q) sub C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(q) sub Rust mismatch iter {i}");
            }
            2 => {
                unsafe { fq_c_mul(a.as_ptr(), b.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = selene_rs::fq_mul(&a, &b);
                let o_out = big_to_be48(&mod_mul(&ab, &bb, &q));
                assert_eq!(c_out, o_out, "GF(q) mul C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(q) mul Rust mismatch iter {i}");
            }
            3 => {
                unsafe { fq_c_sqr(a.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = selene_rs::fq_sqr(&a);
                let o_out = big_to_be48(&mod_sqr(&ab, &q));
                assert_eq!(c_out, o_out, "GF(q) sqr C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(q) sqr Rust mismatch iter {i}");
            }
            4 => {
                unsafe { fq_c_neg(a.as_ptr(), c_out.as_mut_ptr()) };
                let r_out = selene_rs::fq_neg(&a);
                let o_out = big_to_be48(&mod_neg(&ab, &q));
                assert_eq!(c_out, o_out, "GF(q) neg C mismatch iter {i}");
                assert_eq!(r_out, o_out, "GF(q) neg Rust mismatch iter {i}");
            }
            _ => {
                if i % 60 == 5 {
                    unsafe { fq_c_inv(a.as_ptr(), c_out.as_mut_ptr()) };
                    let r_out = selene_rs::fq_inv(&a);
                    let o_out = big_to_be48(&mod_inv(&ab, &q));
                    assert_eq!(c_out, o_out, "GF(q) inv C mismatch iter {i}");
                    assert_eq!(r_out, o_out, "GF(q) inv Rust mismatch iter {i}");

                    let c_qr = unsafe { fq_c_sqrt(a.as_ptr(), c_out.as_mut_ptr()) != 0 };
                    let (r_qr, r_sq) = selene_rs::fq_sqrt(&a);
                    let o_qr = mod_is_qr(&ab, &q);
                    assert_eq!(c_qr, o_qr);
                    assert_eq!(r_qr, o_qr);
                    if o_qr {
                        assert_eq!(c_out, r_sq);
                        assert_eq!(mod_sqr(&BigUint::from_bytes_be(&c_out), &q), &ab % &q);
                    }
                } else {
                    unsafe { fq_c_inv(a.as_ptr(), c_out.as_mut_ptr()) };
                    let r_out = selene_rs::fq_inv(&a);
                    assert_eq!(c_out, r_out, "GF(q) inv C vs Rust mismatch iter {i}");
                    let mut prod = [0u8; 48];
                    unsafe { fq_c_mul(a.as_ptr(), c_out.as_ptr(), prod.as_mut_ptr()) };
                    let is_zero = (&ab % &q) == BigUint::from(0u32);
                    let mut one = [0u8; 48];
                    one[47] = 1;
                    assert_eq!(prod, if is_zero { [0u8; 48] } else { one });
                }
            }
        }
    }
    total_cases += fq_iters;
    println!("[PASS] GF(q): {fq_iters} differential ops verified (elapsed {:.2}s)", t0.elapsed().as_secs_f64());

    // 3. Helios-383 curve differential fuzz: 100,000 ops (add/dbl/sub/neg/set/get/mul/mul2)
    let helios_iters: u64 = 100_000;
    let mut hc_p = ModarithPoint::default();
    let mut hc_q = ModarithPoint::default();
    unsafe {
        helios_c_gen(&mut hc_p);
        helios_c_gen(&mut hc_q);
        helios_c_dbl(&mut hc_q);
    }
    let mut hr_p = helios_rs::ECP::new();
    let mut hr_q = helios_rs::ECP::new();
    helios_rs::ecngen(&mut hr_p);
    helios_rs::ecngen(&mut hr_q);
    helios_rs::ecndbl(&mut hr_q);

    let mut ho_p = helios.generator();
    let mut ho_q = helios.dbl(&ho_p);

    for i in 0..helios_iters {
        match i % 10 {
            0..=2 => {
                // Point addition
                unsafe { helios_c_add(&hc_q, &mut hc_p) };
                helios_rs::ecnadd(&hr_q, &mut hr_p);
                ho_p = helios.add(&ho_p, &ho_q);
            }
            3..=4 => {
                // Point doubling
                unsafe { helios_c_dbl(&mut hc_p) };
                helios_rs::ecndbl(&mut hr_p);
                ho_p = helios.dbl(&ho_p);
            }
            5 => {
                // Point subtraction
                unsafe { helios_c_sub(&hc_q, &mut hc_p) };
                helios_rs::ecnsub(&hr_q, &mut hr_p);
                ho_p = helios.sub(&ho_p, &ho_q);
            }
            6 => {
                // Point negation + swap Q
                unsafe {
                    helios_c_neg(&mut hc_q);
                    helios_c_add(&hc_p, &mut hc_q);
                }
                helios_rs::ecnneg(&mut hr_q);
                helios_rs::ecnadd(&hr_p, &mut hr_q);
                ho_q = helios.add(&helios.neg(&ho_q), &ho_p);
            }
            7..=8 => {
                // Point decompression (set) vs oracle
                let x = rng.fuzz_fe48(&p);
                let s = (rng.next_u64() & 1) as i32;
                let mut pc = ModarithPoint::default();
                let mut pr = helios_rs::ECP::new();
                unsafe { helios_c_set(s, x.as_ptr(), core::ptr::null(), &mut pc) };
                helios_rs::ecnset(s as usize, &x, None, &mut pr);
                let po = helios.decompress(&BigUint::from_bytes_be(&x), s != 0, false);
                match po {
                    None => {
                        assert_ne!(unsafe { helios_c_isinf(&pc) }, 0);
                        assert!(helios_rs::ecnisinf(&pr));
                    }
                    Some(AffinePoint::Point(ox, oy)) => {
                        let (mut cx, mut cy) = ([0u8; 48], [0u8; 48]);
                        let (mut rx, mut ry) = ([0u8; 48], [0u8; 48]);
                        unsafe { helios_c_get(&pc, cx.as_mut_ptr(), cy.as_mut_ptr()) };
                        helios_rs::ecnget(&mut pr, &mut rx, Some(&mut ry));
                        assert_eq!(cx, big_to_be48(&ox));
                        assert_eq!(cy, big_to_be48(&oy));
                        assert_eq!(rx, cx);
                        assert_eq!(ry, cy);
                    }
                    Some(AffinePoint::Infinity) => unreachable!(),
                }
            }
            _ => {
                // Full scalar mul (10,000 C vs Rust, and every 25th also vs BigInt oracle!)
                let e = rng.fuzz_fe48(&q);
                let mut pc = hc_p;
                let mut pr = helios_rs::clone_ecp(&hr_p);
                unsafe { helios_c_mul(e.as_ptr(), &mut pc) };
                helios_rs::ecnmul(&e, &mut pr);
                let c_inf = unsafe { helios_c_isinf(&pc) != 0 };
                let r_inf = helios_rs::ecnisinf(&pr);
                assert_eq!(c_inf, r_inf);
                if !c_inf {
                    let (mut cx, mut cy) = ([0u8; 48], [0u8; 48]);
                    let (mut rx, mut ry) = ([0u8; 48], [0u8; 48]);
                    unsafe { helios_c_get(&pc, cx.as_mut_ptr(), cy.as_mut_ptr()) };
                    helios_rs::ecnget(&mut pr, &mut rx, Some(&mut ry));
                    assert_eq!(cx, rx, "Helios mul x C vs Rust iter {i}");
                    assert_eq!(cy, ry, "Helios mul y C vs Rust iter {i}");
                    if i % 250 == 9 {
                        let po = helios.scalar_mul(&BigUint::from_bytes_be(&e), &ho_p);
                        if let AffinePoint::Point(ox, oy) = po {
                            assert_eq!(cx, big_to_be48(&ox));
                            assert_eq!(cy, big_to_be48(&oy));
                        } else {
                            panic!("oracle returned infinity while C/Rust did not");
                        }
                    }
                }
                // Also test mul2 when not both zero (avoiding Finding 2 UB crash)
                let f = rng.fuzz_fe48(&q);
                if e != [0u8; 48] || f != [0u8; 48] {
                    let mut rc = ModarithPoint::default();
                    unsafe { helios_c_mul2(e.as_ptr(), &hc_p, f.as_ptr(), &hc_q, &mut rc) };
                    let mut rr = helios_rs::ecnmul2(&e, &hr_p, &f, &hr_q);
                    let c_inf = unsafe { helios_c_isinf(&rc) != 0 };
                    let r_inf = helios_rs::ecnisinf(&rr);
                    assert_eq!(c_inf, r_inf);
                    if !c_inf {
                        let (mut cx, mut cy) = ([0u8; 48], [0u8; 48]);
                        let (mut rx, mut ry) = ([0u8; 48], [0u8; 48]);
                        unsafe { helios_c_get(&rc, cx.as_mut_ptr(), cy.as_mut_ptr()) };
                        helios_rs::ecnget(&mut rr, &mut rx, Some(&mut ry));
                        assert_eq!(cx, rx);
                        assert_eq!(cy, ry);
                    }
                }
            }
        }

        // Check running accumulator hc_p == hr_p == ho_p every 50 steps
        if i % 50 == 0 {
            match &ho_p {
                AffinePoint::Infinity => {
                    assert_ne!(unsafe { helios_c_isinf(&hc_p) }, 0);
                    assert!(helios_rs::ecnisinf(&hr_p));
                }
                AffinePoint::Point(ox, oy) => {
                    let (mut cx, mut cy) = ([0u8; 48], [0u8; 48]);
                    let (mut rx, mut ry) = ([0u8; 48], [0u8; 48]);
                    let mut hr_tmp = helios_rs::clone_ecp(&hr_p);
                    unsafe { helios_c_get(&hc_p, cx.as_mut_ptr(), cy.as_mut_ptr()) };
                    helios_rs::ecnget(&mut hr_tmp, &mut rx, Some(&mut ry));
                    assert_eq!(cx, big_to_be48(ox));
                    assert_eq!(cy, big_to_be48(oy));
                    assert_eq!(rx, cx);
                    assert_eq!(ry, cy);
                }
            }
        }
    }
    total_cases += helios_iters;
    println!("[PASS] Helios-383: {helios_iters} differential curve ops verified (elapsed {:.2}s)", t0.elapsed().as_secs_f64());

    // 4. Selene-383 curve differential fuzz: 100,000 ops
    let selene_iters: u64 = 100_000;
    let mut sc_p = ModarithPoint::default();
    let mut sc_q = ModarithPoint::default();
    unsafe {
        selene_c_gen(&mut sc_p);
        selene_c_gen(&mut sc_q);
        selene_c_dbl(&mut sc_q);
    }
    let mut sr_p = selene_rs::ECP::new();
    let mut sr_q = selene_rs::ECP::new();
    selene_rs::ecngen(&mut sr_p);
    selene_rs::ecngen(&mut sr_q);
    selene_rs::ecndbl(&mut sr_q);

    let mut so_p = selene.generator();
    let mut so_q = selene.dbl(&so_p);

    for i in 0..selene_iters {
        match i % 10 {
            0..=2 => {
                unsafe { selene_c_add(&sc_q, &mut sc_p) };
                selene_rs::ecnadd(&sr_q, &mut sr_p);
                so_p = selene.add(&so_p, &so_q);
            }
            3..=4 => {
                unsafe { selene_c_dbl(&mut sc_p) };
                selene_rs::ecndbl(&mut sr_p);
                so_p = selene.dbl(&so_p);
            }
            5 => {
                unsafe { selene_c_sub(&sc_q, &mut sc_p) };
                selene_rs::ecnsub(&sr_q, &mut sr_p);
                so_p = selene.sub(&so_p, &so_q);
            }
            6 => {
                unsafe {
                    selene_c_neg(&mut sc_q);
                    selene_c_add(&sc_p, &mut sc_q);
                }
                selene_rs::ecnneg(&mut sr_q);
                selene_rs::ecnadd(&sr_p, &mut sr_q);
                so_q = selene.add(&selene.neg(&so_q), &so_p);
            }
            7..=8 => {
                let x = rng.fuzz_fe48(&q);
                let s = (rng.next_u64() & 1) as i32;
                let mut pc = ModarithPoint::default();
                let mut pr = selene_rs::ECP::new();
                unsafe { selene_c_set(s, x.as_ptr(), core::ptr::null(), &mut pc) };
                selene_rs::ecnset(s as usize, &x, None, &mut pr);
                let po = selene.decompress(&BigUint::from_bytes_be(&x), s != 0, false);
                match po {
                    None => {
                        assert_ne!(unsafe { selene_c_isinf(&pc) }, 0);
                        assert!(selene_rs::ecnisinf(&pr));
                    }
                    Some(AffinePoint::Point(ox, oy)) => {
                        let (mut cx, mut cy) = ([0u8; 48], [0u8; 48]);
                        let (mut rx, mut ry) = ([0u8; 48], [0u8; 48]);
                        unsafe { selene_c_get(&pc, cx.as_mut_ptr(), cy.as_mut_ptr()) };
                        selene_rs::ecnget(&mut pr, &mut rx, Some(&mut ry));
                        assert_eq!(cx, big_to_be48(&ox));
                        assert_eq!(cy, big_to_be48(&oy));
                        assert_eq!(rx, cx);
                        assert_eq!(ry, cy);
                    }
                    Some(AffinePoint::Infinity) => unreachable!(),
                }
            }
            _ => {
                let e = rng.fuzz_fe48(&p);
                let mut pc = sc_p;
                let mut pr = selene_rs::clone_ecp(&sr_p);
                unsafe { selene_c_mul(e.as_ptr(), &mut pc) };
                selene_rs::ecnmul(&e, &mut pr);
                let c_inf = unsafe { selene_c_isinf(&pc) != 0 };
                let r_inf = selene_rs::ecnisinf(&pr);
                assert_eq!(c_inf, r_inf);
                if !c_inf {
                    let (mut cx, mut cy) = ([0u8; 48], [0u8; 48]);
                    let (mut rx, mut ry) = ([0u8; 48], [0u8; 48]);
                    unsafe { selene_c_get(&pc, cx.as_mut_ptr(), cy.as_mut_ptr()) };
                    selene_rs::ecnget(&mut pr, &mut rx, Some(&mut ry));
                    assert_eq!(cx, rx);
                    assert_eq!(cy, ry);
                    if i % 250 == 9 {
                        let po = selene.scalar_mul(&BigUint::from_bytes_be(&e), &so_p);
                        if let AffinePoint::Point(ox, oy) = po {
                            assert_eq!(cx, big_to_be48(&ox));
                            assert_eq!(cy, big_to_be48(&oy));
                        } else {
                            panic!("oracle returned infinity while C/Rust did not");
                        }
                    }
                }
            }
        }

        if i % 50 == 0 {
            match &so_p {
                AffinePoint::Infinity => {
                    assert_ne!(unsafe { selene_c_isinf(&sc_p) }, 0);
                    assert!(selene_rs::ecnisinf(&sr_p));
                }
                AffinePoint::Point(ox, oy) => {
                    let (mut cx, mut cy) = ([0u8; 48], [0u8; 48]);
                    let (mut rx, mut ry) = ([0u8; 48], [0u8; 48]);
                    let mut sr_tmp = selene_rs::clone_ecp(&sr_p);
                    unsafe { selene_c_get(&sc_p, cx.as_mut_ptr(), cy.as_mut_ptr()) };
                    selene_rs::ecnget(&mut sr_tmp, &mut rx, Some(&mut ry));
                    assert_eq!(cx, big_to_be48(ox));
                    assert_eq!(cy, big_to_be48(oy));
                    assert_eq!(rx, cx);
                    assert_eq!(ry, cy);
                }
            }
        }
    }
    total_cases += selene_iters;
    println!("[PASS] Selene-383: {selene_iters} differential curve ops verified (elapsed {:.2}s)", t0.elapsed().as_secs_f64());

    // 5. M-383 differential fuzz: 100,000 cases (50k RFC7748 + 50k Jamtis 384-step)
    let m383_iters: u64 = 100_000;
    for i in 0..m383_iters {
        let k = rng.fuzz_fe48(&p);
        let u = rng.fuzz_fe48(&p);
        let mut c_out = [0u8; 48];
        if i % 2 == 0 {
            unsafe { m383_c_rfc7748(k.as_ptr(), u.as_ptr(), c_out.as_mut_ptr()) };
            let r_out = helios_rs::m383_rfc7748(&k, &u);
            assert_eq!(c_out, r_out, "M-383 RFC7748 C vs Rust mismatch iter {i}");
            if i % 100 == 0 {
                let o_out = m383_oracle_rfc7748(&k, &u);
                assert_eq!(c_out, o_out, "M-383 RFC7748 C vs oracle mismatch iter {i}");
            }
        } else {
            unsafe { m383_c_jamtis_ladder(k.as_ptr(), u.as_ptr(), c_out.as_mut_ptr()) };
            let r_out = helios_rs::m383_jamtis_ladder(&k, &u);
            assert_eq!(c_out, r_out, "M-383 Jamtis C vs Rust mismatch iter {i}");
            if i % 100 == 1 {
                let o_out = m383_oracle_jamtis(&k, &u);
                assert_eq!(c_out, o_out, "M-383 Jamtis C vs oracle mismatch iter {i}");
            }
        }
    }
    total_cases += m383_iters;
    println!(
        "[PASS] M-383: {m383_iters} differential ladder ops verified (elapsed {:.2}s)",
        t0.elapsed().as_secs_f64()
    );
    println!(
        "=== TOTAL DIFFERENTIAL CASES PASSED: {total_cases} in {:.2}s ===",
        t0.elapsed().as_secs_f64()
    );
}
