/*
 * Minimal standalone ASan reproducer for Finding 1 in tevador/modarith (0a576c4):
 * `weierstrass.c` `ecnXXXmul2` executes `while (w[i]==0) i--;` without checking `i > 0`.
 * Passing e = 0, f = 0 causes stack-buffer-underflow (OOB read before w[0]).
 */
#include <stdint.h>
#include <stdio.h>
#include "modarith_ffi.h"

int main(void) {
    ModarithPoint G, R;
    uint8_t zero[48] = {0};
    helios_c_gen(&G);
    printf("Calling ecn_helios383_mul2(0, G, 0, G, &R)...\n");
    fflush(stdout);
    helios_c_mul2(zero, &G, zero, &G, &R);
    printf("Returned (isinf=%d)\n", helios_c_isinf(&R));
    return 0;
}
