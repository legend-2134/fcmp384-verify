use core::mem::{align_of, size_of};
use std::os::raw::c_int;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModarithPoint {
    pub x: [u64; 7],
    pub y: [u64; 7],
    pub z: [u64; 7],
}

const _: () = assert!(size_of::<ModarithPoint>() == 21 * 8);
const _: () = assert!(align_of::<ModarithPoint>() == align_of::<u64>());

extern "C" {
    pub fn fp_c_imp_exp(a: *const u8, out: *mut u8);
    pub fn fp_c_add(a: *const u8, b: *const u8, out: *mut u8);
    pub fn fp_c_sub(a: *const u8, b: *const u8, out: *mut u8);
    pub fn fp_c_mul(a: *const u8, b: *const u8, out: *mut u8);
    pub fn fp_c_sqr(a: *const u8, out: *mut u8);
    pub fn fp_c_neg(a: *const u8, out: *mut u8);
    pub fn fp_c_inv(a: *const u8, out: *mut u8);
    pub fn fp_c_qr(a: *const u8) -> c_int;
    pub fn fp_c_sqrt(a: *const u8, out: *mut u8) -> c_int;

    pub fn helios_c_gen(p: *mut ModarithPoint);
    pub fn helios_c_inf(p: *mut ModarithPoint);
    pub fn helios_c_isinf(p: *const ModarithPoint) -> c_int;
    pub fn helios_c_set(s: c_int, x: *const u8, y_opt: *const u8, p: *mut ModarithPoint);
    pub fn helios_c_get(p: *const ModarithPoint, x_out: *mut u8, y_out_opt: *mut u8) -> c_int;
    pub fn helios_c_neg(p: *mut ModarithPoint);
    pub fn helios_c_add(q: *const ModarithPoint, p: *mut ModarithPoint);
    pub fn helios_c_sub(q: *const ModarithPoint, p: *mut ModarithPoint);
    pub fn helios_c_dbl(p: *mut ModarithPoint);
    pub fn helios_c_mul(scalar_be: *const u8, p: *mut ModarithPoint);
    pub fn helios_c_mul2(
        e_be: *const u8,
        p: *const ModarithPoint,
        f_be: *const u8,
        q: *const ModarithPoint,
        r: *mut ModarithPoint,
    );
    pub fn helios_c_cmp(p: *const ModarithPoint, q: *const ModarithPoint) -> c_int;

    pub fn m383_c_rfc7748(bk_le: *const u8, bu_le: *const u8, bv_le: *mut u8);
    pub fn m383_c_jamtis_ladder(bk_le: *const u8, bu_le: *const u8, bv_le: *mut u8);

    pub fn fq_c_imp_exp(a: *const u8, out: *mut u8);
    pub fn fq_c_add(a: *const u8, b: *const u8, out: *mut u8);
    pub fn fq_c_sub(a: *const u8, b: *const u8, out: *mut u8);
    pub fn fq_c_mul(a: *const u8, b: *const u8, out: *mut u8);
    pub fn fq_c_sqr(a: *const u8, out: *mut u8);
    pub fn fq_c_neg(a: *const u8, out: *mut u8);
    pub fn fq_c_inv(a: *const u8, out: *mut u8);
    pub fn fq_c_qr(a: *const u8) -> c_int;
    pub fn fq_c_sqrt(a: *const u8, out: *mut u8) -> c_int;

    pub fn selene_c_gen(p: *mut ModarithPoint);
    pub fn selene_c_inf(p: *mut ModarithPoint);
    pub fn selene_c_isinf(p: *const ModarithPoint) -> c_int;
    pub fn selene_c_set(s: c_int, x: *const u8, y_opt: *const u8, p: *mut ModarithPoint);
    pub fn selene_c_get(p: *const ModarithPoint, x_out: *mut u8, y_out_opt: *mut u8) -> c_int;
    pub fn selene_c_neg(p: *mut ModarithPoint);
    pub fn selene_c_add(q: *const ModarithPoint, p: *mut ModarithPoint);
    pub fn selene_c_sub(q: *const ModarithPoint, p: *mut ModarithPoint);
    pub fn selene_c_dbl(p: *mut ModarithPoint);
    pub fn selene_c_mul(scalar_be: *const u8, p: *mut ModarithPoint);
    pub fn selene_c_mul2(
        e_be: *const u8,
        p: *const ModarithPoint,
        f_be: *const u8,
        q: *const ModarithPoint,
        r: *mut ModarithPoint,
    );
    pub fn selene_c_cmp(p: *const ModarithPoint, q: *const ModarithPoint) -> c_int;
}
