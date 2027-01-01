# Source: https://gist.github.com/tevador/78a590c417eb40005f2264957035363a (rev ee57d8931a726ba3d3e790d1e4bf46516fd8f1c5, updated 2026-12-18T13:31:08Z)

# New elliptic curves for Monero

Recent events cast a doubt on the security of 256-bit elliptic curves. An unverified but plausible rumor speculates that a new algorithm can solve ECDLP in asymptotic time $O(\sqrt[3]{n})$, which would reduce the security of 256-bit curves to only about 85 bits.

This technical note recommends a new set of elliptic curves for Monero that retain about 128 bits of security even under the rumored attack.

## 1. The new curves

Three new curves are proposed:

1. **M-383** is a Montgomery curve defined over $\mathbb F_p$ that has an order of $8 \cdot \ell$ where $\ell$ is a 381-bit prime. M-383 is intended to be used only for the Diffie-Hellman key exchange within the sender-receiver protocol.
2. **Helios-383** is the main application layer curve, intended to be used for spend-authorization proofs, commitments and range proofs. It is a short Weierstrass curve defined over $\mathbb F_p$ with an order of $q$, where $q$ is a 383-bit prime.
3. **Selene-383** is an amicable curve for Helios-383, intended to be used in the curve-tree based membership proof. It is a short Weierstrass curve defined over $\mathbb F_q$ with an order of $p$, where $p$ is a 383-bit prime.

The three primes are:

* $p = 2^{383} - 187$
* $q = 2^{383} - 1808448902127852714856929094364657048653495778980745045745$
* $\ell = 2^{380} + 166236275931373516105219794935542153308039234455761613271$

In hexadecimal:

```
0x7fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff45
0x7fffffffffffffffffffffffffffffffffffffffffffffffb63ee99829cad5ad95c413bf422c18410871b8078482190f
0x10000000000000000000000000000000000000000000000006c79673ac36ba6e7a32576f7b1b249e46bbc225be9071d7
```

The curve definitions are:

* M-383: $y^2 = x^3 + A x^2 + x \pmod{p}$
* Helios-383: $y^2 = x^3 - 3 x + b_p \pmod{p}$
* Selene-383: $y^2 = x^3 - 3 x + b_q \pmod{q}$

with

* $A = 2065150$
* $b_p = 7639288295809514097687283186162697497866061114373007597070033237731136686616989469672696985202035965371064560264587$
* $b_q = 7939598898764573883092720603167237231165909134421251333331805229347575110821546377864137543705280034751459447637776$

In hexadecimal:

```
0x1f82fe
0x31a22a46e82b5459d6db167cb8fa8285635d87cfc0cd201a805e9dd0a902eeb5ea0cb6d3899e561f8ee3d981197a258b
0x3395a9535f30e5b3bcc8f3711c301f0863ce8ffc0fd8f8baecf318df1a21fe0bf20f413e8251ec46e8d62e407ecd8710
```

The base points for the three curves are:

* M-383: $[12, 4737623401891753997660546300375902576839617167257703725630389791524463565757299203154901655432096558642117242906494]$
* Helios-383: $[1, 9219993570598605963940414879701997506360610319180006971942603280051773030618377619254596143639626760199251948344214]$
* Selene-383: $[1, 9579052193408989620536044190543067836496346106681859092681360524796279277925868183223164494291400973087263863013102]$

In all three cases, the base point is the point in the prime-order group with the smallest $x$ coordinate and an even $y$ coordinate.

## 2. The origin of M-383

M-383 is not a new curve. It was proposed in a 2013 paper by Aranha et al. [[1](https://eprint.iacr.org/2013/647)]. The curve is also listed on the SafeCurves website and marked as "safe" [[2](https://safecurves.cr.yp.to/index.html)].

## 3. The search for Helios-383 and Selene-383

The FCMP++ protocol [[3](https://moneroresearch.info/index.php?action=resource_RESOURCEVIEW_CORE&id=227&list=1)] requires a *curve cycle*, which is a pair of elliptic curves $E_p$ and $E_q$ over the prime fields $\mathbb F_p$ and $\mathbb F_q$ such that $\\#E_p = q$ and $\\#E_q = p$, i.e. the scalar field of each curve equals the base field of the other curve.

While the curve M-383 cannot be part of a curve cycle (because it has composite order), for performance and rigidity reasons, it makes sense to use the same well-known prime $p = 2^{383} - 187$ for the primary curve.

Finding $q$, $E_p$ and $E_q$ is possible using the algorithm described in the 2007 paper "Constructing elliptic curves of prime order" [[4](https://arxiv.org/abs/0712.2022)].

### 3.1 Searching for the prime $q$

The attached script `search383_1_primes.sage` implements the search for discriminants $D$ and primes $q$ that meet the following 4 conditions:

1. $q < 2^{383}$, so compressed points of $E_q$ can be encoded in 384 bits (48 bytes). This condition implies that $q = p + 1 - t$ where $t > -186$ is the trace of Frobenius.
2. $q = 3 \pmod{4}$ for efficient square root calculation mod $q$ [[5](https://arxiv.org/abs/2008.11814)].
3. $2^{384} - 2q < 2^{192}$, which makes certain modular reduction algorithms more efficient in software.
4. Both $E_p$ and $E_q$ must have twist security of at least 150 bits (about 100 bits under the rumored attack). Although this is not required for the intended use cases of a curve cycle, it is a common search condition recommended by SafeCurves [[2](https://safecurves.cr.yp.to/index.html)] and demanded by auditors.

The discriminant with the lowest absolute value that produces a prime $q$ that matches the 4 conditions is $D = -20248897483$. The attached file `search383_1_primes.txt` lists the full output of the search script, including all primes that were skipped for failing to meet one of the search conditions.

### 3.2 Searching for the curve coefficients

The curve coefficients can be calculated from the roots of the Hilbert class polynomial $H(D)$. Unfortunately, the absolute value of the discriminant $D$ found in the previous step is too large to use the built-in `hilbert_class_polynomial` function in SageMath.

To get around this limitation, the attached file `search383_2_h_mod_pq.zip` contains the coefficients of $H(D)$ reduced modulo $pq$ calculated using Classpoly [[6](https://math.mit.edu/~drew/classpoly.html)]. The archive needs to be extracted before running the search.

The attached script `search383_2_curves.sage` implements the search for the curve coefficients $a$, $b$ for short Weierstrass curves $E_p$, $E_q$ such that both curves meet the following 3 conditions:

1. $a = -3$, which allows for more efficient group law formulas [[7](https://hyperelliptic.org/EFD/g1p/auto-shortw-jacobian-3.html)].
2. $b$ must be a non-square number, which prevents the point $x = 0$ from being on the curve. This protects from some power analysis attacks [[8](https://www.iacr.org/archive/pkc2003/25670199/25670199.pdf)] and is also beneficial for avoiding the point at infinity when hashing from $E_q$ to $E_p$ and vice versa (when hashing, the $x$ coordinate on one curve becomes a scalar on the other curve).
3. The point $x = 1$ exists on the curve. This is done for the convenience of selecting $[1, y]$ with $y$ even, as the base point for both curves.

The smallest $j$ invariant (and the smallest $b$ in case of equal $j$) for each prime that meets the 3 conditions produces the curves Helios-383 and Selene-383 defined above. The file `search383_2_curves.txt` lists the full output of the search script, including all curves that were skipped for failing to meet one of the search conditions.

### 3.3 Security evaluation

Both Helios-383 and Selene-383 meet some of the SafeCurves criteria [[2](https://safecurves.cr.yp.to/index.html)].

#### 3.3.1 Fields :heavy_check_mark:

Both $p$ and $q$ are primes.

#### 3.3.2 Equation :heavy_check_mark:

For both Helios-383 and Selene-383, $b \ne \pm 2$, so the curves are not singular.

#### 3.3.3 Base points :heavy_check_mark:

For both curves, the base point $G$ lies on the curve. For Helios-383, $[q] G = \mathcal{O}$ and for Selene-383, $[p] G = \mathcal{O}$.

#### 3.3.4 Rho :heavy_check_mark:

Both curves provide 191.3 bits of security against the Rho attack and about 128 bits of security against the rumored $O(\sqrt[3]{n})$ attack.

#### 3.3.5 Transfers :heavy_check_mark:

Since $p \ne q$, both curves are safe from additive transfers. The embedding degree of Helios-383 is $(q-1)/1$ and the embedding degree of Selene-383 is $(p-1)/3$, so both are also safe from multiplicative transfers.

#### 3.3.6 Discriminants :x:

Due to the way they were constructed, both curves have a CM field discriminant value of $-20248897483$.

#### 3.3.7 Rigidity :heavy_check_mark:

The curve generation process is completely explained.

#### 3.3.8 Ladders :x:

Both curves have a cofactor of 1, so they don't support the Montgomery ladder.

#### 3.3.9 Twists :heavy_check_mark:

Helios-383 has 153.7 bits of twist security and Selene-383 has 155.6 bits of twist security. While this meets the minimum requirements of SafeCurves even under the $O(\sqrt[3]{n})$ attack, neither of these curves is intended to be used with single-coordinate ladder formulas.

#### 3.3.10 Completeness :x:

Although complete formulas for prime-order curves do exist [[9](https://eprint.iacr.org/2015/1060)], they don't meet the SafeCurves requirements.

#### 3.3.11 Indistinguishability :heavy_check_mark:

Both curves support indistinguishability using Elligator Squared [[10](https://eprint.iacr.org/2014/043)]. The SafeCurves Indistinguishability page was last updated in 2013, which predates Elligator Squared (2014).

## References

[1] A note on high-security general-purpose elliptic curves: https://eprint.iacr.org/2013/647

[2] SafeCurves: choosing safe curves for elliptic-curve cryptography https://safecurves.cr.yp.to/index.html

[3] FCMP++ https://moneroresearch.info/index.php?action=resource_RESOURCEVIEW_CORE&id=227&list=1

[4] Constructing elliptic curves of prime order: https://arxiv.org/abs/0712.2022

[5] A simple algorithm for finding square root modulo p: https://arxiv.org/abs/2008.11814

[6] Computing Hilbert class polynomials with the Chinese Remainder Theorem: https://arxiv.org/abs/0903.2785, source code: https://math.mit.edu/~drew/classpoly.html

[7] Jacobian coordinates with a=-3 for short Weierstrass curves: https://hyperelliptic.org/EFD/g1p/auto-shortw-jacobian-3.html

[8] A Refined Power-Analysis Attack on Elliptic Curve Cryptosystems https://www.iacr.org/archive/pkc2003/25670199/25670199.pdf

[9] Complete addition formulas for prime order elliptic curves https://eprint.iacr.org/2015/1060

[10] Elligator Squared: Uniform Points on Elliptic Curves of Prime Order as Uniform Random Strings https://eprint.iacr.org/2014/043
