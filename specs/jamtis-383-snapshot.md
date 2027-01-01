# Jamtis-383 Gist Verbatim Snapshot

- Source URL: https://gist.github.com/tevador/8fc1e47ef9bce264a614fad71e335801
- Revision SHA: `c4dfbb57a337253b42d0bb8ac27e315f74774c97`
- Gist Updated At: `2027-01-01T14:24:33Z`
- Fetched At: `2027-01-01T11:32:09-04:00`

## File: `jamtis-383.md`

# Jamtis-383

Jamtis is an addressing protocol for the upcoming FCMP++ upgrade to Monero. The protocol introduces a new address format, with 247-character addresses, and brings new privacy and usability features.

## Table of Contents

- [1. Background](#1-background)
   * [1.1 Cryptonote Addresses, Integrated Addresses, and Subaddresses](#11-cryptonote-addresses-integrated-addresses-and-subaddresses)
   * [1.2 The problems of current addresses](#12-the-problems-of-current-addresses)
   * [1.3 FCMP++](#13-fcmp)
   * [1.4 Elliptic curve change](#14-elliptic-curve-change)
   * [1.5 Where Jamtis fits in](#15-where-jamtis-fits-in)
- [2. Features](#2-features)
   * [2.1 Address format](#21-address-format)
      + [2.1.1 Visual prefix](#211-visual-prefix)
   * [2.2 Forward secrecy](#22-forward-secrecy)
   * [2.3 Janus attack mitigation](#23-janus-attack-mitigation)
   * [2.4 Stateless burning bug mitigation](#24-stateless-burning-bug-mitigation)
   * [2.5 Light wallet scanning](#25-light-wallet-scanning)
      + [2.5.1 Wallet component](#251-wallet-component)
      + [2.5.2 Third party services](#252-third-party-services)
   * [2.6 Wallet tiers for merchants](#26-wallet-tiers-for-merchants)
      + [2.6.1 Address generator](#261-address-generator)
      + [2.6.2 Payment validator](#262-payment-validator)
   * [2.7 Full view-only wallets](#27-full-view-only-wallets)
   * [2.8 Robust output detection](#28-robust-output-detection)
- [3. Notation](#3-notation)
   * [3.1 Miscellaneous definitions](#31-miscellaneous-definitions)
   * [3.2 Hash function](#32-hash-function)
   * [3.3 Elliptic curves](#33-elliptic-curves)
      + [3.3.1 M-383](#331-m-383)
      + [3.3.2 Helios-383](#332-helios-383)
   * [3.4 Block cipher](#34-block-cipher)
   * [3.5 Binary-to-text encoding](#35-binary-to-text-encoding)
- [4. FCMP++ consensus abstraction](#4-fcmp-consensus-abstraction)
   * [4.1 Creating a transaction output](#41-creating-a-transaction-output)
   * [4.2 Spending a transaction output](#42-spending-a-transaction-output)
   * [4.3 Transaction model](#43-transaction-model)
   * [4.4 Ledger model](#44-ledger-model)
- [5. Wallets](#5-wallets)
   * [5.1 Wallet parameters](#51-wallet-parameters)
   * [5.2 Wallet creation](#52-wallet-creation)
      + [5.2.1 Standard wallets](#521-standard-wallets)
      + [5.2.2 Multisignature wallets](#522-multisignature-wallets)
   * [5.3 Additional keys](#53-additional-keys)
   * [5.4 Key hierarchy](#54-key-hierarchy)
   * [5.5 Wallet public keys](#55-wallet-public-keys)
   * [5.6 Wallet access tiers](#56-wallet-access-tiers)
      + [5.6.1 Address generator (AddrGen)](#561-address-generator-addrgen)
      + [5.6.2 Transaction filtering wallet (FilterAssist)](#562-transaction-filtering-wallet-filterassist)
      + [5.6.3 Payment validator (ViewReceived)](#563-payment-validator-viewreceived)
      + [5.6.4 View-only wallet (ViewAll)](#564-view-only-wallet-viewall)
      + [5.6.5 Master wallet (Master)](#565-master-wallet-master)
- [6. Addresses](#6-addresses)
   * [6.1 Address generation](#61-address-generation)
      + [6.1.1 Address keys](#611-address-keys)
   * [6.2 Address encoding](#62-address-encoding)
      + [6.2.1 Address structure](#621-address-structure)
      + [6.2.2 Address header](#622-address-header)
      + [6.2.3 Address checksum](#623-address-checksum)
      + [6.2.4 Payload](#624-payload)
- [7. Addressing protocol](#7-addressing-protocol)
   * [7.1 Enote format](#71-enote-format)
      + [7.1.1 The output key](#711-the-output-key)
      + [7.1.2 View tag](#712-view-tag)
      + [7.1.3 Amount commitment](#713-amount-commitment)
      + [7.1.4 Address tag](#714-address-tag)
      + [7.1.5 Amount](#715-amount)
   * [7.2 Transaction global fields](#72-transaction-global-fields)
      + [7.2.1 Ephemeral public keys](#721-ephemeral-public-keys)
   * [7.3 Internal enotes](#73-internal-enotes)
   * [7.4 Enote types](#74-enote-types)
      + [7.4.1 Payment enotes](#741-payment-enotes)
      + [7.4.2 Change enotes](#742-change-enotes)
      + [7.4.3 Mandatory change](#743-mandatory-change)
      + [7.4.4 Hidden enotes](#744-hidden-enotes)
   * [7.5 Input context](#75-input-context)
   * [7.6 Ephemeral public key](#76-ephemeral-public-key)
   * [7.7 Sender-receiver shared secrets](#77-sender-receiver-shared-secrets)
   * [7.8 Janus outputs](#78-janus-outputs)
   * [7.9 Enote derivations](#79-enote-derivations)
      + [7.9.1 Intermediate values](#791-intermediate-values)
      + [7.9.2 Component derivations](#792-component-derivations)
- [8. Balance recovery](#8-balance-recovery)
   * [8.1 Enote scan](#81-enote-scan)
   * [8.2 Transaction scan](#82-transaction-scan)
      + [8.2.1 FilterAssist scan](#821-filterassist-scan)
   * [8.3 Computing key images](#83-computing-key-images)
   * [8.4 Handling key images and calculating balance](#84-handling-key-images-and-calculating-balance)
- [9. Security properties](#9-security-properties)
   * [9.1 Balance recovery security](#91-balance-recovery-security)
      + [9.1.1 Completeness](#911-completeness)
      + [9.1.2 Spend Binding](#912-spend-binding)
      + [9.1.3 Enote Scan Binding](#913-enote-scan-binding)
      + [9.1.4 Burning Bug Resistance](#914-burning-bug-resistance)
      + [9.1.5 Janus Attack Resistance](#915-janus-attack-resistance)
   * [9.2 Unlinkability](#92-unlinkability)
      + [9.2.1 Computational Address-Address Unlinkability](#921-computational-address-address-unlinkability)
      + [9.2.2 Computational Address-Enote Unlinkability](#922-computational-address-enote-unlinkability)
      + [9.2.3 Computational Enote-Enote Unlinkability](#923-computational-enote-enote-unlinkability)
      + [9.2.4 Computational Enote-Key Image Unlinkability](#924-computational-enote-key-image-unlinkability)
   * [9.3 Forward Secrecy](#93-forward-secrecy)
      + [9.3.1 Address-Conditional Forward Secrecy](#931-address-conditional-forward-secrecy)
      + [9.3.2 Internal Forward Secrecy](#932-internal-forward-secrecy)
   * [9.4 Indistinguishability](#94-indistinguishability)
      + [9.4.1 Transaction output random indistinguishability](#941-transaction-output-random-indistinguishability)
      + [9.4.2 Ephemeral pubkey random indistinguishability](#942-ephemeral-pubkey-random-indistinguishability)
      + [9.4.3 Other enote component random indistinguishability](#943-other-enote-component-random-indistinguishability)
   * [9.5 Visual prefix security](#95-visual-prefix-security)
- [10. Credits](#10-credits)
- [References](#references)
- [Appendix A: Domain separation tags](#appendix-a-domain-separation-tags)
- [Appendix B: Address indices as UUIDs](#appendix-b-address-indices-as-uuids)
   * [B.1 Default address](#b1-default-address)
   * [B.2 Named addresses](#b2-named-addresses)
   * [B.3 Random addresses](#b3-random-addresses)
   * [B.4 Accounted addresses](#b4-accounted-addresses)
   * [B.5 Unrecognized indices](#b5-unrecognized-indices)
- [Appendix C: Test vectors](#appendix-c-test-vectors)
   * [C.1 Wallet keys (§ 5)](#c1-wallet-keys--5)
   * [C.2 Addresses (§ 6)](#c2-addresses--6)
      + [C.2.1 Alice's default address](#c21-alices-default-address)
      + [C.2.2 Alice's random address](#c22-alices-random-address)
      + [C.2.3 Bob's default address](#c23-bobs-default-address)
   * [C.3 Transactions (§ 7)](#c3-transactions--7)
      + [C.3.1 Coinbase enote](#c31-coinbase-enote)
      + [C.3.2 External payment](#c32-external-payment)
      + [C.3.3 Internal payment](#c33-internal-payment)
- [Appendix D: Post-quantum migration protocol](#appendix-d-post-quantum-migration-protocol)
   * [D.1 Proving](#d1-proving)
   * [D.2 Verifying](#d2-verifying)
   * [D.3 Security](#d3-security)

## 1. Background

### 1.1 Cryptonote Addresses, Integrated Addresses, and Subaddresses

In 2013, the Cryptonote whitepaper [[1](https://github.com/monero-project/research-lab/blob/master/whitepaper/whitepaper.pdf)] introduced an addressing scheme which remains a crucial component of Monero's privacy model today, providing recipient unlinkability across transactions. Unlike Bitcoin, which uses transparent addresses, Monero's use of addresses ensures that all created transaction outputs cannot be attributed to any single receiver regardless of the number of times an address is reused, and without requiring interactivity.

In the beginning, since there was only one address per wallet, a method was needed for receivers to differentiate their senders. *Payment IDs* [[2](https://www.getmonero.org/resources/moneropedia/paymentid.html)], an arbitrary 32 byte string attached to transactions, was the initial solution to this problem. The aim was that users sending funds would include a 32 byte message that gave the recipient user enough evidence to attribute that transaction to them. *Integrated addresses* improved the UX of these payment IDs by having the recipient's wallet generate and include them inside of addresses, which were automatically added to the transaction data by the sender's wallet. They were also shortened to 8 bytes. Wallets then started encrypting the payment IDs on-chain, and adding dummies if no payment IDs were used, which greatly improved privacy.

In 2016, Monero iterated even further by introducing *subaddresses* [[3](https://github.com/monero-project/research-lab/issues/7)], an addressing scheme that existing wallets could adopt, allowing them to generate an arbitrary number of unlinkable receiving addresses without affecting scan speed.

### 1.2 The problems of current addresses

In 2019, a weakness of subaddresses was identified, which allows an attacker to link two subaddresses belonging to the same wallet. This is called the "Janus attack" [[4](https://www.getmonero.org/2019/10/18/subaddress-janus.html)].

Besides the Janus attack, current address formats suffer from the following issues:

1. For historical reasons described above, there are three distinct types of addresses (main address, integrated address, subaddress), which is bad for privacy and UX.
1. Users of third party services for scanning the blockchain reveal the received amounts to the service.
1. Checking two addresses for equality is difficult for humans because CryptoNote addresses are long and users need to check both the start and the end of the address.
1. Generating subaddresses requires keeping track of a global counter, which complicates implementations and may cause merchants to prefer integrated addresses [[5](https://github.com/monero-project/meta/issues/299#issuecomment-457500149)].
1. The detection of outputs received to subaddresses is based on a lookup table, which can sometimes cause the wallet to miss outputs [[6](https://github.com/monero-project/monero/issues/8138)].

### 1.3 FCMP++

In order to tackle privacy shortcomings with Monero's ring signatures, there is a consensus protocol update planned called FCMP++, an abbreviation of "Full-Chain Membership Proofs + Spend Authorization + Linkability" [[7](https://gist.github.com/kayabaNerve/0e1f7719e5797c826b87249f21ab6f86)]. In contrast to ring signatures' relatively small decoy set size, FCMP++ enables all transaction outputs on the blockchain to be used as decoys for each input. FCMP++'s deterministic anonymity avoids almost all the undesirable edge cases and targeted attacks against ring signatures, as well as improving on it in the normal case. To read more about the FCMP++ upgrade, the original author [wrote a blog post](https://www.getmonero.org/2024/04/27/fcmps.html) outlining new features, academic work, etc.

FCMP++ has a subtle, but powerful effect on how transaction outputs can be composed on-chain. This effect is dubbed "Rerandomization" and is already applied to amounts in Monero RingCT [[8](https://www.getmonero.org/resources/moneropedia/ringCT.html)] to make them confidential. Rerandomization in the context of FCMP++ opens the door for long-desired features, namely forward secrecy and outgoing view keys. Both of these features are described in greater detail in later sections.

### 1.4 Elliptic curve change

In December 2026, the NSA published an advisory, recommending immediate transition to post-quantum cryptography. Rumors started spreading about a possible new attack on elliptic curves that would make them significantly weaker than previously thought [[9](https://words.filippo.io/nsa-advisory/)].

In light of these events, Monero decided to migrate from its 255-bit elliptic curve to a new set of 383-bit elliptic curves [[10](https://gist.github.com/tevador/78a590c417eb40005f2264957035363a)]. This change will be rolled out together with the FCMP++ upgrade and will cause old addresses (that contain 255-bit public keys) to become unusable.

### 1.5 Where Jamtis fits in

Jamtis is an *addressing* protocol, designed to be a layer on top of the *consensus* protocol FCMP++. In other words, FCMP++ dictates the rules that transactions must follow in order to be valid, whereas Jamtis provides a shared framework for how to transmit funds and otherwise interact with addresses meaningfully on FCMP++ transactions. Jamtis also contains a recommended wallet specification, detailing how to construct public and private keys in a way which best leverages FCMP++. Additionally, Jamtis takes advantage of the elliptic curve change to make a clean break from legacy addresses, tackling most of their known issues.

## 2. Features

### 2.1 Address format

Jamtis replaces the legacy main addresses, integrated addresses and subaddresses with a single unified format.

An address starts with the prefix `xmr1` and consists of 247 alphanumeric characters. Example: `xmr1mFBEqPPqcyRtYYUdZNDYtvzL9yXixju7i33dmhq7Wm9kUWaVm6mGdeKJWfyCRRVcKX8iqPAH6KBmA73CpftS4gyTS65jddmhEidaAcrBovkRu83MjgSGRamm2QCaLUU3xEPSM2i59PmnJtn8LvD3udyKbpjA9wFeXW6mQLASBcXkr7N8YTBpRdPmNPbxWfeTBjeUtArRdvc9kjFLT5b7avpARAdiMdN7erDrQNpEekS6Zp2BBzs`

#### 2.1.1 Visual prefix

The first 30 characters of a Jamtis address form a "visual prefix" which includes a cryptographic hash of the address contents and can be used to compare Jamtis addresses for equality much more easily than CryptoNote addresses. Wallet software should display just the first 30 characters in groups of 5 characters. Example: `xmr1m FBEqP PqcyR tYYUd ZNDYt vzL9y`

### 2.2 Forward secrecy

As a result of leveraging the FCMP++ consensus protocol, Jamtis has the ability to hide all transaction details (sender, receiver, amount) from third-parties with the ability to break the security of elliptic curves (e.g. quantum computers), as long as the observer does not know receiver's addresses.

Enotes that are sent "internally" to one's own wallet will have most of their details hidden (view tag, amount, key image) from third-parties with the ability to break the security of elliptic curves (e.g. quantum computers), even if the observer has knowledge of the receiver's addresses.

### 2.3 Janus attack mitigation

A Janus attack [[4](https://www.getmonero.org/2019/10/18/subaddress-janus.html)] is a targeted attack that aims to determine if two addresses A, B belong to the same wallet. Janus outputs are crafted in such a way that they appear to the recipient as being received to the wallet address B, while secretly using a key from address A. If the recipient confirms the receipt of the payment, the sender learns that they own both addresses A and B.

Jamtis prevents this attack by allowing the recipient to recognize a Janus output.

### 2.4 Stateless burning bug mitigation

The burning bug [[11](https://www.getmonero.org/2018/09/25/a-post-mortum-of-the-burning-bug.html)] is an undesirable result of Monero's old scan process wherein if an exploiter creates a transaction with the same ephemeral pubkey, output pubkey, and transaction output index as an existing transaction, a recipient will scan both instances of these enotes as "owned" and interpret their balance as increasing. However, since key images are linked to output pubkeys, the receiver can only spend one of these enotes, "burning" the other. If the exploiter creates an enote with amount `a = 0`, and the receiver happens to spend that enote first, then the receiver burns all of the funds in their original enote with only a tiny fee cost to the exploiter!

An initial patch [[12](https://github.com/monero-project/monero/pull/4438/files#diff-04cf14f64d2023c7f9cd7bd8e51dcb32ed400443c6a67535cb0105cfa2b62c3c)] was introduced secretly to catch when such an attempted attack occurred. However, this patch did not attempt to recover gracefully and instead simply stopped the wallet process with an error message. Further iterations of handling this bug automatically discarded all instances of duplicate output pubkeys which didn't have the greatest amount. However, all instances of burning bug handling in Monero Core require a complete view of all scanning history up to the current chain tip, which makes the workarounds somewhat fragile.

The original *Jamtis-Seraphis* [[13](https://gist.github.com/tevador/50160d160d24cfc6c52ae02eb3d17024)] proposal and the *Guaranteed Address* [[14](https://gist.github.com/kayabaNerve/8066c13f1fe1573286ba7a2fd79f6100)] proposal by @kayabaNerve were some of the first examples of addressing schemes where attempting a burn in this manner is inherently computationally intractable. These schemes somehow bind the output pubkey to an "input context" value, which is unique for every transaction. Thus, the receiver will only ever correctly determine an enote with a given output pubkey to be spendable for a single transaction, avoiding the burning bug without ever having to maintain a complete scan state.

Jamtis prevents this attack statelessly in the same manner.

### 2.5 Light wallet scanning

Jamtis introduces new wallet tiers below the view-only wallet. One of the new wallet tiers called "FilterAssist" is intended for wallet-scanning and only has the ability to locate transactions that belong to the wallet with a high probability.

#### 2.5.1 Wallet component

A wallet can have a "FilterAssist" component that stays connected to the network at all times and filters out transactions in the blockchain. The full wallet can thus be synchronized much faster when it comes online (it only needs to decrypt the transactions that passed the filter).

#### 2.5.2 Third party services

If the "FilterAssist" secret key is provided to a third party, it can scan the blockchain and provide a list of transactions relevant to the wallet. This greatly reduces the amount of data that a light wallet has to download. The third party will not learn the output amounts.

### 2.6 Wallet tiers for merchants

Jamtis introduces new wallet tiers that are useful for merchants.

#### 2.6.1 Address generator

This tier is intended for merchant point-of-sale terminals. It can generate addresses on demand, but otherwise has no access to the wallet (i.e. it cannot recognize any payments in the blockchain).

#### 2.6.2 Payment validator

This wallet tier combines the Address generator tier with the ability to also view received payments (including amounts). It is intended for validating paid orders. It cannot see outgoing payments.

### 2.7 Full view-only wallets

Jamtis supports full view-only wallets that can identify spent outputs (unlike legacy view-only wallets), so they can display the correct wallet balance and list all incoming and outgoing transactions.

### 2.8 Robust output detection

Jamtis addresses and outputs contain an encrypted address index which enables a more robust output detection mechanism that does not need a lookup table and can reliably detect outputs sent to arbitrary wallet addresses.

## 3. Notation

### 3.1 Miscellaneous definitions

1. The function `BytesToInt64(x)` deserializes a 64-bit little-endian integer from an 8-byte input.
1. The function `BytesToInt384(x)` deserializes a 384-bit little-endian integer from a 48-byte input.
1. The function `IntToBytes64(x)` serializes an integer into a little-endian encoded 8-byte output.
1. The function `IntToBytes384(x)` serializes an integer into a little-endian encoded 48-byte output.
1. The function `RandBytes(x)` generates a random x-byte string.
1. Concatenation is denoted by `||`.
1. Bit-wise XOR (exclusive-or) is denoted by `⊕`.
1. String literals are ASCII bytes, with no terminator and no length prefix.

### 3.2 Hash function

The function <code>H<sub>b</sub>(x)</code> with parameters `b, x`, refers to the Blake2b hash function [[15](https://eprint.iacr.org/2013/322.pdf)] initialized as follows:

* The output length is set to `b` bytes.
* Hashing is done in sequential mode.
* The Personalization string is set to the ASCII value "Monero", padded with zero bytes.
* The input `x` is hashed.

The input `x` in this document always starts with a domain separation tag. Appendix A lists all domain separation tags.

### 3.3 Elliptic curves

Two elliptic curves are used in this specification:

1. **M-383** - a Montgomery curve. Points on this curve include a cyclic subgroup 𝔾<sub>M</sub> of size `ℓ`.
1. **Helios-383** - a short Weierstrass curve. Points on this curve form a cyclic group 𝔾<sub>W</sub> of size `q`.

Both curves are defined over the same prime field with <code>p = 2<sup>383</sup> - 187</code>.

#### 3.3.1 M-383

The Montgomery curve M-383 [[16](https://eprint.iacr.org/2013/647)] is used exclusively for the Diffie-Hellman key exchange. Only a single generator point `B`, where `x = 12`, is used.

Elements of 𝔾<sub>M</sub> are denoted by `D`, and are serialized in 48 bytes as their x-coordinate (the canonical representative in `[0, p)`) in little-endian format. No point validation is performed when decoding. Scalar multiplication is denoted by a space, e.g. <code>D = d B</code> and is done using the Montgomery ladder. The Montgomery ladder implementation must meet the following requirements:

* Must be constant time
* Must ignore the most significant bit of the x-coordinate
* Must perform exactly 384 ladder steps for up to 384-bit private keys
* Must clamp the 3 least significant bits of the private key to zero
* Must output zero if the result is the neutral element of 𝔾<sub>M</sub>

Private keys for M-383 are 48-byte integers denoted by a lowercase letter `d`. They are constructed using the following `KeyClampM(i)` function from a uniformly distributed 48-byte integer `i`:

1. <code>i[47] &= 0x7f</code> (clear the most significant bit)
1. <code>i[0] &= 0xf8</code> (clear the least significant 3 bits)
1. return `i`

Note that bit 382 is **not** clamped to 1 in order to support inverted keys.

Private keys are derived deterministically using the following `KeyDeriveM(x)` function:

1. <code>i = BytesToInt384(H<sub>48</sub>(x))</code>
2. return `KeyClampM(i)`

The `KeyClampM` function causes all M-383 private keys to be multiples of the cofactor 8, which ensures that all shared secrets are in the prime-order subgroup 𝔾<sub>M</sub>. Division modulo ℓ is calculated as <code>d<sub>1</sub>/d<sub>2</sub> = 8\*(d<sub>1</sub>\*(8\*d<sub>2</sub>)<sup>-1</sup> mod ℓ)</code> where the outer multiplication by 8 is done over the integers to ensure the result is a multiple of 8. Because ℓ is a 381-bit prime number, the result of the division always fits in 384 bits supported by the ladder implementation. The division modulo ℓ must be constant-time.

The function `KeyGenM()` is defined in a similar way to `KeyDeriveM(x)` except <code>H<sub>48</sub>(x)</code> is replaced with `RandBytes(48)`.

#### 3.3.2 Helios-383

The Weierstrass curve Helios-383 [[10](https://gist.github.com/tevador/78a590c417eb40005f2264957035363a)] is used for all other cryptographic operations on FCMP++. Three generators with unknown discrete logarithm relations are used: `G`, `H`, and `T`.

Elements of 𝔾<sub>W</sub> are denoted by `K` or `C` and are serialized as 384-bit little-endian integers, with the lower 383 bits being the x-coordinate of the corresponding Helios-383 point and the most significant bit being the parity of the y-coordinate. This is also known as "Compressed-X" form. Scalar-point multiplication is denoted by a space, e.g. <code>K = k G</code>. Decoded Helios-383 points must be strictly validated: the x-coordinate must be the canonical representative in `[0, p)` and the point `(x, y)` must be on the curve. The neutral element of 𝔾<sub>W</sub> has no encoding.

The group law of 𝔾<sub>W</sub> and scalar-point multiplication must be constant-time with respect to secret values. Exception-free group law formulas should be used.

The function <code>H<sub>p</sub></code> is defined as <code>H<sub>p</sub>(x) = hash_to_curve(x)</code>, where `hash_to_curve` is the function from RFC 9380 [[17](https://www.rfc-editor.org/info/rfc9380/)] using <code>H<sub>64</sub>()</code> as the hash function, a DST of `Helios-383_XMD:BLAKE2b-512_SSWU_RO_`, `L = 64` and SSWU mapping with `Z = 11`.

Generators `G`, `H`, and `T` are derived as follows:

|Point|Derivation|Serialized (hex)|
|-----|----------|----------|
| `G` | `x = 1`, `y` "positive"/"even" | `010000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000`
| `H` | <code>H<sub>p</sub>("Monero Generator H")</code> | `32dbe8630be1708f3b2bd3d97c16c6ad59404a6cec6c326036cd31b4a122e3ab729ff041097ef4d6a22ad2c3456ae051`
| `T` | <code>H<sub>p</sub>("Monero Generator T")</code> | `3c11d93dcdeab5cba42582799922245fa9eb243fac0fea8df5506f1a32d78d4ec874cef82fb0620a26681d31a3f5f376`

Private keys for Helios are 48-byte integers denoted by a lowercase letter `k`. They are generated using the following function:

<code>KeyDeriveW(x) = BytesToInt384(H<sub>48</sub>(x)) mod q</code>

where q = 2<sup>383</sup> - 1808448902127852714856929094364657048653495778980745045745 is the size of the prime order group. The bias of generated keys is below 2<sup>-192</sup>. Using <code>H<sub>48</sub>(x)</code> has the same bias as <code>H<sub>64</sub>(x)</code> but is simpler to implement.

### 3.4 Block cipher

The function `BlockEnc(s, x)` refers to the application of the AES-192 [[18](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.197-upd1.pdf)] permutation using the 24-byte secret key `s` on the 16-byte input `x`. The function `BlockDec(s, x)` refers to the application of the inverse permutation using the key `s`.

### 3.5 Binary-to-text encoding

Jamtis uses base58 to encode binary data to an alphanumeric representation. The encoding is done in chunks of 8 bytes and each chunk is encoded in 11 base58 characters, which is the same encoding used by legacy addresses [[19](https://docs.getmonero.org/cryptography/base58/)]. The decoder must reject strings with an 11-character base58 chunk that decodes to a value larger than 2<sup>64</sup>-1.

## 4. FCMP++ consensus abstraction

Here we formally define an abstraction of the FCMP++ consensus layer which lays out the requirements that Jamtis needs. All elliptic curve arithmetic occurs on Helios-383. When we use the term "list" in this section, we refer to a sequence of elements where the order of elements is encoded and preserved. Thus, the list `{A, B}` is distinct from the list `{B, A}`.

### 4.1 Creating a transaction output

Transaction outputs are defined as the two points <code>(K<sub>o</sub>, C<sub>a</sub>)</code>. To create a valid transaction output, the sender must know <code>k<sub>a</sub>, a</code> such that <code>C<sub>a</sub> = k<sub>a</sub> G + a H</code> where <code>0 ≤ a < 2<sup>64</sup></code>. Coinbase transactions have a plaintext integer amount `a` instead of the amount commitment <code>C<sub>a</sub></code>, which is implied to be <code>C<sub>a</sub> = G + a H</code>.

### 4.2 Spending a transaction output

To spend this output, the recipient must know <code>k<sub>g</sub>, k<sub>t</sub>, k<sub>a</sub>, a</code> such that <code>K<sub>o</sub> = k<sub>g</sub> G + k<sub>t</sub> T</code> and <code>C<sub>a</sub> = k<sub>a</sub> G + a H</code> where <code>0 ≤ a < 2<sup>64</sup></code>. Spending an output necessarily emits a *key image* (AKA *"linking tag"* or *"nullifier"*) <code>K<sub>o</sub><sup>link</sup> = k<sub>g</sub> H<sub>p</sub>("Key image base" \|\| K<sub>o</sub>)</code>.

### 4.3 Transaction model

Transactions contain a list of outputs, a list of key images, and additional unstructured data. All key images must be unique within a transaction. Similarly, all output pubkeys must be unique within a transaction. Coinbase transactions contain no key images and non-coinbase transactions contain at least one key image and at least two outputs.

### 4.4 Ledger model

The ledger can be modeled as an append-only list of transactions. Transactions can only contain key images of transaction outputs of "lower" positions within the ledger list. No two key images in the ledger may ever be equal to one another. In practice, the ledger will contain additional cryptographic proofs that verify the integrity of the data within each transaction, but those can largely be ignored for this addressing protocol.

## 5. Wallets

### 5.1 Wallet parameters

Each Jamtis wallet consists of two main keys, a timestamp and a bit flag:

| Field | Type | Description |
|-------|------|-------------|
|<code>k<sub>ps</sub></code>| private key | prove-spend key     |
|<code>s<sub>vb</sub></code>| secret key | view-balance secret  |
| `birthday` | timestamp | date when the wallet was created     |
| `jamtis` | bit | always set to `1`                            |

The prove-spend key <code>k<sub>ps</sub></code> is required to spend money in the wallet and the view-balance secret <code>s<sub>vb</sub></code> provides full view-only access.

The `birthday` timestamp is important when restoring a wallet and determines the blockchain height where scanning for owned outputs should begin.

Wallets with the `jamtis` bit set to `0` are legacy wallets using the CryptoNote address format and the legacy keys. Jamtis wallets always set the `jamtis` bit-flag to `1` and use the new address format.

### 5.2 Wallet creation

**Jamtis wallet implementations must never reuse old legacy private keys or seeds to generate Jamtis addresses. Jamtis wallet seeds must always be freshly generated using a high-entropy cryptographically secure random number generator.**
Reusing keys would compromise most of the security features of Jamtis and would nullify the security margin of 383-bit elliptic curves over legacy 255-bit elliptic curves.

#### 5.2.1 Standard wallets

Standard Jamtis wallets are generated as a 16-word Polyseed mnemonic [[20](https://github.com/tevador/polyseed)], which provides the wallet master secret <code>s<sub>m</sub></code> and also encodes the date when the wallet was created and the `jamtis` bit-flag. The keys <code>k<sub>ps</sub></code> and <code>s<sub>vb</sub></code> are derived from the master secret.

| Field | Derivation |
|-------|------------|
|<code>s<sub>m</sub></code> | the first 32 bytes from `polyseed_keygen` with `coin = POLYSEED_MONERO` |
|<code>s<sub>ps</sub></code>| <code>s<sub>ps</sub> = H<sub>32</sub>("Jamtis prove-spend secret" \|\| s<sub>m</sub>)</code> |
|<code>k<sub>ps</sub></code>| <code>k<sub>ps</sub> = KeyDeriveW("Jamtis prove-spend key" \|\| s<sub>ps</sub>)</code> |
|<code>s<sub>vb</sub></code>| <code>s<sub>vb</sub> = H<sub>32</sub>("Jamtis view-balance secret" \|\| s<sub>m</sub>)</code>
| `birthday` |  from Polyseed |
| `jamtis`   |  from Polyseed |

The prove-spend secret <code>s<sub>ps</sub></code> allows the wallet owner to prove the hash preimage for <code>k<sub>ps</sub></code> without giving away the master secret. This is useful for the post-quantum migration protocol in Appendix D.

The `jamtis` bit flag is the least significant bit of the Polyseed feature bit mask. If the flag is not set in the mnemonic phrase, the wallet is a legacy wallet that produces legacy addresses, not Jamtis addresses.

#### 5.2.2 Multisignature wallets

Multisignature wallets are generated in a setup ceremony, where all the signers collectively generate the prove-spend key <code>k<sub>ps</sub></code> and the view-balance secret <code>s<sub>vb</sub></code>.

| Field | Derivation |
|-------|-------|
|<code>k<sub>ps</sub></code>| setup ceremony |
|<code>s<sub>vb</sub></code>| setup ceremony |
| `birthday` |  setup ceremony |
| `jamtis` |  setup ceremony |

This specification does not prescribe how the individual signers' shares of <code>k<sub>ps</sub></code> should be generated, but it is recommended that they are derived using the `KeyDeriveW` function from a unique seed that is stored by the wallet. This is important for a future multisignature variant of the post-quantum migration protocol (Appendix D).

### 5.3 Additional keys

There are additional keys derived from <code>s<sub>vb</sub></code>:

| Key | Name | Derivation | Used to |
|-----|------|------------|-------|
|<code>s<sub>gp</sub></code> | generate-image preimage secret   | <code>s<sub>gp</sub> = H<sub>32</sub>("Jamtis generate-image preimage secret" \|\| s<sub>vb</sub>)</code> | preimage for the generate-image key |
|<code>k<sub>gi</sub></code> | generate-image key   | <code>k<sub>gi</sub> = KeyDeriveW("Jamtis generate-image key" \|\| s<sub>gp</sub> \|\| K<sub>ps</sub>)</code> | generate key images |
|<code>s<sub>fa</sub></code> | filter-assist secret  | <code>s<sub>fa</sub> = H<sub>32</sub>("Jamtis filter-assist secret" \|\| s<sub>vb</sub>)</code> | derive enote shared secrets
|<code>s<sub>fp</sub></code> | filter-payments secret  | <code>s<sub>fp</sub> = H<sub>32</sub>("Jamtis filter-payments secret" \|\| s<sub>fa</sub>)</code> | derive enote shared secrets (internal payments)
|<code>d<sub>fp</sub></code> | filter-payments key  | <code>d<sub>fp</sub> = KeyDeriveM("Jamtis filter-payments key" \|\| s<sub>fp</sub>)</code> | derive enote shared secrets (external payments)
|<code>s<sub>vr</sub></code> | view-received secret    | <code>s<sub>vr</sub> = H<sub>32</sub>("Jamtis view-received secret" \|\| s<sub>vb</sub>)</code> | decrypt received payments |
|<code>d<sub>ur</sub></code> | unlock-received key    | <code>d<sub>ur</sub> = KeyDeriveM("Jamtis unlock-received key" \|\| s<sub>vr</sub>)</code> | derive enote shared secrets |
|<code>s<sub>ga</sub></code> | generate-address secret    | <code>s<sub>ga</sub> = H<sub>32</sub>("Jamtis generate-address secret" \|\| s<sub>vr</sub>)</code> | generate addresses
|<code>s<sub>ct</sub></code> | cipher-tag secret  | <code>s<sub>ct</sub> = H<sub>24</sub>("Jamtis cipher-tag secret" \|\| s<sub>ga</sub>)</code> | encrypt/decrypt address tags

The key <code>k<sub>gi</sub></code> is required to generate key images. The secret <code>s<sub>gp</sub></code> serves to commit to the opening of the public spend key <code>K<sub>s</sub></code> for a future post-quantum migration (Appendix D).

The secret <code>s<sub>fa</sub></code> (and its child keys) is used to derive shared secrets mainly for view tags.

The secret <code>s<sub>vr</sub></code> together with <code>s<sub>fp</sub></code> give the wallet the ability to receive and validate payments.

The secret <code>s<sub>ga</sub></code> (and its child secret <code>s<sub>ct</sub></code>) is used to generate public addresses.

### 5.4 Key hierarchy

The following figure shows the overall hierarchy of wallet keys. Note that the master secret <code>s<sub>m</sub></code> doesn't exist for multisignature wallets.

```
s_m (master secret)
 |
 |
 +- s_ps (prove-spend secret)
 |   |
 |   |
 |   +- k_ps (prove-spend key)
 |
 |
 +- s_vb (view-balance secret)
     |
     |
     +- s_gp (generate-image preimage secret)
     |   |
     |   | 
     |   +- k_gi (generate-image key)
     |
     |
     +- s_fa (filter-assist secret)
     |   |
     |   |
     |   +- s_fp (filter-payments secret)
     |       |
     |       |
     |       +- d_fp (filter-payments key)
     |
     |
     +- s_vr (view-received secret)
         |
         |
         +- d_ur (unlock-received key)
         |
         |
         +- s_ga (generate-address secret)
             |
             |
             +- s_ct (cipher-tag secret)
```

### 5.5 Wallet public keys

There are 4 global wallet public keys. These keys are not usually published, but are needed by lower wallet tiers.

| Key | Name | Value |
|-----|------|-------|
|<code>K<sub>ps</sub></code> | public prove-spend key | <code>K<sub>ps</sub> = k<sub>ps</sub> T</code>|
|<code>K<sub>s</sub></code> | public spend key    | <code>K<sub>s</sub> = k<sub>gi</sub> G + K<sub>ps</sub></code>|
|<code>D<sub>ur</sub></code> | public unlock-received key  | <code>D<sub>ur</sub> = d<sub>ur</sub> B</code> |
|<code>D<sub>fp</sub></code> | public filter-payments key | <code>D<sub>fp</sub> = d<sub>fp</sub> D<sub>ur</sub></code> |

### 5.6 Wallet access tiers

The private key hierarchy enables the following useful wallet tiers:

| Tier | Secrets | Public keys | Off-chain capabilities | On-chain capabilities |
|------|--------|-------------|------------------------|-----------------------|
| AddrGen   | <code>s<sub>ga</sub></code> | <code>K<sub>s</sub>, D<sub>ur</sub>, D<sub>fp</sub></code> | generate and recognize public addresses | none |
| FilterAssist | <code>s<sub>fa</sub></code> | - | recognize all public wallet addresses | locate transactions relevant to the wallet |
| ViewReceived  | <code>s<sub>vr</sub>, s<sub>fp</sub></code> | <code>K<sub>s</sub></code> | generate and recognize public addresses, interactive payments | view all payments |
| ViewAll   | <code>s<sub>vb</sub></code> | <code>K<sub>ps</sub></code> | all | view all |
| Master   | <code>s<sub>m</sub></code> | - | all | all |

#### 5.6.1 Address generator (AddrGen)

This wallet tier can generate public addresses for the wallet. It doesn't provide any blockchain access.

#### 5.6.2 Transaction filtering wallet (FilterAssist)

Thanks to view tags, this tier can locate transactions that belong to the wallet with a high probability. This tier should provide a noticeable UX improvement with a reduced impact on privacy. Possible use cases include:

1. An always-online wallet component that filters out transactions in the blockchain. A higher-tier wallet can thus be synchronized much faster when it comes online.
2. Third party scanning services. The service can preprocess the blockchain and provide a list of relevant transactions. This greatly reduces the amount of data that a light wallet has to download.

#### 5.6.3 Payment validator (ViewReceived)

This level provides the wallet with the ability to accept and verify incoming payments, but cannot see outgoing payments. It can be used for payment processing or auditing purposes.

This wallet tier can also accept interactive payments. An interactive payment is an external payment that is received using the internal-payment derivation constructed by the receiving wallet. Interactive payments avoid exposing a quantum-vulnerable key exchange on the blockchain. Details of interactive payments are out of scope of this specification.

#### 5.6.4 View-only wallet (ViewAll)

This is a full view-only wallet that can see all incoming payments and spent amounts (and thus can calculate the correct wallet balance).

#### 5.6.5 Master wallet (Master)

This tier has full control of the wallet.

## 6. Addresses

### 6.1 Address generation

Jamtis wallets can generate up to 2<sup>128</sup> different addresses. Each address is constructed from a 16-byte index `j`. The size of the index space allows stateless generation of new addresses without collisions. It is recommended that wallets construct `j` as a UUID [[21](https://www.rfc-editor.org/info/rfc9562)]. Appendix B lists more specific recommendations that wallets should follow when selecting `j`.

Each Jamtis address encodes the tuple <code>(K<sub>1</sub><sup>j</sup>, D<sub>2</sub><sup>j</sup>, D<sub>3</sub><sup>j</sup>, j')</code>, where <code>j' = BlockEnc(s<sub>ct</sub>, j)</code> is the address tag and the other three values are public keys.

#### 6.1.1 Address keys

The three public keys are constructed as:

* <code>K<sub>1</sub><sup>j</sup> = k<sub>ab</sub><sup>j</sup> K<sub>s</sub></code>
* <code>D<sub>2</sub><sup>j</sup> = (1 / d<sub>ab</sub><sup>j</sup>) D<sub>ur</sub></code>
* <code>D<sub>3</sub><sup>j</sup> = (1 / d<sub>ab</sub><sup>j</sup>) D<sub>fp</sub></code>

The address blinders <code>k<sub>ab</sub><sup>j</sup></code>, <code>d<sub>ab</sub><sup>j</sup></code> are derived as follows:

* <code>s<sub>ap1</sub><sup>j</sup> = H<sub>32</sub>("Jamtis address index preimage 1" \|\| s<sub>ga</sub> \|\| j)</code>
* <code>s<sub>ap2</sub><sup>j</sup> = H<sub>32</sub>("Jamtis address index preimage 2" \|\| s<sub>ap1</sub><sup>j</sup> \|\| j \|\| K<sub>s</sub> \|\| D<sub>ur</sub> \|\| D<sub>fp</sub>)</code>
* <code>k<sub>ab</sub><sup>j</sup> = KeyDeriveW("Jamtis address K blinder" \|\| s<sub>ap2</sub><sup>j</sup> \|\| K<sub>s</sub>)</code>
* <code>d<sub>ab</sub><sup>j</sup> = KeyDeriveM("Jamtis address D inverse blinder" \|\| s<sub>ap2</sub><sup>j</sup> \|\| D<sub>ur</sub> \|\| D<sub>fp</sub>)</code>

The address index preimage <code>s<sub>ap1</sub><sup>j</sup></code> can be used to prove that the address was constructed from the index `j`, the address tag `j'` and the public keys <code>K<sub>s</sub>, D<sub>ur</sub>, D<sub>fp</sub></code> without revealing <code>s<sub>ga</sub></code> (although it cannot prove that `j'` is the correct encryption of `j`).

The address index preimage <code>s<sub>ap2</sub><sup>j</sup></code> can be used to prove that the individual address public keys were constructed from the corresponding wallet public keys without revealing the address index.

### 6.2 Address encoding

#### 6.2.1 Address structure

An address has the following overall structure:

| Field | Length | Description |
|-------|--------|-------------|
| Header|  5   | human-readable address header (§ 6.2.2)
| Address checksum | 22 | base58 encoded address checksum (§ 6.2.3)
| Payload | 220 | base58 encoded address tuple (§ 6.2.4)

The length is given in characters. The total address length is 247. It is recommended that wallet software displays the first 30 characters of each address (the header, the checksum, and the first 3 characters of the payload).

#### 6.2.2 Address header

The address starts with a human-readable header, which has the following format consisting of 5 alphanumeric characters:

```
"xmr" [version char] [network type char]
```

The software decoding an address shall abort if the first 3 bytes are not `0x78 0x6d 0x72` ("xmr").

The "xmr" prefix serves as a disambiguation from legacy addresses that start with "4" or "8". Additionally, base58 strings that start with the character `x` are invalid due to overflow [[22](https://github.com/monero-project/monero/blob/319b831e65437f1c8e5ff4b4cb9be03f091f6fc6/src/common/base58.cpp#L157)], so legacy Monero software can never accidentally decode a Jamtis address.

The version character is `"1"`. The software decoding an address shall abort if a different character is encountered.

The following 3 network types are defined:

| network char | network type |
|------|--------------|
| `"t"` | testnet      |
| `"s"` | stagenet     |
| `"m"` | mainnet      |

The software decoding an address shall abort if an invalid network character is encountered.

#### 6.2.3 Address checksum

The human-readable header is followed by a 22-character address checksum. The purpose of the checksum is to detect both accidental and malicious corruption of the address and it also helps to visually compare two addresses for equality.

The 128-bit address checksum is calculated as follows:

<code>checksum = H<sub>16</sub>("Jamtis address checksum" \|\| [version char] \|\| [network type char] \|\| K<sub>1</sub><sup>j</sup> \|\| D<sub>2</sub><sup>j</sup> \|\| D<sub>3</sub><sup>j</sup> \|\| j')</code>

The software decoding an address shall abort if the calculated checksum does not match the value encoded in the address.

The checksum provides 128 bits of preimage resistance, so it can be used to compare two addresses for equality in a cryptographically secure way if one of the addresses comes from a trusted source (e.g. the user's own wallet).

It should be noted that a malicious actor can create two distinct addresses with the same checksum after about 2<sup>64</sup> attempts, so it's generally not safe to compare just the checksum in the case of two addresses coming from untrusted sources.

#### 6.2.4 Payload

The address tuple <code>(K<sub>1</sub><sup>j</sup>, D<sub>2</sub><sup>j</sup>, D<sub>3</sub><sup>j</sup>, j')</code>, a total of 160 bytes, is encoded in 220 base58 characters.

## 7. Addressing protocol

The following table lists the relevant transaction fields and how they are used in the Jamtis addressing protocol:

|Location | Field |  Size  | Value  |
|---------|-------|--------|--------|
| enote  | output public key | 48 | <code>K<sub>o</sub></code> |
| enote  | view tag | 2 | <code>vt</code>
| enote  | amount commitment | 48 | <code>C<sub>a</sub></code>
| enote  | encrypted address tag | 16 | <code>j'<sub>enc</sub></code>
| enote  | encrypted amount | 8 | <code>a<sub>enc</sub></code>
| transaction  | tx extra | variable | <code>D<sub>e</sub></code>

### 7.1 Enote format

A Jamtis enote consists of the output public key <code>K<sub>o</sub></code>, the view tag <code>vt</code>, the amount commitment <code>C<sub>a</sub></code>, encrypted address tag <code>j'<sub>enc</sub></code>, and the encrypted amount <code>a<sub>enc</sub></code>.

Coinbase enotes don't include <code>C<sub>a</sub></code> and the amount `a` is not encrypted.

#### 7.1.1 The output key

The output key is constructed as <code>K<sub>o</sub> = K<sub>1</sub> + k<sub>g</sub><sup>o</sup> G + k<sub>t</sub><sup>o</sup> T</code>, where <code>k<sub>g</sub><sup>o</sup></code> and <code>k<sub>t</sub><sup>o</sup></code> are key extensions of the address spend key <code>K<sub>1</sub></code>.

#### 7.1.2 View tag

Jamtis uses a 16-bit view tag, which can be used to check enote ownership with a high probability.

#### 7.1.3 Amount commitment

The amount commitment is constructed as <code>C<sub>a</sub> = k<sub>a</sub> G + a H</code>, where <code>k<sub>a</sub></code> is the commitment mask and `a` is the amount.

#### 7.1.4 Address tag

The address tag `j'` is encrypted by exclusive or (XOR) with an encryption mask <code>m<sub>j'</sub></code>.

#### 7.1.5 Amount

The amount `a` is encrypted by exclusive or (XOR) with an encryption mask <code>m<sub>a</sub></code>.

### 7.2 Transaction global fields

Transaction global fields are stored in "tx extra".

#### 7.2.1 Ephemeral public keys

The ephemeral public keys <code>D<sub>e</sub></code> for key exchange are stored in tx-extra. A 2-output non-coinbase transaction has one ephemeral public key. A transaction with `N > 2` outputs has `N` ephemeral public keys. Coinbase transactions always have one ephemeral public key per output.

### 7.3 Internal enotes

Enotes are classified as "internal" if they are sent to an address that belongs to the sending wallet, or "external" otherwise. Internal enotes use a different construction for the sender-receiver secret. Coinbase enotes are always external.

When sending a payment, wallet implementations must check if the address belongs to the wallet itself. This should be done by decrypting the nominal index `j` from the address and then rederiving the address keys (§ 6.1.1). If all three keys exactly match the address, the payment is internal. If there is a mismatch of at least one key, the payment must proceed as external.

There should be no visual difference in the software between an internal and external payment. Wallets should not visibly label enotes as internal or external. The distinction only exists on the protocol level.

### 7.4 Enote types

There are 2 enote types: payment and change.

#### 7.4.1 Payment enotes

These enotes represent a received payment and show up in the wallet transaction history as a positive amount. These enotes can be received both from the outside (external payments) or from the wallet itself (internal payments).

#### 7.4.2 Change enotes

These enotes represent change returned back to the wallet after a payment is made. The UX difference is that the wallet will not display change enotes in the transaction history as a positive amount, but rather will use the change to reduce the amount that was spent. Change enotes are always internal. If a change enote has a zero amount, it's called a dummy enote.

#### 7.4.3 Mandatory change

Every transaction that spends funds from the wallet must produce at least one change enote. If there is no change left, a dummy enote is added (change with a zero amount). This ensures that all transactions relevant to the wallet have a matching view tag on at least one output.

In a 2-out transaction with two internal enotes, one enote must be a payment, and the other change.

#### 7.4.4 Hidden enotes

If a transaction constructed by the wallet contains more than 1 internal enote (e.g. multiple internal payments or change enotes), only one of them will get a view tag calculated according to § 7.9.2. The remaining enotes get a view tag value of `vt = RandBytes(2)`. These enotes are "hidden" from the FilterAssist wallet tier.

The enote with the calculated view tag is selected at random among the internal payment enotes, or, if the transaction contains no internal payment enote, among the change enotes.

### 7.5 Input context

For each transaction, we assign a value `input_context`, whose purpose is to be unique for every single transaction within a valid ledger. We define this value as follows:

| transaction type | `input_context`                                   |
|----------------- |-------------------------------------------------- |
| coinbase         | <code>"C" \|\| IntToBytes384(block height)</code> |
| non-coinbase     | <code>"R" \|\| first spent key image</code>       |
| legacy migration | <code>"M" \|\| first spent key image \|\| 0x00000000000000000000000000000000</code>       |

Migrations from old CryptoNote keys, which publish legacy 32-byte key images, have a different prefix and the key image is null padded to 48 bytes.

### 7.6 Ephemeral public key

The ephemeral pubkey <code>D<sub>e</sub></code>, an M-383 point, for a given enote is constructed differently based on the enote class and how many outputs are in the transaction.

| Enote class, outputs     | <code>D<sub>e</sub></code> Derivation |
|--------------------------|---------------------------------------|
| External                 | <code>d<sub>e</sub> D<sub>2</sub></code>  |
| Internal, 2-out          | <code>D<sub>e</sub><sup>other</sup></code>|
| Internal, >2-out         | <code>d<sub>e</sub> B</code>  |

A fresh ephemeral private key <code>d<sub>e</sub> = KeyGenM()</code> is constructed for each ephemeral public key in the transaction. For external sends, if <code>d<sub>e</sub> D<sub>2</sub></code> is zero, the sender should abort because the address is invalid.

<code>D<sub>e</sub><sup>other</sup></code> refers to the ephemeral pubkey that would be derived on the *other* enote in a 2-out transaction. If both enotes in a 2-out transaction are internal, then <code>D<sub>e</sub></code> should be set to <code>d<sub>e</sub> B</code>.

### 7.7 Sender-receiver shared secrets

The sender and the recipient of an external enote can both derive the following shared secrets:

| Shared secrets | Sender | Recipient |
|----------------|--------|-----------|
|<code>s<sub>sr</sub><sup>1</sup>, s<sub>sr</sub><sup>2</sup></code>|<code>d<sub>e</sub> D<sub>3</sub></code>| <code>d<sub>fp</sub> D<sub>e</sub></code> |
|<code>s<sub>sr</sub><sup>3</sup></code>|<code>d<sub>e</sub> B</code>| <code>(d<sub>ab</sub><sup>j</sup> / d<sub>ur</sub>) D<sub>e</sub></code> |

For external enotes, <code>s<sub>sr</sub><sup>2</sup></code> equals <code>s<sub>sr</sub><sup>1</sup></code>.

If <code>d<sub>e</sub> D<sub>3</sub></code> is zero, the sender should abort because the address is invalid.

When deriving the shared key <code>s<sub>sr</sub><sup>3</sup></code>, wallet implementations must use a representation of <code>d<sub>ab</sub><sup>j</sup> / d<sub>ur</sub></code> that is a multiple of 8 over the integers. This is achieved by evaluating the expression as <code>8\*(d<sub>ab</sub><sup>j</sup>\*(8\*d<sub>ur</sub>)<sup>-1</sup> mod ℓ)</code>.

Internal enotes use the following values of the three shared secrets:

| Shared secrets | Change | Payment   |
|----------------|--------|-----------|
|<code>s<sub>sr</sub><sup>1</sup></code>|<code>s<sub>fa</sub></code> | <code>s<sub>fp</sub></code>
|<code>s<sub>sr</sub><sup>2</sup>, s<sub>sr</sub><sup>3</sup></code>|<code>s<sub>vb</sub></code> | <code>s<sub>vr</sub></code>

For internal enotes, <code>s<sub>sr</sub><sup>2</sup></code> equals <code>s<sub>sr</sub><sup>3</sup></code>.

The shared keys <code>s<sub>sr</sub><sup>1</sup></code> and <code>s<sub>sr</sub><sup>3</sup></code> are used to derive a high-level shared secret:

<code>s<sub>sr</sub><sup>ctx</sup> = H<sub>32</sub>("Jamtis sender-receiver secret" \|\| s<sub>sr</sub><sup>1</sup> \|\| s<sub>sr</sub><sup>3</sup> \|\| D<sub>e</sub> \|\| input_context)</code>

The value of <code>D<sub>e</sub></code> is the literal byte string included in the transaction, even if its encoding is non-canonical or the point has a torsion component.

### 7.8 Janus outputs

In case of a Janus attack, the recipient will derive a different value of the shared secret <code>s<sub>sr</sub><sup>3</sup></code>, which depends on the address index `j`. The attacker will not be able to derive the recipient's value even if they know the value of <code>d<sub>ab</sub><sup>j</sup></code> for one of the involved addresses.

### 7.9 Enote derivations

#### 7.9.1 Intermediate values

The intermediate enote components are derived as follows:

| Symbol | Name   | Derivation |
|-----------|--------|-----------|
|<code>k<sub>a</sub></code>|amount commitment blinding factor| <code>k<sub>a</sub> = KeyDeriveW("Jamtis commitment mask" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| IntToBytes64(a) \|\| K<sub>1</sub><sup>j</sup>)</code> |
| <code>k<sub>g</sub><sup>o</sup></code>|output pubkey extension G | <code>k<sub>g</sub><sup>o</sup> = KeyDeriveW("Jamtis key extension G" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| C<sub>a</sub> \|\| K<sub>1</sub><sup>j</sup>)</code> |
| <code>k<sub>t</sub><sup>o</sup></code>|output pubkey extension T | <code>k<sub>t</sub><sup>o</sup> = KeyDeriveW("Jamtis key extension T" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| C<sub>a</sub> \|\| K<sub>1</sub><sup>j</sup>)</code> |
|<code>m<sub>j'</sub></code>|encryption mask for `j'`| <code>m<sub>j'</sub> = H<sub>16</sub>("Jamtis encryption mask j'" \|\| s<sub>sr</sub><sup>2</sup> \|\| input_context \|\| K<sub>o</sub>)</code> |
|<code>m<sub>a</sub></code>|encryption mask for `a`| <code>m<sub>a</sub> = H<sub>8</sub>("Jamtis encryption mask a" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| K<sub>o</sub>)</code> |

For coinbase enotes, the amount commitment is implied to be <code>C<sub>a</sub> = G + a H</code>.

#### 7.9.2 Component derivations

| Symbol                           | Name                  | Derivation |
|----------------------------------|-----------------------|------------|
|<code>K<sub>o</sub></code>        | output pubkey         | <code>K<sub>o</sub> = K<sub>1</sub><sup>j</sup> + k<sub>g</sub><sup>o</sup> G + k<sub>t</sub><sup>o</sup> T</code> |
|<code>C<sub>a</sub></code>        | amount commitment     | <code>C<sub>a</sub> = k<sub>a</sub> G + a H</code> |
|<code>a<sub>enc</sub></code>      | encrypted amount      | <code>a<sub>enc</sub> = IntToBytes64(a) ⊕ m<sub>a</sub></code>   |
|<code>vt</code>|view tag| <code>vt = H<sub>2</sub>("Jamtis view tag" \|\| s<sub>sr</sub><sup>1</sup> \|\| input_context \|\| K<sub>o</sub>)</code> |
|<code>j'<sub>enc</sub></code> |encrypted address tag | <code>j'<sub>enc</sub> = j' ⊕ m<sub>j'</sub></code> |

The view tag binds to `input_context` so that an external observer (i.e. someone without knowledge of at least <code>s<sub>sr</sub><sup>1</sup></code>) cannot simply copy <code>D<sub>e</sub></code>, <code>K<sub>o</sub></code>, and <code>vt</code> into a new transaction to force a view tag match. Binding to `input_context` causes the view tag of a copied enote to match with the same probability as any random, unrelated enote.

For hidden enotes (§ 7.4.4), the view tag is set to `vt = RandBytes(2)`.

## 8. Balance recovery

### 8.1 Enote scan

The enote scan process is a function which takes public enote information and returns successfully or not. If this enote scan returns successfully, we will be able to recover the private keys corresponding to <code>K<sub>o</sub></code>, the address index `j`, the amount, and the enote type. Additionally, a successful return guarantees that A) the enote is uniquely addressed to our wallet, B) Janus attacks are mitigated, and C) burning bug attacks due to duplicate output pubkeys are mitigated.

The following values are part of the enote, and thus public: <ins><code>input_context, D<sub>e</sub>, K<sub>o</sub>, C<sub>a</sub>, a<sub>enc</sub>, vt, j'<sub>enc</sub></code></ins> (coinbase enotes contain the plaintext amount <ins>`a`</ins> instead of <code>C<sub>a</sub></code> and <code>a<sub>enc</sub></code>).
By contrast, the following values are private to each scanner: <code>s<sub>fa</sub>, s<sub>fp</sub>, d<sub>fp</sub>, s<sub>vr</sub>, d<sub>ur</sub>, s<sub>ga</sub>, s<sub>ct</sub>, s<sub>vb</sub>, D<sub>ur</sub>, D<sub>fp</sub>, and K<sub>s</sub></code>. For readability, we will denote public values with an <ins>underline</ins> in this section.

The scan is performed in one of three modes, which differ in the sender-receiver shared secrets used (§ 7.7):

| Scan mode | <code>s<sub>sr</sub><sup>1</sup></code> | <code>s<sub>sr</sub><sup>2</sup></code> | <code>s<sub>sr</sub><sup>3</sup></code> |
|-----------|-----|-----|-----|
| `external`         | <code>d<sub>fp</sub> <ins>D<sub>e</sub></ins></code> | <code>= s<sub>sr</sub><sup>1</sup></code> | <code>(d<sub>ab</sub><sup>j</sup> / d<sub>ur</sub>) <ins>D<sub>e</sub></ins></code> |
| `internal_payment` | <code>s<sub>fp</sub></code> | <code>= s<sub>sr</sub><sup>3</sup></code> | <code>s<sub>vr</sub></code> |
| `internal_change`  | <code>s<sub>fa</sub></code> | <code>= s<sub>sr</sub><sup>3</sup></code> | <code>s<sub>vb</sub></code> |

A full scan in the `external` and `internal_payment` modes requires <code>s<sub>fp</sub></code> and <code>s<sub>vr</sub></code>, while the `internal_change` mode requires <code>s<sub>vb</sub></code>. Coinbase enotes are only scanned in the `external` mode.

The scan takes a boolean parameter `check_vt`, which determines whether the view tag is verified. It is always `true` in the `external` mode. In the internal modes, it is set by the transaction scan (§ 8.2).

1. If the mode is `internal_payment`, then let <code>s<sub>sr</sub><sup>1</sup> = s<sub>fp</sub></code> and <code>s<sub>sr</sub><sup>2</sup> = s<sub>sr</sub><sup>3</sup> = s<sub>vr</sub></code>, and jump to step 5
1. If the mode is `internal_change`, then let <code>s<sub>sr</sub><sup>1</sup> = s<sub>fa</sub></code> and <code>s<sub>sr</sub><sup>2</sup> = s<sub>sr</sub><sup>3</sup> = s<sub>vb</sub></code>, and jump to step 5
1. Let <code>s<sub>sr</sub><sup>1</sup> = s<sub>sr</sub><sup>2</sup> = d<sub>fp</sub> <ins>D<sub>e</sub></ins></code>
1. If <code>s<sub>sr</sub><sup>1</sup> == 0</code> (i.e. <code><ins>D<sub>e</sub></ins></code> is a small order point), then <code><b>ABORT</b></code>
1. If `check_vt` is `false`, then jump to step 8
1. Let <code>vt' = H<sub>2</sub>("Jamtis view tag" \|\| s<sub>sr</sub><sup>1</sup> \|\| <ins>input_context</ins> \|\| <ins>K<sub>o</sub></ins>)</code>
1. If <code>vt' ≠ <ins>vt</ins></code>, then <code><b>ABORT</b></code>
1. Let <code>m<sub>j'</sub> = H<sub>16</sub>("Jamtis encryption mask j'" \|\| s<sub>sr</sub><sup>2</sup> \|\| <ins>input_context</ins> \|\| <ins>K<sub>o</sub></ins>)</code>
1. Let <code>j' = <ins>j'<sub>enc</sub></ins> ⊕ m<sub>j'</sub></code>
1. Let <code>j = BlockDec(s<sub>ct</sub>, j')</code>
1. Let <code>k<sub>ab</sub><sup>j</sup>, d<sub>ab</sub><sup>j</sup></code> be the address blinders for the index `j` (§ 6.1.1)
1. Let <code>K<sub>1</sub><sup>j</sup> = k<sub>ab</sub><sup>j</sup> K<sub>s</sub></code>
1. If the mode is `external`, then let <code>s<sub>sr</sub><sup>3</sup> = (d<sub>ab</sub><sup>j</sup> / d<sub>ur</sub>) <ins>D<sub>e</sub></ins></code>
1. Let <code>s<sub>sr</sub><sup>ctx</sup> = H<sub>32</sub>("Jamtis sender-receiver secret" \|\| s<sub>sr</sub><sup>1</sup> \|\| s<sub>sr</sub><sup>3</sup> \|\| <ins>D<sub>e</sub></ins> \|\| <ins>input_context</ins>)</code>
1. If a coinbase enote, then let <code>a' = <ins>a</ins></code> and <code>C<sub>a</sub>' = G + a' H</code>, and jump to step 21
1. Let <code>m<sub>a</sub> = H<sub>8</sub>("Jamtis encryption mask a" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| <ins>K<sub>o</sub></ins>)</code>
1. Let <code>a' = BytesToInt64(<ins>a<sub>enc</sub></ins> ⊕ m<sub>a</sub>)</code>
1. Let <code>k<sub>a</sub>' = KeyDeriveW("Jamtis commitment mask" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| IntToBytes64(a') \|\| K<sub>1</sub><sup>j</sup>)</code>
1. Let <code>C<sub>a</sub>' = k<sub>a</sub>' G + a' H</code>
1. If <code>C<sub>a</sub>' ≠ <ins>C<sub>a</sub></ins></code>, then <code><b>ABORT</b></code>
1. Let <code>k<sub>g</sub><sup>o</sup>' = KeyDeriveW("Jamtis key extension G" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| C<sub>a</sub>' \|\| K<sub>1</sub><sup>j</sup>)</code>
1. Let <code>k<sub>t</sub><sup>o</sup>' = KeyDeriveW("Jamtis key extension T" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| C<sub>a</sub>' \|\| K<sub>1</sub><sup>j</sup>)</code>
1. Let <code>K<sub>o</sub>' = K<sub>1</sub><sup>j</sup> + k<sub>g</sub><sup>o</sup>' G + k<sub>t</sub><sup>o</sup>' T</code>
1. If <code>K<sub>o</sub>' ≠ <ins>K<sub>o</sub></ins></code>, then <code><b>ABORT</b></code>
1. Return successfully!

If the success is reported by the `external` or `internal_payment` mode, the enote type is "payment". In the `internal_change` mode, the enote type is "change".

### 8.2 Transaction scan

Hidden enotes (§ 7.4.4) carry a randomized view tag, so the enote scan cannot be applied to each enote in isolation (a hidden enote would be discarded at the view tag check in step 7). Scanners therefore process each transaction as a whole:

1. For each enote in the transaction, perform the enote scan in the `external` mode with `check_vt = true`.
1. For each enote in the transaction and each internal mode available to the scanner, let <code>vt' = H<sub>2</sub>("Jamtis view tag" \|\| s<sub>sr</sub><sup>1</sup> \|\| <ins>input_context</ins> \|\| <ins>K<sub>o</sub></ins>)</code> and compare it with <code><ins>vt</ins></code>.
1. If no enote produced an internal view tag match, then the transaction contains no internal enotes detectable by the scanner and the scan of the transaction is complete.
1. Otherwise, for each enote in the transaction and each internal mode available to the scanner, perform the enote scan with `check_vt = false`.

The mandatory change rule (§ 7.4.3) and the hidden enote rule together guarantee that a transaction constructed by the wallet contains exactly one internal enote with a calculated view tag, so a match in step 2 of the transaction scan is a signal that the remaining enotes of the transaction must be scanned internally as well.

Coinbase transactions contain no internal enotes and only require step 1 of the transaction scan.

The ViewReceived tier does not know <code>s<sub>fa</sub></code> and <code>s<sub>vb</sub></code>, so it cannot perform the `internal_change` mode and therefore cannot detect change enotes. It still detects every internal payment, because § 7.4.4 requires the enote with the calculated view tag to be an internal payment whenever the transaction contains one.

#### 8.2.1 FilterAssist scan

The FilterAssist wallet tier knows <code>s<sub>fa</sub></code> (therefore also <code>s<sub>fp</sub></code> and <code>d<sub>fp</sub></code>), so it can compute <code>s<sub>sr</sub><sup>1</sup></code> in all three scan modes. It performs steps 1-7 of the enote scan in each mode. In the `external` mode, it can also technically perform steps 8-9, which recover the nominal address tag `j'`, but FilterAssist implementations should not attempt to do so.

A transaction is returned from the FilterAssist scan if at least one of its enotes passes the view tag check in step 7 in any mode, together with the key images spent by that transaction. A higher wallet tier then only needs to run the transaction scan (§ 8.2) on the transactions returned from the FilterAssist scan. The higher tier recomputes the view tag checks and does not rely on the results of the FilterAssist scan.

Transactions returned from the FilterAssist scan will contain false positives (unrelated transactions). The false positive rate depends on the number of transaction outputs:

| Number of outputs | Approximate false positive rate |
|-------------------|---------------------------------|
|         2         | 1 / 10923
|        16         | 1 / 1366

### 8.3 Computing key images

For a successfully scanned enote, the full private keys from § 4.2 are:

* <code>k<sub>g</sub> = k<sub>ab</sub><sup>j</sup> \* k<sub>gi</sub> + k<sub>g</sub><sup>o</sup></code>
* <code>k<sub>t</sub> = k<sub>ab</sub><sup>j</sup> \* k<sub>ps</sub> + k<sub>t</sub><sup>o</sup></code>

The corresponding key image can be computed as:

<code>K<sub>o</sub><sup>link</sup> = (k<sub>ab</sub><sup>j</sup> \* k<sub>gi</sub> + k<sub>g</sub><sup>o</sup>) H<sub>p</sub>("Key image base" \|\| K<sub>o</sub>)</code>

### 8.4 Handling key images and calculating balance

If a scanner who knows <code>s<sub>vb</sub></code> successfully scans any enote within a transaction, they should save all key images spent by that transaction indefinitely as "potentially spent". The rest of the ledger's key images can be discarded. Then, the key images for each enote should be calculated. The "unspent" enotes are determined as those whose key images are not within the set of potentially spent key images. The sum total of the amounts of these enotes is the current balance of the wallet, and the unspent enotes can be used in future input proofs.

## 9. Security properties

Below are listed some security properties which are to hold for Jamtis. Unless otherwise specified, it is assumed that no participant can efficiently solve the decisional Diffie-Hellman problem in groups 𝔾<sub>M</sub> and 𝔾<sub>W</sub> (i.e. the decisional Diffie-Hellman assumption [[23](https://crypto.stanford.edu/~dabo/pubs/papers/DDH.pdf)] holds).

### 9.1 Balance recovery security

The term "honest receiver" below means an entity with certain private key material correctly executing the balance recovery instructions of the addressing protocol as described above. A receiver who correctly follows balance recovery instructions but lies to the sender whether they received funds is still considered "honest". Likewise, an "honest sender" is an entity who follows the sending instructions of the addressing protocol as described above.

#### 9.1.1 Completeness

An honest sender who sends amount `a` to address <code>(K<sub>1</sub>, D<sub>2</sub>, D<sub>3</sub>, j')</code>, internally or externally, can be guaranteed that the honest receiver (ViewReceived tier for payment enotes, ViewAll tier for change enotes) who derived that address will:

1. Recover the same `a`, `j'` and enote type
2. Recover <code>k<sub>g</sub>, k<sub>t</sub>, k<sub>a</sub></code> such that <code>K<sub>o</sub> = k<sub>g</sub> G + k<sub>t</sub> T</code> and <code>C<sub>a</sub> = k<sub>a</sub> G + a H</code>

This is to be achieved without any other interactivity.

#### 9.1.2 Spend Binding

If an honest receiver recovers <code>k<sub>g</sub></code> and <code>k<sub>t</sub></code> for an enote such that <code>K<sub>o</sub> = k<sub>g</sub> G + k<sub>t</sub> T</code>, then it is guaranteed within a security factor that no other entity without knowledge of <code>k<sub>ps</sub></code> will also be able to find <code>k<sub>g</sub></code> and <code>k<sub>t</sub></code>.

#### 9.1.3 Enote Scan Binding

No two honest receivers using different values of <code>(s<sub>vb</sub>, K<sub>ps</sub>)</code> will both successfully return from the enote scan process given the same enote, even if that enote was constructed dishonestly.

#### 9.1.4 Burning Bug Resistance

For any <code>K<sub>o</sub></code>, it is computationally intractable to find two unique values of `input_context` such that an honest receiver will return successfully from both scans.

#### 9.1.5 Janus Attack Resistance

There is no algorithm that allows a sender to construct an enote using only the public components of two honestly-derived addresses which successfully passes the enote scan process when the two addresses were derived from the same wallet, but fails when the addresses are unrelated.

Let <code>A<sub>i</sub> = (K<sub>1</sub><sup>i</sup>, D<sub>2</sub><sup>i</sup>, D<sub>3</sub><sup>i</sup>, i')</code> and <code>A<sub>j</sub> = (K<sub>1</sub><sup>j</sup>, D<sub>2</sub><sup>j</sup>, D<sub>3</sub><sup>j</sup>, j')</code> be two honest addresses with <code>i ≠ j</code>. Apart from honest sends to <code>A<sub>i</sub></code> or <code>A<sub>j</sub></code>, there are 14 ways a dishonest sender can combine the components from <code>A<sub>i</sub></code> and <code>A<sub>j</sub></code>. For 12 of these combinations, the enote scan would fail for related and unrelated addresses alike even if <code>s<sub>sr</sub><sup>3</sup></code> were not used in the derivation of <code>s<sub>sr</sub><sup>ctx</sup></code>. Only the combinations <code>(K<sub>1</sub><sup>i</sup>, D<sub>2</sub><sup>j</sup>, D<sub>3</sub><sup>j</sup>, i')</code> and <code>(K<sub>1</sub><sup>j</sup>, D<sub>2</sub><sup>i</sup>, D<sub>3</sub><sup>i</sup>, j')</code> give a Janus attack attempt. Without loss of generality, we assume the latter combination.

It is computationally intractable, without knowledge of both address blinders <code>d<sub>ab</sub><sup>i</sup></code> and <code>d<sub>ab</sub><sup>j</sup></code> (or both <code>d<sub>ab</sub><sup>j</sup></code> and <code>d<sub>ur</sub></code>), to construct an external enote with the ephemeral pubkey <code>D<sub>e</sub> = d<sub>e</sub> D<sub>2</sub><sup>i</sup></code> for some sender-chosen <code>d<sub>e</sub></code>, which successfully passes the enote scan process with the address index `j` decrypted from <code>j'<sub>enc</sub></code>. Such an enote requires the sender to compute the recipient's shared secret <code>s<sub>sr</sub><sup>3</sup> = (d<sub>ab</sub><sup>j</sup> / d<sub>ur</sub>) D<sub>e</sub></code>, which is equal to <code>d<sub>e</sub> (d<sub>ab</sub><sup>j</sup> / d<sub>ab</sub><sup>i</sup>) B</code> (or <code>d<sub>e</sub> (d<sub>ab</sub><sup>j</sup> / d<sub>ur</sub>) D<sub>2</sub><sup>i</sup></code>) if both addresses belong to the same wallet. Computing <code>s<sub>sr</sub><sup>3</sup></code> without the knowledge of the private keys is a variant of the computational Diffie-Hellman problem.

### 9.2 Unlinkability

#### 9.2.1 Computational Address-Address Unlinkability

A third party cannot determine if two addresses share the same <code>d<sub>fp</sub></code> with any better probability than random guessing.

#### 9.2.2 Computational Address-Enote Unlinkability

A third party cannot determine if an address is the destination of an enote with any better probability than random guessing, even if they know the destination address.

#### 9.2.3 Computational Enote-Enote Unlinkability

A third party cannot determine if two enotes have the same destination address with any better probability than random guessing, even if they know the destination address.

#### 9.2.4 Computational Enote-Key Image Unlinkability

A third party cannot determine if any key image is *the* key image for any enote with any better probability than random guessing, even if they know the destination address.

### 9.3 Forward Secrecy

Forward secrecy refers to the preservation of privacy properties of past transactions against a future adversary capable of solving the elliptic curve discrete logarithm problem (ECDLP), for example a quantum computer. We refer to an entity with this capability as a *SDLP* (Solver of the Discrete Log Problem). We assume that the properties of secure hash functions still apply to SDLPs (i.e. collision-resistance, preimage-resistance, one-way).

#### 9.3.1 Address-Conditional Forward Secrecy

A SDLP can learn no receiver or amount information about a transaction output, nor where it is spent, without knowing a receiver's public address.

#### 9.3.2 Internal Forward Secrecy

Assume that a SDLP has knowledge of <code>s<sub>ga</sub></code>, <code>k<sub>ps</sub></code>, <code>k<sub>gi</sub></code>, <code>d<sub>fp</sub></code>, <code>d<sub>ur</sub></code>, and other public values. Without explicit knowledge of <code>s<sub>fa</sub></code> or <code>s<sub>fp</sub></code>, the SDLP will not be able to detect internal enotes by their view tag, decrypt their amounts or calculate their key images.

### 9.4 Indistinguishability

We define multiple processes by which public value representations are created as "indistinguishable" if a SDLP, without knowledge of public addresses or private account keys, cannot determine by which process the public values were created with any better probability than random guessing. The processes in question are described below.

#### 9.4.1 Transaction output random indistinguishability

Jamtis transaction outputs are indistinguishable from random transaction outputs, up to a negligible bias bounded by 2<sup>-192</sup>. The Jamtis transaction output process is described earlier in this document. The random transaction output process is modeled as follows:

1. Sample <code>k<sub>1</sub></code> and <code>k<sub>2</sub></code> independently from uniform integer distribution `[0, q)`.
2. Set <code>K<sub>o</sub> = k<sub>1</sub> G</code>
3. Set <code>C<sub>a</sub> = k<sub>2</sub> G</code> (non-coinbase)

#### 9.4.2 Ephemeral pubkey random indistinguishability

An honest sender paying an honest receiver produces ephemeral pubkeys that are indistinguishable from random M-383 pubkeys, up to a negligible bias bounded by 2<sup>-192</sup>. The Jamtis ephemeral pubkey process is described earlier in this document. The random ephemeral pubkey process is modeled as follows:

1. Sample `d` from uniform integer distribution `[0, ℓ)`.
2. Set <code>D<sub>e</sub> = 8d B</code>

Since the generator `B` has order `ℓ` and multiplication by 8 is a permutation, this process samples <code>D<sub>e</sub></code> uniformly from 𝔾<sub>M</sub>. The Jamtis process is not exactly uniform, because every M-383 private key is subject to key clamping and therefore cannot represent every residue modulo `ℓ` but since <code>ℓ = 2<sup>380</sup> + δ</code>, where <code>δ < 2<sup>187</sup></code>, the bias is negligible.

#### 9.4.3 Other enote component random indistinguishability

The remaining Jamtis enote components are indistinguishable from random byte strings. The Jamtis enote process is described earlier in this document. The random enote byte string process is modeled as follows:

1. Sample <code>a<sub>enc</sub> = RandBytes(8)</code> (non-coinbase)
2. Sample <code>j'<sub>enc</sub> = RandBytes(16)</code>
3. Sample <code>vt = RandBytes(2)</code>

### 9.5 Visual prefix security

It is computationally intractable for an attacker to construct a valid Jamtis address that has the same visual prefix as an address generated by an honest user. This relies on the second preimage resistance of <code>H<sub>16</sub>()</code>. This property does not extend to two addresses that were both generated by the attacker.

## 10. Credits

Special thanks to everyone who commented and provided feedback on the original [Jamtis](https://gist.github.com/tevador/50160d160d24cfc6c52ae02eb3d17024) and [Jamtis-RCT](https://gist.github.com/tevador/d3656a217c0177c160b9b6219d9ebb96) proposals, in #monero-research-lab or anywhere else. Some of the ideas were incorporated in this document.

Special thanks to @jeffro256 for the Carrot specification [[24](https://github.com/jeffro256/carrot/blob/master/carrot.md)]. Some Carrot improvements have been backported to Jamtis and some parts of the Jamtis specification are literal copies from the Carrot specification.

## References

1. CryptoNote: https://github.com/monero-project/research-lab/blob/master/whitepaper/whitepaper.pdf
2. Payment ID: https://www.getmonero.org/resources/moneropedia/paymentid.html
3. Subaddresses: https://github.com/monero-project/research-lab/issues/7
4. Janus attack: https://www.getmonero.org/2019/10/18/subaddress-janus.html
5. Merchants and subaddresses: https://github.com/monero-project/meta/issues/299#issuecomment-457500149
6. Subaddress lookahead issue: https://github.com/monero-project/monero/issues/8138
7. FCMP++: https://gist.github.com/kayabaNerve/0e1f7719e5797c826b87249f21ab6f86
8. RingCT: https://www.getmonero.org/resources/moneropedia/ringCT.html
9. What to make of the NSA advisory: https://words.filippo.io/nsa-advisory/
10. New elliptic curves for Monero: https://gist.github.com/tevador/78a590c417eb40005f2264957035363a
11. Burning bug: https://www.getmonero.org/2018/09/25/a-post-mortum-of-the-burning-bug.html
12. Burning bug mitigation: https://github.com/monero-project/monero/pull/4438/files#diff-04cf14f64d2023c7f9cd7bd8e51dcb32ed400443c6a67535cb0105cfa2b62c3c
13. Jamtis-Seraphis: https://gist.github.com/tevador/50160d160d24cfc6c52ae02eb3d17024
14. Guaranteed address: https://gist.github.com/kayabaNerve/8066c13f1fe1573286ba7a2fd79f6100
15. Blake2: https://eprint.iacr.org/2013/322.pdf
16. M-383: https://eprint.iacr.org/2013/647
17. Hashing to Elliptic Curves: https://www.rfc-editor.org/info/rfc9380/
18. Advanced Encryption Standard: https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.197-upd1.pdf
19. Monero base58: https://docs.getmonero.org/cryptography/base58/
20. Polyseed: https://github.com/tevador/polyseed
21. Universally Unique IDentifiers: https://www.rfc-editor.org/info/rfc9562
22. Base58 overflow: https://github.com/monero-project/monero/blob/319b831e65437f1c8e5ff4b4cb9be03f091f6fc6/src/common/base58.cpp#L157
23. DDH: https://crypto.stanford.edu/~dabo/pubs/papers/DDH.pdf
24. Carrot: https://github.com/jeffro256/carrot/blob/master/carrot.md
25. Group funds into accounts: https://docs.getmonero.org/public-address/subaddress/#group-funds-into-accounts
26. Carrot PQ migration: https://gist.github.com/jeffro256/146bfd5306ea3a8a2a0ea4d660cd2243
27. Switch commitments: https://eprint.iacr.org/2017/237

## Appendix A: Domain separation tags

The following table lists (in lexicographic order) all domain separation tags that are used as inputs into <code>H<sub>b</sub>()</code>. The table can be used to check that no domain separation tag is the prefix of another tag, which prevents cross-domain input collisions since all hash inputs in this document start with a tag.

| Tag | Section | Derives |
|-----|---------|---------|
| `"Jamtis address D inverse blinder"` | § 6.1.1 | <code>d<sub>ab</sub><sup>j</sup></code> |
| `"Jamtis address K blinder"` | § 6.1.1 | <code>k<sub>ab</sub><sup>j</sup></code> |
| `"Jamtis address checksum"` | § 6.2.3 | <code>checksum</code> |
| `"Jamtis address index preimage 1"` | § 6.1.1 | <code>s<sub>ap1</sub><sup>j</sup></code> |
| `"Jamtis address index preimage 2"` | § 6.1.1 | <code>s<sub>ap2</sub><sup>j</sup></code> |
| `"Jamtis cipher-tag secret"` | § 5.3 | <code>s<sub>ct</sub></code> |
| `"Jamtis commitment mask"` | § 7.9.1 | <code>k<sub>a</sub></code> |
| `"Jamtis encryption mask a"` | § 7.9.1 | <code>m<sub>a</sub></code> |
| `"Jamtis encryption mask j'"` | § 7.9.1 | <code>m<sub>j'</sub></code> |
| `"Jamtis filter-assist secret"` | § 5.3 | <code>s<sub>fa</sub></code> |
| `"Jamtis filter-payments key"` | § 5.3 | <code>d<sub>fp</sub></code> |
| `"Jamtis filter-payments secret"` | § 5.3 | <code>s<sub>fp</sub></code> |
| `"Jamtis generate-address secret"` | § 5.3 | <code>s<sub>ga</sub></code> |
| `"Jamtis generate-image key"` | § 5.3 | <code>k<sub>gi</sub></code> |
| `"Jamtis generate-image preimage secret"` | § 5.3 | <code>s<sub>gp</sub></code> |
| `"Jamtis key extension G"` | § 7.9.1 | <code>k<sub>g</sub><sup>o</sup></code> |
| `"Jamtis key extension T"` | § 7.9.1 | <code>k<sub>t</sub><sup>o</sup></code> |
| `"Jamtis prove-spend key"` | § 5.2.1 | <code>k<sub>ps</sub></code> |
| `"Jamtis prove-spend secret"` | § 5.2.1 | <code>s<sub>ps</sub></code> |
| `"Jamtis sender-receiver secret"` | § 7.7 | <code>s<sub>sr</sub><sup>ctx</sup></code> |
| `"Jamtis unlock-received key"` | § 5.3 | <code>d<sub>ur</sub></code> |
| `"Jamtis view tag"` | § 7.9.2 | `vt` |
| `"Jamtis view-balance secret"` | § 5.2.1 | <code>s<sub>vb</sub></code> |
| `"Jamtis view-received secret"` | § 5.3 | <code>s<sub>vr</sub></code> |

The function <code>H<sub>p</sub>()</code> internally calls <code>H<sub>64</sub>()</code> *without* a domain separation prefix (it uses a suffix), but input collisions cannot occur because other derivations use <code>H<sub>48</sub>()</code>, <code>H<sub>32</sub>()</code>, <code>H<sub>24</sub>()</code>, <code>H<sub>16</sub>()</code>, <code>H<sub>8</sub>()</code>, or <code>H<sub>2</sub>()</code> and Blake2b internally domain separates by `b`. Calls to <code>H<sub>p</sub>()</code> use its own set of domain separation tags:

| Tag | Section | Derives |
|-----|---------|---------|
| `"Monero Generator H"` | § 3.3.2 | generator point H |
| `"Monero Generator T"` | § 3.3.2 | generator point T |
| `"Key image base"` | § 4.2 | key image base point |

## Appendix B: Address indices as UUIDs

For interoperability reasons, wallets should create address indices as RFC 9562 UUIDs [[21](https://www.rfc-editor.org/info/rfc9562)] using one of the formats specified below. UUID bit patterns other than the ones described in B.1, B.2, B.3 and B.4 are reserved and should not be used. UUID bit numbering in this section follows RFC 9562.

### B.1 Default address

Each wallet has a default address generated with the Nil UUID `j = 00000000-0000-0000-0000-000000000000`. This is the equivalent of a legacy main address. Wallets should display the default address upon opening so that users can recognize which wallet is being used.

### B.2 Named addresses

A named address is generated from 1 to 15 non-zero bytes that encode a valid UTF-8 string. They use UUID v8 with bits 66 and 67 set to `0b00`. The first 6 bytes are stored in the 48-bit `custom_a` field, `custom_b` stores the 7th byte and the upper 4 bits of the 8th byte and `custom_c` stores the 2-bit named address specifier `0b00` followed by the low 4 bits of the 8th byte and then the remaining 7 bytes. Names that are shorter than 15 bytes are padded with null bytes (this padding is stripped when decoding).

In hexadecimal, the UUID pattern for named addresses is `NNNNNNNN-NNNN-8NNN-8NNN-NNNNNNNNNNNN`, where `N` is a nibble that encodes the name. For example, the named address for the string "donations" is created from `j = 646f6e61-7469-86f6-8e73-000000000000`.

Wallet implementations that cannot support UTF-8 may restrict named addresses to printable ASCII characters.

When listing transactions received to a named address, wallets should display the string encoded in the address index if it is a supported sequence of printable characters.

### B.3 Random addresses

Random addresses are used for the stateless generation of addresses with a high level of collision resistance. Random addresses replace legacy integrated addresses.

The address index `j` is generated as a UUID v4 with 122 random bits. Over 100 trillion random addresses can be generated per wallet before the collision probability exceeds 10<sup>-9</sup>.

In cases when temporal ordering is required (such as when used in a database index), UUID v7 may be used with a 48-bit timestamp and 74 random bits.

When spending funds received to the default address, a named address or a random address, the change enote should go to a freshly generated random address.

### B.4 Accounted addresses

Accounted addresses can be used to group funds under a separate balance per account. Accounts are only a bookkeeping layer inside the wallet and are not cryptographically separated. Legacy subaddresses have similar functionality [[25](https://docs.getmonero.org/public-address/subaddress/#group-funds-into-accounts)].

Each wallet supports up to 2<sup>32</sup> accounts in addition to the main account. The main account is separate and includes all balance received to addresses defined in B.1, B.2 and B.3. The total number of accounts per wallet is 2<sup>32</sup>+1.

Accounted addresses use UUID v8 with bits 66 and 67 set to `0b10`. In hexadecimal, the UUID pattern for accounted addresses is `TTTTTTTT-RRRR-8RRR-aRRR-RRRRRRRRRRRR` where `TTTTTTTT` is the 32-bit account index encoded in big endian format, and `R` is a nibble filled with random bits. Each accounted address contains 88 random bits, which gives sufficient collision resistance to generate several hundred million addresses per account before the collision probability exceeds 10<sup>-9</sup>.

When spending funds received to an accounted address, the change enote should go to a freshly generated random accounted address under the same account index. Wallets should not create transactions that spend enotes from more than one account.

### B.5 Unrecognized indices

Wallets must be able to receive enotes with an arbitrary value of `j` even if its format does not match any of B.1, B.2, B.3 or B.4. Such enotes should contribute to the balance of the main account.

## Appendix C: Test vectors

This section contains test vectors for the derivations in chapters 5-7.

### C.1 Wallet keys (§ 5)

Let Alice's wallet be a standard wallet restored from the following 16-word Polyseed mnemonic:

```
light fringe purity catch select coffee phone space relax tackle arm rocket busy fat spoil wire
```

Alice derives the following set of private and public keys:

| Key | Value |
|-------|-------|
|<code>s<sub>m</sub></code>|`40be31feca534be6106d3bcdd3887337342c922a856d79909ce9ab92c923fc88`|
|<code>s<sub>ps</sub></code>|`2407b82827e59f52990b34fdadcf4514da8dc2fcabbdcf886972edf63f7506c8`|
|<code>k<sub>ps</sub></code>|`27046ec37de7054db2bb0ec0d12ce8cd5bcd8c0f74cc88c03a997cee55f2082fa22bd6ed6c5ca30a697a7d9e017cfc22`|
|<code>s<sub>vb</sub></code>|`1533b7f8d841dbcea4a8a5ee788c12fa19dac124d933197a0f49ebfbb11301d4`|
|<code>s<sub>gp</sub></code>|`d9a26c740d3a227ca42a865fec9b1fbcb76c10c9eaf59e6e356f8ef716c9aba5`|
|<code>k<sub>gi</sub></code>|`48a158c74f4b99322ac41f83c6b1802079d487334a9fd279e1bf06961430c0215c83b7fb03fc58d80f916ed438d18725`|
|<code>s<sub>fa</sub></code>|`2a8bb2f629133c19977c43d3742fca7f015d675f401b4d4f9dac95b77c3a0c7a`|
|<code>s<sub>fp</sub></code>|`4f9a0a29968d8542ca7fa4b1f9509d53196a31b7da332212b44a1f23b73ba7f7`|
|<code>d<sub>fp</sub></code>|`808d0324e5897bc550ab93a175a3d4090dab38d7cd4a38fbe6aa73f4efcdb2d70de0a297203d48b7001ccb251602de6f`|
|<code>s<sub>vr</sub></code>|`04d3ecedccb5066c324e815ba431f87de6bd26272cfdd982d94d4e8b6f982f54`|
|<code>d<sub>ur</sub></code>|`c8cc23a99fccfb4ce305174b705afa1e0fa76dfccd259092d6fcf0ade4510ea02534127e8b9c2571f2702d5299062559`|
|<code>s<sub>ga</sub></code>|`d10266ee2b5634c093aa78356ef59980c4e135ed86fb69e0888dccd49350dd4c`|
|<code>s<sub>ct</sub></code>|`a672633fd6bb07ad3c73d95daa409d51a1493ce020177438`|
|<code>K<sub>ps</sub></code>|`f97ef06ac57897236ff46f573174849f7b1222e9b16b5e5bae4c1d4eefc68cc119d15c79e3dba0a2c79390c102b1af5d`|
|<code>K<sub>s</sub></code>|`c12a679cbf50077a5ad2a86625f3e90419663724c1ed8148aefa35eb5b14d2a6bc903e709207a9d70b35be2118f7f58d`|
|<code>D<sub>ur</sub></code>|`70a7f9ac7caba5c97cfd547b9f798bcdcce9acd257140f2f2ce596f1624f8d86d6367c917e7d2d65cbac3cc7ef471b54`|
|<code>D<sub>fp</sub></code>|`73e9969e628a68a36c0288b0ec92182a57e7d3e1d639ee1023fa76de5aca4a47efcf0f34e72ac0311d9245b7f9e53203`|

### C.2 Addresses (§ 6)

#### C.2.1 Alice's default address

Alice's default address is derived as follows:

| Field | Value |
|-------|-------|
|`j`|`00000000-0000-0000-0000-000000000000`|
|<code>s<sub>ap1</sub><sup>j</sup></code>|`a42bb6d74f1eca0230d12e6ec2c526f5f1e4fdcb502cefee300294e992af28a8`|
|<code>s<sub>ap2</sub><sup>j</sup></code>|`b9d32298f97d6f2b15bd3aae147782876db71720027a63aae7c15ab97b05dd6c`|
|<code>k<sub>ab</sub><sup>j</sup></code>|`6375d28e11e82267e4b226152bb00e22408ba292eea2c9e16332b010e27059b28c8abec20776fc8420fa0ca9a11a4002`|
|<code>d<sub>ab</sub><sup>j</sup></code>|`f0426b1b95246016e3fdb194785fbd9e1d437f14a7f17a61d5db0c3b0890f1497916ed26002b68591f1a3e1c87380f33`|
|<code>K<sub>1</sub><sup>j</sup></code>|`7284c83a6ccc61840fbf5e103d3c3a69b0d518b2764b6aa9b1658564188eed13fa1c34e6c74a9d900d2d022c64344885`|
|<code>D<sub>2</sub><sup>j</sup></code>|`1e6191cd9a88fa153980afbb175917f87bf8bb879c78d6b145337074876531ce0a3654f4869b37dd7714054da46fda68`|
|<code>D<sub>3</sub><sup>j</sup></code>|`36ba818fe68c7211386740c6e370d7899c8f15920f8c60cbb15cfe0ee40696af934af21339d972c4cbf3950be08b8136`|
|`j'`|`d9680bc1863c0a8fe1af8135b3bae304`|

The encoded address is:

```
xmr1mFBEqPPqcyRtYYUdZNDYtvzL9yXixju7i33dmhq7Wm9kUWaVm6mGdeKJWfyCRRVcKX8iqPAH6KBmA73CpftS4gyTS65jddmhEidaAcrBovkRu83MjgSGRamm2QCaLUU3xEPSM2i59PmnJtn8LvD3udyKbpjA9wFeXW6mQLASBcXkr7N8YTBpRdPmNPbxWfeTBjeUtArRdvc9kjFLT5b7avpARAdiMdN7erDrQNpEekS6Zp2BBzs
```

#### C.2.2 Alice's random address

A random address generated by Alice's wallet is derived as follows:

| Field | Value |
|-------|-------|
|`j`|`1928f296-ee6a-4c33-84b0-69f6f5801b9b`|
|<code>s<sub>ap1</sub><sup>j</sup></code>|`e269d640d3deb8aab963708de6602c118460da28f5883bb6ecd0f120ae692ef1`|
|<code>s<sub>ap2</sub><sup>j</sup></code>|`3fb9a829989491466a5c956003d6f99651710bc06d187cbadbffaa0a81ef4e06`|
|<code>k<sub>ab</sub><sup>j</sup></code>|`398b97572360c8468902d56a9f881a1f2ec7a3332b67c1a637cbf3447e6771fbdb8727b1e75e4af692afac235c693665`|
|<code>d<sub>ab</sub><sup>j</sup></code>|`80507128775c10b3931cd7224fe3af9b00319c3564dc8bb962999440f657ca1ce889e0f48ac94c853745063d8c0b1848`|
|<code>K<sub>1</sub><sup>j</sup></code>|`6ab4fae7c7afbce4adebbcc69eacd94de5651e332c8adf5e16071ec866698ececdee1ae202c2da5eacf9268c9dcfa9b3`|
|<code>D<sub>2</sub><sup>j</sup></code>|`1587d152508feb530dc468faa3a58c5092f30d61fdf2eb97551af846bd29867dd0abc5af818fea2abb93d9b85ab2432b`|
|<code>D<sub>3</sub><sup>j</sup></code>|`f0f4a862291c459b58adc78e3f2c1374a69336806fa1ff155d2d4f275349f0c03a4421bb5ebb5eb26ba7f9f6f980d549`|
|`j'`|`152f40023f50c5f3fb37f2c3c8c94bd8`|

The encoded address is:

```
xmr1mU7e3NDwPdv5bUA9zRAPA96JrC5uxHBgePW6FWLTmXUjEfNRHm13rzjF4ghSzvw6kWhbSnEc4VyZw3Vw4KEx3sV6J4bseQ8v6hge3JZSe7qtnC7RabRTscpqocFEdTK34GCtUbuNTWM3E5tdYNjkf9hkebChJaBSQ71WeeFqJ9jESsppsUrzE65H3VxYGaw9LNoNpvTAkFmHFwBooXK1QBDH7gxqv4YWykaa5LFCj28op67K471
```

#### C.2.3 Bob's default address

Bob's wallet is generated from the following Polyseed mnemonic:

```
desk sword video lunar above gorilla educate flower audit total mechanic copper legal napkin man nice
```

His default address is derived as follows:

| Field | Value |
|-------|-------|
|`j`|`00000000-0000-0000-0000-000000000000`|
|<code>K<sub>1</sub><sup>j</sup></code>|`b326c2afbd4e07e64c6db1f3750ce3e03fe00305e0be48422c09d5e30fcb16054c849ed69f62f45118ee860005eaf874`|
|<code>D<sub>2</sub><sup>j</sup></code>|`6a2de2f456d931105aa182c58bd972eff74950822b9809f934e15e0207c22224cc45ef882204df3350761ec2392a243f`|
|<code>D<sub>3</sub><sup>j</sup></code>|`b7e4c0b74294b5d92bcbf8a1b52c626094b187c26c3133470524dcf2a97a3647750d7e27dded48564ee0149d1648cb3f`|
|`j'`|`90a6ec9af1d255cd9969599b1fc41300`|

The encoded address is:

```
xmr1m18qfXxev1uZGpuTuR9kD4aWxzbhZVPDY1DnTE3rNwkGFBgfk283DMdj8NEDSuAiDf2DoKcarRpo8C5AsQRkGcUgBJm5A7hXRGs1GAEXjmCX3wCiMzHcBy4t969r1Key9NqLFbAhwGxUrwErETaS8fG9254Xkzt5EnUh7v8KtExSrJUEBRsWkiZoCpdk1ruPPrV953cLaZMhRoxNJHECByzHja3XcRCJkbRTpG8cSfHUCvCbAiK
```

### C.3 Transactions (§ 7)

The three transactions listed in this section form a chain: the coinbase enote of § C.3.1 is spent by the transaction of § C.3.2, whose change enote is in turn spent by the transaction of § C.3.3. Each spend supplies the `input_context` of the following transaction.

#### C.3.1 Coinbase enote

This section lists a single-output coinbase enote paying 0.6 XMR to Alice's default address.

| Field | Value |
|-------|-------|
|block height|`4000000`|
|`input_context`|`4300093d000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000`|
|<code>d<sub>e</sub></code>|`f0c63657dcb09267c876b176bb060ebda46487844ea36b798afb420f53040e55c12918bea05a88d598a4550214bc9c35`|
|<code>D<sub>e</sub></code>|`4c01a78b78c4687cfd8962b23653b56d01c877a4fd2bbb9db7eb3485dca94a175ae0dc5088e8ba596a4661eb17e1b23d`|

| Field | Value |
|-------|-------|
|`a`|`600000000000`|
|<code>s<sub>sr</sub><sup>1</sup></code>|`c146616458571ece7f614ded6ba2b7d1e8ac20015cdcc461058d690b79a6fd6f1a80aa56607d99b7ff0e9b47570e2c7f`|
|<code>s<sub>sr</sub><sup>2</sup></code>|`c146616458571ece7f614ded6ba2b7d1e8ac20015cdcc461058d690b79a6fd6f1a80aa56607d99b7ff0e9b47570e2c7f`|
|<code>s<sub>sr</sub><sup>3</sup></code>|`8cfd67f3afd00b313cbb24b5d3aa1a3a250c0742d90e144770e5d9e7541a8db5db69e2999f66d264e61e95c28d9f2130`|
|<code>s<sub>sr</sub><sup>ctx</sup></code>|`9bf9db08b72613a9c0f5122eef02736bb7ab5fa84cc762921dc0b7b76fb6c672`|
|<code>k<sub>g</sub><sup>o</sup></code>|`fb97d0f793f7fbd95f4b006f029eb947326cfcd2ea91df4b3a5fb7cbcaf3eec11f6336ca14164e7cf63d8fe6db29d50c`|
|<code>k<sub>t</sub><sup>o</sup></code>|`6e9601dc5d2d1c1c58a43f20f9adb6fdd178bef81ecbb2dff63b389ff4f2d1745b14875d24f28485843b1297c1326e37`|
|<code>K<sub>o</sub></code>|`b8923f1acf30da6fe9411fc7b8dd6c80f61ddded12987e549b0fe3e8a702bc60070145bc092440ba0254894c4de27b28`|
|<code>vt</code>|`467d`|
|<code>j'<sub>enc</sub></code>|`12404ccef08ec9505c2e23c60bd5da87`|
|<code>K<sub>o</sub><sup>link</sup></code>|`0718ce391bccc1735afed6212734a8ff0efb6bdf3bce9b85d0fcbacef181e1c79f7d2329996a38e25d589cde244cd666`|

#### C.3.2 External payment

This section lists a payment of 0.4 XMR from Alice to Bob's default address, with 0.199 XMR of change returned to a freshly generated random address. It spends the coinbase enote of § C.3.1.

| Field | Value |
|-------|-------|
|spent key image|`0718ce391bccc1735afed6212734a8ff0efb6bdf3bce9b85d0fcbacef181e1c79f7d2329996a38e25d589cde244cd666`|
|`input_context`|`520718ce391bccc1735afed6212734a8ff0efb6bdf3bce9b85d0fcbacef181e1c79f7d2329996a38e25d589cde244cd666`|
|<code>d<sub>e</sub></code>|`785bcde5a4cf7f18c158964922381528f941549599111fe25a9e8eb188f9875076a8e69e9d866cf76591e8c5f305660e`|
|<code>D<sub>e</sub></code>|`245832c0583541635c00bd08d1699afa90d76ad5b927dcfbe0bf8208e5982d57b646f12d9889ff18ba430c2945126024`|

Output 0 is an external payment enote to the address `xmr1m18qfXxev1uZGpuTuR9kD4aWxzbhZVPDY1DnTE3rNwkGFBgfk283DMdj8NEDSuAiDf2DoKcarRpo8C5AsQRkGcUgBJm5A7hXRGs1GAEXjmCX3wCiMzHcBy4t969r1Key9NqLFbAhwGxUrwErETaS8fG9254Xkzt5EnUh7v8KtExSrJUEBRsWkiZoCpdk1ruPPrV953cLaZMhRoxNJHECByzHja3XcRCJkbRTpG8cSfHUCvCbAiK`:

| Field | Value |
|-------|-------|
|`a`|`400000000000`|
|<code>s<sub>sr</sub><sup>1</sup></code>|`6333b74970dc5f184e4786f5cf7ef74000da90e82b49c11bbfb4298f97e04b22303133f44a1466772c996054ba49713d`|
|<code>s<sub>sr</sub><sup>2</sup></code>|`6333b74970dc5f184e4786f5cf7ef74000da90e82b49c11bbfb4298f97e04b22303133f44a1466772c996054ba49713d`|
|<code>s<sub>sr</sub><sup>3</sup></code>|`553eada385366b3f23de17885812159bbeddfbbd9c612070dd1dd3b6d923aba79715f38709275f80ded6fbe8afec086d`|
|<code>s<sub>sr</sub><sup>ctx</sup></code>|`20ded57b48b7f5b0568bdc1259eb0328e0df041746b90d17ecfcf7ab37b9cd85`|
|<code>k<sub>a</sub></code>|`abe19824e9d9d245038914f4c884e1bb37fda7501b94524fbdc8ec9f32f006a3e4ad68ddb6317cb90e7180ef2fa07576`|
|<code>C<sub>a</sub></code>|`b0410776f11a988201e60a4da2f79bc9ed972810b2fbd1dc9466afc4f00b6fc462fdee9d4b2e9d5594c9e523848031c9`|
|<code>k<sub>g</sub><sup>o</sup></code>|`a159fec258f44ee262136079ce9b294cc5f981bbbcda03cb6852a72a930a18abe3d742d9b0b289dc078ad8a0ecb8455d`|
|<code>k<sub>t</sub><sup>o</sup></code>|`7d6404eeddba4bd56439170a240eef1721f8593caeaad283dd24af153a9eefa364ef86268f547200dab603f72139b800`|
|<code>K<sub>o</sub></code>|`a206d225e52f634c5fc45c41798ab405725f8c0fc3a6959186c41509b16fdca8f4867d40e0507d12ab8c6fc39857e8f9`|
|<code>vt</code>|`d0d5`|
|<code>j'<sub>enc</sub></code>|`4d3a5ecf442ec66654a8b01e45be62ab`|
|<code>a<sub>enc</sub></code>|`b8775a3e1164f559`|

Output 1 is an internal change enote going to a freshly generated random address:

| Field | Value |
|-------|-------|
|`j`|`39836534-5d7c-45e0-9796-6d5766ba014b`|
|<code>s<sub>ap1</sub><sup>j</sup></code>|`b0321763e6d64694ead5d0ab6f4d69252e23c0470b618a0ab39a678e0354f08a`|
|<code>s<sub>ap2</sub><sup>j</sup></code>|`973fb75dd92dd69da117710288d77e896cb78c946c51eba770f6fef7f1a0e6d3`|
|<code>k<sub>ab</sub><sup>j</sup></code>|`e6258dc7eebae0d7927bb668501d7c9688d99888b93629b7ff7a2fe16cadff24d5c8822500121214c50f81594ad1c267`|
|<code>K<sub>1</sub><sup>j</sup></code>|`79e81dcc89ca5d8dd7ef0f7b2b83d9358028714612c132674c00255893a4469dd893e9e4b78143e50e119d41b40c2c2b`|
|`j'`|`67ce03303c6a68cf5f49d941bed5a7ec`|

| Field | Value |
|-------|-------|
|`a`|`199000000000`|
|<code>s<sub>sr</sub><sup>1</sup></code>|`2a8bb2f629133c19977c43d3742fca7f015d675f401b4d4f9dac95b77c3a0c7a`|
|<code>s<sub>sr</sub><sup>2</sup></code>|`1533b7f8d841dbcea4a8a5ee788c12fa19dac124d933197a0f49ebfbb11301d4`|
|<code>s<sub>sr</sub><sup>3</sup></code>|`1533b7f8d841dbcea4a8a5ee788c12fa19dac124d933197a0f49ebfbb11301d4`|
|<code>s<sub>sr</sub><sup>ctx</sup></code>|`b921011f50c821f1acb7408cf10ede58d4089ceb7351026a3ff45bc12408cd58`|
|<code>k<sub>a</sub></code>|`e8276f35bf01f73dadb04e769d90b436ef13f604f2ce35efa495880dede06208821b89674cf4fb4cb0a5d81545268723`|
|<code>C<sub>a</sub></code>|`b03f666e9edc9de15ded378376446d034a0e5717217f5a5d69441194a0ab683dea458d4935b0f9a969db28916966302a`|
|<code>k<sub>g</sub><sup>o</sup></code>|`7dea4e2930fbe562784a74bf63e63ddf88e7acf47542e31aa8a9dd75e94b7054a02419bdf1e4baa5c8072996c60d5f16`|
|<code>k<sub>t</sub><sup>o</sup></code>|`e0013940b69572f909f43c99edf88c627d9a475a1a5298edd022fe36e54621817ef5fbbbafa01bff64ae0790bfd6b25c`|
|<code>K<sub>o</sub></code>|`a583552bedd16a4cd42d76fe33515de5d9a37aeb757714e6b4f585f3e3c5e3c16462646101641a0122ab87a46b22b662`|
|<code>vt</code>|`53ff`|
|<code>j'<sub>enc</sub></code>|`28e637da378bf85c54ab83d0bb0c1273`|
|<code>a<sub>enc</sub></code>|`eccf1194165367de`|
|<code>K<sub>o</sub><sup>link</sup></code>|`87a4df9c17b79e267abf254c5a53033e2159b9543c0e87664e29dca4c9a85c272857542073435a8aebf00fc7806de71f`|

#### C.3.3 Internal payment

This section lists a payment of 0.1 XMR to the wallet's own address from § C.2.2, with 0.098 XMR of change returned to a freshly generated wallet address. It spends the change enote of § C.3.2. Both outputs are internal, so the ephemeral public key is <code>D<sub>e</sub> = d<sub>e</sub> B</code>.

Because the transaction contains two internal enotes, the hidden enote rule (§ 7.4.4) applies: a wallet gives the calculated view tag to output 0 (the internal payment) and sets the view tag of output 1 to `RandBytes(2)` (not included in the listing).

| Field | Value |
|-------|-------|
|spent key image|`87a4df9c17b79e267abf254c5a53033e2159b9543c0e87664e29dca4c9a85c272857542073435a8aebf00fc7806de71f`|
|`input_context`|`5287a4df9c17b79e267abf254c5a53033e2159b9543c0e87664e29dca4c9a85c272857542073435a8aebf00fc7806de71f`|
|<code>d<sub>e</sub></code>|`703eefa5c238d8ea48f76599653ccb66b4aa503af31a32b6d4063a411e416aff5926bb6b66bbae17a02076c5d3f72e0a`|
|<code>D<sub>e</sub></code>|`67f8ba7160523a1006bce2fa8334d427e6fd468b63a8de3387d68fc7c9441b395fb90142e2d42191e3d79c63efddd443`|

Output 0 is the internal payment enote to the address `xmr1mU7e3NDwPdv5bUA9zRAPA96JrC5uxHBgePW6FWLTmXUjEfNRHm13rzjF4ghSzvw6kWhbSnEc4VyZw3Vw4KEx3sV6J4bseQ8v6hge3JZSe7qtnC7RabRTscpqocFEdTK34GCtUbuNTWM3E5tdYNjkf9hkebChJaBSQ71WeeFqJ9jESsppsUrzE65H3VxYGaw9LNoNpvTAkFmHFwBooXK1QBDH7gxqv4YWykaa5LFCj28op67K471`:

| Field | Value |
|-------|-------|
|`a`|`100000000000`|
|<code>s<sub>sr</sub><sup>1</sup></code>|`4f9a0a29968d8542ca7fa4b1f9509d53196a31b7da332212b44a1f23b73ba7f7`|
|<code>s<sub>sr</sub><sup>2</sup></code>|`04d3ecedccb5066c324e815ba431f87de6bd26272cfdd982d94d4e8b6f982f54`|
|<code>s<sub>sr</sub><sup>3</sup></code>|`04d3ecedccb5066c324e815ba431f87de6bd26272cfdd982d94d4e8b6f982f54`|
|<code>s<sub>sr</sub><sup>ctx</sup></code>|`645ad981690a3328b39793da23e8b7c044268f5dc23ba7790c340bb4ab727642`|
|<code>k<sub>a</sub></code>|`520753b12089faee794ef85f4cfab460cb5c1364c3739e935109b85b1f3ba0f90b2a251b495e5649f18c5bfe36a4827d`|
|<code>C<sub>a</sub></code>|`ce47b2218d064ea15a2dfeb65e01a41dafa5723283dc4cc67f5faa00b328c495bfdc1ffbf12ebae9ad7a5fcbfb3fb1e7`|
|<code>k<sub>g</sub><sup>o</sup></code>|`1617153cb029f7d9e071c5a2a1640166280e6ab0dc0164d5d34505aa4dac23775a39ad9b247a7e6722fa870847564f1d`|
|<code>k<sub>t</sub><sup>o</sup></code>|`f87cf18ecf51520e536c9a667262d40337504115e830b5e84b25b58de3a88e5eaab354bafe773fced33bffd3c2b35f0c`|
|<code>K<sub>o</sub></code>|`359c76bdb416ea7c9572fa441860418dd3443c5af2cdcaf5ddab09e3cf801d86f1ac7741a47ea02ed4a8cd0cc0f7764a`|
|<code>vt</code>|`2bec`|
|<code>j'<sub>enc</sub></code>|`dff8a370638bf668c14e659583b6c315`|
|<code>a<sub>enc</sub></code>|`94d076ceec8dcbb9`|

Output 1 is an internal change enote going to a freshly generated random address:

| Field | Value |
|-------|-------|
|`j`|`fe16f795-9a7b-4d4f-a616-1075b2d13b45`|
|<code>s<sub>ap1</sub><sup>j</sup></code>|`b0600c97121e499b64c298845069ac4b10296db9680087b94e15d0eb4de23a8e`|
|<code>s<sub>ap2</sub><sup>j</sup></code>|`151a29be30eaa17b537f05a495f7b82b94fd660d2d364ecaefabd5b0ea0a77da`|
|<code>k<sub>ab</sub><sup>j</sup></code>|`a2ed21c7a9a4226e6d15e4f69e8076d0fa3acd244f2ae2886ca7c879011d200c5a7942f0f184889b81bb01fc4d6c7b71`|
|<code>K<sub>1</sub><sup>j</sup></code>|`a6089c2f5f5f1d37f0db122c50177b9f30b0566fcdc88b1c08c7e1bbcf4ff1cb1273ebece6155090da838d37827dc956`|
|`j'`|`4938b8235f02e75db852b17d35422ee2`|

| Field | Value |
|-------|-------|
|`a`|`98000000000`|
|<code>s<sub>sr</sub><sup>1</sup></code>|`2a8bb2f629133c19977c43d3742fca7f015d675f401b4d4f9dac95b77c3a0c7a`|
|<code>s<sub>sr</sub><sup>2</sup></code>|`1533b7f8d841dbcea4a8a5ee788c12fa19dac124d933197a0f49ebfbb11301d4`|
|<code>s<sub>sr</sub><sup>3</sup></code>|`1533b7f8d841dbcea4a8a5ee788c12fa19dac124d933197a0f49ebfbb11301d4`|
|<code>s<sub>sr</sub><sup>ctx</sup></code>|`a8f00096a90b0f9dbbad3e314774e86aa1c30ac75b3bc06d4f7a76835cb83821`|
|<code>k<sub>a</sub></code>|`e307220a14948e8f0ce95ce2e45e56dd0cc77d02152d536b04de0147143f2d52963bd9110c53916c41c7a6762498646f`|
|<code>C<sub>a</sub></code>|`d838aa83c7594e7b87e46a5c0130a29fef851196b3490edea61df2caf961937a5cec565cde780785c6ae08a00e367a2e`|
|<code>k<sub>g</sub><sup>o</sup></code>|`394631d5ab30d5f43249bad5936882ce0eabf4626c368c705e6cf5fbebf1b7b100ccbd19379b49c2ae095866ba84b86a`|
|<code>k<sub>t</sub><sup>o</sup></code>|`bee8b1c29ba0f0ecffa03f84ee2187f7bb8e9f5fc52a3899e78b1f36d313a71416efce16e1685b93f0e1b241d574be45`|
|<code>K<sub>o</sub></code>|`a2c024c89d9f75a9053fb60c9ede2bc9c292a72a7bdfac01e7b74526b7315468925ae572a039898ea5c785517f053cc2`|
|<code>j'<sub>enc</sub></code>|`5916de3365ff3bfd887fcf29c9ae9cde`|
|<code>a<sub>enc</sub></code>|`615cc8cbac471512`|

## Appendix D: Post-quantum migration protocol

Jamtis supports a post-quantum migration protocol that allows enotes sent to Jamtis addresses to be safely migrated to a future post-quantum enote format without relying on the hardness of the elliptic curve discrete logarithm. The protocol sketched below is based on the original design for Carrot [[26](https://gist.github.com/jeffro256/146bfd5306ea3a8a2a0ea4d660cd2243)].

This migration sketch is not intended to be perfect. It shows that a migration path *exists*. Privacy-preserving migrations, hardware wallets and multisignature wallets are out of scope of this sketch and are left for future work.

### D.1 Proving

To spend an FCMP++ enote with output pubkey <code>K<sub>o</sub></code>, the prover must reference the spent enote in the ledger and provide the public prove-spend key <code>K<sub>ps</sub></code>, the generate-image preimage secret <code>s<sub>gp</sub></code>, the second address index preimage <code>s<sub>ap2</sub><sup>j</sup></code>, the sender-receiver secret <code>s<sub>sr</sub><sup>ctx</sup></code>, the amount `a`, and a STARK proof <code>π<sub>m</sub><sup>ps</sup></code> of knowledge of a secret witness <code>w<sub>ps</sub></code> such that <code>k<sub>ps</sub> = KeyDeriveW(w<sub>ps</sub>)</code> and <code>K<sub>ps</sub> = k<sub>ps</sub> T</code> with the migration transaction `m` (inputs, outputs and fee) hashed into the proof transcript. The details of the STARK proof are intentionally left out of this specification.

For coinbase enotes, the amount `a` is a public part of the spent enote and doesn't have to be provided by the prover.

### D.2 Verifying

1. Fetch <code>K<sub>o</sub></code> from the spent enote, or, if the enote doesn't exist in the ledger, return `FAIL`
1. Let <code>k<sub>gi</sub> = KeyDeriveW("Jamtis generate-image key" \|\| s<sub>gp</sub> \|\| K<sub>ps</sub>)</code>
1. Let <code>K<sub>s</sub> = K<sub>ps</sub> + k<sub>gi</sub> G</code>
1. Let <code>k<sub>ab</sub><sup>j</sup> = KeyDeriveW("Jamtis address K blinder" \|\| s<sub>ap2</sub><sup>j</sup> \|\| K<sub>s</sub>)</code>
1. Let <code>K<sub>1</sub><sup>j</sup> = k<sub>ab</sub><sup>j</sup> K<sub>s</sub></code>
1. If spending a coinbase enote, then let `a` be the plaintext amount of the spent enote and <code>C<sub>a</sub> = G + a H</code>, and jump to step 11
1. Fetch the amount commitment <code>C<sub>a</sub></code> from the spent enote
1. Let <code>k<sub>a</sub> = KeyDeriveW("Jamtis commitment mask" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| IntToBytes64(a) \|\| K<sub>1</sub><sup>j</sup>)</code>
1. Let <code>C<sub>a</sub>' = k<sub>a</sub> G + a H</code>
1. If <code>C<sub>a</sub>' ≠ C<sub>a</sub></code>, then return `FAIL`
1. Let <code>k<sub>g</sub><sup>o</sup> = KeyDeriveW("Jamtis key extension G" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| C<sub>a</sub> \|\| K<sub>1</sub><sup>j</sup>)</code>
1. Let <code>k<sub>t</sub><sup>o</sup> = KeyDeriveW("Jamtis key extension T" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| C<sub>a</sub> \|\| K<sub>1</sub><sup>j</sup>)</code>
1. Let <code>K<sub>o</sub>' = K<sub>1</sub><sup>j</sup> + k<sub>g</sub><sup>o</sup> G + k<sub>t</sub><sup>o</sup> T</code>
1. If <code>K<sub>o</sub>' ≠ K<sub>o</sub></code>, then return `FAIL`
1. If the proof <code>π<sub>m</sub><sup>ps</sup></code> does not verify for migration transaction `m` and pubkey <code>K<sub>ps</sub></code>, return `FAIL`
1. Let <code>K<sub>o</sub><sup>link</sup> = (k<sub>ab</sub><sup>j</sup> \* k<sub>gi</sub> + k<sub>g</sub><sup>o</sup>) H<sub>p</sub>("Key image base" \|\| K<sub>o</sub>)</code>
1. If <code>K<sub>o</sub><sup>link</sup></code> is already spent in the ledger, return `FAIL`
1. Return `SUCCESS`

If this procedure succeeds, then <code>K<sub>o</sub><sup>link</sup></code> is marked as spent, and the migration transaction is funded with the amount `a` through this input. Optionally, the sum total of migration inputs `a` can be tracked to further mitigate unintended inflation.

### D.3 Security

Amounts cannot be altered during migration. Coinbase enotes have transparent amounts, so they cannot be spent with a different amount `a'`.
For non-coinbase enotes, the opening of amount commitments in this manner is PQ-secure, taking a large amount of
inspiration from Switch commitments [[27](https://eprint.iacr.org/2017/237)].
To find an opening of <code>C<sub>a</sub></code> where the amount is modified, an adversary must find <code>s<sub>sr</sub><sup>ctx</sup></code>, `a'`, <code>K<sub>1</sub><sup>j</sup></code> s.t. <code>C<sub>a</sub> = KeyDeriveW("Jamtis commitment mask" \|\| s<sub>sr</sub><sup>ctx</sup> \|\| IntToBytes64(a') \|\| K<sub>1</sub><sup>j</sup>) G + a' H</code>. This problem effectively boils down to a preimage search, which is intractable even for a quantum adversary.

The output pubkey <code>K<sub>o</sub></code> is bound to the public spend key <code>K<sub>s</sub></code>. Note that <code>K<sub>1</sub><sup>j</sup></code> is a function of <code>K<sub>s</sub></code> and the address blinder, which is also bound to <code>K<sub>s</sub></code>, and that <code>K<sub>o</sub></code> is a function of <code>K<sub>1</sub><sup>j</sup></code> and the sender extensions, which bind to <code>K<sub>1</sub><sup>j</sup></code> directly.
For non-coinbase enotes, the amount blinding factor also binds to <code>K<sub>1</sub><sup>j</sup></code>, which means that <code>C<sub>a</sub></code> is bound to <code>K<sub>s</sub></code> as well.
And since <code>k<sub>gi</sub></code> is bound to <code>K<sub>ps</sub> = k<sub>ps</sub> T</code>, finding new <code>k<sub>ps</sub>'</code>, <code>k<sub>gi</sub>'</code> s.t. <code>K<sub>s</sub> = k<sub>ps</sub>' T + k<sub>gi</sub>' G</code> boils down to a preimage search.

Since all variables in the calculation of the key image <code>K<sub>o</sub><sup>link</sup></code> bind to <code>K<sub>o</sub></code>, it should be intractable for a quantum adversary to fake the key image opening.

The STARK proof shows that <code>K<sub>ps</sub></code> is a multiple of the generator `T`, so the key image <code>K<sub>o</sub><sup>link</sup></code> produced by the FCMP++ spend (§ 4.2) under the assumed hardness of the elliptic curve discrete logarithm is equal to the key image produced by the migration, which prevents double spending.

The knowledge of the witness <code>w<sub>ps</sub></code> implies the knowledge of the private key <code>k<sub>ps</sub></code>, so whoever is able to spend using the post-quantum migration protocol already had the ability to spend using the FCMP++ protocol.

