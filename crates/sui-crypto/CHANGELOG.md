# Unreleased

## Added
- secp384r1 (NIST P-384) ECDSA signing and verification behind the new
  `secp384r1` feature: `Secp384r1PrivateKey`, `Secp384r1VerifyingKey`, and
  `Secp384r1Verifier` in a new `secp384r1` module, with `suiprivkey` and
  Base64 import and export, and secp384r1 support in `SimpleKeypair`,
  `SimpleVerifiyingKey`, `SimpleVerifier`, and multisig verification. As in
  Sui, signing hashes with SHA-384, uses RFC 6979 nonces and returns a low
  `s`, and verification rejects a high `s` and any public key that is not
  SEC1 compressed. PEM and DER encoding are not supported for secp384r1

## Fixed
- secp256r1 signing now returns a low `s`, and secp256r1 and passkey
  verification now reject a high `s`, as Sui validators do. Before, about
  half of the signatures from `Secp256r1PrivateKey` had a high `s`, which
  validators reject, and verification accepted such signatures
- `Secp256r1VerifyingKey::new` and `Secp256k1VerifyingKey::new` now return
  an error for a public key that is not SEC1 compressed (tag `0x02` or
  `0x03`), as Sui validators do. Before, they also took the compact encoding
  (tag `0x05`), so secp256r1, secp256k1 and passkey verification accepted a
  second 33-byte encoding of a key
- `MultisigVerifier` now rejects a multisig in the legacy format when a
  member key is not a valid public key, also when that member does not sign.
  Sui validators decode every member key of that format. Verification of a
  legacy multisig now returns an error when the feature for the scheme of a
  member is not enabled
- `MultisigVerifier` and `MultisigAggregator` now reject a committee with a
  secp384r1 member whose bytes are not a secp384r1 public key, also when
  that member does not sign. A companion change in Sui adds the same rule to
  validators. Without the `secp384r1` feature they return an error for every
  committee with a secp384r1 member
- `from_suiprivkey` now rejects a string that breaks the BIP-173 padding
  rule (padding bits that are not zero, or more than four of them), as the
  Sui CLI does. Before, several strings decoded to the same key

# [0.5.0] - 2026-12-01

## Added
- [#308] ML-DSA-65 signing and verification behind the new `mldsa65`
  feature: `MlDsa65PrivateKey` and `MlDsa65VerifyingKey` in a new `mldsa65`
  module, with `suiprivkey` and Base64 import and export, and ML-DSA-65
  support in `SimpleKeypair`, `SimpleVerifiyingKey`, `SimpleVerifier`, and
  multisig verification
- [#308] `SuiRandomizedSigner`, the dyn-compatible counterpart of
  `SuiSigner` for schemes that take fresh randomness per signature, with a
  blanket implementation for every `signature::RandomizedSigner<UserSignature>`;
  `SimpleKeypair` implements `RandomizedSigner` for every scheme, while its
  `Signer` implementations return an error for an ML-DSA-65 key
- [#353] zkLogin v2 authenticator verification: `ZkloginVerifier`,
  `UserSignatureVerifier`, and `MultisigVerifier` verify
  `ZkLoginAuthenticatorV2` signatures against the v2 circuit. The mainnet
  verifier does not have a v2 verifying key yet, so it rejects them
- [#308] the `pem` feature now enables `pkcs8/pem`

## Changed
- [#353] `ZkLoginCircuitMode` now selects which authenticator versions are
  accepted instead of which circuits a v1 authenticator's proof is checked
  against: a `ZkLoginAuthenticator` is always checked against the v1
  circuit and a `ZkLoginAuthenticatorV2` against the v2 circuit, and
  `V1Only` rejects v2 authenticators while `V2Only` rejects v1
  authenticators. Its variants now have explicit discriminants
- update sui-sdk-types to 0.5.0

[#308]: https://github.com/MystenLabs/sui-rust-sdk/pull/308
[#353]: https://github.com/MystenLabs/sui-rust-sdk/pull/353

# [0.4.0] - 2026-09-09

## Changed
- update sui-sdk-types to 0.4.0

# [0.3.1] - 2026-07-16

## Added
- [#254] `from_suiprivkey` and `to_suiprivkey` on `SimpleKeypair`,
  `Ed25519PrivateKey`, `Secp256k1PrivateKey`, and `Secp256r1PrivateKey` for
  the Sui CLI's `suiprivkey` Bech32 key format, behind the new `bech32`
  feature
- [#281] `from_base64` and `to_base64` on the same key types for the legacy
  Base64 keystore key format (available whenever the corresponding key scheme
  feature is enabled), plus `SimpleVerifiyingKey::derive_address`
- [#282] zklogin v2 circuit support: `ZkLoginCircuitMode` and the
  `circuit_mode`/`set_circuit_mode` accessors on `ZkloginVerifier`; the
  default mode remains v1-only

[#254]: https://github.com/MystenLabs/sui-rust-sdk/pull/254
[#281]: https://github.com/MystenLabs/sui-rust-sdk/pull/281
[#282]: https://github.com/MystenLabs/sui-rust-sdk/pull/282

# [0.3.0] - 2026-03-23

## Fixed
- [#227] replace panicking unwraps with proper error handling in zklogin verify

[#227]: https://github.com/MystenLabs/sui-rust-sdk/pull/227

# [0.2.0] - 2026-01-05

## Changed
- Updated sui-sdk-types to 0.2.0

# [0.1.0] - 2025-11-07

## Changed
- Updated to rust 2024 edition [#171]

[#171]: https://github.com/MystenLabs/sui-rust-sdk/pull/171

# [0.0.8] - 2025-10-03

## Changed

- Update to use version 0.0.8 of `sui-sdk-types`

# [0.0.7] - 2025-08-29

## Added

- Introduced bls12381 support ([`e6d79e1a`])
- Added QoL derives to keys ([`68bb4ede`])

## Changed

- Update to use version 0.0.7 of `sui-sdk-types`

[`e6d79e1a`]: https://github.com/mystenlabs/sui-rust-sdk/commit/e6d79e1a
[`68bb4ede`]: https://github.com/mystenlabs/sui-rust-sdk/commit/68bb4ede

# [0.0.6] - 2025-07-16

- Update to use version 0.0.6 of `sui-sdk-types`

# [0.0.5] - 2025-06-12

## Added

- Added support for verifying passkeys in multisigs ([`6d7fab8`])

[`6d7fab8`]: https://github.com/mystenlabs/sui-rust-sdk/commit/6d7fab81c214d9f27555de8a2b8b47233ae9f655

## Changed
- Update to use version 0.0.5 of `sui-sdk-types`

# [0.0.4] - 2025-03-31

- Update to use version 0.0.4 of `sui-sdk-types`

# [0.0.3] - 2025-03-20

- Update to use version 0.0.3 of `sui-sdk-types`

# [0.0.2] - 2025-01-06

## Added

- Added support for multisig verification and aggregation ([#25])
- Added blanket implementation for SuiSigner and SuiVerifier ([`bc481a1`])
- Added support for der and pem format for public and private keys ([`df32a46`])
- Added a `SimpleKeypair` type which could be either an ed25519, secp256k1, or secp256r1 keypair ([`8d64c06`])
- Added support for verifying passkey authenticators ([#81])

[#25]: https://github.com/mystenlabs/sui-rust-sdk/pull/25
[`bc481a1`]: https://github.com/mystenlabs/sui-rust-sdk/commit/bc481a1ea156e6ccb528b5b49e62a511be5ba60a
[`df32a46`]: https://github.com/mystenlabs/sui-rust-sdk/commit/df32a46bfbecbbbf4ec7e9c1974eef0916ccd359
[`8d64c06`]: https://github.com/mystenlabs/sui-rust-sdk/commit/8d64c06628b9494c674c27158ce74036fe45080e
[#81]: https://github.com/MystenLabs/sui-rust-sdk/pull/81

# [0.0.1] - 2024-09-25

Initial release

[0.4.0]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.4.0
[0.3.1]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.3.1
[0.3.0]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.3.0
[0.2.0]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.2.0
[0.1.0]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.1.0
[0.0.8]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.0.8
[0.0.7]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.0.7
[0.0.6]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.0.6
[0.0.5]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.0.5
[0.0.4]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.0.4
[0.0.3]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.0.3
[0.0.2]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.0.2
[0.0.1]: https://github.com/mystenlabs/sui-rust-sdk/releases/tag/sui-crypto-0.0.1
