/* Minimal standalone reproducer for tevador/modarith@0a576c4 `weierstrass.rs:287-297`.
 * Run in one command from repo root:
 *   cargo run --release -p curve-oracle-fuzz --example repro_ecnaffine_inf
 */
use curve_oracle_fuzz::modarith_rs::helios_rs::{ecnaffine, ecninf, ecnisinf, ECP};

fn main() {
    let mut p = ECP::new();
    ecninf(&mut p);
    println!("Before ecnaffine: isinf={}", ecnisinf(&p));
    ecnaffine(&mut p);
    println!("After  ecnaffine: isinf={} (BUG: expected true)", ecnisinf(&p));
    assert!(!ecnisinf(&p), "bug no longer reproduces");
}
