#include <stddef.h>
#include <stdint.h>
#include <string.h>

/* Include modarith generated Selene-383 C code (Montgomery GF(q)) */
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Wunused-parameter"
#pragma GCC diagnostic ignored "-Wunused-function"
#if defined(__GNUC__) && !defined(__clang__)
#pragma GCC diagnostic ignored "-Wold-style-declaration"
#endif
#include "../generated/c/weierstrass_selene383.c"
#pragma GCC diagnostic pop
#include "modarith_ffi.h"

_Static_assert(sizeof(ModarithPoint) == sizeof(point), "ModarithPoint size mismatch");
_Static_assert(_Alignof(ModarithPoint) == _Alignof(point), "ModarithPoint align mismatch");

/* ---------- GF(q) wrappers ---------- */

void fq_c_imp_exp(const uint8_t a[48], uint8_t out[48]) {
    spint x[Nlimbs];
    modimp((const char *)a, x);
    modexp(x, (char *)out);
}

void fq_c_add(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]) {
    spint xa[Nlimbs], xb[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modimp((const char *)b, xb);
    modadd(xa, xb, xr);
    modexp(xr, (char *)out);
}

void fq_c_sub(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]) {
    spint xa[Nlimbs], xb[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modimp((const char *)b, xb);
    modsub(xa, xb, xr);
    modexp(xr, (char *)out);
}

void fq_c_mul(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]) {
    spint xa[Nlimbs], xb[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modimp((const char *)b, xb);
    modmul(xa, xb, xr);
    modexp(xr, (char *)out);
}

void fq_c_sqr(const uint8_t a[48], uint8_t out[48]) {
    spint xa[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modsqr(xa, xr);
    modexp(xr, (char *)out);
}

void fq_c_neg(const uint8_t a[48], uint8_t out[48]) {
    spint xa[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modneg(xa, xr);
    modexp(xr, (char *)out);
}

void fq_c_inv(const uint8_t a[48], uint8_t out[48]) {
    spint xa[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modinv(xa, NULL, xr);
    modexp(xr, (char *)out);
}

int fq_c_qr(const uint8_t a[48]) {
    spint xa[Nlimbs], h[Nlimbs];
    modimp((const char *)a, xa);
    modpro(xa, h);
    return (int)modqr(h, xa);
}

int fq_c_sqrt(const uint8_t a[48], uint8_t out[48]) {
    spint xa[Nlimbs], h[Nlimbs], xr[Nlimbs];
    modimp((const char *)a, xa);
    modpro(xa, h);
    int is_qr = (int)modqr(h, xa);
    modsqrt(xa, h, xr);
    modexp(xr, (char *)out);
    return is_qr;
}

/* ---------- Selene-383 curve wrappers ---------- */

void selene_c_gen(ModarithPoint *P) {
    point tmp;
    ecn_selene383_gen(&tmp);
    memcpy(P, &tmp, sizeof(tmp));
}

void selene_c_inf(ModarithPoint *P) {
    point tmp;
    ecn_selene383_inf(&tmp);
    memcpy(P, &tmp, sizeof(tmp));
}

int selene_c_isinf(const ModarithPoint *P) {
    point tmp;
    memcpy(&tmp, P, sizeof(tmp));
    return ecn_selene383_isinf(&tmp);
}

void selene_c_set(int s, const uint8_t x[48], const uint8_t *y_opt, ModarithPoint *P) {
    point tmp;
    ecn_selene383_set(s, (const char *)x, (const char *)y_opt, &tmp);
    memcpy(P, &tmp, sizeof(tmp));
}

int selene_c_get(const ModarithPoint *P, uint8_t x_out[48], uint8_t *y_out_opt) {
    point tmp;
    memcpy(&tmp, P, sizeof(tmp));
    return ecn_selene383_get(&tmp, (char *)x_out, (char *)y_out_opt);
}

void selene_c_neg(ModarithPoint *P) {
    point tmp;
    memcpy(&tmp, P, sizeof(tmp));
    ecn_selene383_neg(&tmp);
    memcpy(P, &tmp, sizeof(tmp));
}

void selene_c_add(const ModarithPoint *Q, ModarithPoint *P) {
    point tq, tp;
    memcpy(&tq, Q, sizeof(tq));
    memcpy(&tp, P, sizeof(tp));
    ecn_selene383_add(&tq, &tp);
    memcpy(P, &tp, sizeof(tp));
}

void selene_c_sub(const ModarithPoint *Q, ModarithPoint *P) {
    point tq, tp;
    memcpy(&tq, Q, sizeof(tq));
    memcpy(&tp, P, sizeof(tp));
    ecn_selene383_sub(&tq, &tp);
    memcpy(P, &tp, sizeof(tp));
}

void selene_c_dbl(ModarithPoint *P) {
    point tp;
    memcpy(&tp, P, sizeof(tp));
    ecn_selene383_dbl(&tp);
    memcpy(P, &tp, sizeof(tp));
}

void selene_c_mul(const uint8_t scalar_be[48], ModarithPoint *P) {
    point tp;
    memcpy(&tp, P, sizeof(tp));
    ecn_selene383_mul((const char *)scalar_be, &tp);
    memcpy(P, &tp, sizeof(tp));
}

void selene_c_mul2(const uint8_t e_be[48], const ModarithPoint *P,
                   const uint8_t f_be[48], const ModarithPoint *Q,
                   ModarithPoint *R) {
    point tp, tq, tr;
    memcpy(&tp, P, sizeof(tp));
    memcpy(&tq, Q, sizeof(tq));
    ecn_selene383_mul2((const char *)e_be, &tp, (const char *)f_be, &tq, &tr);
    memcpy(R, &tr, sizeof(tr));
}

int selene_c_cmp(const ModarithPoint *P, const ModarithPoint *Q) {
    point tp, tq;
    memcpy(&tp, P, sizeof(tp));
    memcpy(&tq, Q, sizeof(tq));
    return ecn_selene383_cmp(&tp, &tq);
}
