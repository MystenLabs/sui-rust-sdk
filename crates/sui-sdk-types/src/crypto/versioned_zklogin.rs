#[cfg(feature = "serde")]
use base64ct::Encoding;
#[cfg(feature = "proptest")]
use proptest::prelude::any;
#[cfg(feature = "proptest")]
use proptest::strategy::Strategy;

use super::InvalidZkLoginAuthenticatorError;
use super::JwkId;
use super::SimpleSignature;
#[cfg(feature = "serde")]
use super::zklogin::JwtHeader;
use crate::Secp384r1Signature;
use crate::checkpoint::EpochId;

/// A zkLogin authenticator using the V2 circuit and address derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub enum VersionedZkLoginAuthenticator {
    /// V2 proof with an optional enclave signer.
    V2(ZkLoginWithEnclave),
}

#[cfg(feature = "serde")]
#[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
impl VersionedZkLoginAuthenticator {
    /// Serialize with the dedicated 0x08 signature flag.
    pub fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::V2(auth) => Self::signature_bytes(
                auth.inputs.zkp_bundle_bcs(),
                &auth.user_signature,
                &auth.second_signature,
            ),
        }
    }

    /// Assemble a flagged V2 signature without interpreting the prover's bundle.
    /// Pass the Base64-decoded `zkpBundleBcs` bytes without an outer length prefix.
    pub fn signature_bytes(
        zkp_bundle_bcs: &[u8],
        user_signature: &SimpleSignature,
        second_signature: &ZkLoginSecondSignature,
    ) -> Vec<u8> {
        #[derive(serde_derive::Serialize)]
        enum Wire<'a> {
            V2(&'a [u8], &'a SimpleSignature, &'a ZkLoginSecondSignature),
        }
        let mut bytes = vec![crate::SignatureScheme::VersionedZkLogin.to_u8()];
        bcs::serialize_into(
            &mut bytes,
            &Wire::V2(zkp_bundle_bcs, user_signature, second_signature),
        )
        .expect("versioned zkLogin authenticator serializes");
        bytes
    }

    /// Decode a complete, flagged versioned zkLogin signature.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, bcs::Error> {
        if bytes.first() != Some(&crate::SignatureScheme::VersionedZkLogin.to_u8()) {
            return Err(serde::de::Error::custom("invalid versioned zkLogin flag"));
        }
        let raw: v2_serialization::RawVersionedAuthenticator = bcs::from_bytes(&bytes[1..])?;
        Ok(raw.into())
    }
}

/// Address commitment byte. RPC enum values are mapped separately.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
#[repr(u8)]
pub enum ZkLoginSecondSignatureKind {
    None = 0,
    EnokiEnclave = 1,
}

/// Versioned public identity used by multisig committees.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub enum VersionedZkLoginPublicIdentifier {
    V2(ZkLoginPublicIdentifierV2),
}

/// Public fields committed to by a V2 address.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct ZkLoginPublicIdentifierV2 {
    #[cfg_attr(
        feature = "serde",
        serde(deserialize_with = "ZkLoginPublicIdentifierV2::deserialize_issuer")
    )]
    #[cfg_attr(feature = "proptest", strategy("[a-z]{1,32}"))]
    iss: String,
    #[cfg_attr(feature = "serde", serde(with = "v2_serialization::hex0x_bytes"))]
    pub address_seed_sha256: [u8; 32],
    pub second_signature_kind: ZkLoginSecondSignatureKind,
}

impl ZkLoginPublicIdentifierV2 {
    /// Construct an identity whose issuer fits in the circuit and one-byte address length.
    pub fn new(
        iss: String,
        address_seed_sha256: [u8; 32],
        second_signature_kind: ZkLoginSecondSignatureKind,
    ) -> Option<Self> {
        if iss.is_empty() || iss.len() > 174 {
            return None;
        }
        Some(Self {
            iss,
            address_seed_sha256,
            second_signature_kind,
        })
    }

    /// Return the decoded issuer used in the address.
    pub fn iss(&self) -> &str {
        &self.iss
    }

    /// Enforce issuer bounds on committee deserialization too.
    #[cfg(feature = "serde")]
    fn deserialize_issuer<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
        let iss = <String as serde::Deserialize>::deserialize(d)?;
        if iss.is_empty() || iss.len() > 174 {
            return Err(serde::de::Error::custom("invalid V2 issuer"));
        }
        Ok(iss)
    }
}

impl ZkLoginWithEnclave {
    /// Derive public metadata from the proof inputs and selected signer mode.
    pub fn public_identifier(&self) -> ZkLoginPublicIdentifierV2 {
        ZkLoginPublicIdentifierV2 {
            iss: self.inputs.issuer.clone(),
            address_seed_sha256: self.inputs.address_seed_sha256,
            second_signature_kind: match self.second_signature {
                ZkLoginSecondSignature::None => ZkLoginSecondSignatureKind::None,
                ZkLoginSecondSignature::EnokiEnclave(_) => ZkLoginSecondSignatureKind::EnokiEnclave,
            },
        }
    }
}

impl VersionedZkLoginAuthenticator {
    /// Derive the committee member identifier for this authenticator.
    pub fn public_identifier(&self) -> VersionedZkLoginPublicIdentifier {
        match self {
            Self::V2(v) => VersionedZkLoginPublicIdentifier::V2(v.public_identifier()),
        }
    }
}

/// The V2 proof, its ephemeral user signature, and the second signer.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct ZkLoginWithEnclave {
    pub inputs: ZkLoginInputsV2,
    pub user_signature: SimpleSignature,
    pub second_signature: ZkLoginSecondSignature,
}

/// The second signer selected by the V2 address.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub enum ZkLoginSecondSignature {
    /// No second signer. The address commits to 0x00.
    None,
    /// Signature from a registered Enoki enclave key. The address commits to 0x01.
    EnokiEnclave(VersionedEnclaveSignature),
}

/// Versioned enclave signature carried by a zkLogin V2 authenticator.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub enum VersionedEnclaveSignature {
    /// 0x00 || index || bcs(IndexedSignature).
    EnclaveSignatureV0 { index: u8, sig: IndexedSignature },
}

/// Signature scheme selected by the guardian key at an index.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub enum IndexedSignature {
    /// BCS variant 0x00, followed by a 96-byte P-384 signature.
    P384 { sig: Secp384r1Signature },
    /// BCS variant 0x01, followed by a 3309-byte ML-DSA-65 signature.
    MLDSA { sig: Box<crate::MlDsa65Signature> },
}

impl VersionedEnclaveSignature {
    /// Parse the guardian's unchanged `/sign` output: version || index || scheme || signature.
    pub fn from_guardian_bytes(bytes: &[u8]) -> Result<Self, InvalidZkLoginAuthenticatorError> {
        let [version, index, flag, raw_signature @ ..] = bytes else {
            return Err(InvalidZkLoginAuthenticatorError::new(
                "short guardian signature",
            ));
        };
        if *version != ZkLoginGuardianStatement::VERSION {
            return Err(InvalidZkLoginAuthenticatorError::new(
                "unknown guardian signature version",
            ));
        }
        let sig = match *flag {
            0x00 => IndexedSignature::P384 {
                sig: Secp384r1Signature::from_bytes(raw_signature).map_err(|_| {
                    InvalidZkLoginAuthenticatorError::new("invalid P-384 signature")
                })?,
            },
            0x01 => IndexedSignature::MLDSA {
                sig: crate::MlDsa65Signature::from_bytes(raw_signature)
                    .map(Box::new)
                    .map_err(|_| {
                        InvalidZkLoginAuthenticatorError::new("invalid ML-DSA-65 signature")
                    })?,
            },
            _ => {
                return Err(InvalidZkLoginAuthenticatorError::new(
                    "unsupported guardian signature scheme",
                ));
            }
        };
        Ok(Self::EnclaveSignatureV0 { index: *index, sig })
    }

    /// Return the guardian's `/sign` output, which matches this value's BCS bytes.
    pub fn to_guardian_bytes(&self) -> Vec<u8> {
        let Self::EnclaveSignatureV0 { index, sig } = self;
        let (scheme, raw_signature) = match sig {
            IndexedSignature::P384 { sig } => (0x00, sig.as_bytes()),
            IndexedSignature::MLDSA { sig } => (0x01, sig.as_bytes()),
        };
        let mut bytes = vec![ZkLoginGuardianStatement::VERSION, *index, scheme];
        bytes.extend_from_slice(raw_signature);
        bytes
    }

    pub fn key_index(&self) -> u8 {
        let Self::EnclaveSignatureV0 { index, .. } = self;
        *index
    }
}

/// Canonical statement signed by a zkLogin guardian enclave (`VERSION || bcs(statement)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde_derive::Serialize))]
pub struct ZkLoginGuardianStatement<'a> {
    pub eph_pk_hash: [u8; 32],
    pub max_epoch: EpochId,
    pub address_seed: [u8; 32],
    pub iss: &'a str,
    pub modulus: &'a [u8],
}

impl ZkLoginGuardianStatement<'_> {
    /// Current version prefix of the signed guardian statement.
    pub const VERSION: u8 = 0;

    /// Serialize as `VERSION || bcs(statement)`.
    #[cfg(feature = "serde")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
    pub fn to_bytes(&self) -> Result<Vec<u8>, bcs::Error> {
        let mut message = vec![Self::VERSION];
        bcs::serialize_into(&mut message, self)?;
        Ok(message)
    }
}

/// V2 inputs returned by the prover, before attaching an optional second signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZkLoginInputsV2 {
    zkp_bundle_bcs: Vec<u8>,
    max_epoch: EpochId,
    ext_iss_ascii: String,
    header_json: String,
    address_seed_sha256: [u8; 32],
    issuer: String,
    kid: String,
}

impl ZkLoginInputsV2 {
    const PROOF_LENGTH: usize = 128;

    /// Create a V2 bundle from decoded inputs.
    #[cfg(feature = "serde")]
    pub fn new(
        compressed_proof: [u8; Self::PROOF_LENGTH],
        ext_iss_ascii: String,
        header_json: String,
        address_seed_sha256: [u8; 32],
        max_epoch: EpochId,
    ) -> Result<Self, InvalidZkLoginAuthenticatorError> {
        let bundle = v2_serialization::Bundle::V2 {
            compressed_proof,
            ext_iss_ascii,
            header_json,
            address_seed_sha256,
            max_epoch,
        };
        let bytes = bcs::to_bytes(&bundle)
            .map_err(|_| InvalidZkLoginAuthenticatorError::new("invalid zkLogin bundle"))?;
        Self::from_zkp_bundle_bcs(bytes)
    }

    /// Decode a supported bundle for verification or address derivation.
    /// Wallets can forward other bundles via VersionedZkLoginAuthenticator::signature_bytes.
    #[cfg(feature = "serde")]
    pub fn from_zkp_bundle_bcs(
        zkp_bundle_bcs: Vec<u8>,
    ) -> Result<Self, InvalidZkLoginAuthenticatorError> {
        let v2_serialization::Bundle::V2 {
            compressed_proof: _,
            ext_iss_ascii,
            header_json,
            address_seed_sha256,
            max_epoch,
        } = bcs::from_bytes(&zkp_bundle_bcs).map_err(|_| {
            InvalidZkLoginAuthenticatorError::new("invalid or unsupported zkLogin bundle")
        })?;
        #[derive(serde_derive::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct IssuerClaim {
            iss: String,
        }
        // The circuit bounds the unpadded base64url encoding of the original JSON.
        if base64ct::Base64UrlUnpadded::encoded_len(header_json.as_bytes()) > 317
            || !header_json
                .trim_start_matches([' ', '\t', '\r', '\n'])
                .starts_with('{')
        {
            return Err(InvalidZkLoginAuthenticatorError::new("invalid V2 header"));
        }
        if ext_iss_ascii.len() > 174
            || !ext_iss_ascii.is_ascii()
            || !ext_iss_ascii.starts_with("\"iss\"")
        {
            return Err(InvalidZkLoginAuthenticatorError::new(
                "invalid V2 issuer claim",
            ));
        }
        let body = ext_iss_ascii
            .strip_suffix(',')
            .or_else(|| ext_iss_ascii.strip_suffix('}'))
            .ok_or_else(|| InvalidZkLoginAuthenticatorError::new("invalid V2 issuer claim"))?;
        let claim: IssuerClaim = serde_json::from_str(&format!("{{{body}}}"))
            .map_err(|_| InvalidZkLoginAuthenticatorError::new("invalid V2 issuer claim"))?;
        if claim.iss.is_empty() {
            return Err(InvalidZkLoginAuthenticatorError::new("empty V2 issuer"));
        }
        let header = JwtHeader::from_json(header_json.as_bytes())?;
        Ok(Self {
            zkp_bundle_bcs,
            max_epoch,
            ext_iss_ascii,
            header_json,
            address_seed_sha256,
            issuer: claim.iss,
            kid: header.kid,
        })
    }

    /// Unmodified BCS bytes from the prover, including the bundle variant.
    pub fn zkp_bundle_bcs(&self) -> &[u8] {
        &self.zkp_bundle_bcs
    }

    pub fn max_epoch(&self) -> EpochId {
        self.max_epoch
    }

    /// The V2 variant contains a fixed-size proof immediately after its variant index.
    pub fn compressed_proof(&self) -> &[u8] {
        &self.zkp_bundle_bcs[1..1 + Self::PROOF_LENGTH]
    }

    pub fn ext_iss_ascii(&self) -> &str {
        &self.ext_iss_ascii
    }

    pub fn header_json(&self) -> &str {
        &self.header_json
    }

    pub fn address_seed_sha256(&self) -> &[u8; 32] {
        &self.address_seed_sha256
    }

    /// Normalize Microsoft tenant issuers only for key lookup, as in fastcrypto.
    pub fn jwk_id(&self) -> JwkId {
        let iss = if self
            .issuer
            .starts_with("https://login.microsoftonline.com/")
            && self.issuer.ends_with("/v2.0")
        {
            "https://login.microsoftonline.com/v2.0".to_owned()
        } else {
            self.issuer.clone()
        };
        JwkId {
            iss,
            kid: self.kid.clone(),
        }
    }

    pub fn iss(&self) -> &str {
        &self.issuer
    }
}

#[cfg(feature = "proptest")]
impl proptest::arbitrary::Arbitrary for ZkLoginInputsV2 {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;

    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        (
            any::<[u8; 128]>(),
            any::<u64>(),
            "[a-z]{1,32}",
            "[a-z0-9]{1,16}",
            any::<[u8; 32]>(),
        )
            .prop_map(
                |(compressed_proof, max_epoch, iss, kid, address_seed_sha256)| {
                    Self::new(
                        compressed_proof,
                        format!("\"iss\":\"https://{iss}.example\","),
                        format!("{{\"alg\":\"RS256\",\"kid\":\"{kid}\"}}"),
                        address_seed_sha256,
                        max_epoch,
                    )
                    .unwrap()
                },
            )
            .boxed()
    }
}

#[cfg(feature = "serde")]
mod v2_serialization {
    use std::fmt::Write;

    use super::*;
    use serde::Deserialize;
    use serde::Deserializer;
    use serde::Serialize;
    use serde::Serializer;
    use serde_with::DeserializeAs;

    fn serialize_hex0x<S: Serializer>(value: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        let mut hex = String::with_capacity(2 + 2 * value.len());
        hex.push_str("0x");
        for byte in value {
            write!(hex, "{byte:02x}").expect("writing to a string cannot fail");
        }
        serializer.serialize_str(&hex)
    }

    pub(super) mod hex0x_bytes {
        use super::*;

        pub fn serialize<T: AsRef<[u8]> + Serialize, S: Serializer>(
            value: &T,
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            if serializer.is_human_readable() {
                serialize_hex0x(value.as_ref(), serializer)
            } else {
                value.serialize(serializer)
            }
        }

        pub fn deserialize<'de, T, D: Deserializer<'de>>(deserializer: D) -> Result<T, D::Error>
        where
            T: Deserialize<'de> + TryFrom<Vec<u8>>,
        {
            if !deserializer.is_human_readable() {
                return T::deserialize(deserializer);
            }
            let hex = String::deserialize(deserializer)?;
            let digits = hex.strip_prefix("0x").unwrap_or(&hex);
            let (pairs, rest) = digits.as_bytes().as_chunks::<2>();
            if !rest.is_empty() || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(serde::de::Error::custom("invalid hex bytes"));
            }
            let mut bytes = Vec::with_capacity(pairs.len());
            for pair in pairs {
                let pair = std::str::from_utf8(pair).map_err(serde::de::Error::custom)?;
                bytes.push(u8::from_str_radix(pair, 16).map_err(serde::de::Error::custom)?);
            }
            T::try_from(bytes).map_err(|_| serde::de::Error::custom("invalid hex byte length"))
        }
    }

    // Mirrors fastcrypto's VersionedZkLoginInputs. The variant identifies the entire bundle.
    #[derive(Serialize, Deserialize)]
    pub(super) enum Bundle {
        V2 {
            #[serde(
                with = "::serde_with::As::<[::serde_with::Same; ZkLoginInputsV2::PROOF_LENGTH]>"
            )]
            compressed_proof: [u8; ZkLoginInputsV2::PROOF_LENGTH],
            ext_iss_ascii: String,
            header_json: String,
            address_seed_sha256: [u8; 32],
            max_epoch: EpochId,
        },
    }

    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct ProverResponse {
        #[serde(with = "crate::_serde::ReadableBase64Encoded")]
        zkp_bundle_bcs: Vec<u8>,
    }

    impl Serialize for ZkLoginInputsV2 {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            if !serializer.is_human_readable() {
                return serializer.serialize_bytes(&self.zkp_bundle_bcs);
            }
            ProverResponse {
                zkp_bundle_bcs: self.zkp_bundle_bcs.clone(),
            }
            .serialize(serializer)
        }
    }

    impl<'de> Deserialize<'de> for ZkLoginInputsV2 {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let zkp_bundle_bcs = if !deserializer.is_human_readable() {
                serde_with::Bytes::deserialize_as(deserializer)?
            } else {
                ProverResponse::deserialize(deserializer)?.zkp_bundle_bcs
            };
            Self::from_zkp_bundle_bcs(zkp_bundle_bcs).map_err(serde::de::Error::custom)
        }
    }

    #[derive(Serialize)]
    pub(super) enum RawVersionedAuthenticatorRef<'a> {
        V2(&'a ZkLoginWithEnclave),
    }

    impl<'a> From<&'a VersionedZkLoginAuthenticator> for RawVersionedAuthenticatorRef<'a> {
        fn from(value: &'a VersionedZkLoginAuthenticator) -> Self {
            match value {
                VersionedZkLoginAuthenticator::V2(v2) => Self::V2(v2),
            }
        }
    }

    #[derive(Deserialize)]
    pub(super) enum RawVersionedAuthenticator {
        V2(ZkLoginWithEnclave),
    }

    impl From<RawVersionedAuthenticator> for VersionedZkLoginAuthenticator {
        fn from(value: RawVersionedAuthenticator) -> Self {
            match value {
                RawVersionedAuthenticator::V2(v2) => Self::V2(v2),
            }
        }
    }

    impl Serialize for VersionedZkLoginAuthenticator {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            if serializer.is_human_readable() {
                RawVersionedAuthenticatorRef::from(self).serialize(serializer)
            } else {
                let bytes = self.to_bytes();
                serializer.serialize_bytes(&bytes)
            }
        }
    }

    impl<'de> Deserialize<'de> for VersionedZkLoginAuthenticator {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            if deserializer.is_human_readable() {
                RawVersionedAuthenticator::deserialize(deserializer).map(Into::into)
            } else {
                let bytes: std::borrow::Cow<'de, [u8]> =
                    serde_with::Bytes::deserialize_as(deserializer)?;
                Self::from_bytes(&bytes).map_err(serde::de::Error::custom)
            }
        }
    }
}

#[cfg(all(test, feature = "serde"))]
mod test {
    use super::*;
    #[cfg(feature = "hash")]
    use crate::Ed25519PublicKey;
    #[cfg(feature = "hash")]
    use crate::Ed25519Signature;
    #[cfg(feature = "hash")]
    use crate::UserSignature;

    #[test]
    fn v2_rejects_invalid_headers() {
        for header in [
            r#"["RS256","key",null]"#,
            r#"{"alg":"none","kid":"key"}"#,
            r#"{"alg":"RS256"}"#,
            &" ".repeat(238),
        ] {
            assert!(
                ZkLoginInputsV2::new(
                    [0; 128],
                    r#""iss":"issuer","#.into(),
                    header.into(),
                    [0; 32],
                    10
                )
                .is_err()
            );
        }
    }

    #[test]
    fn v2_microsoft_key_lookup_preserves_address_issuer() {
        let inputs = ZkLoginInputsV2::new(
            [0; 128],
            r#""iss":"https://login.microsoftonline.com/tenant/v2.0","#.to_owned(),
            r#"{"alg":"RS256","kid":"id"}"#.to_owned(),
            [0; 32],
            10,
        )
        .unwrap();
        assert_eq!(
            inputs.iss(),
            "https://login.microsoftonline.com/tenant/v2.0"
        );
        assert_eq!(
            inputs.jwk_id().iss,
            "https://login.microsoftonline.com/v2.0"
        );
        assert_eq!(inputs.jwk_id().kid, "id");
    }

    #[cfg(feature = "hash")]
    #[test]
    fn versioned_authenticator_flag_and_second_signer_address() {
        let user_signature = SimpleSignature::Ed25519 {
            signature: Ed25519Signature::new([0; 64]),
            public_key: Ed25519PublicKey::new([0; 32]),
        };
        let inputs = ZkLoginInputsV2::new(
            [0; 128],
            "\"iss\":\"https://issuer.example\",".to_owned(),
            "{\"alg\":\"RS256\",\"kid\":\"key\"}".to_owned(),
            [0xab; 32],
            10,
        )
        .unwrap();
        let v2 = ZkLoginWithEnclave {
            inputs,
            user_signature,
            second_signature: ZkLoginSecondSignature::None,
        };
        // Wallets need no decoder to frame an unfamiliar bundle.
        let future = VersionedZkLoginAuthenticator::signature_bytes(
            &[0x7f, 1, 2],
            &v2.user_signature,
            &v2.second_signature,
        );
        assert_eq!(&future[..6], &[0x08, 0, 3, 0x7f, 1, 2]);
        let plain = UserSignature::VersionedZkLogin(Box::new(VersionedZkLoginAuthenticator::V2(
            v2.clone(),
        )));
        let bytes = plain.to_bytes();
        assert_eq!(&bytes[..2], &[0x08, 0x00]);
        assert_eq!(UserSignature::from_bytes(&bytes).unwrap(), plain);
        assert_eq!(
            plain.derive_address(),
            crate::Address::from_static(
                "0x2ab2497f4f487c3251b6c6b201feacc9721c6ec6f91723e9c8e9c6c3b963e681"
            )
        );

        let enclave_signature = VersionedEnclaveSignature::EnclaveSignatureV0 {
            index: 3,
            sig: IndexedSignature::P384 {
                sig: crate::Secp384r1Signature::new([7; 96]),
            },
        };
        let inner = bcs::to_bytes(&enclave_signature).unwrap();
        assert!(inner.starts_with(&[0, 3, 0]));
        assert_eq!(inner.len(), 99);
        assert_eq!(
            bcs::from_bytes::<VersionedEnclaveSignature>(&inner).unwrap(),
            enclave_signature
        );
        assert_eq!(
            enclave_signature.to_guardian_bytes(),
            [&[0, 3, 0x00][..], &[7; 96]].concat()
        );
        assert_eq!(
            VersionedEnclaveSignature::from_guardian_bytes(&enclave_signature.to_guardian_bytes())
                .unwrap(),
            enclave_signature
        );
        let mldsa = VersionedEnclaveSignature::EnclaveSignatureV0 {
            index: 4,
            sig: IndexedSignature::MLDSA {
                sig: Box::new(crate::MlDsa65Signature::new([5; 3309])),
            },
        };
        let mldsa_raw = mldsa.to_guardian_bytes();
        assert_eq!(&mldsa_raw[..3], &[0, 4, 0x01]);
        assert_eq!(
            VersionedEnclaveSignature::from_guardian_bytes(&mldsa_raw).unwrap(),
            mldsa
        );
        assert_eq!(&bcs::to_bytes(&mldsa).unwrap()[..3], &[0, 4, 1]);
        assert!(VersionedEnclaveSignature::from_guardian_bytes(&[2, 4, 0x00]).is_err());
        let second_signature = ZkLoginSecondSignature::EnokiEnclave(enclave_signature);
        assert_eq!(
            &bcs::to_bytes(&second_signature).unwrap()[1..],
            inner.as_slice()
        );
        let with_enclave = UserSignature::VersionedZkLogin(Box::new(
            VersionedZkLoginAuthenticator::V2(ZkLoginWithEnclave {
                second_signature,
                ..v2
            }),
        ));
        let bytes = with_enclave.to_bytes();
        assert!(bytes.ends_with(&[&[1, 0, 3, 0][..], &[7; 96]].concat()));
        let mut unknown = bytes.clone();
        let offset = unknown.len() - 100;
        unknown[offset] = 2;
        assert!(UserSignature::from_bytes(&unknown).is_err());
        let mut wrong_format = bytes.clone();
        let offset = wrong_format.len() - 99;
        wrong_format[offset] = 2;
        assert!(UserSignature::from_bytes(&wrong_format).is_err());
        let mut wrong_scheme = bytes.clone();
        let offset = wrong_scheme.len() - 97;
        wrong_scheme[offset] = 2;
        assert!(UserSignature::from_bytes(&wrong_scheme).is_err());
        assert!(UserSignature::from_bytes(&bytes[..bytes.len() - 1]).is_err());
        assert_eq!(UserSignature::from_bytes(&bytes).unwrap(), with_enclave);
        let json = serde_json::to_value(&with_enclave).unwrap();
        assert_eq!(
            serde_json::from_value::<UserSignature>(json).unwrap(),
            with_enclave
        );
        assert_eq!(
            with_enclave.derive_address(),
            crate::Address::from_static(
                "0xa4d443abc143bc74a82f4e3a5b043255c62a318ad65393dd7399d5fd46cb664f"
            )
        );

        let UserSignature::VersionedZkLogin(auth) = with_enclave else {
            unreachable!()
        };
        assert_eq!(
            auth.derive_address(),
            auth.public_identifier().derive_address()
        );
        assert_eq!(
            auth.public_identifier().scheme(),
            crate::SignatureScheme::VersionedZkLogin
        );
        let pub_id_json = serde_json::to_value(auth.public_identifier()).unwrap();
        assert!(
            pub_id_json["V2"]["address_seed_sha256"]
                .as_str()
                .unwrap()
                .starts_with("0x")
        );
        let key = crate::MultisigMemberPublicKey::VersionedZkLogin(auth.public_identifier());
        let committee = crate::MultisigCommittee::new(vec![crate::MultisigMember::new(key, 1)], 1);
        assert_eq!(
            committee.derive_address(),
            crate::Address::from_static(
                "0xd598ac074a87cb9783ac1d3b32ed0cbf7a60a57b6bfd718fb22d6f8a43483d37"
            )
        );
    }
}
