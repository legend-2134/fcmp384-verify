
// Automatically generated modular arithmetic C code for pseudo-Mersenne primes
// Command line : python pseudo.py 64 HELIOS383
// Python Script by Mike Scott (Technology Innovation Institute, UAE, 2025)

#include <stdint.h>
#include <stdio.h>

#define sspint int64_t
#define spint uint64_t
#define dpint __uint128_t
#define sdpint __int128_t
#define Wordlength 64
#define Nlimbs 7
#define Radix 55
#define Nbits 383
#define Nbytes 48

#define PMOD8 5

#define MERSENNE
#define HELIOS383

// propagate carries
static spint inline prop(spint *n) {
  int i;
  spint mask = ((spint)1 << 55u) - (spint)1;
  sspint carry = (sspint)n[0];
  carry >>= 55u;
  n[0] &= mask;
  for (i = 1; i < 6; i++) {
    carry += (sspint)n[i];
    n[i] = (spint)carry & mask;
    carry >>= 55u;
  }
  n[6] += (spint)carry;
  return -((n[6] >> 1) >> 62u);
}

// Montgomery final subtract
static spint inline modfsb(spint *n) {
  n[0] += (spint)187u;
  n[6] -= (spint)0x20000000000000u;
  spint carry = prop(n);
  n[0] -= ((spint)187u) & carry;
  n[6] += ((spint)0x20000000000000u) & carry;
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
  n[0] += (spint)374u;
  n[6] -= (spint)0x40000000000000u;
  carry = prop(n);
  n[0] -= ((spint)374u) & carry;
  n[6] += ((spint)0x40000000000000u) & carry;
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
  n[0] -= ((spint)374u) & carry;
  n[6] += ((spint)0x40000000000000u) & carry;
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
  n[0] += 0x17ffffffffffdcf;
  n[1] += 0x17ffffffffffffd;
  n[2] += 0x17ffffffffffffd;
  n[3] += 0x17ffffffffffffd;
  n[4] += 0x17ffffffffffffd;
  n[5] += 0x17ffffffffffffd;
  n[6] += 0x5ffffffffffffd;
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
  n[0] -= ((spint)374u) & carry;
  n[6] += ((spint)0x40000000000000u) & carry;
  (void)prop(n);
}

// Modular multiplication by an integer, c=a*b mod 2p
static void inline modmli(const spint *a, int b, spint *c) {
  dpint t = 0;
  spint carry;
  spint s;
  spint mask = ((spint)1 << 55u) - (spint)1;
  t += (dpint)a[0] * (dpint)b;
  spint v0 = (spint)t & mask;
  t = t >> 55u;
  t += (dpint)a[1] * (dpint)b;
  spint v1 = (spint)t & mask;
  t = t >> 55u;
  t += (dpint)a[2] * (dpint)b;
  spint v2 = (spint)t & mask;
  t = t >> 55u;
  t += (dpint)a[3] * (dpint)b;
  spint v3 = (spint)t & mask;
  t = t >> 55u;
  t += (dpint)a[4] * (dpint)b;
  spint v4 = (spint)t & mask;
  t = t >> 55u;
  t += (dpint)a[5] * (dpint)b;
  spint v5 = (spint)t & mask;
  t = t >> 55u;
  t += (dpint)a[6] * (dpint)b;
  spint v6 = (spint)t & mask;
  t = t >> 55u;
  // second reduction pass

  dpint ut = (dpint)t;
  ut = (ut << 2) + (dpint)(v6 >> 53u);
  v6 &= 0x1fffffffffffff;
  ut *= 0xbb;
  s = v0 + ((spint)ut & mask);
  c[0] = (s & mask);
  carry = (s >> 55) + (spint)(ut >> 55);
  c[1] = v1 + carry;
  c[2] = v2;
  c[3] = v3;
  c[4] = v4;
  c[5] = v5;
  c[6] = v6;
}

// Modular multiplication, c=a*b mod 2p
static void inline modmul(const spint *a, const spint *b, spint *c) {
  dpint t = 0;
  dpint tt;
  spint carry;
  spint s;
  spint mask = ((spint)1 << 55u) - (spint)1;
  tt = (dpint)a[1] * (dpint)b[6];
  tt += (dpint)a[2] * (dpint)b[5];
  tt += (dpint)a[3] * (dpint)b[4];
  tt += (dpint)a[4] * (dpint)b[3];
  tt += (dpint)a[5] * (dpint)b[2];
  tt += (dpint)a[6] * (dpint)b[1];
  tt *= 0x2ec;
  t += tt;
  t += (dpint)a[0] * (dpint)b[0];
  spint v0 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[2] * (dpint)b[6];
  tt += (dpint)a[3] * (dpint)b[5];
  tt += (dpint)a[4] * (dpint)b[4];
  tt += (dpint)a[5] * (dpint)b[3];
  tt += (dpint)a[6] * (dpint)b[2];
  tt *= 0x2ec;
  t += tt;
  t += (dpint)a[0] * (dpint)b[1];
  t += (dpint)a[1] * (dpint)b[0];
  spint v1 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[3] * (dpint)b[6];
  tt += (dpint)a[4] * (dpint)b[5];
  tt += (dpint)a[5] * (dpint)b[4];
  tt += (dpint)a[6] * (dpint)b[3];
  tt *= 0x2ec;
  t += tt;
  t += (dpint)a[0] * (dpint)b[2];
  t += (dpint)a[1] * (dpint)b[1];
  t += (dpint)a[2] * (dpint)b[0];
  spint v2 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[4] * (dpint)b[6];
  tt += (dpint)a[5] * (dpint)b[5];
  tt += (dpint)a[6] * (dpint)b[4];
  tt *= 0x2ec;
  t += tt;
  t += (dpint)a[0] * (dpint)b[3];
  t += (dpint)a[1] * (dpint)b[2];
  t += (dpint)a[2] * (dpint)b[1];
  t += (dpint)a[3] * (dpint)b[0];
  spint v3 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[5] * (dpint)b[6];
  tt += (dpint)a[6] * (dpint)b[5];
  tt *= 0x2ec;
  t += tt;
  t += (dpint)a[0] * (dpint)b[4];
  t += (dpint)a[1] * (dpint)b[3];
  t += (dpint)a[2] * (dpint)b[2];
  t += (dpint)a[3] * (dpint)b[1];
  t += (dpint)a[4] * (dpint)b[0];
  spint v4 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[6] * (dpint)b[6];
  tt *= 0x2ec;
  t += tt;
  t += (dpint)a[0] * (dpint)b[5];
  t += (dpint)a[1] * (dpint)b[4];
  t += (dpint)a[2] * (dpint)b[3];
  t += (dpint)a[3] * (dpint)b[2];
  t += (dpint)a[4] * (dpint)b[1];
  t += (dpint)a[5] * (dpint)b[0];
  spint v5 = (spint)t & mask;
  t = t >> 55u;
  t += (dpint)a[0] * (dpint)b[6];
  t += (dpint)a[1] * (dpint)b[5];
  t += (dpint)a[2] * (dpint)b[4];
  t += (dpint)a[3] * (dpint)b[3];
  t += (dpint)a[4] * (dpint)b[2];
  t += (dpint)a[5] * (dpint)b[1];
  t += (dpint)a[6] * (dpint)b[0];
  spint v6 = (spint)t & mask;
  t = t >> 55u;
  // second reduction pass

  dpint ut = (dpint)t;
  ut = (ut << 2) + (dpint)(v6 >> 53u);
  v6 &= 0x1fffffffffffff;
  ut *= 0xbb;
  s = v0 + ((spint)ut & mask);
  c[0] = (s & mask);
  carry = (s >> 55) + (spint)(ut >> 55);
  c[1] = v1 + carry;
  c[2] = v2;
  c[3] = v3;
  c[4] = v4;
  c[5] = v5;
  c[6] = v6;
}

// Modular squaring, c=a*a mod 2p
static void inline modsqr(const spint *a, spint *c) {
  dpint t = 0;
  dpint tt;
  dpint t2;
  spint carry;
  spint s;
  spint mask = ((spint)1 << 55u) - (spint)1;
  tt = (dpint)a[1] * (dpint)a[6];
  tt += (dpint)a[2] * (dpint)a[5];
  tt += (dpint)a[3] * (dpint)a[4];
  tt *= 2;
  tt *= 0x2ec;
  t += tt;
  t2 = (dpint)a[0] * (dpint)a[0];
  t += t2;
  spint v0 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[2] * (dpint)a[6];
  tt += (dpint)a[3] * (dpint)a[5];
  tt *= 2;
  tt += (dpint)a[4] * (dpint)a[4];
  tt *= 0x2ec;
  t += tt;
  t2 = (dpint)a[0] * (dpint)a[1];
  t2 *= 2;
  t += t2;
  spint v1 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[3] * (dpint)a[6];
  tt += (dpint)a[4] * (dpint)a[5];
  tt *= 2;
  tt *= 0x2ec;
  t += tt;
  t2 = (dpint)a[0] * (dpint)a[2];
  t2 *= 2;
  t2 += (dpint)a[1] * (dpint)a[1];
  t += t2;
  spint v2 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[4] * (dpint)a[6];
  tt *= 2;
  tt += (dpint)a[5] * (dpint)a[5];
  tt *= 0x2ec;
  t += tt;
  t2 = (dpint)a[0] * (dpint)a[3];
  t2 += (dpint)a[1] * (dpint)a[2];
  t2 *= 2;
  t += t2;
  spint v3 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[5] * (dpint)a[6];
  tt *= 2;
  tt *= 0x2ec;
  t += tt;
  t2 = (dpint)a[0] * (dpint)a[4];
  t2 += (dpint)a[1] * (dpint)a[3];
  t2 *= 2;
  t2 += (dpint)a[2] * (dpint)a[2];
  t += t2;
  spint v4 = (spint)t & mask;
  t = t >> 55u;
  tt = (dpint)a[6] * (dpint)a[6];
  tt *= 0x2ec;
  t += tt;
  t2 = (dpint)a[0] * (dpint)a[5];
  t2 += (dpint)a[1] * (dpint)a[4];
  t2 += (dpint)a[2] * (dpint)a[3];
  t2 *= 2;
  t += t2;
  spint v5 = (spint)t & mask;
  t = t >> 55u;
  t2 = (dpint)a[0] * (dpint)a[6];
  t2 += (dpint)a[1] * (dpint)a[5];
  t2 += (dpint)a[2] * (dpint)a[4];
  t2 *= 2;
  t2 += (dpint)a[3] * (dpint)a[3];
  t += t2;
  spint v6 = (spint)t & mask;
  t = t >> 55u;
  // second reduction pass

  dpint ut = (dpint)t;
  ut = (ut << 2) + (dpint)(v6 >> 53u);
  v6 &= 0x1fffffffffffff;
  ut *= 0xbb;
  s = v0 + ((spint)ut & mask);
  c[0] = (s & mask);
  carry = (s >> 55) + (spint)(ut >> 55);
  c[1] = v1 + carry;
  c[2] = v2;
  c[3] = v3;
  c[4] = v4;
  c[5] = v5;
  c[6] = v6;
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

// Calculate progenitor - use optimal addition chain
static void modpro(const spint *w, spint *z) {
  spint x[7];
  spint t0[7];
  spint t1[7];
  modcpy(w, x);
  modsqr(x, z);
  modmul(x, z, t0);
  modcpy(t0, z);
  modnsqr(z, 2);
  modmul(t0, z, z);
  modnsqr(z, 2);
  modmul(t0, z, z);
  modsqr(z, z);
  modmul(x, z, z);
  modcpy(z, t1);
  modnsqr(t1, 7);
  modmul(z, t1, t1);
  modnsqr(t1, 7);
  modmul(z, t1, t1);
  modnsqr(t1, 2);
  modmul(t0, t1, t0);
  modcpy(t0, t1);
  modnsqr(t1, 23);
  modmul(t0, t1, t0);
  modcpy(t0, t1);
  modnsqr(t1, 46);
  modmul(t0, t1, t0);
  modcpy(t0, t1);
  modnsqr(t1, 92);
  modmul(t0, t1, t0);
  modcpy(t0, t1);
  modnsqr(t1, 184);
  modmul(t0, t1, t0);
  modnsqr(t0, 7);
  modmul(z, t0, z);
  modnsqr(z, 2);
  modmul(x, z, z);
  modnsqr(z, 3);
}

// calculate inverse, provide progenitor h if available, NULL if not
static void modinv(const spint *x, const spint *h, spint *z) {
  int i;
  spint s[7];
  spint t[7];
  if (h == NULL) {
    modpro(x, t);
  } else {
    modcpy(h, t);
  }
  modcpy(x, s);
  for (i = 0; i < 1; i++) {
    modsqr(s, s);
    modmul(s, x, s);
  }
  modnsqr(t, 3);
  modmul(s, t, z);
}

// Convert m to internal form, n=nres(m)
static void nres(const spint *m, spint *n) {
  int i;
  for (i = 0; i < 7; i++) {
    n[i] = m[i];
  }
}

// Convert n back to normal form, m=redc(n)
static void redc(const spint *n, spint *m) {
  int i;
  for (i = 0; i < 7; i++) {
    m[i] = n[i];
  }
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
  return ((spint)1 & ((d - (spint)1) >> 55u) &
          (((c0 ^ (spint)1) - (spint)1) >> 55u));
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
  return ((spint)1 & ((d - (spint)1) >> 55u));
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

// Test for quadratic residue, provide progenitor h if available, NULL if not
static int modqr(const spint *h, const spint *x) {
  spint r[7];
  if (h == NULL) {
    modpro(x, r);
    modsqr(r, r);
  } else {
    modsqr(h, r);
  }
  modmul(r, x, r);
  modnsqr(r, 1);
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
  int k;
  spint t[7];
  spint b[7];
  spint v[7];
  spint z[7] = {0x3bd5336eddd6da, 0x6001970e65c1a8, 0x4b7792c29368c2,
                0x2212e130719c58, 0x5c9a4224711299, 0x61e9012f9fb602,
                0x9185f7e57fd1c};
  spint s[7];
  spint y[7];
  if (h == NULL) {
    modpro(x, y);
  } else {
    modcpy(h, y);
  }
  modmul(y, x, s);
  modmul(s, y, t);
  nres(z, z);
  for (k = 2; k > 1; k--) {
    modcpy(t, b);
    modnsqr(b, k - 2);
    int d = 1 - modis1(b);
    modmul(s, z, v);
    modcmv(d, v, s);
    modsqr(z, z);
    modmul(t, z, v);
    modcmv(d, v, t);
  }
  modcpy(s, r);
}

// shift left by less than a word
static void modshl(unsigned int n, spint *a) {
  int i;
  a[6] = ((a[6] << n)) + (a[5] >> (55u - n));
  for (i = 5; i > 0; i--) {
    a[i] = ((a[i] << n) & (spint)0x7fffffffffffff) + (a[i - 1] >> (55u - n));
  }
  a[0] = (a[0] << n) & (spint)0x7fffffffffffff;
}

// shift right by less than a word. Return shifted out part
static int modshr(unsigned int n, spint *a) {
  int i;
  spint r = a[0] & (((spint)1 << n) - (spint)1);
  for (i = 0; i < 6; i++) {
    a[i] = (a[i] >> n) + ((a[i + 1] << (55u - n)) & (spint)0x7fffffffffffff);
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
  n[0] -= (spint)187u;
  n[6] += (spint)0x20000000000000u;
  (void)prop(n);
  modshr(1, n);
  modcmv(1 - lsb, t, n);
}

// set a= 2^r
static void mod2r(unsigned int r, spint *a) {
  unsigned int n = r / 55u;
  unsigned int m = r % 55u;
  modzer(a);
  if (r >= 48 * 8)
    return;
  a[n] = 1;
  a[n] <<= m;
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
    eq &= (((c[i] ^ d[i]) - 1) >> 55) & 1;
  }
  return eq;
}
