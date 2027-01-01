
// Automatically generated modular arithmetic C code
// Command line : python monty.py 64
// 0019701003098197239606139520050071806902539869635232723333972338253220733033033748376612768470393804324624333250107663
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
