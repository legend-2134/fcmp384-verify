// Weierstrass curve support 
// Use python scripts to generate code for standard curves, or your own curves
// y^2=x^3+Ax+B
// Assumes A constant is -3 or 0
//
// Mike Scott 5th September 2024
// TII
//
// code for 32/64-bit processor for NIST curve can be generated  by 
//
// python curve.py 32/64 NIST256
//

// make sure decoration is set to False in monty.py or pseudo.py

/*** Insert automatically generated code for modulus field.c here ***/


// Automatically generated modular arithmetic C code
// Command line : python monty.py 64 SELENE383
// Python Script by Mike Scott (Technology Innovation Institute, UAE, 2025)

#include <stdint.h>
#include <stdio.h>

#define sspint int64_t
#define spint uint64_t
#define dpint __uint128_t
#define sdpint __int128_t
#define Wordlength 64
#define Nlimbs 7
#define Radix 56
#define Nbits 383
#define Nbytes 48
#define PMOD8 7

#define MONTGOMERY
#define SELENE383

// propagate carries
static spint inline prop(spint *n) {
  int i;
  spint mask = ((spint)1 << 56u) - (spint)1;
  sspint carry = (sspint)n[0];
  carry >>= 56u;
  n[0] &= mask;
  for (i = 1; i < 6; i++) {
    carry += (sspint)n[i];
    n[i] = (spint)carry & mask;
    carry >>= 56u;
  }
  n[6] += (spint)carry;
  return -((n[6] >> 1) >> 62u);
}

// Montgomery final subtract
static spint inline modfsb(spint *n) {
  n[0] -= (spint)0x71b8078482190fu;
  n[1] -= (spint)0x13bf422c184108u;
  n[2] -= (spint)0x9829cad5ad95c4u;
  n[3] -= (spint)0xffffffffb63ee9u;
  n[4] += (spint)1u;
  n[6] -= (spint)0x800000000000u;
  spint carry = prop(n);
  n[0] += ((spint)0x71b8078482190fu) & carry;
  n[1] += ((spint)0x13bf422c184108u) & carry;
  n[2] += ((spint)0x9829cad5ad95c4u) & carry;
  n[3] += ((spint)0xffffffffb63ee9u) & carry;
  n[4] -= (spint)1u & carry;
  n[6] += ((spint)0x800000000000u) & carry;
  (void)prop(n);
  return (carry & 1);
}

// Modular addition - can be used in all cases - reduce less than 2p
static void inline modadd(const spint *a, const spint *b, spint *n) {
  spint carry;
  n[0] = a[0] + b[0];
  n[1] = a[1] + b[1];
  n[2] = a[2] + b[2];
  n[3] = a[3] + b[3];
  n[4] = a[4] + b[4];
  n[5] = a[5] + b[5];
  n[6] = a[6] + b[6];
  n[0] -= (spint)0xe3700f0904321eu;
  n[1] -= (spint)0x277e8458308210u;
  n[2] -= (spint)0x1305395ab5b2b88u;
  n[3] -= (spint)0x1ffffffff6c7dd2u;
  n[4] += (spint)2u;
  n[6] -= (spint)0x1000000000000u;
  carry = prop(n);
  n[0] += ((spint)0xe3700f0904321eu) & carry;
  n[1] += ((spint)0x277e8458308210u) & carry;
  n[2] += ((spint)0x1305395ab5b2b88u) & carry;
  n[3] += ((spint)0x1ffffffff6c7dd2u) & carry;
  n[4] -= (spint)2u & carry;
  n[6] += ((spint)0x1000000000000u) & carry;
  (void)prop(n);
}

// Fast modular addition - can be used if output is consumed ONLY by
// multiplication or squaring
static void inline modaddf(const spint *a, const spint *b, spint *n) {
  n[0] = a[0] + b[0];
  n[1] = a[1] + b[1];
  n[2] = a[2] + b[2];
  n[3] = a[3] + b[3];
  n[4] = a[4] + b[4];
  n[5] = a[5] + b[5];
  n[6] = a[6] + b[6];
}

// Modular subtraction - can be used in all cases - reduce less than 2p
static void inline modsub(const spint *a, const spint *b, spint *n) {
  spint carry;
  n[0] = a[0] - b[0];
  n[1] = a[1] - b[1];
  n[2] = a[2] - b[2];
  n[3] = a[3] - b[3];
  n[4] = a[4] - b[4];
  n[5] = a[5] - b[5];
  n[6] = a[6] - b[6];
  carry = prop(n);
  n[0] += ((spint)0xe3700f0904321eu) & carry;
  n[1] += ((spint)0x277e8458308210u) & carry;
  n[2] += ((spint)0x1305395ab5b2b88u) & carry;
  n[3] += ((spint)0x1ffffffff6c7dd2u) & carry;
  n[4] -= (spint)2u & carry;
  n[6] += ((spint)0x1000000000000u) & carry;
  (void)prop(n);
}

// Fast modular subtraction - can be used if output is ONLY consumed by
// multiplication or squaring
static void inline modsubf(const spint *a, const spint *b, spint *n) {
  n[0] = a[0] - b[0];
  n[1] = a[1] - b[1];
  n[2] = a[2] - b[2];
  n[3] = a[3] - b[3];
  n[4] = a[4] - b[4];
  n[5] = a[5] - b[5];
  n[6] = a[6] - b[6];
  n[0] += 0x1e3700f0904321e;
  n[1] += 0x1277e845830820f;
  n[2] += 0x1305395ab5b2b87;
  n[3] += 0x1ffffffff6c7dd2;
  n[4] += 0x1fffffffffffffe;
  n[5] += 0x1fffffffffffffe;
  n[6] += 0xfffffffffffe;
}

// Modular negation
static void inline modneg(const spint *b, spint *n) {
  spint carry;
  n[0] = (spint)0 - b[0];
  n[1] = (spint)0 - b[1];
  n[2] = (spint)0 - b[2];
  n[3] = (spint)0 - b[3];
  n[4] = (spint)0 - b[4];
  n[5] = (spint)0 - b[5];
  n[6] = (spint)0 - b[6];
  carry = prop(n);
  n[0] += ((spint)0xe3700f0904321eu) & carry;
  n[1] += ((spint)0x277e8458308210u) & carry;
  n[2] += ((spint)0x1305395ab5b2b88u) & carry;
  n[3] += ((spint)0x1ffffffff6c7dd2u) & carry;
  n[4] -= (spint)2u & carry;
  n[6] += ((spint)0x1000000000000u) & carry;
  (void)prop(n);
}

// Modular multiplication, c=a*b mod 2p
static void inline modmul(const spint *a, const spint *b, spint *c) {
  dpint t = 0;
  spint p0 = 0x71b8078482190fu;
  spint p1 = 0x13bf422c184108u;
  spint p2 = 0x9829cad5ad95c4u;
  spint p3 = 0xffffffffb63ee9u;
  spint q = ((spint)1 << 56u); // q is unsaturated radix
  spint mask = (spint)(q - (spint)1);
  spint ndash = 0xfb156f3a024a11u;
  t += (dpint)a[0] * b[0];
  spint v0 = (((spint)t * ndash) & mask);
  t += (dpint)v0 * (dpint)p0;
  t >>= 56;
  t += (dpint)a[0] * b[1];
  t += (dpint)a[1] * b[0];
  t += (dpint)v0 * (dpint)p1;
  spint v1 = (((spint)t * ndash) & mask);
  t += (dpint)v1 * (dpint)p0;
  t >>= 56;
  t += (dpint)a[0] * b[2];
  t += (dpint)a[1] * b[1];
  t += (dpint)a[2] * b[0];
  t += (dpint)v0 * (dpint)p2;
  t += (dpint)v1 * (dpint)p1;
  spint v2 = (((spint)t * ndash) & mask);
  t += (dpint)v2 * (dpint)p0;
  t >>= 56;
  t += (dpint)a[0] * b[3];
  t += (dpint)a[1] * b[2];
  t += (dpint)a[2] * b[1];
  t += (dpint)a[3] * b[0];
  t += (dpint)v0 * (dpint)p3;
  t += (dpint)v1 * (dpint)p2;
  t += (dpint)v2 * (dpint)p1;
  spint v3 = (((spint)t * ndash) & mask);
  t += (dpint)v3 * (dpint)p0;
  t >>= 56;
  t += (dpint)a[0] * b[4];
  t += (dpint)a[1] * b[3];
  t += (dpint)a[2] * b[2];
  t += (dpint)a[3] * b[1];
  t += (dpint)a[4] * b[0];
  t += (dpint)(spint)(q - v0);
  t += (dpint)v1 * (dpint)p3;
  t += (dpint)v2 * (dpint)p2;
  t += (dpint)v3 * (dpint)p1;
  spint v4 = (((spint)t * ndash) & mask);
  t += (dpint)v4 * (dpint)p0;
  t >>= 56;
  t += (dpint)a[0] * b[5];
  t += (dpint)a[1] * b[4];
  t += (dpint)a[2] * b[3];
  t += (dpint)a[3] * b[2];
  t += (dpint)a[4] * b[1];
  t += (dpint)a[5] * b[0];
  spint s = (spint)mask;
  s -= v1;
  t += (dpint)v2 * (dpint)p3;
  t += (dpint)v3 * (dpint)p2;
  t += (dpint)v4 * (dpint)p1;
  t += (dpint)s;
  spint v5 = (((spint)t * ndash) & mask);
  t += (dpint)v5 * (dpint)p0;
  t >>= 56;
  t += (dpint)a[0] * b[6];
  t += (dpint)a[1] * b[5];
  t += (dpint)a[2] * b[4];
  t += (dpint)a[3] * b[3];
  t += (dpint)a[4] * b[2];
  t += (dpint)a[5] * b[1];
  t += (dpint)a[6] * b[0];
  s = (spint)mask;
  t += (dpint)(dpint)((dpint)v0 << 47u);
  s -= v2;
  t += (dpint)v3 * (dpint)p3;
  t += (dpint)v4 * (dpint)p2;
  t += (dpint)v5 * (dpint)p1;
  t += (dpint)s;
  spint v6 = (((spint)t * ndash) & mask);
  t += (dpint)v6 * (dpint)p0;
  t >>= 56;
  t += (dpint)a[1] * b[6];
  t += (dpint)a[2] * b[5];
  t += (dpint)a[3] * b[4];
  t += (dpint)a[4] * b[3];
  t += (dpint)a[5] * b[2];
  t += (dpint)a[6] * b[1];
  s = (spint)mask;
  t += (dpint)(dpint)((dpint)v1 << 47u);
  s -= v3;
  t += (dpint)v4 * (dpint)p3;
  t += (dpint)v5 * (dpint)p2;
  t += (dpint)v6 * (dpint)p1;
  t += (dpint)s;
  c[0] = ((spint)t & mask);
  t >>= 56;
  t += (dpint)a[2] * b[6];
  t += (dpint)a[3] * b[5];
  t += (dpint)a[4] * b[4];
  t += (dpint)a[5] * b[3];
  t += (dpint)a[6] * b[2];
  s = (spint)mask;
  t += (dpint)(dpint)((dpint)v2 << 47u);
  s -= v4;
  t += (dpint)v5 * (dpint)p3;
  t += (dpint)v6 * (dpint)p2;
  t += (dpint)s;
  c[1] = ((spint)t & mask);
  t >>= 56;
  t += (dpint)a[3] * b[6];
  t += (dpint)a[4] * b[5];
  t += (dpint)a[5] * b[4];
  t += (dpint)a[6] * b[3];
  s = (spint)mask;
  t += (dpint)(dpint)((dpint)v3 << 47u);
  s -= v5;
  t += (dpint)v6 * (dpint)p3;
  t += (dpint)s;
  c[2] = ((spint)t & mask);
  t >>= 56;
  t += (dpint)a[4] * b[6];
  t += (dpint)a[5] * b[5];
  t += (dpint)a[6] * b[4];
  s = (spint)mask;
  t += (dpint)(dpint)((dpint)v4 << 47u);
  s -= v6;
  t += (dpint)s;
  c[3] = ((spint)t & mask);
  t >>= 56;
  t += (dpint)a[5] * b[6];
  t += (dpint)a[6] * b[5];
  s = (spint)mask;
  t += (dpint)(dpint)((dpint)v5 << 47u);
  t += (dpint)s;
  c[4] = ((spint)t & mask);
  t >>= 56;
  t += (dpint)a[6] * b[6];
  s = (spint)mask;
  t += (dpint)(dpint)((dpint)v6 << 47u);
  t += (dpint)s;
  c[5] = ((spint)t & mask);
  t >>= 56;
  t -= (dpint)1u;
  c[6] = (spint)t;
}

// Modular squaring, c=a*a  mod 2p
static void inline modsqr(const spint *a, spint *c) {
  dpint tot;
  dpint t = 0;
  spint p0 = 0x71b8078482190fu;
  spint p1 = 0x13bf422c184108u;
  spint p2 = 0x9829cad5ad95c4u;
  spint p3 = 0xffffffffb63ee9u;
  spint q = ((spint)1 << 56u); // q is unsaturated radix
  spint mask = (spint)(q - (spint)1);
  spint ndash = 0xfb156f3a024a11u;
  tot = (dpint)a[0] * a[0];
  t = tot;
  spint v0 = (((spint)t * ndash) & mask);
  t += (dpint)v0 * p0;
  t >>= 56;
  tot = (dpint)a[0] * a[1];
  tot *= 2;
  t += tot;
  t += (dpint)v0 * p1;
  spint v1 = (((spint)t * ndash) & mask);
  t += (dpint)v1 * p0;
  t >>= 56;
  tot = (dpint)a[0] * a[2];
  tot *= 2;
  tot += (dpint)a[1] * a[1];
  t += tot;
  t += (dpint)v0 * p2;
  t += (dpint)v1 * p1;
  spint v2 = (((spint)t * ndash) & mask);
  t += (dpint)v2 * p0;
  t >>= 56;
  tot = (dpint)a[0] * a[3];
  tot += (dpint)a[1] * a[2];
  tot *= 2;
  t += tot;
  t += (dpint)v0 * p3;
  t += (dpint)v1 * p2;
  t += (dpint)v2 * p1;
  spint v3 = (((spint)t * ndash) & mask);
  t += (dpint)v3 * p0;
  t >>= 56;
  tot = (dpint)a[0] * a[4];
  tot += (dpint)a[1] * a[3];
  tot *= 2;
  tot += (dpint)a[2] * a[2];
  t += tot;
  t += (dpint)(spint)(q - v0);
  t += (dpint)v1 * p3;
  t += (dpint)v2 * p2;
  t += (dpint)v3 * p1;
  spint v4 = (((spint)t * ndash) & mask);
  t += (dpint)v4 * p0;
  t >>= 56;
  tot = (dpint)a[0] * a[5];
  tot += (dpint)a[1] * a[4];
  tot += (dpint)a[2] * a[3];
  tot *= 2;
  t += tot;
  spint s = (spint)mask;
  s -= v1;
  t += (dpint)v2 * p3;
  t += (dpint)v3 * p2;
  t += (dpint)v4 * p1;
  t += (dpint)s;
  spint v5 = (((spint)t * ndash) & mask);
  t += (dpint)v5 * p0;
  t >>= 56;
  tot = (dpint)a[0] * a[6];
  tot += (dpint)a[1] * a[5];
  tot += (dpint)a[2] * a[4];
  tot *= 2;
  tot += (dpint)a[3] * a[3];
  t += tot;
  s = (spint)mask;
  t += (dpint)v0 << 47u;
  s -= v2;
  t += (dpint)v3 * p3;
  t += (dpint)v4 * p2;
  t += (dpint)v5 * p1;
  t += (dpint)s;
  spint v6 = (((spint)t * ndash) & mask);
  t += (dpint)v6 * p0;
  t >>= 56;
  tot = (dpint)a[1] * a[6];
  tot += (dpint)a[2] * a[5];
  tot += (dpint)a[3] * a[4];
  tot *= 2;
  t += tot;
  s = (spint)mask;
  t += (dpint)v1 << 47u;
  s -= v3;
  t += (dpint)v4 * p3;
  t += (dpint)v5 * p2;
  t += (dpint)v6 * p1;
  t += (dpint)s;
  c[0] = ((spint)t & mask);
  t >>= 56;
  tot = (dpint)a[2] * a[6];
  tot += (dpint)a[3] * a[5];
  tot *= 2;
  tot += (dpint)a[4] * a[4];
  t += tot;
  s = (spint)mask;
  t += (dpint)v2 << 47u;
  s -= v4;
  t += (dpint)v5 * p3;
  t += (dpint)v6 * p2;
  t += (dpint)s;
  c[1] = ((spint)t & mask);
  t >>= 56;
  tot = (dpint)a[3] * a[6];
  tot += (dpint)a[4] * a[5];
  tot *= 2;
  t += tot;
  s = (spint)mask;
  t += (dpint)v3 << 47u;
  s -= v5;
  t += (dpint)v6 * p3;
  t += (dpint)s;
  c[2] = ((spint)t & mask);
  t >>= 56;
  tot = (dpint)a[4] * a[6];
  tot *= 2;
  tot += (dpint)a[5] * a[5];
  t += tot;
  s = (spint)mask;
  t += (dpint)v4 << 47u;
  s -= v6;
  t += (dpint)s;
  c[3] = ((spint)t & mask);
  t >>= 56;
  tot = (dpint)a[5] * a[6];
  tot *= 2;
  t += tot;
  s = (spint)mask;
  t += (dpint)v5 << 47u;
  t += (dpint)s;
  c[4] = ((spint)t & mask);
  t >>= 56;
  tot = (dpint)a[6] * a[6];
  t += tot;
  s = (spint)mask;
  t += (dpint)v6 << 47u;
  t += (dpint)s;
  c[5] = ((spint)t & mask);
  t >>= 56;
  t -= 1u;
  c[6] = (spint)t;
}

// copy
static void inline modcpy(const spint *a, spint *c) {
  int i;
  for (i = 0; i < 7; i++) {
    c[i] = a[i];
  }
}

// square n times
static void modnsqr(spint *a, int n) {
  int i;
  for (i = 0; i < n; i++) {
    modsqr(a, a);
  }
}

// Calculate progenitor
static void modpro(const spint *w, spint *z) {
  spint x[7];
  spint t0[7];
  spint t1[7];
  spint t2[7];
  spint t3[7];
  spint t4[7];
  spint t5[7];
  spint t6[7];
  spint t7[7];
  spint t8[7];
  spint t9[7];
  spint t10[7];
  spint t11[7];
  spint t12[7];
  spint t13[7];
  spint t14[7];
  spint t15[7];
  spint t16[7];
  spint t17[7];
  spint t18[7];
  modcpy(w, x);
  modsqr(x, t11);
  modmul(x, t11, z);
  modmul(x, z, t3);
  modmul(z, t3, t4);
  modmul(x, t4, t6);
  modmul(x, t6, t0);
  modmul(t11, t0, t5);
  modmul(t3, t5, t2);
  modmul(t11, t2, t8);
  modmul(t6, t8, t12);
  modmul(t11, t12, t10);
  modmul(t11, t10, t15);
  modmul(t11, t15, t16);
  modmul(t11, t16, t1);
  modmul(t6, t16, t7);
  modmul(t11, t7, t13);
  modmul(t11, t13, t9);
  modmul(t11, t9, t11);
  modmul(t6, t9, t14);
  modmul(t3, t14, t3);
  modmul(t6, t3, t6);
  modcpy(t6, t17);
  modnsqr(t17, 6);
  modmul(t6, t17, t17);
  modcpy(t17, t18);
  modnsqr(t18, 12);
  modmul(t17, t18, t17);
  modcpy(t17, t18);
  modnsqr(t18, 24);
  modmul(t17, t18, t17);
  modcpy(t17, t18);
  modnsqr(t18, 48);
  modmul(t17, t18, t17);
  modcpy(t17, t18);
  modnsqr(t18, 96);
  modmul(t17, t18, t17);
  modnsqr(t17, 6);
  modmul(t10, t17, t17);
  modnsqr(t17, 8);
  modmul(t16, t17, t16);
  modnsqr(t16, 6);
  modmul(t15, t16, t15);
  modnsqr(t15, 8);
  modmul(t14, t15, t14);
  modnsqr(t14, 11);
  modmul(t13, t14, t13);
  modnsqr(t13, 5);
  modmul(t12, t13, t12);
  modnsqr(t12, 7);
  modmul(t11, t12, t12);
  modnsqr(t12, 7);
  modmul(t11, t12, t11);
  modnsqr(t11, 6);
  modmul(t10, t11, t10);
  modnsqr(t10, 8);
  modmul(t9, t10, t9);
  modnsqr(t9, 5);
  modmul(t8, t9, t8);
  modnsqr(t8, 11);
  modmul(t7, t8, t7);
  modnsqr(t7, 7);
  modmul(t6, t7, t6);
  modnsqr(t6, 7);
  modmul(t1, t6, t6);
  modnsqr(t6, 7);
  modmul(t5, t6, t5);
  modnsqr(t5, 7);
  modmul(z, t5, t5);
  modnsqr(t5, 5);
  modmul(x, t5, t5);
  modnsqr(t5, 11);
  modmul(t1, t5, t5);
  modnsqr(t5, 7);
  modmul(t4, t5, t4);
  modnsqr(t4, 9);
  modmul(t3, t4, t3);
  modnsqr(t3, 12);
  modmul(t2, t3, t2);
  modnsqr(t2, 8);
  modmul(t0, t2, t2);
  modnsqr(t2, 11);
  modmul(t1, t2, t1);
  modnsqr(t1, 4);
  modmul(t0, t1, t0);
  modnsqr(t0, 6);
  modmul(z, t0, z);
}

// calculate inverse, provide progenitor h if available
static void modinv(const spint *x, const spint *h, spint *z) {
  spint s[7];
  spint t[7];
  if (h == NULL) {
    modpro(x, t);
  } else {
    modcpy(h, t);
  }
  modcpy(x, s);
  modnsqr(t, 2);
  modmul(s, t, z);
}

// Convert m to n-residue form, n=nres(m)
static void nres(const spint *m, spint *n) {
  const spint c[7] = {0x3be0d7e466552du, 0x25d2515b750500u, 0xf291fdb49e3701u,
                      0x2df16f155ddd0cu, 0x5dde9379b27f1au, 0x189605dd15be86u,
                      0x41a80ac544f0u};
  modmul(m, c, n);
}

// Convert n back to normal canonical form, m=redc(n)
static void redc(const spint *n, spint *m) {
  const spint c[7] = {1u, 0u, 0u, 0u, 0u, 0u, 0u};
  modmul(n, c, m);
  (void)modfsb(m);
}

// is unity?
static int modis1(const spint *a) {
  int i;
  spint c[7];
  spint c0;
  spint d = 0;
  redc(a, c);
  for (i = 1; i < 7; i++) {
    d |= c[i];
  }
  c0 = (spint)c[0];
  return ((spint)1 & ((d - (spint)1) >> 56u) &
          (((c0 ^ (spint)1) - (spint)1) >> 56u));
}

// is zero?
static int modis0(const spint *a) {
  int i;
  spint c[7];
  spint d = 0;
  redc(a, c);
  for (i = 0; i < 7; i++) {
    d |= c[i];
  }
  return ((spint)1 & ((d - (spint)1) >> 56u));
}

// is lexically less than?
static int modltn(const spint *a, const spint *b) {
  int i;
  spint c[7], d[7];
  redc(a, c);
  redc(b, d);
  for (i = 0; i < 7; i++) {
    c[i] -= d[i];
  }
  return prop(c) & 1;
}

// set to zero
static void modzer(spint *a) {
  int i;
  for (i = 0; i < 7; i++) {
    a[i] = 0;
  }
}

// set to one
static void modone(spint *a) {
  int i;
  a[0] = 1;
  for (i = 1; i < 7; i++) {
    a[i] = 0;
  }
  nres(a, a);
}

// set to integer
static void modint(int x, spint *a) {
  int i;
  a[0] = (spint)x;
  for (i = 1; i < 7; i++) {
    a[i] = 0;
  }
  nres(a, a);
}

// Modular multiplication by an integer, c=a*b mod 2p
// uses special method for trinomials, otherwise Barrett-Dhem reduction
static void inline modmli(const spint *a, int b, spint *c) {
  spint p0 = 0x71b8078482190fu;
  spint p1 = 0x13bf422c184108u;
  spint p2 = 0x9829cad5ad95c4u;
  spint p3 = 0xffffffffb63ee9u;
  spint mask = ((spint)1 << 56u) - (spint)1;
  dpint t = 0;
  spint q, h, r = 0x100000000000000;
  t += (dpint)a[0] * (dpint)b;
  c[0] = (spint)t & mask;
  t = t >> 56u;
  t += (dpint)a[1] * (dpint)b;
  c[1] = (spint)t & mask;
  t = t >> 56u;
  t += (dpint)a[2] * (dpint)b;
  c[2] = (spint)t & mask;
  t = t >> 56u;
  t += (dpint)a[3] * (dpint)b;
  c[3] = (spint)t & mask;
  t = t >> 56u;
  t += (dpint)a[4] * (dpint)b;
  c[4] = (spint)t & mask;
  t = t >> 56u;
  t += (dpint)a[5] * (dpint)b;
  c[5] = (spint)t & mask;
  t = t >> 56u;
  t += (dpint)a[6] * (dpint)b;
  c[6] = (spint)t;

  // Barrett-Dhem reduction
  h = (spint)(t >> 39u);
  q = (spint)(((dpint)h * (dpint)r) >> 64u);
  t = (dpint)q * (dpint)p0;
  c[0] -= (spint)t & mask;
  c[1] -= (spint)(t >> 56u);
  t = (dpint)q * (dpint)p1;
  c[1] -= (spint)t & mask;
  c[2] -= (spint)(t >> 56u);
  t = (dpint)q * (dpint)p2;
  c[2] -= (spint)t & mask;
  c[3] -= (spint)(t >> 56u);
  t = (dpint)q * (dpint)p3;
  c[3] -= (spint)t & mask;
  c[4] -= (spint)(t >> 56u);
  c[4] += q;
  c[6] -= q << 47u;
  (void)prop(c);
}

// Test for quadratic residue
static int modqr(const spint *h, const spint *x) {
  spint r[7];
  if (h == NULL) {
    modpro(x, r);
    modsqr(r, r);
  } else {
    modsqr(h, r);
  }
  modmul(r, x, r);
  return modis1(r) | modis0(x);
}

// conditional move g to f if d=1
// strongly recommend inlining be disabled using compiler specific syntax
static void __attribute__((noinline))
modcmv(int b, const spint *g, volatile spint *f) {
  int i;
  spint c0, c1, s, t, w, aux;
  static spint R = 0;
  R += 0x3cc3c33c5aa5a55au;
  w = R;
  c0 = (~b) & (w + 1);
  c1 = b + w;
  for (i = 0; i < 7; i++) {
    s = g[i];
    t = f[i];
    f[i] = aux = c0 * t + c1 * s;
    f[i] = aux - w * (t + s);
  }
}

// conditional swap g and f if d=1
// strongly recommend inlining be disabled using compiler specific syntax
static void __attribute__((noinline))
modcsw(int b, volatile spint *g, volatile spint *f) {
  int i;
  spint c0, c1, s, t, w, v, aux;
  static spint R = 0;
  R += 0x3cc3c33c5aa5a55au;
  w = R;
  c0 = (~b) & (w + 1);
  c1 = b + w;
  for (i = 0; i < 7; i++) {
    s = g[i];
    t = f[i];
    v = w * (t + s);
    f[i] = aux = c0 * t + c1 * s;
    f[i] = aux - v;
    g[i] = aux = c0 * s + c1 * t;
    g[i] = aux - v;
  }
}

// Modular square root, provide progenitor h if available, NULL if not
static void modsqrt(const spint *x, const spint *h, spint *r) {
  spint s[7];
  spint y[7];
  if (h == NULL) {
    modpro(x, y);
  } else {
    modcpy(h, y);
  }
  modmul(y, x, s);
  modcpy(s, r);
}

// shift left by less than a word
static void modshl(unsigned int n, spint *a) {
  int i;
  a[6] = ((a[6] << n)) + (a[5] >> (56u - n));
  for (i = 5; i > 0; i--) {
    a[i] = ((a[i] << n) & (spint)0xffffffffffffff) + (a[i - 1] >> (56u - n));
  }
  a[0] = (a[0] << n) & (spint)0xffffffffffffff;
}

// shift right by less than a word. Return shifted out part
static int modshr(unsigned int n, spint *a) {
  int i;
  spint r = a[0] & (((spint)1 << n) - (spint)1);
  for (i = 0; i < 6; i++) {
    a[i] = (a[i] >> n) + ((a[i + 1] << (56u - n)) & (spint)0xffffffffffffff);
  }
  a[6] = a[6] >> n;
  return r;
}

// divide by 2. Shift right 1 bit (or add p and shift right one bit)
static void modhaf(spint *n) {
  int lsb;
  spint t[7];
  (void)prop(n);
  modcpy(n, t);
  lsb = modshr(1, t);
  n[0] += ((spint)0x71b8078482190fu);
  n[1] += ((spint)0x13bf422c184108u);
  n[2] += ((spint)0x9829cad5ad95c4u);
  n[3] += ((spint)0xffffffffb63ee9u);
  n[4] -= (spint)1;
  n[6] += ((spint)0x800000000000u);
  (void)prop(n);
  modshr(1, n);
  modcmv(1 - lsb, t, n);
}

// set a= 2^r
static void mod2r(unsigned int r, spint *a) {
  unsigned int n = r / 56u;
  unsigned int m = r % 56u;
  modzer(a);
  if (r >= 48 * 8)
    return;
  a[n] = 1;
  a[n] <<= m;
  nres(a, a);
}

// export to byte array
static void modexp(const spint *a, char *b) {
  int i;
  spint c[7];
  redc(a, c);
  for (i = 47; i >= 0; i--) {
    b[i] = c[0] & (spint)0xff;
    (void)modshr(8, c);
  }
}

// import from byte array
// returns 1 if in range, else 0
static int modimp(const char *b, spint *a) {
  int i, res;
  for (i = 0; i < 7; i++) {
    a[i] = 0;
  }
  for (i = 0; i < 48; i++) {
    modshl(8, a);
    a[0] += (spint)(unsigned char)b[i];
  }
  res = (int)modfsb(a);
  nres(a, a);
  return res;
}

// determine sign
static int modsign(const spint *a) {
  spint c[7];
  redc(a, c);
  return c[0] % 2;
}

// return true if equal
static int modcmp(const spint *a, const spint *b) {
  spint c[7], d[7];
  int i, eq = 1;
  redc(a, c);
  redc(b, d);
  for (i = 0; i < 7; i++) {
    eq &= (((c[i] ^ d[i]) - 1) >> 56) & 1;
  }
  return eq;
}


/*** End of automatically generated code ***/

#include "curve.h"

#define BYTES Nbytes
#define LIMBS Nlimbs
#define TOPBIT (8*sizeof(int)-1)

/*** Insert automatically generated curve definition curve.c here ***/


#define COF 0
#define CONSTANT_A -3
static const spint constant_b[7]={0xfd587d0f5f10c4,0xbbd2ebe9b8de4c,0x8d864b7a51540,0xe56c9dcd201732,0x4b18391b52e343,0xb84438e3ca0f86,0x2a780ae10b54};
static const spint constant_b3[7]={0xf809772e1d324c,0x3378c3bd2a9ae6,0x1a892e26ef3fc2,0xb045d967604596,0xe148ab51f8a9cb,0x28ccaaab5e2e92,0x7f6820a321fe};
#define CONSTANT_X 1



/*** End of automatically generated code ***/

// return 1 if b==c, no branching 
static int teq(int b, int c)
{
    int x = b ^ c;
    x -= 1; // if x=0, x now -1
    return ((x >> TOPBIT) & 1);
}

// copy point
void ecn_selene383_cpy(point *Q,point *P)
{
    modcpy(Q->x,P->x);
    modcpy(Q->y,P->y);
    modcpy(Q->z,P->z);
}

// randomize projective point
void ecn_selene383_ran(int r,point *P)
{
    if (r>1)
    {
        modmli(P->x,r,P->x);
        modmli(P->y,r,P->y);
        modmli(P->z,r,P->z);
    }
}

// negate P
void ecn_selene383_neg(point *P)
{
    modneg(P->y,P->y);
}

// add Q to P
// complete formulae from https://eprint.iacr.org/2015/1060
void ecn_selene383_add(point *Q,point *P)
{
    spint B[Nlimbs],T0[Nlimbs],T1[Nlimbs],T2[Nlimbs],T3[Nlimbs],T4[Nlimbs];

    modmul(P->x,Q->x,T0);   // 1
    modmul(P->y,Q->y,T1);   // 2
    modmul(P->z,Q->z,T2);   // 3

    modaddf(P->x,P->y,T3);   // 4
    modaddf(Q->x,Q->y,T4);   // 5
    modmul(T3,T4,T3);       // 6

    modadd(T0,T1,T4);       // 7
    modsubf(T3,T4,T3);       // 8
    modaddf(P->y,P->z,T4);   // 9

    modaddf(Q->y,Q->z,B); // 10
    modmul(T4,B,T4);     // 11
    modadd(T1,T2,B);        // 12  use B

    modsubf(T4,B,T4);        // 13
    modaddf(P->x,P->z,P->x); // 14
    modaddf(Q->z,Q->x,P->y); // 15

    modmul(P->x,P->y,P->x); // 16
    modadd(T0,T2,P->y);     // 17
    modsub(P->x,P->y,P->y); // 18

#if CONSTANT_A==0
    modadd(T0,T0,P->x);   // 19
    modaddf(T0,P->x,T0);   // 20

#ifdef CONSTANT_B
#if CONSTANT_B>0
    modmli(T2,3*CONSTANT_B,T2);      // 21
    modmli(P->y,3*CONSTANT_B,P->y);  // 24
#else
    modmli(T2,-3*CONSTANT_B,T2);  modneg(T2,T2);    // 21
    modmli(P->y,-3*CONSTANT_B,P->y);  modneg(P->y,P->y);// 24
#endif
#else
    modcpy(constant_b3,B);
    modmul(T2,B,T2);      // 21
    modmul(P->y,B,P->y);  // 24
#endif
    modaddf(T1,T2,P->z);   // 22
    modsubf(T1,T2,T1);     // 23

    modmul(P->y,T4,P->x); // 25
    modmul(T3,T1,T2);     // 26
    modsub(T2,P->x,P->x); // 27
    modmul(P->y,T0,P->y); // 28
    modmul(T1,P->z,T1);   // 29
    modadd(P->y,T1,P->y); // 30
    modmul(T0,T3,T0);     // 31
    modmul(P->z,T4,P->z); // 32
    modadd(P->z,T0,P->z); // 33
#else

#ifdef CONSTANT_B
#if CONSTANT_B>0
    modmli(T2,CONSTANT_B,P->z);      //19
    modsub(P->y,P->z,P->x); // 20
    modmli(P->y,CONSTANT_B,P->y);    // 25
#else
    modmli(T2,-CONSTANT_B,P->z);      //19
    modadd(P->y,P->z,P->x); // 20
    modmli(P->y,-CONSTANT_B,P->y); modneg(P->y,P->y);    // 25
#endif
#else
    modcpy(constant_b,B);
    modmul(B,T2,P->z);      //19
    modsub(P->y,P->z,P->x); // 20
    modmul(P->y,B,P->y);    // 25
#endif
    modadd(P->x,P->x,P->z); // 21

    modadd(P->x,P->z,P->x); // 22
    modsubf(T1,P->x,P->z);   // 23
    modaddf(P->x,T1,P->x);   // 24

    modadd(T2,T2,T1);       // 26
    modadd(T2,T1,T2);       // 27

    modsub(P->y,T2,P->y);   // 28
    modsub(P->y,T0,P->y);   // 29
    modadd(P->y,P->y,T1);   // 30

    modaddf(P->y,T1,P->y);   // 31
    modadd(T0,T0,T1);       // 32
    modadd(T0,T1,T0);       // 33

    modsubf(T0,T2,T0);       // 34
    modmul(T4,P->y,T1);     // 35
    modmul(T0,P->y,T2);     // 36

    modmul(P->x,P->z,P->y); // 37
    modadd(P->y,T2,P->y);   // 38
    modmul(P->x,T3,P->x);   // 39

    modsub(P->x,T1,P->x);   // 40
    modmul(P->z,T4,P->z);   // 41
    modmul(T3,T0,T1);       // 42

    modadd(P->z,T1,P->z);   // 43
#endif
}

// subtract Q from P
void ecn_selene383_sub(point *Q,point *P)
{
    point W;
    ecn_selene383_cpy(Q,&W); ecn_selene383_neg(&W);
    ecn_selene383_add(&W,P);
}

// double P
// complete formulae from https://eprint.iacr.org/2015/1060
void ecn_selene383_dbl(point *P)
{
    spint B[Nlimbs],T0[Nlimbs],T1[Nlimbs],T2[Nlimbs],T3[Nlimbs],T4[Nlimbs];

#if CONSTANT_A==0
    modsqr(P->y,T0); // 1
    modadd(T0,T0,T3);  // 2 T3=Z3
    modadd(T3,T3,T3);  // 3
    modaddf(T3,T3,T3);  // 4
    modmul(P->x,P->y,T4); // 16 T4=X*Y
    modmul(P->y,P->z,T1); // 5
    modsqr(P->z,T2);      // 6
 #ifdef CONSTANT_B
  #if CONSTANT_B>0
    modmli(T2,3*CONSTANT_B,T2);      // 7
  #else
    modmli(T2,-3*CONSTANT_B,T2); modneg(T2,T2);
  #endif
 #else
    modcpy(constant_b3,B);
    modmul(T2,B,T2);      // 7
 #endif
    modmul(T2,T3,P->x);   // 8
    modaddf(T0,T2,P->y);   // 9
    modmul(T3,T1,P->z); // 10
    modadd(T2,T2,T1);     // 11
    modadd(T2,T1,T2);     // 12
    modsubf(T0,T2,T0);     // 13
    modmul(P->y,T0,P->y); // 14
    modadd(P->y,P->x,P->y); // 15
    modmul(T0,T4,P->x);    // 17
    modadd(P->x,P->x,P->x); // 18
#else
    modsqr(P->x,T0); // 1
    modsqr(P->y,T1); // 2
    modsqr(P->z,T2); // 3

    modmul(P->x,P->y,T3); // 4
    modmul(P->y,P->z,T4); // 28
    modaddf(T3,T3,T3);     // 5
    modmul(P->z,P->x,P->z); // 6

    modadd(P->z,P->z,P->z); // 7

#ifdef CONSTANT_B
#if CONSTANT_B>0 
    modmli(T2,CONSTANT_B,P->y); // 8
    modsub(P->y,P->z,P->y); // 9
    modmli(P->z,CONSTANT_B,P->z); // 18
#else
    modmli(T2,-CONSTANT_B,P->y); modneg(P->y,P->y); // 8
    modsub(P->y,P->z,P->y); // 9
    modmli(P->z,-CONSTANT_B,P->z);  modneg(P->z,P->z); // 18
#endif
#else
    modcpy(constant_b,B);
    modmul(T2,B,P->y); // 8
    modsub(P->y,P->z,P->y); // 9
    modmul(P->z,B,P->z); // 18
#endif

    modadd(P->y,P->y,P->x); // 10
    modadd(P->y,P->x,P->y); // 11
    modsubf(T1,P->y,P->x); // 12

    modaddf(P->y,T1,P->y); // 13
    modmul(P->y,P->x,P->y); // 14
    modmul(P->x,T3,P->x); // 15

    modadd(T2,T2,T3); // 16
    modadd(T2,T3,T2); // 17

    modsub(P->z,T2,P->z); // 19
    modsub(P->z,T0,P->z); // 20
    modadd(P->z,P->z,T3); // 21

    modaddf(P->z,T3,P->z); // 22
    modadd(T0,T0,T3); // 23
    modadd(T0,T3,T0); // 24

    modsubf(T0,T2,T0); // 25
    modmul(T0,P->z,T0); // 26
    modadd(P->y,T0,P->y); // 27

    modaddf(T4,T4,T4); // 29
    modmul(P->z,T4,P->z); // 30

    modsub(P->x,P->z,P->x); // 31
    modmul(T4,T1,P->z); // 32
    modadd(P->z,P->z,P->z); // 33

    modadd(P->z,P->z,P->z); // 34
#endif
}

// set to infinity
void ecn_selene383_inf(point *P)
{
    modzer(P->x);
    modone(P->y);
    modzer(P->z);
}

// test for infinity
int ecn_selene383_isinf(point *P)
{
    return (modis0(P->x) && modis0(P->z));
}

// set to affine
void ecn_selene383_affine(point *P)
{
    spint I[Nlimbs];
    if (modis0(P->z)) {
        modzer(P->x);
        modone(P->y);
        return;
    }
    modinv(P->z,NULL,I);
    modone(P->z);
    modmul(P->x,I,P->x);
    modmul(P->y,I,P->y);
}

// move Q to P if d=1
void ecn_selene383_cmv(int d,point *Q,point *P)
{
    modcmv(d,Q->x,P->x);
    modcmv(d,Q->y,P->y);
    modcmv(d,Q->z,P->z);
}

// return 1 if equal, else 0
int ecn_selene383_cmp(point *P,point *Q)
{
    spint a[Nlimbs],b[Nlimbs];
    modmul(P->x,Q->z,a);
    modmul(Q->x,P->z,b);
    if (!modcmp(a,b)) return 0;
    modmul(P->y,Q->z,a);
    modmul(Q->y,P->z,b);
    if (!modcmp(a,b)) return 0;
    return 1;
}

// extract (x,y) from point, if y is NULL compress and just return x and sign of y
int ecn_selene383_get(point *P,char *x,char *y)
{
    spint X[Nlimbs],Y[Nlimbs];
    ecn_selene383_affine(P);

    modcpy(P->x,X);
    modexp(X,x);

    if (y!=NULL)
    {
        modcpy(P->y,Y);
        modexp(Y,y);
        return 0;
    }
    else
        return modsign(P->y);
}
/*
int ecn_selene383_getxyz(point *P,char *x,char *y,char *z)
{
    spint X[Nlimbs],Y[Nlimbs];
    modexp(P->x,x);
    modexp(P->y,y);
    modexp(P->z,z);
    return 0;
}
*/
// weierstrass set point function
// sets P=O if point not on curve
// if y!=NULL tries to set (x,y)
// if y==NULL calculates y (decompresses x) and selects sign from s=0/1
static void setxy(int s,const spint *x,const spint *y,point *P)
{
    spint T[Nlimbs],V[Nlimbs],H[Nlimbs];
    modcpy(x,P->x);
    modsqr(x,V);
    modmul(V,x,V); // x^3
#if CONSTANT_A==-3
    modsub(V,x,V);
    modsub(V,x,V);
    modsub(V,x,V); // x^3-3x
#endif
#ifdef CONSTANT_B
#if CONSTANT_B>0
    modint(CONSTANT_B,T);
    modadd(V,T,V); // V=1+dx^2
#else
    modint(-CONSTANT_B,T);
    modsub(V,T,V); // V=1-dx^2
#endif      
#else
    modadd(V,constant_b,V);
#endif
    if (y!=NULL)
    {
        modsqr(y,T);
        if (modcmp(T,V)) {
            modcpy(y,P->y);
            modone(P->z);
        } else {
            ecn_selene383_inf(P);
        }
        return;
    }
    modpro(V,H);
    if (!modqr(H,V))
    { // point not on curve
        ecn_selene383_inf(P);
        return;
    }
    modsqrt(V,H,P->y);
    int d=(modsign(P->y)-s)&1;
    modneg(P->y,T);
    modcmv(d,T,P->y);
    modone(P->z);
}    

// multiply point by small curve cofactor (here assumed to be 1)
void ecn_selene383_cof(point *P)
{}

// api visible version, x and y are big endian byte arrays
void ecn_selene383_set(int s,const char *x,const char *y,point *P)
{
    spint X[Nlimbs],Y[Nlimbs];
    modimp(x,X);
    if (y!=NULL)
    {
        modimp(y,Y);
        setxy(s,X,Y,P);
        return;
    }
    setxy(s,X,NULL,P);
}

// set generator
void ecn_selene383_gen(point *P)
{
#ifdef CONSTANT_X
    spint X[Nlimbs];
    modint(CONSTANT_X,X);
    setxy(0,X,NULL,P);
#else
    setxy(0,constant_x,constant_y,P);
#endif
}

// select point from precomputed array in constant time
static void select(int b,point W[],point *P)
{
    point MP;  
    int m = b >> TOPBIT;
    int babs = (b ^ m) - m;

    ecn_selene383_cmv(teq(babs, 0),&W[0],P); // conditional move
    ecn_selene383_cmv(teq(babs, 1),&W[1],P); // conditional move
    ecn_selene383_cmv(teq(babs, 2),&W[2],P); // conditional move
    ecn_selene383_cmv(teq(babs, 3),&W[3],P); // conditional move
    ecn_selene383_cmv(teq(babs, 4),&W[4],P); // conditional move
    ecn_selene383_cmv(teq(babs, 5),&W[5],P); // conditional move
    ecn_selene383_cmv(teq(babs, 6),&W[6],P); // conditional move
    ecn_selene383_cmv(teq(babs, 7),&W[7],P); // conditional move
    ecn_selene383_cmv(teq(babs, 8),&W[8],P); // conditional move
    
    ecn_selene383_cpy(P,&MP);
    ecn_selene383_neg(&MP);  // minus P
    ecn_selene383_cmv((int)(m & 1),&MP,P);
}

// convert to double naf form
static void dnaf(const char *e,const char *f, signed char *w)
{
    int i,j,t;
    unsigned char ce=0;
    unsigned char cf=0;
    unsigned char m,n,p,q;
    for (i=0;i<Nbytes;i++)
    {
        m=n=e[Nbytes-i-1];
        t=3*(int)n+ce;
        ce=(unsigned char)(t>>8);
        n=(unsigned char)(t&0xff);
        p=q=f[Nbytes-i-1];
        t=3*(int)q+cf;
        cf=(unsigned char)(t>>8);
        q=(unsigned char)(t&0xff);
        for (j=0;j<8;j++)
        {
            w[8*i+j]=(n&1)-(m&1)+3*((q&1)-(p&1));
            n>>=1; m>>=1; p>>=1; q>>=1;
        }
    }
    for (j=0;j<8;j++)
    {
        w[8*Nbytes+j]=(ce&1)+3*(cf&1);
        ce>>=1; cf>>=1;
    }
}

// multiply point by scalar
// constant time
void ecn_selene383_mul(const char *e,point *P) 
{
    int i,j;
    point Q,W[9];
    signed char w[2*Nbytes+1];

    ecn_selene383_inf(&Q);
    ecn_selene383_inf(&W[0]);                         // O
    ecn_selene383_cpy(P,&W[1]);                       // P
    ecn_selene383_cpy(P,&W[2]); ecn_selene383_dbl(&W[2]);        // 2P
    ecn_selene383_cpy(&W[2],&W[3]); ecn_selene383_add(P,&W[3]);  // 3P
    ecn_selene383_cpy(&W[2],&W[4]); ecn_selene383_dbl(&W[4]);    // 4P
    ecn_selene383_cpy(&W[4],&W[5]); ecn_selene383_add(P,&W[5]);  // 5P
    ecn_selene383_cpy(&W[3],&W[6]); ecn_selene383_dbl(&W[6]);    // 6P
    ecn_selene383_cpy(&W[6],&W[7]); ecn_selene383_add(P,&W[7]);  // 7P
    ecn_selene383_cpy(&W[4],&W[8]); ecn_selene383_dbl(&W[8]);    // 8P

// convert exponent to signed digit
    for (i=j=0;i<Nbytes;i++,j+=2)
    {
        char c=e[Nbytes-i-1];
        w[j]=c&0xf;
        w[j+1]=(c>>4)&0xf;
    }
    w[2*Nbytes]=0;
    for (j=0;j<2*Nbytes;j++)
    {
        int t=7-w[j];
        int m=(t>>4)&1;
        w[j]-=(m<<4);
        w[j+1]+=m;
    }

//    printf("w= ");
//    for (i=0;i<2*Nbytes+1;i++) printf(" %d",(int)w[i]);
//    printf("\n");

    select(w[2*Nbytes],W,P);
    for (i = 2*Nbytes - 1; i >= 0; i--)
    {
        select(w[i],W,&Q);
        ecn_selene383_dbl(P);
        ecn_selene383_dbl(P);
        ecn_selene383_dbl(P);
        ecn_selene383_dbl(P);
        ecn_selene383_add(&Q,P);
    }
}

// double point multiplication R=eP+fQ
// not constant time
void ecn_selene383_mul2(const char *e,point *P,const char *f,point *Q,point *R)
{
    int i,j;
    point W[5];
    signed char w[8*Nbytes+8];
    ecn_selene383_inf(&W[0]);     // O
    ecn_selene383_cpy(P,&W[1]);   // P
    ecn_selene383_cpy(Q,&W[3]);   // Q
    ecn_selene383_cpy(Q,&W[2]); ecn_selene383_sub(P,&W[2]);  // Q-P
    ecn_selene383_cpy(Q,&W[4]); ecn_selene383_add(P,&W[4]);  // Q+P

    dnaf(e,f,w);

    i=8*Nbytes+7;
    while (w[i]==0) i--; // ignore leading zeros
    ecn_selene383_inf(R);
    while (i>=1)
    {
        ecn_selene383_dbl(R);
        j=w[i];
        if (j>0) ecn_selene383_add(&W[j],R);
        if (j<0) ecn_selene383_sub(&W[-j],R);
        i--;
    }
}
