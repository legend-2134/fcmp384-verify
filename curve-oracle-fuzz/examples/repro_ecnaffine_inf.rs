//! Minimal standalone reproducer for tevador/modarith@0a576c4 `weierstrass.rs:287-297`:
//! `ecnaffine` omits `return;` inside `if modis0(&P.z)`, corrupting infinity (0,1,0) -> (0,0,1).
use curve_oracle_fuzz::modarith_rs::helios_rs::{ecnaffine, ecninf, ecnisinf, ECP};

fn main() {
    let mut p = ECP::new();
    ecninf(&mut p);
    println!("Before ecnaffine: isinf={}", ecnisinf(&p));
    ecnaffine(&mut p);
    println!("After  ecnaffine: isinf={} (BUG: expected true)", ecnisinf(&p));
    assert!(!ecnisinf(&p), "bug no longer reproduces");
}
