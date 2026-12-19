use super::SimpleSignature;
use crate::checkpoint::EpochId;
use crate::u256::U256;

/// A zklogin authenticator
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// zklogin-bcs = bytes             ; contents are defined by <zklogin-authenticator>
/// zklogin     = zklogin-flag
///               zklogin-inputs
///               u64               ; max epoch
///               simple-signature    
/// ```
///
/// Note: Due to historical reasons, signatures are serialized slightly different from the majority
/// of the types in Sui. In particular if a signature is ever embedded in another structure it
/// generally is serialized as `bytes` meaning it has a length prefix that defines the length of
/// the completely serialized signature.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct ZkLoginAuthenticator {
    /// Zklogin proof and inputs required to perform proof verification.
    pub inputs: ZkLoginInputs,

    /// Maximum epoch for which the proof is valid.
    pub max_epoch: EpochId,

    /// User signature with the pubkey attested to by the provided proof.
    pub signature: SimpleSignature,
}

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
        let mut bytes = vec![crate::SignatureScheme::VersionedZkLogin.to_u8()];
        bytes.extend(
            bcs::to_bytes(&v2_serialization::RawVersionedAuthenticatorRef::from(self))
                .expect("versioned zkLogin authenticator serializes"),
        );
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
    pub max_epoch: EpochId,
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
    EnokiEnclave(ZkLoginEnclaveSignature),
}

/// The BCS variant tag selects the entire enclave scheme, including how the key
/// is identified. A scheme without an index must use a new variant.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub enum ZkLoginEnclaveSignature {
    /// 0x00 || key_index || ECDSA P-384 signature (96 bytes, r || s).
    IndexedP384 {
        /// Slot in the on-chain guardian registry.
        key_index: u8,
        sig: crate::Secp384r1Signature,
    },
}

/// Trusted public key registered for a zkLogin enclave signer slot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ZkLoginEnclavePublicKey {
    Secp384r1(crate::Secp384r1PublicKey),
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
    pub const VERSION: u8 = 1;

    /// Serialize as `VERSION || bcs(statement)`.
    #[cfg(feature = "serde")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
    pub fn to_bytes(&self) -> Result<Vec<u8>, bcs::Error> {
        let mut message = vec![Self::VERSION];
        bcs::serialize_into(&mut message, self)?;
        Ok(message)
    }
}

impl ZkLoginEnclavePublicKey {
    /// Parse a flagged enclave public key (`flag || key`) stored in the on-chain guardian registry.
    pub fn from_flagged_bytes(bytes: &[u8]) -> Result<Self, InvalidZkLoginAuthenticatorError> {
        let Some((flag, key)) = bytes.split_first() else {
            return Err(InvalidZkLoginAuthenticatorError::new("empty enclave key"));
        };
        let scheme = crate::SignatureScheme::from_byte(*flag)
            .map_err(|_| InvalidZkLoginAuthenticatorError::new("unknown enclave key scheme"))?;
        match scheme {
            crate::SignatureScheme::Secp384r1 => crate::Secp384r1PublicKey::from_bytes(key)
                .map(Self::Secp384r1)
                .map_err(|_| InvalidZkLoginAuthenticatorError::new("invalid P-384 enclave key")),
            _ => Err(InvalidZkLoginAuthenticatorError::new(
                "unsupported enclave key scheme",
            )),
        }
    }
}

impl From<crate::Secp384r1PublicKey> for ZkLoginEnclavePublicKey {
    fn from(key: crate::Secp384r1PublicKey) -> Self {
        Self::Secp384r1(key)
    }
}

/// V2 inputs returned by the prover, before attaching an optional second signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZkLoginInputsV2 {
    compressed_proof: [u8; 128],
    ext_iss_ascii: String,
    header_json: String,
    address_seed_sha256: [u8; 32],
    issuer: String,
    kid: String,
}

impl ZkLoginInputsV2 {
    #[cfg(feature = "serde")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
    pub fn new(
        compressed_proof: [u8; 128],
        ext_iss_ascii: String,
        header_json: String,
        address_seed_sha256: [u8; 32],
    ) -> Result<Self, InvalidZkLoginAuthenticatorError> {
        #[derive(serde_derive::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct IssuerClaim {
            iss: String,
        }
        use base64ct::Encoding;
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
            compressed_proof,
            ext_iss_ascii,
            header_json,
            address_seed_sha256,
            issuer: claim.iss,
            kid: header.kid,
        })
    }

    pub fn compressed_proof(&self) -> &[u8; 128] {
        &self.compressed_proof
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
        use proptest::prelude::*;
        (
            proptest::collection::vec(any::<u8>(), 128),
            "[a-z]{1,32}",
            "[a-z0-9]{1,16}",
            any::<[u8; 32]>(),
        )
            .prop_map(|(proof, iss, kid, address_seed_sha256)| {
                let compressed_proof: [u8; 128] = proof.try_into().unwrap();
                Self::new(
                    compressed_proof,
                    format!("\"iss\":\"https://{iss}.example\","),
                    format!("{{\"alg\":\"RS256\",\"kid\":\"{kid}\"}}"),
                    address_seed_sha256,
                )
                .unwrap()
            })
            .boxed()
    }
}

#[cfg(feature = "serde")]
mod v2_serialization {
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
            use std::fmt::Write;
            write!(hex, "{byte:02x}").expect("writing to a string cannot fail");
        }
        serializer.serialize_str(&hex)
    }

    fn deserialize_hex0x<'de, const N: usize, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<[u8; N], D::Error> {
        let hex = String::deserialize(deserializer)?;
        let digits = hex.strip_prefix("0x").unwrap_or(&hex);
        if digits.len() != 2 * N || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(serde::de::Error::custom("invalid hex byte length"));
        }
        let mut bytes = [0; N];
        let (pairs, _) = digits.as_bytes().as_chunks::<2>();
        for (byte, pair) in bytes.iter_mut().zip(pairs) {
            let pair = std::str::from_utf8(pair).map_err(serde::de::Error::custom)?;
            *byte = u8::from_str_radix(pair, 16).map_err(serde::de::Error::custom)?;
        }
        Ok(bytes)
    }

    pub(super) mod hex0x_bytes {
        use super::*;

        pub fn serialize<const N: usize, S: Serializer>(
            value: &[u8; N],
            serializer: S,
        ) -> Result<S::Ok, S::Error> {
            if serializer.is_human_readable() {
                serialize_hex0x(value, serializer)
            } else {
                use serde::ser::SerializeTuple;
                let mut tuple = serializer.serialize_tuple(N)?;
                for byte in value {
                    tuple.serialize_element(byte)?;
                }
                tuple.end()
            }
        }

        pub fn deserialize<'de, const N: usize, D: Deserializer<'de>>(
            deserializer: D,
        ) -> Result<[u8; N], D::Error> {
            if deserializer.is_human_readable() {
                deserialize_hex0x(deserializer)
            } else {
                struct ArrayVisitor<const N: usize>;
                impl<'de, const N: usize> serde::de::Visitor<'de> for ArrayVisitor<N> {
                    type Value = [u8; N];

                    fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(f, "a {N}-byte array")
                    }

                    fn visit_seq<A: serde::de::SeqAccess<'de>>(
                        self,
                        mut seq: A,
                    ) -> Result<Self::Value, A::Error> {
                        let mut bytes = [0u8; N];
                        for (i, slot) in bytes.iter_mut().enumerate() {
                            *slot = seq
                                .next_element()?
                                .ok_or_else(|| serde::de::Error::invalid_length(i, &self))?;
                        }
                        Ok(bytes)
                    }
                }
                deserializer.deserialize_tuple(N, ArrayVisitor::<N>)
            }
        }
    }

    #[derive(Serialize, Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct InputsV2 {
        #[serde(with = "hex0x_bytes")]
        compressed_proof: [u8; 128],
        ext_iss_ascii: String,
        header_json: String,
        #[serde(with = "hex0x_bytes")]
        address_seed_sha256: [u8; 32],
    }

    impl Serialize for ZkLoginInputsV2 {
        fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
            InputsV2 {
                compressed_proof: self.compressed_proof,
                ext_iss_ascii: self.ext_iss_ascii.clone(),
                header_json: self.header_json.clone(),
                address_seed_sha256: self.address_seed_sha256,
            }
            .serialize(serializer)
        }
    }

    impl<'de> Deserialize<'de> for ZkLoginInputsV2 {
        fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let inputs = InputsV2::deserialize(deserializer)?;
            Self::new(
                inputs.compressed_proof,
                inputs.ext_iss_ascii,
                inputs.header_json,
                inputs.address_seed_sha256,
            )
            .map_err(serde::de::Error::custom)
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

/// A zklogin groth16 proof and the required inputs to perform proof verification.
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// zklogin-inputs = zklogin-proof
///                  zklogin-claim
///                  string              ; base64url-unpadded encoded JwtHeader
///                  bn254-field-element ; address_seed
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZkLoginInputs {
    proof_points: ZkLoginProof,
    iss_base64_details: ZkLoginClaim,
    header_base64: String,

    jwt_header: JwtHeader,
    jwk_id: JwkId,
    public_identifier: ZkLoginPublicIdentifier,
}

impl ZkLoginInputs {
    #[cfg(feature = "serde")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
    pub fn new(
        proof_points: ZkLoginProof,
        iss_base64_details: ZkLoginClaim,
        header_base64: String,
        address_seed: Bn254FieldElement,
    ) -> Result<Self, InvalidZkLoginAuthenticatorError> {
        let iss = {
            const ISS: &str = "iss";

            let iss = iss_base64_details.verify_extended_claim(ISS)?;

            if iss.len() > 255 {
                return Err(InvalidZkLoginAuthenticatorError::new(
                    "invalid iss: too long",
                ));
            }
            iss
        };

        let jwt_header = JwtHeader::from_base64(&header_base64)?;
        let jwk_id = JwkId {
            iss: iss.clone(),
            kid: jwt_header.kid.clone(),
        };

        let public_identifier = ZkLoginPublicIdentifier { iss, address_seed };

        Ok(Self {
            proof_points,
            iss_base64_details,
            header_base64,
            jwt_header,
            jwk_id,
            public_identifier,
        })
    }

    pub fn proof_points(&self) -> &ZkLoginProof {
        &self.proof_points
    }

    pub fn iss_base64_details(&self) -> &ZkLoginClaim {
        &self.iss_base64_details
    }

    pub fn header_base64(&self) -> &str {
        &self.header_base64
    }

    pub fn address_seed(&self) -> &Bn254FieldElement {
        &self.public_identifier.address_seed
    }

    pub fn jwk_id(&self) -> &JwkId {
        &self.jwk_id
    }

    pub fn iss(&self) -> &str {
        &self.public_identifier.iss
    }

    pub fn public_identifier(&self) -> &ZkLoginPublicIdentifier {
        &self.public_identifier
    }
}

#[cfg(feature = "proptest")]
impl proptest::arbitrary::Arbitrary for ZkLoginInputs {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;

    fn arbitrary_with(_args: Self::Parameters) -> Self::Strategy {
        use proptest::prelude::*;

        (any::<ZkLoginProof>(), any::<Bn254FieldElement>())
            .prop_map(|(proof_points, address_seed)| {
                //TODO implement Arbitrary for real for ZkLoginClaim and header_base64 values
                let iss_base64_details = ZkLoginClaim {
                    value: "wiaXNzIjoiaHR0cHM6Ly9pZC50d2l0Y2gudHYvb2F1dGgyIiw".to_owned(),
                    index_mod_4: 2,
                };
                let header_base64 = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6IjEifQ".to_owned();
                Self::new(
                    proof_points,
                    iss_base64_details,
                    header_base64,
                    address_seed,
                )
                .unwrap()
            })
            .boxed()
    }
}

/// A claim of the iss in a zklogin proof
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// zklogin-claim = string u8
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct ZkLoginClaim {
    pub value: String,
    pub index_mod_4: u8,
}

#[derive(Debug)]
pub struct InvalidZkLoginAuthenticatorError(String);

impl InvalidZkLoginAuthenticatorError {
    fn new<T: Into<String>>(err: T) -> Self {
        Self(err.into())
    }
}

impl std::fmt::Display for InvalidZkLoginAuthenticatorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid zklogin claim: {}", self.0)
    }
}

impl std::error::Error for InvalidZkLoginAuthenticatorError {}

#[cfg(feature = "serde")]
#[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
impl ZkLoginClaim {
    /// Base64-decode `value` at its `index_mod_4` offset within the JWT payload, yielding
    /// the decoded extended claim string (e.g. `"iss":"https://accounts.google.com",`).
    pub fn decoded_extended_claim(&self) -> Result<String, InvalidZkLoginAuthenticatorError> {
        decode_base64_url(&self.value, &self.index_mod_4)
    }

    fn verify_extended_claim(
        &self,
        expected_key: &str,
    ) -> Result<String, InvalidZkLoginAuthenticatorError> {
        let extended_claim = self.decoded_extended_claim()?;

        // Last character of each extracted_claim must be '}' or ','
        if !(extended_claim.ends_with('}') || extended_claim.ends_with(',')) {
            return Err(InvalidZkLoginAuthenticatorError::new(
                "Invalid extended claim",
            ));
        }

        let json_str = format!("{{{}}}", &extended_claim[..extended_claim.len() - 1]);

        serde_json::from_str::<serde_json::Value>(&json_str)
            .map_err(|e| InvalidZkLoginAuthenticatorError::new(e.to_string()))?
            .as_object_mut()
            .and_then(|o| o.get_mut(expected_key))
            .map(serde_json::Value::take)
            .and_then(|v| match v {
                serde_json::Value::String(s) => Some(s),
                _ => None,
            })
            .ok_or_else(|| InvalidZkLoginAuthenticatorError::new("invalid extended claim"))
    }
}

#[cfg(feature = "serde")]
/// Map a base64 string to a bit array by taking each char's index and convert it to binary form with one bit per u8
/// element in the output. Returns InvalidZkLoginClaimError if one of the characters is not in the base64 charset.
fn base64_to_bitarray(input: &str) -> Result<Vec<u8>, InvalidZkLoginAuthenticatorError> {
    use itertools::Itertools;

    const BASE64_URL_CHARSET: &str =
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

    input
        .chars()
        .map(|c| {
            BASE64_URL_CHARSET
                .find(c)
                .map(|index| index as u8)
                .map(|index| (0..6).rev().map(move |i| (index >> i) & 1))
                .ok_or_else(|| {
                    InvalidZkLoginAuthenticatorError::new("base64_to_bitarry invalid input")
                })
        })
        .flatten_ok()
        .collect()
}

#[cfg(feature = "serde")]
/// Convert a bitarray (each bit is represented by a u8) to a byte array by taking each 8 bits as a
/// byte in big-endian format.
fn bitarray_to_bytearray(bits: &[u8]) -> Result<Vec<u8>, InvalidZkLoginAuthenticatorError> {
    #[expect(clippy::manual_is_multiple_of)]
    if bits.len() % 8 != 0 {
        return Err(InvalidZkLoginAuthenticatorError::new(
            "bitarray_to_bytearray invalid input",
        ));
    }
    Ok(bits
        .chunks(8)
        .map(|chunk| {
            let mut byte = 0u8;
            for (i, bit) in chunk.iter().rev().enumerate() {
                byte |= bit << i;
            }
            byte
        })
        .collect())
}

#[cfg(feature = "serde")]
/// Parse the base64 string, add paddings based on offset, and convert to a bytearray.
fn decode_base64_url(
    s: &str,
    index_mod_4: &u8,
) -> Result<String, InvalidZkLoginAuthenticatorError> {
    if s.len() < 2 {
        return Err(InvalidZkLoginAuthenticatorError::new(
            "Base64 string smaller than 2",
        ));
    }
    let mut bits = base64_to_bitarray(s)?;
    match index_mod_4 {
        0 => {}
        1 => {
            bits.drain(..2);
        }
        2 => {
            bits.drain(..4);
        }
        _ => {
            return Err(InvalidZkLoginAuthenticatorError::new(
                "Invalid first_char_offset",
            ));
        }
    }

    // Compute the offset in `usize` so that an `s.len()` past
    // `u8::MAX` cannot wrap to a small value (or underflow when
    // combined with the `- 1`). The earlier match has already
    // narrowed `*index_mod_4` to `0..=2`, and `s.len() >= 2`,
    // so the unsigned subtraction never underflows here.
    let last_char_offset = (*index_mod_4 as usize + s.len() - 1) % 4;
    match last_char_offset {
        3 => {}
        2 => {
            bits.drain(bits.len() - 2..);
        }
        1 => {
            bits.drain(bits.len() - 4..);
        }
        _ => {
            return Err(InvalidZkLoginAuthenticatorError::new(
                "Invalid last_char_offset",
            ));
        }
    }

    if bits.len() % 8 != 0 {
        return Err(InvalidZkLoginAuthenticatorError::new("Invalid bits length"));
    }

    Ok(std::str::from_utf8(&bitarray_to_bytearray(&bits)?)
        .map_err(|_| InvalidZkLoginAuthenticatorError::new("Invalid UTF8 string"))?
        .to_owned())
}

/// Struct that represents a standard JWT header according to
/// https://openid.net/specs/openid-connect-core-1_0.html
#[derive(Debug, Clone, PartialEq, Eq)]
struct JwtHeader {
    alg: String,
    kid: String,
    typ: Option<String>,
}

impl JwtHeader {
    #[cfg(feature = "serde")]
    fn from_base64(s: &str) -> Result<Self, InvalidZkLoginAuthenticatorError> {
        use base64ct::Base64UrlUnpadded;
        use base64ct::Encoding;

        let header_bytes = Base64UrlUnpadded::decode_vec(s)
            .map_err(|e| InvalidZkLoginAuthenticatorError::new(format!("invalid base64: {e}")))?;
        Self::from_json(&header_bytes)
    }

    /// Parse the decoded JWT header shared by both zkLogin versions.
    #[cfg(feature = "serde")]
    fn from_json(header_bytes: &[u8]) -> Result<Self, InvalidZkLoginAuthenticatorError> {
        #[derive(serde_derive::Deserialize)]
        struct Header {
            alg: String,
            kid: String,
            #[serde(skip_serializing_if = "Option::is_none")]
            typ: Option<String>,
        }

        let Header { alg, kid, typ } = serde_json::from_slice(header_bytes)
            .map_err(|e| InvalidZkLoginAuthenticatorError::new(format!("invalid json: {e}")))?;
        if alg != "RS256" {
            return Err(InvalidZkLoginAuthenticatorError::new(
                "jwt alg must be RS256",
            ));
        }
        Ok(Self { alg, kid, typ })
    }
}

/// A zklogin groth16 proof
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// zklogin-proof = circom-g1 circom-g2 circom-g1
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct ZkLoginProof {
    pub a: CircomG1,
    pub b: CircomG2,
    pub c: CircomG1,
}

/// A G1 point
///
/// This represents the canonical decimal representation of the projective coordinates in Fq.
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// circom-g1 = %x03 3(bn254-field-element)
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct CircomG1(pub [Bn254FieldElement; 3]);

/// A G2 point
///
/// This represents the canonical decimal representation of the coefficients of the projective
/// coordinates in Fq2.
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// circom-g2 = %x03 3(%x02 2(bn254-field-element))
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct CircomG2(pub [[Bn254FieldElement; 2]; 3]);

/// Public Key equivalent for Zklogin authenticators
///
/// A `ZkLoginPublicIdentifier` is the equivalent of a public key for other account authenticators,
/// and contains the information required to derive the onchain account [`Address`] for a Zklogin
/// authenticator.
///
/// ## Note
///
/// Due to a historical bug that was introduced in the Sui Typescript SDK when the zklogin
/// authenticator was first introduced, there are now possibly two "valid" addresses for each
/// zklogin authenticator depending on the bit-pattern of the `address_seed` value.
///
/// The original bug incorrectly derived a zklogin's address by stripping any leading
/// zero-bytes that could have been present in the 32-byte length `address_seed` value prior to
/// hashing, leading to a different derived address. This incorrectly derived address was
/// presented to users of various wallets, leading them to sending funds to these addresses
/// that they couldn't access. Instead of letting these users lose any assets that were sent to
/// these addresses, the Sui network decided to change the protocol to allow for a zklogin
/// authenticator who's `address_seed` value had leading zero-bytes be authorized to sign for
/// both the addresses derived from both the unpadded and padded `address_seed` value.
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// zklogin-public-identifier-bcs = bytes ; where the contents are defined by
///                                       ; <zklogin-public-identifier>
///
/// zklogin-public-identifier = zklogin-public-identifier-iss
///                             address-seed
///
/// zklogin-public-identifier-unpadded = zklogin-public-identifier-iss
///                                      address-seed-unpadded
///
/// ; The iss, or issuer, is a utf8 string that is less than 255 bytes long
/// ; and is serialized with the iss's length in bytes as a u8 followed by
/// ; the bytes of the iss
/// zklogin-public-identifier-iss = u8 *255(OCTET)
///
/// ; A Bn254FieldElement serialized as a 32-byte big-endian value
/// address-seed = 32(OCTET)
///
/// ; A Bn254FieldElement serialized as a 32-byte big-endian value
/// ; with any leading zero bytes stripped
/// address-seed-unpadded = %x00 / %x01-ff *31(OCTET)
/// ```
///
/// [`Address`]: crate::Address
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct ZkLoginPublicIdentifier {
    iss: String,
    address_seed: Bn254FieldElement,
}

impl ZkLoginPublicIdentifier {
    pub fn new(iss: String, address_seed: Bn254FieldElement) -> Option<Self> {
        if iss.len() > 255 {
            None
        } else {
            Some(Self { iss, address_seed })
        }
    }

    pub fn iss(&self) -> &str {
        &self.iss
    }

    pub fn address_seed(&self) -> &Bn254FieldElement {
        &self.address_seed
    }
}

/// A JSON Web Key
///
/// Struct that contains info for a JWK. A list of them for different kids can
/// be retrieved from the JWK endpoint (e.g. <https://www.googleapis.com/oauth2/v3/certs>).
/// The JWK is used to verify the JWT token.
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// jwk = string string string string
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct Jwk {
    /// Key type parameter, <https://datatracker.ietf.org/doc/html/rfc7517#section-4.1>
    pub kty: String,

    /// RSA public exponent, <https://datatracker.ietf.org/doc/html/rfc7517#section-9.3>
    pub e: String,

    /// RSA modulus, <https://datatracker.ietf.org/doc/html/rfc7517#section-9.3>
    pub n: String,

    /// Algorithm parameter, <https://datatracker.ietf.org/doc/html/rfc7517#section-4.4>
    pub alg: String,
}

/// Key to uniquely identify a JWK
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// jwk-id = string string
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct JwkId {
    /// The issuer or identity of the OIDC provider.
    pub iss: String,

    /// A key id use to uniquely identify a key from an OIDC provider.
    pub kid: String,
}

/// A point on the BN254 elliptic curve.
///
/// This is a 32-byte, or 256-bit, value that is generally represented as radix10 when a
/// human-readable display format is needed, and is represented as a 32-byte big-endian value while
/// in memory.
///
/// # BCS
///
/// The BCS serialized form for this type is defined by the following ABNF:
///
/// ```text
/// bn254-field-element = *DIGIT ; which is then interpreted as a radix10 encoded 32-byte value
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
pub struct Bn254FieldElement([u8; 32]);

impl Bn254FieldElement {
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub const fn from_str_radix_10(s: &str) -> Result<Self, Bn254FieldElementParseError> {
        let u256 = match U256::from_str_radix(s, 10) {
            Ok(u256) => u256,
            Err(e) => return Err(Bn254FieldElementParseError(e)),
        };
        let be = u256.to_be();
        Ok(Self(*be.digits()))
    }

    pub fn unpadded(&self) -> &[u8] {
        let mut buf = self.0.as_slice();

        while !buf.is_empty() && buf[0] == 0 {
            buf = &buf[1..];
        }

        // If the value is '0' then just return a slice of length 1 of the final byte
        if buf.is_empty() { &self.0[31..] } else { buf }
    }

    pub fn padded(&self) -> &[u8] {
        &self.0
    }
}

impl std::fmt::Display for Bn254FieldElement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let u256 = U256::from_be(U256::from_digits(self.0));
        let radix10 = u256.to_str_radix(10);
        f.write_str(&radix10)
    }
}

#[derive(Debug)]
pub struct Bn254FieldElementParseError(crate::U256ParseError);

impl std::fmt::Display for Bn254FieldElementParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "unable to parse radix10 encoded value {}", self.0)
    }
}

impl std::error::Error for Bn254FieldElementParseError {}

impl std::str::FromStr for Bn254FieldElement {
    type Err = Bn254FieldElementParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let u256 = U256::from_str_radix(s, 10).map_err(Bn254FieldElementParseError)?;
        let be = u256.to_be();
        Ok(Self(*be.digits()))
    }
}

#[cfg(test)]
mod test {
    use super::Bn254FieldElement;
    use num_bigint::BigUint;
    use proptest::prelude::*;
    use std::str::FromStr;
    use test_strategy::proptest;

    #[cfg(feature = "serde")]
    #[test]
    fn v2_inputs_json_and_bcs_round_trip() {
        use super::ZkLoginInputsV2;
        // Captured prover-dev response from fastcrypto's 2048-bit RSA fixture.
        let mut json = serde_json::json!({
            "compressedProof": "0x6b083709b177adbb5b3cf54d03f1e538276fa7aa778090cf145b47e0d7ea84818cb62ffe0e254a560bd77a2d1d7552b284edbf1b57cdcb35e99d611180521b269a1bd9db4e0ce79102c88601a803937d05dac62656beebda37ddc3eeb4c5c58b8e7bf1dfb9fafab5be0780afd902d34881e217566227e085ede5912a9dbf3f92",
            "extIssAscii": "\"iss\":\"https://oauth.sui.io\",",
            "headerJson": "{\"kid\":\"sui-key-id\",\"typ\":\"JWT\",\"alg\":\"RS256\"}",
            "addressSeedSha256": "0x3cd10a230aa72aa85f76afba63785a46c33efc4db63f1ce4621d0e31f04616e7"
        });
        let inputs: ZkLoginInputsV2 = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(inputs.iss(), "https://oauth.sui.io");
        assert_eq!(serde_json::to_value(&inputs).unwrap(), json);

        let bytes = bcs::to_bytes(&inputs).unwrap();
        assert_eq!(
            bytes.len(),
            128 + 1 + inputs.ext_iss_ascii().len() + 1 + inputs.header_json().len() + 32
        );
        let decoded: ZkLoginInputsV2 = bcs::from_bytes(&bytes).unwrap();
        assert_eq!(decoded, inputs);
        for key in ["compressedProof", "addressSeedSha256"] {
            json[key] = json[key].as_str().unwrap()[2..].into();
        }
        assert_eq!(
            serde_json::from_value::<ZkLoginInputsV2>(json.clone()).unwrap(),
            inputs
        );
        for header in [
            r#"["RS256","key",null]"#,
            r#"{"alg":"none","kid":"key"}"#,
            r#"{"alg":"RS256"}"#,
        ] {
            json["headerJson"] = header.into();
            assert!(serde_json::from_value::<ZkLoginInputsV2>(json.clone()).is_err());
        }
        json["headerJson"] = format!("{:238}", inputs.header_json()).into();
        assert!(serde_json::from_value::<ZkLoginInputsV2>(json).is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn v2_microsoft_key_lookup_preserves_address_issuer() {
        let inputs = super::ZkLoginInputsV2::new(
            [0; 128],
            r#""iss":"https://login.microsoftonline.com/tenant/v2.0","#.to_owned(),
            r#"{"alg":"RS256","kid":"id"}"#.to_owned(),
            [0; 32],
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

    #[cfg(all(feature = "serde", feature = "hash"))]
    #[test]
    fn versioned_authenticator_flag_and_second_signer_address() {
        use super::*;
        use crate::Ed25519PublicKey;
        use crate::Ed25519Signature;
        use crate::UserSignature;
        let user_signature = SimpleSignature::Ed25519 {
            signature: Ed25519Signature::new([0; 64]),
            public_key: Ed25519PublicKey::new([0; 32]),
        };
        let inputs = ZkLoginInputsV2::new(
            [0; 128],
            "\"iss\":\"https://issuer.example\",".to_owned(),
            "{\"alg\":\"RS256\",\"kid\":\"key\"}".to_owned(),
            [0xab; 32],
        )
        .unwrap();
        let v2 = ZkLoginWithEnclave {
            inputs,
            max_epoch: 10,
            user_signature,
            second_signature: ZkLoginSecondSignature::None,
        };
        let plain = UserSignature::VersionedZkLogin(Box::new(VersionedZkLoginAuthenticator::V2(
            v2.clone(),
        )));
        let bytes = plain.to_bytes();
        assert_eq!(&bytes[..2], &[0x08, 0x00]);
        assert_eq!(UserSignature::from_bytes(&bytes).unwrap(), plain);
        assert_eq!(
            plain.derive_address(),
            crate::Address::from_static(
                "0x2b86244ba4e2775684a1e2079ff97010e8ca6c00d4cb8f196e1038265a370216"
            )
        );

        let with_enclave = UserSignature::VersionedZkLogin(Box::new(
            VersionedZkLoginAuthenticator::V2(ZkLoginWithEnclave {
                second_signature: ZkLoginSecondSignature::EnokiEnclave(
                    ZkLoginEnclaveSignature::IndexedP384 {
                        key_index: 3,
                        sig: crate::Secp384r1Signature::new([7; 96]),
                    },
                ),
                ..v2
            }),
        ));
        let bytes = with_enclave.to_bytes();
        assert!(bytes.ends_with(&[&[1, 0, 3][..], &[7; 96]].concat()));
        let mut unknown = bytes.clone();
        let flag = unknown.len() - 98;
        unknown[flag] = 2;
        assert!(UserSignature::from_bytes(&unknown).is_err());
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
                "0xa7911c166a7e71f2b740f037c3d9a6d37825b409e43a562ce2913b77cfa0c079"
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
                "0x6569d9adb35e0796e12b98893e6fc2ccbe5fa7ae5e1b235db5947ce1f1f572ec"
            )
        );
    }

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    #[test]
    fn unpadded_slice() {
        let seed = Bn254FieldElement([0; 32]);
        let zero: [u8; 1] = [0];
        assert_eq!(seed.unpadded(), zero.as_slice());

        let mut seed = Bn254FieldElement([1; 32]);
        seed.0[0] = 0;
        assert_eq!(seed.unpadded(), [1; 31].as_slice());
    }

    #[proptest]
    fn dont_crash_on_large_inputs(
        #[strategy(proptest::collection::vec(any::<u8>(), 33..1024))] bytes: Vec<u8>,
    ) {
        let big_int = BigUint::from_bytes_be(&bytes);
        let radix10 = big_int.to_str_radix(10);

        // doesn't crash
        let _ = Bn254FieldElement::from_str(&radix10);
    }

    #[proptest]
    fn valid_address_seeds(
        #[strategy(proptest::collection::vec(any::<u8>(), 1..=32))] bytes: Vec<u8>,
    ) {
        let big_int = BigUint::from_bytes_be(&bytes);
        let radix10 = big_int.to_str_radix(10);

        let seed = Bn254FieldElement::from_str(&radix10).unwrap();
        assert_eq!(radix10, seed.to_string());
        // Ensure unpadded doesn't crash
        seed.unpadded();
    }

    // Regression test: BCS deserialization used to call
    // `DisplayFromStr::deserialize_as` directly, which accepts any
    // radix10 string `bnum::U256::from_str_radix` would parse —
    // including encodings with leading zeros like `"007"`. Two
    // distinct BCS byte strings (`0x01 0x37` and `0x03 0x30 0x30 0x37`)
    // therefore decoded to the same `Bn254FieldElement`, breaking the
    // canonicality invariant that downstream signature deduplication
    // and digesting rely on. The deserializer must now reject any
    // encoding that does not round-trip through `Display`.
    #[cfg(feature = "serde")]
    #[test]
    fn bcs_rejects_non_canonical_radix10_encoding() {
        let canonical = bcs::to_bytes("7").unwrap();
        let leading_zero = bcs::to_bytes("007").unwrap();
        assert_ne!(canonical, leading_zero);

        let parsed: Bn254FieldElement = bcs::from_bytes(&canonical).unwrap();
        assert_eq!(parsed.to_string(), "7");

        let err = bcs::from_bytes::<Bn254FieldElement>(&leading_zero).unwrap_err();
        assert!(
            err.to_string().contains("non-canonical"),
            "unexpected error: {err}"
        );
    }

    // Regression test: `decode_base64_url` used to compute
    // `(index_mod_4 + s.len() as u8 - 1) % 4` in `u8`. With an
    // attacker-supplied JWT claim value of length 256 the cast
    // truncates `s.len()` to `0` and the subtraction underflows,
    // panicking under `debug_assertions`. The arithmetic must now use
    // `usize` so that the function returns a structured error rather
    // than crashing the caller.
    #[cfg(feature = "serde")]
    #[test]
    fn long_claim_value_does_not_panic_on_u8_overflow() {
        use super::ZkLoginClaim;

        let claim = ZkLoginClaim {
            value: "A".repeat(256),
            index_mod_4: 0,
        };
        assert!(claim.verify_extended_claim("iss").is_err());
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
mod serialization {
    use crate::SignatureScheme;

    use super::*;
    use serde::Deserialize;
    use serde::Deserializer;
    use serde::Serialize;
    use serde::Serializer;
    use serde_with::Bytes;
    use serde_with::DeserializeAs;
    use serde_with::SerializeAs;
    use std::borrow::Cow;

    // Serialized format is: iss_bytes_len || iss_bytes || padded_32_byte_address_seed.
    impl Serialize for ZkLoginPublicIdentifier {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            if serializer.is_human_readable() {
                #[derive(serde_derive::Serialize)]
                struct Readable<'a> {
                    iss: &'a str,
                    address_seed: &'a Bn254FieldElement,
                }
                let readable = Readable {
                    iss: &self.iss,
                    address_seed: &self.address_seed,
                };
                readable.serialize(serializer)
            } else {
                let mut buf = Vec::new();
                let iss_bytes = self.iss.as_bytes();
                buf.push(iss_bytes.len() as u8);
                buf.extend(iss_bytes);

                buf.extend(&self.address_seed.0);

                serializer.serialize_bytes(&buf)
            }
        }
    }

    impl<'de> Deserialize<'de> for ZkLoginPublicIdentifier {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            if deserializer.is_human_readable() {
                #[derive(serde_derive::Deserialize)]
                struct Readable {
                    iss: String,
                    address_seed: Bn254FieldElement,
                }

                let Readable { iss, address_seed } = Deserialize::deserialize(deserializer)?;
                Self::new(iss, address_seed)
                    .ok_or_else(|| serde::de::Error::custom("invalid zklogin public identifier"))
            } else {
                let bytes: Cow<'de, [u8]> = Bytes::deserialize_as(deserializer)?;
                let iss_len = *bytes
                    .first()
                    .ok_or_else(|| serde::de::Error::custom("invalid zklogin public identifier"))?;
                let iss_bytes = bytes
                    .get(1..(1 + iss_len as usize))
                    .ok_or_else(|| serde::de::Error::custom("invalid zklogin public identifier"))?;
                let iss = std::str::from_utf8(iss_bytes).map_err(serde::de::Error::custom)?;
                let address_seed_bytes = bytes
                    .get((1 + iss_len as usize)..)
                    .ok_or_else(|| serde::de::Error::custom("invalid zklogin public identifier"))?;

                let address_seed = <[u8; 32]>::try_from(address_seed_bytes)
                    .map_err(serde::de::Error::custom)
                    .map(Bn254FieldElement)?;

                Self::new(iss.into(), address_seed)
                    .ok_or_else(|| serde::de::Error::custom("invalid zklogin public identifier"))
            }
        }
    }

    #[derive(serde_derive::Serialize)]
    struct AuthenticatorRef<'a> {
        inputs: &'a ZkLoginInputs,
        max_epoch: EpochId,
        signature: &'a SimpleSignature,
    }

    #[derive(serde_derive::Deserialize)]
    struct Authenticator {
        inputs: ZkLoginInputs,
        max_epoch: EpochId,
        signature: SimpleSignature,
    }

    impl Serialize for ZkLoginAuthenticator {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            if serializer.is_human_readable() {
                let authenticator_ref = AuthenticatorRef {
                    inputs: &self.inputs,
                    max_epoch: self.max_epoch,
                    signature: &self.signature,
                };

                authenticator_ref.serialize(serializer)
            } else {
                let bytes = self.to_bytes();
                serializer.serialize_bytes(&bytes)
            }
        }
    }

    impl<'de> Deserialize<'de> for ZkLoginAuthenticator {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            if deserializer.is_human_readable() {
                let Authenticator {
                    inputs,
                    max_epoch,
                    signature,
                } = Authenticator::deserialize(deserializer)?;
                Ok(Self {
                    inputs,
                    max_epoch,
                    signature,
                })
            } else {
                let bytes: Cow<'de, [u8]> = Bytes::deserialize_as(deserializer)?;
                Self::from_serialized_bytes(bytes)
            }
        }
    }

    impl ZkLoginAuthenticator {
        pub(crate) fn to_bytes(&self) -> Vec<u8> {
            let authenticator_ref = AuthenticatorRef {
                inputs: &self.inputs,
                max_epoch: self.max_epoch,
                signature: &self.signature,
            };

            let mut buf = Vec::new();
            buf.push(SignatureScheme::ZkLogin as u8);

            bcs::serialize_into(&mut buf, &authenticator_ref).expect("serialization cannot fail");
            buf
        }

        pub(crate) fn from_serialized_bytes<T: AsRef<[u8]>, E: serde::de::Error>(
            bytes: T,
        ) -> Result<Self, E> {
            let bytes = bytes.as_ref();
            let flag = SignatureScheme::from_byte(
                *bytes
                    .first()
                    .ok_or_else(|| serde::de::Error::custom("missing signature scheme flag"))?,
            )
            .map_err(serde::de::Error::custom)?;
            if flag != SignatureScheme::ZkLogin {
                return Err(serde::de::Error::custom("invalid zklogin flag"));
            }
            let bcs_bytes = &bytes[1..];

            let Authenticator {
                inputs,
                max_epoch,
                signature,
            } = bcs::from_bytes(bcs_bytes).map_err(serde::de::Error::custom)?;
            Ok(Self {
                inputs,
                max_epoch,
                signature,
            })
        }
    }

    impl Serialize for ZkLoginInputs {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: Serializer,
        {
            #[derive(serde_derive::Serialize)]
            struct Inputs<'a> {
                proof_points: &'a ZkLoginProof,
                iss_base64_details: &'a ZkLoginClaim,
                header_base64: &'a str,
                address_seed: &'a Bn254FieldElement,
            }

            Inputs {
                proof_points: self.proof_points(),
                iss_base64_details: self.iss_base64_details(),
                header_base64: self.header_base64(),
                address_seed: self.address_seed(),
            }
            .serialize(serializer)
        }
    }

    impl<'de> Deserialize<'de> for ZkLoginInputs {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            #[derive(serde_derive::Deserialize)]
            struct Inputs {
                proof_points: ZkLoginProof,
                iss_base64_details: ZkLoginClaim,
                header_base64: String,
                address_seed: Bn254FieldElement,
            }

            let Inputs {
                proof_points,
                iss_base64_details,
                header_base64,
                address_seed,
            } = Inputs::deserialize(deserializer)?;
            Self::new(
                proof_points,
                iss_base64_details,
                header_base64,
                address_seed,
            )
            .map_err(serde::de::Error::custom)
        }
    }

    // AddressSeed's serialized format is as a radix10 encoded string
    impl Serialize for Bn254FieldElement {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer,
        {
            serde_with::DisplayFromStr::serialize_as(self, serializer)
        }
    }

    impl<'de> Deserialize<'de> for Bn254FieldElement {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            // `Display` strips any leading zeros from the radix10
            // encoding while `FromStr` (via `bnum::U256::from_str_radix`)
            // accepts them, so the bare `DisplayFromStr` round-trip is
            // not canonical: the BCS encodings of e.g. `"7"` and
            // `"007"` both parse to the same value but differ at the
            // byte level. Any consumer that keys signature dedup,
            // replay protection, or content digesting on the BCS
            // bytes of a `ZkLoginAuthenticator` (which embeds ten
            // `Bn254FieldElement`s) would treat such pairs as
            // distinct, so reject any encoding whose `Display`
            // round-trip differs from the input.
            let s: std::borrow::Cow<'de, str> = Deserialize::deserialize(deserializer)?;
            let value = s
                .parse::<Bn254FieldElement>()
                .map_err(serde::de::Error::custom)?;
            if value.to_string() != *s {
                return Err(serde::de::Error::custom(
                    "non-canonical Bn254FieldElement encoding",
                ));
            }
            Ok(value)
        }
    }

    impl Serialize for CircomG1 {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer,
        {
            use serde::ser::SerializeSeq;
            let mut seq = serializer.serialize_seq(Some(self.0.len()))?;
            for element in &self.0 {
                seq.serialize_element(element)?;
            }
            seq.end()
        }
    }

    impl<'de> Deserialize<'de> for CircomG1 {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let inner = <Vec<_>>::deserialize(deserializer)?;
            Ok(Self(inner.try_into().map_err(|_| {
                serde::de::Error::custom("expected array of length 3")
            })?))
        }
    }

    impl Serialize for CircomG2 {
        fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
        where
            S: serde::Serializer,
        {
            use serde::ser::SerializeSeq;

            struct Inner<'a>(&'a [Bn254FieldElement; 2]);

            impl Serialize for Inner<'_> {
                fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
                where
                    S: serde::Serializer,
                {
                    let mut seq = serializer.serialize_seq(Some(self.0.len()))?;
                    for element in self.0 {
                        seq.serialize_element(element)?;
                    }
                    seq.end()
                }
            }

            let mut seq = serializer.serialize_seq(Some(self.0.len()))?;
            for element in &self.0 {
                seq.serialize_element(&Inner(element))?;
            }
            seq.end()
        }
    }

    impl<'de> Deserialize<'de> for CircomG2 {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            let vecs = <Vec<Vec<Bn254FieldElement>>>::deserialize(deserializer)?;
            let mut inner: [[Bn254FieldElement; 2]; 3] = Default::default();

            if vecs.len() != 3 {
                return Err(serde::de::Error::custom(
                    "vector of three vectors each being a vector of two strings",
                ));
            }

            for (i, v) in vecs.into_iter().enumerate() {
                if v.len() != 2 {
                    return Err(serde::de::Error::custom(
                        "vector of three vectors each being a vector of two strings",
                    ));
                }

                for (j, point) in v.into_iter().enumerate() {
                    inner[i][j] = point;
                }
            }

            Ok(Self(inner))
        }
    }
}
