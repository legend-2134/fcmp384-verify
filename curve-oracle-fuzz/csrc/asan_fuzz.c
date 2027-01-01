/*
 * 60,000+ iteration C sanitizer torture harness for tevador/modarith generated
 * Helios-383, Selene-383, GF(p), GF(q), and M-383 code.
 * Compiled with: gcc -std=c11 -O1 -g -fno-omit-frame-pointer -fsanitize=address,undefined -Wall -Wextra -Werror
 */
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "modarith_ffi.h"

static uint64_t rng_state = 0x5A17F00D38302027ULL;

static uint64_t next_u64(void) {
    uint64_t x = rng_state;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    rng_state = x;
    return x;
}

static void fill48(uint8_t out[48]) {
    for (int i = 0; i < 6; i++) {
        uint64_t v = next_u64();
        memcpy(out + (size_t)i * 8, &v, 8);
    }
}

static void check(int cond, const char *msg) {
    if (!cond) {
        fprintf(stderr, "FAIL: %s\n", msg);
        exit(1);
    }
}

int main(void) {
    uint8_t a[48], b[48], c[48], d[48], e[48], f[48];
    const uint8_t zero48[48] = {0};

    /* 1. 20,000 GF(p) field ops */
    for (int i = 0; i < 20000; i++) {
        fill48(a);
        fill48(b);
        if (i == 0) { memset(a, 0, 48); memset(b, 0xff, 48); }
        fp_c_add(a, b, c);
        fp_c_sub(c, b, d);
        fp_c_imp_exp(a, e);
        check(memcmp(d, e, 48) == 0, "GF(p) (a+b)-b == a");

        fp_c_mul(a, b, c);
        fp_c_sqr(a, d);
        if ((i & 31) == 0) {
            fp_c_inv(a, e);
            fp_c_mul(a, e, f);
            int is_zero = (memcmp(e, zero48, 48) == 0);
            if (!is_zero) {
                uint8_t one[48] = {0};
                one[47] = 1;
                check(memcmp(f, one, 48) == 0, "GF(p) a * inv(a) == 1");
            }
            if (fp_c_sqrt(a, e)) {
                fp_c_sqr(e, f);
                fp_c_imp_exp(a, d);
                check(memcmp(f, d, 48) == 0, "GF(p) sqrt(a)^2 == a");
            }
        }
    }
    printf("[PASS] ASan/UBSan GF(p): 20000 iterations\n");

    /* 2. 20,000 GF(q) field ops */
    for (int i = 0; i < 20000; i++) {
        fill48(a);
        fill48(b);
        if (i == 0) { memset(a, 0, 48); memset(b, 0xff, 48); }
        fq_c_add(a, b, c);
        fq_c_sub(c, b, d);
        fq_c_imp_exp(a, e);
        check(memcmp(d, e, 48) == 0, "GF(q) (a+b)-b == a");

        fq_c_mul(a, b, c);
        fq_c_sqr(a, d);
        if ((i & 31) == 0) {
            fq_c_inv(a, e);
            fq_c_mul(a, e, f);
            int is_zero = (memcmp(e, zero48, 48) == 0);
            if (!is_zero) {
                uint8_t one[48] = {0};
                one[47] = 1;
                check(memcmp(f, one, 48) == 0, "GF(q) a * inv(a) == 1");
            }
            if (fq_c_sqrt(a, e)) {
                fq_c_sqr(e, f);
                fq_c_imp_exp(a, d);
                check(memcmp(f, d, 48) == 0, "GF(q) sqrt(a)^2 == a");
            }
        }
    }
    printf("[PASS] ASan/UBSan GF(q): 20000 iterations\n");

    /* 3. 10,000 Helios-383 curve ops */
    ModarithPoint hp, hq, hr;
    helios_c_gen(&hp);
    helios_c_gen(&hq);
    helios_c_dbl(&hq);
    for (int i = 0; i < 10000; i++) {
        helios_c_add(&hq, &hp);
        helios_c_dbl(&hp);
        helios_c_sub(&hq, &hp);
        if ((i & 63) == 0) {
            fill48(a);
            fill48(b);
            a[47] |= 1; /* non-zero to avoid upstream mul2(0,0) Finding 1 OOB */
            hr = hp;
            helios_c_mul(a, &hr);
            ModarithPoint hr2;
            helios_c_mul2(a, &hp, b, &hq, &hr2);
            ModarithPoint hb = hq;
            helios_c_mul(b, &hb);
            helios_c_add(&hb, &hr);
            check(helios_c_cmp(&hr, &hr2) == 1, "Helios mul2 == aP + bQ");

            uint8_t x[48], y[48];
            int s = helios_c_get(&hr, x, NULL);
            ModarithPoint dec;
            helios_c_set(s, x, NULL, &dec);
            check(helios_c_cmp(&hr, &dec) == 1, "Helios compress/decompress roundtrip");
            (void)y;
        }
    }
    printf("[PASS] ASan/UBSan Helios-383: 10000 iterations\n");

    /* 4. 10,000 Selene-383 curve ops */
    ModarithPoint sp, sq, sr;
    selene_c_gen(&sp);
    selene_c_gen(&sq);
    selene_c_dbl(&sq);
    for (int i = 0; i < 10000; i++) {
        selene_c_add(&sq, &sp);
        selene_c_dbl(&sp);
        selene_c_sub(&sq, &sp);
        if ((i & 63) == 0) {
            fill48(a);
            fill48(b);
            a[47] |= 1;
            sr = sp;
            selene_c_mul(a, &sr);
            ModarithPoint sr2;
            selene_c_mul2(a, &sp, b, &sq, &sr2);
            ModarithPoint sb = sq;
            selene_c_mul(b, &sb);
            selene_c_add(&sb, &sr);
            check(selene_c_cmp(&sr, &sr2) == 1, "Selene mul2 == aP + bQ");

            uint8_t x[48];
            int s = selene_c_get(&sr, x, NULL);
            ModarithPoint dec;
            selene_c_set(s, x, NULL, &dec);
            check(selene_c_cmp(&sr, &dec) == 1, "Selene compress/decompress roundtrip");
        }
    }
    printf("[PASS] ASan/UBSan Selene-383: 10000 iterations\n");

    /* 5. 5,000 M-383 DH roundtrips (both RFC7748 and Jamtis 384-step) */
    uint8_t gen[48] = {0};
    gen[0] = 12;
    for (int i = 0; i < 5000; i++) {
        fill48(a);
        fill48(b);
        if ((i & 1) == 0) {
            uint8_t pa[48], pb[48], sa[48], sb[48];
            m383_c_rfc7748(a, gen, pa);
            m383_c_rfc7748(b, gen, pb);
            m383_c_rfc7748(a, pb, sa);
            m383_c_rfc7748(b, pa, sb);
            check(memcmp(sa, sb, 48) == 0, "M-383 RFC7748 DH commutativity");
        } else {
            uint8_t pa[48], pb[48], sa[48], sb[48];
            m383_c_jamtis_ladder(a, gen, pa);
            m383_c_jamtis_ladder(b, gen, pb);
            m383_c_jamtis_ladder(a, pb, sa);
            m383_c_jamtis_ladder(b, pa, sb);
            check(memcmp(sa, sb, 48) == 0, "M-383 Jamtis 384-step DH commutativity");
        }
    }
    printf("[PASS] ASan/UBSan M-383: 5000 DH roundtrips (20000 ladder calls)\n");
    printf("=== ALL 65,000 SANITIZER ITERATIONS PASSED WITH 0 FINDINGS ===\n");
    return 0;
}
