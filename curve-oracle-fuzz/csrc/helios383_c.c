#include <stddef.h>
#include <stdint.h>
#include <string.h>

/* Include unmodified tevador/modarith generated Helios-383 C code */
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-parameter"
#pragma GCC diagnostic ignored "-Wunused-function"
#if defined(__GNUC__) && !defined(__clang__)
#pragma GCC diagnostic ignored "-Wold-style-declaration"
#endif
#include "../generated/c/weierstrass_helios383.c"
#pragma GCC diagnostic pop
#include "modarith_ffi.h"

_Static_assert(sizeof(ModarithPoint) == sizeof(point), "ModarithPoint size mismatch");
_Static_assert(_Alignof(ModarithPoint) == _Alignof(point), "ModarithPoint align mismatch");

/* ---------- GF(p) wrappers ---------- */

void fp_c_imp_exp(const uint8_t a[48], uint8_t out[48]) {
    spint x[Nlimbs];
    modimp((const char *)a, x);
    modexp(x, (char *)out);
}

void fp_c_add(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]) {
    spint xa[Nlimbs], xb[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modimp((const char *)b, xb);
    modadd(xa, xb, xr);
    modexp(xr, (char *)out);
}

void fp_c_sub(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]) {
    spint xa[Nlimbs], xb[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modimp((const char *)b, xb);
    modsub(xa, xb, xr);
    modexp(xr, (char *)out);
}

void fp_c_mul(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]) {
    spint xa[Nlimbs], xb[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modimp((const char *)b, xb);
    modmul(xa, xb, xr);
    modexp(xr, (char *)out);
}

void fp_c_sqr(const uint8_t a[48], uint8_t out[48]) {
    spint xa[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modsqr(xa, xr);
    modexp(xr, (char *)out);
}

void fp_c_neg(const uint8_t a[48], uint8_t out[48]) {
    spint xa[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modneg(xa, xr);
    modexp(xr, (char *)out);
}

void fp_c_inv(const uint8_t a[48], uint8_t out[48]) {
    spint xa[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modinv(xa, NULL, xr);
    modexp(xr, (char *)out);
}

int fp_c_qr(const uint8_t a[48]) {
    spint xa[Nlimbs], h[Nlimbs];
    modimp((const char *)a, xa);
    modpro(xa, h);
    return (int)modqr(h, xa);
}

int fp_c_sqrt(const uint8_t a[48], uint8_t out[48]) {
    spint xa[Nlimbs], h[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modpro(xa, h);
    int is_qr = (int)modqr(h, xa);
    modsqrt(xa, h, xr);
    modexp(xr, (char *)out);
    return is_qr;
}

/* ---------- Helios-383 curve wrappers ---------- */

void helios_c_gen(ModarithPoint *P) {
    point tmp;
    ecn_helios383_gen(&tmp);
    memcpy(P, &tmp, sizeof(tmp));
}

void helios_c_inf(ModarithPoint *P) {
    point tmp;
    ecn_helios383_inf(&tmp);
    memcpy(P, &tmp, sizeof(tmp));
}

int helios_c_isinf(const ModarithPoint *P) {
    point tmp;
    memcpy(&tmp, P, sizeof(tmp));
    return ecn_helios383_isinf(&tmp);
}

void helios_c_set(int s, const uint8_t x[48], const uint8_t *y_opt, ModarithPoint *P) {
    point tmp;
    ecn_helios383_set(s, (const char *)x, (const char *)y_opt, &tmp);
    memcpy(P, &tmp, sizeof(tmp));
}

int helios_c_get(const ModarithPoint *P, uint8_t x_out[48], uint8_t *y_out_opt) {
    point tmp;
    memcpy(&tmp, P, sizeof(tmp));
    return ecn_helios383_get(&tmp, (char *)x_out, (char *)y_out_opt);
}

void helios_c_neg(ModarithPoint *P) {
    point tmp;
    memcpy(&tmp, P, sizeof(tmp));
    ecn_helios383_neg(&tmp);
    memcpy(P, &tmp, sizeof(tmp));
}

void helios_c_add(const ModarithPoint *Q, ModarithPoint *P) {
    point tq, tp;
    memcpy(&tq, Q, sizeof(tq));
    memcpy(&tp, P, sizeof(tp));
    ecn_helios383_add(&tq, &tp);
    memcpy(P, &tp, sizeof(tp));
}

void helios_c_sub(const ModarithPoint *Q, ModarithPoint *P) {
    point tq, tp;
    memcpy(&tq, Q, sizeof(tq));
    memcpy(&tp, P, sizeof(tp));
    ecn_helios383_sub(&tq, &tp);
    memcpy(P, &tp, sizeof(tp));
}

void helios_c_dbl(ModarithPoint *P) {
    point tp;
    memcpy(&tp, P, sizeof(tp));
    ecn_helios383_dbl(&tp);
    memcpy(P, &tp, sizeof(tp));
}

void helios_c_mul(const uint8_t scalar_be[48], ModarithPoint *P) {
    point tp;
    memcpy(&tp, P, sizeof(tp));
    ecn_helios383_mul((const char *)scalar_be, &tp);
    memcpy(P, &tp, sizeof(tp));
}

void helios_c_mul2(const uint8_t e_be[48], const ModarithPoint *P,
                   const uint8_t f_be[48], const ModarithPoint *Q,
                   ModarithPoint *R) {
    point tp, tq, tr;
    memcpy(&tp, P, sizeof(tp));
    memcpy(&tq, Q, sizeof(tq));
    ecn_helios383_mul2((const char *)e_be, &tp, (const char *)f_be, &tq, &tr);
    memcpy(R, &tr, sizeof(tr));
}

int helios_c_cmp(const ModarithPoint *P, const ModarithPoint *Q) {
    point tp, tq;
    memcpy(&tp, P, sizeof(tp));
    memcpy(&tq, Q, sizeof(tq));
    return ecn_helios383_cmp(&tp, &tq);
}

/* ---------- M-383 Montgomery ladders ---------- */

#define M383_A24 516287
#define M383_COF 3

static void m383_reverse(uint8_t w[48]) {
    for (int i = 0; i < 24; i++) {
        uint8_t ch = w[i];
        w[i] = w[47 - i];
        w[47 - i] = ch;
    }
}

static int m383_bit(int n, const uint8_t a[48]) {
    return (int)((a[(unsigned)n / 8u] & ((uint8_t)1u << ((unsigned)n % 8u))) >> ((unsigned)n % 8u));
}

static void m383_ladder_core(const uint8_t ck[48], const uint8_t bu_le[48],
                             int n_steps, uint8_t bv_le[48]) {
    int i, kt;
    int swap = 0;
    uint8_t cu[48];
    spint u[Nlimbs], x1[Nlimbs], x2[Nlimbs], x3[Nlimbs], z2[Nlimbs], z3[Nlimbs];
    spint A[Nlimbs], B[Nlimbs], AA[Nlimbs], BB[Nlimbs], C[Nlimbs], D[Nlimbs], E[Nlimbs];

    memcpy(cu, bu_le, 48);
    m383_reverse(cu);  /* LE -> BE */
    cu[0] &= 0x7fu;    /* ignore bit 383 of u-coordinate */

    modimp((const char *)cu, u);
    modcpy(u, x1);
    modone(x2);
    modzer(z2);
    modcpy(u, x3);
    modone(z3);

    for (i = n_steps - 1; i >= 0; i--) {
        kt = m383_bit(i, ck);
        swap ^= kt;
        modcsw(swap, x2, x3);
        modcsw(swap, z2, z3);
        swap = kt;

        modaddf(x2, z2, A);
        modaddf(x3, z3, C);
        modsubf(x2, z2, B);
        modsubf(x3, z3, D);

        modsqr(A, AA);
        modsqr(B, BB);

        modmul(D, A, D);
        modmul(C, B, C);

        modsubf(D, C, z3);
        modsubf(AA, BB, E);

        modmli(E, M383_A24, z2);
        modaddf(D, C, x3);
        modaddf(z2, AA, z2);
        modmul(z2, E, z2);

        modsqr(x3, x3);
        modsqr(z3, z3);

        modmul(z3, x1, z3);
        modmul(AA, BB, x2);
    }
    modcsw(swap, x2, x3);
    modcsw(swap, z2, z3);

    modpro(z2, A);
    modinv(z2, A, z2);
    modmul(x2, z2, x2);

    modexp(x2, (char *)bv_le);
    m383_reverse(bv_le); /* BE -> LE */
}

/* Verbatim RFC7748 clamping & 383 steps from modarith/rfc7748.c */
void m383_c_rfc7748(const uint8_t bk_le[48], const uint8_t bu_le[48], uint8_t bv_le[48]) {
    uint8_t ck[48];
    memcpy(ck, bk_le, 48);
    ck[0] &= (uint8_t)(-(1 << M383_COF)); /* 0xf8 */
    ck[47] &= 0x7fu;
    ck[47] |= 0x40u; /* bit 382 set */
    m383_ladder_core(ck, bu_le, 383, bv_le);
}

/* Jamtis-383 section 3.3.1 ladder: clamp 3 LSBs only, 384 steps (supports inverted keys > 2^383) */
void m383_c_jamtis_ladder(const uint8_t bk_le[48], const uint8_t bu_le[48], uint8_t bv_le[48]) {
    uint8_t ck[48];
    memcpy(ck, bk_le, 48);
    ck[0] &= 0xf8u; /* clear 3 LSBs; do NOT clamp bit 382 or bit 383 */
    m383_ladder_core(ck, bu_le, 384, bv_le);
}
