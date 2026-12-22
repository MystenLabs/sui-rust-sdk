//! Encoding and decoding helpers for the serialized Sui private key formats.
//!
//! Both formats carry the same payload of `flag || private_key`, where the
//! leading flag byte is the `SignatureScheme` flag for the contained key
//! (`0x00` for Ed25519, `0x01` for Secp256k1, `0x02` for Secp256r1, `0x07`
//! for ML-DSA-65, `0x09` for Secp384r1). The payload has two wire encodings,
//! mirroring the Sui CLI and the `sui-types` crate:
//!
//! - `bech32`: a Bech32 (BIP-173) string with the human-readable part
//!   `suiprivkey`, produced by `sui keytool generate` and `sui keytool
//!   export`.
//! - `base64`: a plain Base64 string, the legacy encoding used for entries
//!   of the Sui CLI's `sui.keystore` file and by older versions of `sui
//!   keytool`.
//!
//! These helpers are kept `pub(crate)` on purpose. Callers reach the formats
//! through strongly-typed wrappers like `Ed25519PrivateKey::from_suiprivkey`
//! or `SimpleKeypair::from_base64` to avoid handing raw key bytes back as a
//! `Vec<u8>` at the public boundary.

use sui_sdk_types::SignatureScheme;

use crate::SignatureError;

/// Join a scheme flag and key bytes into a `flag || private_key` payload.
fn join_payload(scheme: SignatureScheme, key: &[u8]) -> Vec<u8> {
    let mut payload = Vec::with_capacity(1 + key.len());
    payload.push(scheme.to_u8());
    payload.extend_from_slice(key);
    payload
}

/// Split a `flag || private_key` payload into its scheme flag and key bytes.
///
/// The returned key bytes are not validated against the scheme — the caller
/// is responsible for verifying the length and constructing a scheme-specific
/// key from them.
fn split_payload(bytes: &[u8]) -> Result<(SignatureScheme, Vec<u8>), SignatureError> {
    let (flag, key) = bytes
        .split_first()
        .ok_or_else(|| SignatureError::from_source("private key payload is empty"))?;
    let scheme = SignatureScheme::from_byte(*flag).map_err(|e| {
        SignatureError::from_source(format!("invalid private key scheme flag: {e}"))
    })?;
    Ok((scheme, key.to_vec()))
}

/// The human-readable part of the `suiprivkey` Bech32 encoding.
#[cfg(feature = "bech32")]
const HRP: &str = "suiprivkey";

#[cfg(feature = "bech32")]
fn hrp() -> bech32::Hrp {
    // "suiprivkey" is a valid Bech32 HRP (lowercase ASCII, length 10).
    bech32::Hrp::parse(HRP).expect("`suiprivkey` is a valid Bech32 HRP")
}

/// Encode a `flag || private_key` payload as a Bech32 `suiprivkey` string.
#[cfg(feature = "bech32")]
pub(crate) fn encode(scheme: SignatureScheme, key: &[u8]) -> Result<String, SignatureError> {
    bech32::encode::<bech32::Bech32>(hrp(), &join_payload(scheme, key))
        .map_err(|e| SignatureError::from_source(format!("bech32 encode failed: {e}")))
}

/// Decode a Bech32 `suiprivkey` string into its scheme flag and key bytes.
///
/// The BIP-173 checksum is validated strictly; Bech32m-checksummed strings are
/// rejected. The BIP-173 padding rule is validated too: the bits after the
/// last whole byte must number at most four and must be zero.
#[cfg(feature = "bech32")]
pub(crate) fn decode(s: &str) -> Result<(SignatureScheme, Vec<u8>), SignatureError> {
    let parsed = bech32::primitives::decode::CheckedHrpstring::new::<bech32::Bech32>(s)
        .map_err(|e| SignatureError::from_source(format!("invalid suiprivkey string: {e}")))?;

    if parsed.hrp() != hrp() {
        return Err(SignatureError::from_source(format!(
            "expected `{HRP}` human-readable part",
        )));
    }

    // `byte_iter` drops the bits after the last whole byte and does not check
    // them. Sui rejects a string that breaks the padding rule.
    parsed
        .validate_segwit_padding()
        .map_err(|e| SignatureError::from_source(format!("invalid suiprivkey string: {e}")))?;

    let bytes: Vec<u8> = parsed.byte_iter().collect();
    split_payload(&bytes)
}

/// Encode a `flag || private_key` payload as a legacy Base64 keystore string.
pub(crate) fn encode_base64(scheme: SignatureScheme, key: &[u8]) -> String {
    use base64ct::Encoding;

    base64ct::Base64::encode_string(&join_payload(scheme, key))
}

/// Decode a legacy Base64 keystore string into its scheme flag and key bytes.
pub(crate) fn decode_base64(s: &str) -> Result<(SignatureScheme, Vec<u8>), SignatureError> {
    use base64ct::Encoding;

    let bytes = base64ct::Base64::decode_vec(s).map_err(|e| {
        SignatureError::from_source(format!("invalid base64 private key string: {e}"))
    })?;
    split_payload(&bytes)
}

#[cfg(all(test, feature = "bech32"))]
mod test {
    use super::*;

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    /// Encode five-bit groups as a `suiprivkey` string with a valid checksum.
    fn encode_groups(groups: &[u8]) -> String {
        use bech32::primitives::iter::Fe32IterExt;

        groups
            .iter()
            .map(|&group| bech32::Fe32::try_from(group).unwrap())
            .with_checksum::<bech32::Bech32>(&hrp())
            .chars()
            .collect()
    }

    /// The five-bit groups of `payload`. The padding bits of the last group are zero.
    fn groups(payload: &[u8]) -> Vec<u8> {
        use bech32::primitives::iter::ByteIterExt;

        payload
            .iter()
            .copied()
            .bytes_to_fes()
            .map(bech32::Fe32::to_u8)
            .collect()
    }

    /// BIP-173 requires that the bits after the last whole byte number at most four and are
    /// zero. Sui rejects a `suiprivkey` string that breaks this rule, so each key has one
    /// string.
    #[test]
    fn rejects_invalid_padding() {
        // The payload `0x00 || [7; 32]`: 33 bytes, 53 groups and 1 padding bit.
        let (scheme, key) =
            decode("suiprivkey1qqrswpc8qurswpc8qurswpc8qurswpc8qurswpc8qurswpc8qurswxzszc4")
                .unwrap();
        assert_eq!(scheme, SignatureScheme::Ed25519);
        assert_eq!(key, [7; 32]);
        for s in [
            // The padding bit is 1.
            "suiprivkey1qqrswpc8qurswpc8qurswpc8qurswpc8qurswpc8qurswpc8qurs0m5yh98",
            // One more group with the value 0, and with the value 1. Six bits remain.
            "suiprivkey1qqrswpc8qurswpc8qurswpc8qurswpc8qurswpc8qurswpc8qurswq7lpagk",
            "suiprivkey1qqrswpc8qurswpc8qurswpc8qurswpc8qurswpc8qurswpc8qurswprf4g4y",
        ] {
            decode(s).unwrap_err();
        }

        // The payload `0x09 || 0x01..=0x30`: 49 bytes, 79 groups and 3 padding bits.
        let (scheme, key) = decode("suiprivkey1pyqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqgfzyvjz2f389q5j52ev95hz7vqydtqn0").unwrap();
        assert_eq!(scheme, SignatureScheme::Secp384r1);
        assert_eq!(key, (1..=48).collect::<Vec<u8>>());
        for s in [
            "suiprivkey1pyqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqgfzyvjz2f389q5j52ev95hz7vpeml4wa",
            "suiprivkey1pyqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqgfzyvjz2f389q5j52ev95hz7vzhg2rqz",
            "suiprivkey1pyqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqgfzyvjz2f389q5j52ev95hz7vr277kas",
            "suiprivkey1pyqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqgfzyvjz2f389q5j52ev95hz7vyt8fxu4",
            "suiprivkey1pyqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqgfzyvjz2f389q5j52ev95hz7v9k3anp8",
            "suiprivkey1pyqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqgfzyvjz2f389q5j52ev95hz7vxczg90c",
            "suiprivkey1pyqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqgfzyvjz2f389q5j52ev95hz7v895usj2",
        ] {
            decode(s).unwrap_err();
        }
    }

    /// Every value of the padding bits other than zero is rejected, for each payload length
    /// that a key has: 33 bytes, and 49 bytes for secp384r1.
    #[test]
    fn rejects_every_nonzero_padding_value() {
        for (scheme, key_length, padding_bits) in [
            (SignatureScheme::Ed25519, 32, 1),
            (SignatureScheme::Secp384r1, 48, 3),
        ] {
            let key = vec![0xa5; key_length];
            let valid = groups(&join_payload(scheme, &key));
            assert_eq!(valid.len() * 5 - (1 + key_length) * 8, padding_bits);
            assert_eq!(encode_groups(&valid), encode(scheme, &key).unwrap());
            assert_eq!(decode(&encode_groups(&valid)).unwrap(), (scheme, key));

            for padding in 1..(1 << padding_bits) {
                let mut invalid = valid.clone();
                *invalid.last_mut().unwrap() |= padding;
                decode(&encode_groups(&invalid)).unwrap_err();
            }
        }
    }
}
