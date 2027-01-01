#ifndef MODARITH_FFI_H
#define MODARITH_FFI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct {
    uint64_t x[7];
    uint64_t y[7];
    uint64_t z[7];
} ModarithPoint;

/* Field GF(p) ops (48-byte big-endian encodings matching modimp/modexp) */
void fp_c_imp_exp(const uint8_t a[48], uint8_t out[48]);
void fp_c_add(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]);
void fp_c_sub(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]);
void fp_c_mul(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]);
void fp_c_sqr(const uint8_t a[48], uint8_t out[48]);
void fp_c_neg(const uint8_t a[48], uint8_t out[48]);
void fp_c_inv(const uint8_t a[48], uint8_t out[48]);
int  fp_c_qr(const uint8_t a[48]);
int  fp_c_sqrt(const uint8_t a[48], uint8_t out[48]);

/* Helios-383 curve ops (big-endian coordinates/scalars matching modarith API) */
void helios_c_gen(ModarithPoint *P);
void helios_c_inf(ModarithPoint *P);
int  helios_c_isinf(const ModarithPoint *P);
void helios_c_set(int s, const uint8_t x[48], const uint8_t *y_opt, ModarithPoint *P);
int  helios_c_get(const ModarithPoint *P, uint8_t x_out[48], uint8_t *y_out_opt);
void helios_c_neg(ModarithPoint *P);
void helios_c_add(const ModarithPoint *Q, ModarithPoint *P);
void helios_c_sub(const ModarithPoint *Q, ModarithPoint *P);
void helios_c_dbl(ModarithPoint *P);
void helios_c_mul(const uint8_t scalar_be[48], ModarithPoint *P);
void helios_c_mul2(const uint8_t e_be[48], const ModarithPoint *P,
                   const uint8_t f_be[48], const ModarithPoint *Q,
                   ModarithPoint *R);
int  helios_c_cmp(const ModarithPoint *P, const ModarithPoint *Q);

/* M-383 Montgomery ladders (48-byte little-endian scalar & u-coordinate) */
void m383_c_rfc7748(const uint8_t bk_le[48], const uint8_t bu_le[48], uint8_t bv_le[48]);
void m383_c_jamtis_ladder(const uint8_t bk_le[48], const uint8_t bu_le[48], uint8_t bv_le[48]);

/* Field GF(q) ops (48-byte big-endian encodings matching modimp/modexp) */
void fq_c_imp_exp(const uint8_t a[48], uint8_t out[48]);
void fq_c_add(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]);
void fq_c_sub(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]);
void fq_c_mul(const uint8_t a[48], const uint8_t b[48], uint8_t out[48]);
void fq_c_sqr(const uint8_t a[48], uint8_t out[48]);
void fq_c_neg(const uint8_t a[48], uint8_t out[48]);
void fq_c_inv(const uint8_t a[48], uint8_t out[48]);
int  fq_c_qr(const uint8_t a[48]);
int  fq_c_sqrt(const uint8_t a[48], uint8_t out[48]);

/* Selene-383 curve ops */
void selene_c_gen(ModarithPoint *P);
void selene_c_inf(ModarithPoint *P);
int  selene_c_isinf(const ModarithPoint *P);
void selene_c_set(int s, const uint8_t x[48], const uint8_t *y_opt, ModarithPoint *P);
int  selene_c_get(const ModarithPoint *P, uint8_t x_out[48], uint8_t *y_out_opt);
void selene_c_neg(ModarithPoint *P);
void selene_c_add(const ModarithPoint *Q, ModarithPoint *P);
void selene_c_sub(const ModarithPoint *Q, ModarithPoint *P);
void selene_c_dbl(ModarithPoint *P);
void selene_c_mul(const uint8_t scalar_be[48], ModarithPoint *P);
void selene_c_mul2(const uint8_t e_be[48], const ModarithPoint *P,
                   const uint8_t f_be[48], const ModarithPoint *Q,
                   ModarithPoint *R);
int  selene_c_cmp(const ModarithPoint *P, const ModarithPoint *Q);

#ifdef __cplusplus
}
#endif

#endif
