fn main() {
    println!("cargo:rerun-if-changed=csrc/modarith_ffi.h");
    println!("cargo:rerun-if-changed=csrc/helios383_c.c");
    println!("cargo:rerun-if-changed=csrc/selene383_c.c");
    println!("cargo:rerun-if-changed=generated/c/weierstrass_helios383.c");
    println!("cargo:rerun-if-changed=generated/c/weierstrass_selene383.c");

    cc::Build::new()
        .file("csrc/helios383_c.c")
        .include("csrc/inc_helios")
        .flag("-std=c11")
        .flag("-O2")
        .flag("-Wall")
        .flag("-Wextra")
        .flag("-Werror")
        .compile("modarith_helios383");

    cc::Build::new()
        .file("csrc/selene383_c.c")
        .include("csrc/inc_selene")
        .flag("-std=c11")
        .flag("-O2")
        .flag("-Wall")
        .flag("-Wextra")
        .flag("-Werror")
        .compile("modarith_selene383");
}
