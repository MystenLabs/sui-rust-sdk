use crate::SignatureError;
use k256::ecdsa::SigningKey;
use k256::ecdsa::VerifyingKey;
use k256::elliptic_curve::group::GroupEncoding;
use signature::Signer;
use signature::Verifier;
use sui_sdk_types::Secp256k1PublicKey;
use sui_sdk_types::Secp256k1Signature;
use sui_sdk_types::SignatureScheme;
use sui_sdk_types::SimpleSignature;
use sui_sdk_types::UserSignature;

#[derive(Clone)]
pub struct Secp256k1PrivateKey(SigningKey);

impl std::fmt::Debug for Secp256k1PrivateKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Secp256k1PrivateKey")
            .field(&"__elided__")
            .finish()
    }
}

#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Secp256k1PrivateKey {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::strategy::Strategy;

        proptest::arbitrary::any::<[u8; Self::LENGTH]>()
            .prop_filter_map("invalid secp256k1 private key", |bytes| {
                Self::new(bytes).ok()
            })
            .boxed()
    }
}

impl Secp256k1PrivateKey {
    /// The length of an secp256k1 private key in bytes.
    pub const LENGTH: usize = 32;

    pub fn new(bytes: [u8; Self::LENGTH]) -> Result<Self, SignatureError> {
        SigningKey::from_bytes(&bytes.into()).map(Self)
    }

    pub fn scheme(&self) -> SignatureScheme {
        SignatureScheme::Secp256k1
    }

    pub fn verifying_key(&self) -> Secp256k1VerifyingKey {
        let verifying_key = self.0.verifying_key();
        Secp256k1VerifyingKey(*verifying_key)
    }

    pub fn public_key(&self) -> Secp256k1PublicKey {
        Secp256k1PublicKey::new(self.0.verifying_key().as_ref().to_bytes().into())
    }

    pub fn generate<R>(mut rng: R) -> Self
    where
        R: rand_core::RngCore + rand_core::CryptoRng,
    {
        Self(SigningKey::random(&mut rng))
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Deserialize PKCS#8 private key from ASN.1 DER-encoded data (binary format).
    pub fn from_der(bytes: &[u8]) -> Result<Self, SignatureError> {
        k256::pkcs8::DecodePrivateKey::from_pkcs8_der(bytes)
            .map(Self)
            .map_err(SignatureError::from_source)
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Serialize this private key as DER-encoded PKCS#8
    pub fn to_der(&self) -> Result<Vec<u8>, SignatureError> {
        use k256::pkcs8::EncodePrivateKey;

        self.0
            .to_pkcs8_der()
            .map_err(SignatureError::from_source)
            .map(|der| der.as_bytes().to_owned())
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Deserialize PKCS#8-encoded private key from PEM.
    pub fn from_pem(s: &str) -> Result<Self, SignatureError> {
        k256::pkcs8::DecodePrivateKey::from_pkcs8_pem(s)
            .map(Self)
            .map_err(SignatureError::from_source)
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Serialize this private key as PEM-encoded PKCS#8
    pub fn to_pem(&self) -> Result<String, SignatureError> {
        use pkcs8::EncodePrivateKey;

        self.0
            .to_pkcs8_pem(pkcs8::LineEnding::default())
            .map_err(SignatureError::from_source)
            .map(|pem| (*pem).to_owned())
    }

    #[cfg(feature = "pem")]
    pub(crate) fn from_k256(private_key: SigningKey) -> Self {
        Self(private_key)
    }

    /// Build a key from the scheme flag and key bytes of a decoded
    /// `flag || private_key` payload.
    pub(crate) fn from_flagged_key_bytes(
        scheme: SignatureScheme,
        key: Vec<u8>,
    ) -> Result<Self, SignatureError> {
        if scheme != SignatureScheme::Secp256k1 {
            return Err(SignatureError::from_source(format!(
                "private key scheme flag is `{}`, expected `secp256k1`",
                scheme.name(),
            )));
        }
        let bytes: [u8; Self::LENGTH] = key.try_into().map_err(|_: Vec<u8>| {
            SignatureError::from_source("private key has invalid length for secp256k1")
        })?;
        Self::new(bytes)
    }

    #[cfg(feature = "bech32")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "bech32")))]
    /// Decode a Bech32 `suiprivkey` string produced by the Sui CLI.
    ///
    /// Returns an error if the string does not have the `suiprivkey` HRP, has
    /// an invalid Bech32 (BIP-173) checksum, has a flag byte that is not
    /// Secp256k1, has the wrong number of key bytes, or carries bytes that do
    /// not form a valid secp256k1 scalar.
    pub fn from_suiprivkey(s: &str) -> Result<Self, SignatureError> {
        let (scheme, key) = crate::suipriv::decode(s)?;
        Self::from_flagged_key_bytes(scheme, key)
    }

    #[cfg(feature = "bech32")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "bech32")))]
    /// Encode this private key as a Bech32 `suiprivkey` string.
    pub fn to_suiprivkey(&self) -> Result<String, SignatureError> {
        let bytes = self.0.to_bytes();
        crate::suipriv::encode(SignatureScheme::Secp256k1, &bytes)
    }

    /// Decode a Base64 `flag || private_key` string, the legacy keystore
    /// format used for entries of the Sui CLI's `sui.keystore` file.
    ///
    /// Returns an error if the string is not valid Base64, has a flag byte
    /// that is not Secp256k1, has the wrong number of key bytes, or carries
    /// bytes that do not form a valid secp256k1 scalar.
    pub fn from_base64(s: &str) -> Result<Self, SignatureError> {
        let (scheme, key) = crate::suipriv::decode_base64(s)?;
        Self::from_flagged_key_bytes(scheme, key)
    }

    /// Encode this private key as a Base64 `flag || private_key` string, the
    /// legacy keystore format used for entries of the Sui CLI's
    /// `sui.keystore` file.
    pub fn to_base64(&self) -> String {
        let bytes = self.0.to_bytes();
        crate::suipriv::encode_base64(SignatureScheme::Secp256k1, &bytes)
    }
}

impl Signer<Secp256k1Signature> for Secp256k1PrivateKey {
    fn try_sign(&self, message: &[u8]) -> Result<Secp256k1Signature, SignatureError> {
        let signature: k256::ecdsa::Signature = self.0.try_sign(message)?;
        Ok(Secp256k1Signature::new(signature.to_bytes().into()))
    }
}

impl Signer<SimpleSignature> for Secp256k1PrivateKey {
    fn try_sign(&self, msg: &[u8]) -> Result<SimpleSignature, SignatureError> {
        <Self as Signer<Secp256k1Signature>>::try_sign(self, msg).map(|signature| {
            SimpleSignature::Secp256k1 {
                signature,
                public_key: self.public_key(),
            }
        })
    }
}

impl Signer<UserSignature> for Secp256k1PrivateKey {
    fn try_sign(&self, msg: &[u8]) -> Result<UserSignature, SignatureError> {
        <Self as Signer<SimpleSignature>>::try_sign(self, msg).map(UserSignature::Simple)
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Secp256k1VerifyingKey(VerifyingKey);

impl Secp256k1VerifyingKey {
    /// Parse a public key.
    ///
    /// Returns an error unless the bytes are the SEC1 compressed encoding of a point on the
    /// curve: a `0x02` or `0x03` tag and an x-coordinate below the field modulus. The `k256`
    /// decoder also takes the compact encoding (tag `0x05`), which Sui rejects.
    pub fn new(public_key: &Secp256k1PublicKey) -> Result<Self, SignatureError> {
        let bytes = public_key.inner();
        if !matches!(bytes[0], 0x02 | 0x03) {
            return Err(SignatureError::from_source(
                "secp256k1 public key is not SEC1 compressed",
            ));
        }
        VerifyingKey::from_sec1_bytes(bytes).map(Self)
    }

    pub fn public_key(&self) -> Secp256k1PublicKey {
        Secp256k1PublicKey::new(self.0.as_ref().to_bytes().into())
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Deserialize public key from ASN.1 DER-encoded data (binary format).
    pub fn from_der(bytes: &[u8]) -> Result<Self, SignatureError> {
        k256::pkcs8::DecodePublicKey::from_public_key_der(bytes)
            .map(Self)
            .map_err(SignatureError::from_source)
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Serialize this public key as DER-encoded data
    pub fn to_der(&self) -> Result<Vec<u8>, SignatureError> {
        use pkcs8::EncodePublicKey;

        self.0
            .to_public_key_der()
            .map_err(SignatureError::from_source)
            .map(|der| der.into_vec())
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Deserialize public key from PEM.
    pub fn from_pem(s: &str) -> Result<Self, SignatureError> {
        k256::pkcs8::DecodePublicKey::from_public_key_pem(s)
            .map(Self)
            .map_err(SignatureError::from_source)
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Serialize this public key into PEM
    pub fn to_pem(&self) -> Result<String, SignatureError> {
        use pkcs8::EncodePublicKey;

        self.0
            .to_public_key_pem(pkcs8::LineEnding::default())
            .map_err(SignatureError::from_source)
    }

    #[cfg(feature = "pem")]
    pub(crate) fn from_k256(verifying_key: VerifyingKey) -> Self {
        Self(verifying_key)
    }
}

impl Verifier<Secp256k1Signature> for Secp256k1VerifyingKey {
    fn verify(&self, message: &[u8], signature: &Secp256k1Signature) -> Result<(), SignatureError> {
        let signature = k256::ecdsa::Signature::from_bytes(signature.inner().into())?;
        self.0.verify(message, &signature)
    }
}

impl Verifier<SimpleSignature> for Secp256k1VerifyingKey {
    fn verify(&self, message: &[u8], signature: &SimpleSignature) -> Result<(), SignatureError> {
        let SimpleSignature::Secp256k1 {
            signature,
            public_key,
        } = signature
        else {
            return Err(SignatureError::from_source("not a secp256k1 signature"));
        };

        if public_key.inner() != self.public_key().inner() {
            return Err(SignatureError::from_source(
                "public_key in signature does not match",
            ));
        }

        <Self as Verifier<Secp256k1Signature>>::verify(self, message, signature)
    }
}

impl Verifier<UserSignature> for Secp256k1VerifyingKey {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        let UserSignature::Simple(signature) = signature else {
            return Err(SignatureError::from_source("not a secp256k1 signature"));
        };

        <Self as Verifier<SimpleSignature>>::verify(self, message, signature)
    }
}

#[derive(Default, Clone, Debug)]
pub struct Secp256k1Verifier {}

impl Secp256k1Verifier {
    pub fn new() -> Self {
        Self {}
    }
}

impl Verifier<SimpleSignature> for Secp256k1Verifier {
    fn verify(&self, message: &[u8], signature: &SimpleSignature) -> Result<(), SignatureError> {
        let SimpleSignature::Secp256k1 {
            signature,
            public_key,
        } = signature
        else {
            return Err(SignatureError::from_source("not a secp256k1 signature"));
        };

        let verifying_key = Secp256k1VerifyingKey::new(public_key)?;

        verifying_key.verify(message, signature)
    }
}

impl Verifier<UserSignature> for Secp256k1Verifier {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        let UserSignature::Simple(signature) = signature else {
            return Err(SignatureError::from_source("not a secp256k1 signature"));
        };

        <Self as Verifier<SimpleSignature>>::verify(self, message, signature)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::SuiSigner;
    use crate::SuiVerifier;
    use sui_sdk_types::PersonalMessage;
    use test_strategy::proptest;

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    // TODO need to export proptest impl from core crate
    // #[proptest]
    // fn transaction_signing(signer: Secp256k1PrivateKey, transaction: Transaction) {
    //     let signature = signer.sign_transaction(&transaction).unwrap();
    //     let verifier = signer.public_key();
    //     verifier
    //         .verify_transaction(&transaction, &signature)
    //         .unwrap();
    // }

    #[proptest]
    fn personal_message_signing(signer: Secp256k1PrivateKey, message: Vec<u8>) {
        let message = PersonalMessage(message.into());
        let signature = signer.sign_personal_message(&message).unwrap();
        let verifying_key = signer.verifying_key();
        verifying_key
            .verify_personal_message(&message, &signature)
            .unwrap();

        let verifier = Secp256k1Verifier::default();
        verifier
            .verify_personal_message(&message, &signature)
            .unwrap();
    }

    #[test]
    fn personal_message_signing_fixture() {
        let key = [
            172, 12, 96, 180, 207, 143, 111, 151, 81, 57, 242, 89, 74, 5, 150, 51, 56, 111, 245,
            150, 182, 30, 149, 178, 29, 255, 188, 27, 48, 241, 151, 193,
        ];

        let signer = Secp256k1PrivateKey::new(key).unwrap();

        let message = PersonalMessage(b"hello".into());
        let sig = signer.sign_personal_message(&message).unwrap();
        let external_sig = "AVFAWGjuD8+xUoc6jMC0lKqMtT+4ukln7vz+8Nuv+EbYKl47jwzOWn39maDsqu81kezLPgLzz6o/AfSE0M9+jVwClcrtiuyUggEt/6CEZi8+JQ+NS9TmOhPBZV2X1KjhGCw=";
        let b64 = sig.to_base64();
        assert_eq!(external_sig, b64);
    }

    fn base64(s: &str) -> Vec<u8> {
        use base64ct::Encoding;
        base64ct::Base64::decode_vec(s).unwrap()
    }

    /// Sui accepts a secp256k1 public key only in the SEC1 compressed encoding. The `k256`
    /// decoder also takes the compact encoding (tag `0x05`), which would give a point a second
    /// 33-byte encoding and a second address.
    #[test]
    fn rejects_public_keys_that_are_not_compressed() {
        use sui_sdk_types::MultisigAggregatedSignature;
        use sui_sdk_types::MultisigCommittee;
        use sui_sdk_types::MultisigMember;
        use sui_sdk_types::MultisigMemberPublicKey;
        use sui_sdk_types::MultisigMemberSignature;

        const TAG: usize = 1 + Secp256k1Signature::LENGTH;

        // A personal message signature that verifies under the point that the compact key
        // decodes to. Sui rejects it.
        let message =
            PersonalMessage(base64("xCa20BIoh2y/QNJKieqe5BajJeL5wnx+xeCvH2WkjGw=").into());
        let mut bytes = base64(
            "AXWyLWG9F/EDnV2vYrN6vaZkQwHlZfY80eqPVOMIVaH6LWKDMUqtdpoQNUbJnYpmXHHDK7w/V8PRgXD+xKghZfUFDLh8a/vm9W2hz0WyX8FcpE+IAjOI6f0N4Nmm0+7+SGc=",
        );
        assert_eq!(bytes[TAG], 0x05);
        let compact = UserSignature::from_bytes(&bytes).unwrap();
        Secp256k1Verifier::new()
            .verify_personal_message(&message, &compact)
            .unwrap_err();
        crate::simple::SimpleVerifier
            .verify_personal_message(&message, &compact)
            .unwrap_err();
        crate::multisig::UserSignatureVerifier::new()
            .verify_personal_message(&message, &compact)
            .unwrap_err();

        // The same key and signature as the only member of a multisig.
        let UserSignature::Simple(SimpleSignature::Secp256k1 {
            signature,
            public_key,
        }) = compact
        else {
            panic!("not a secp256k1 signature");
        };
        let committee = MultisigCommittee::new(
            vec![MultisigMember::new(
                MultisigMemberPublicKey::Secp256k1(public_key),
                1,
            )],
            1,
        );
        let multisig = UserSignature::Multisig(MultisigAggregatedSignature::new(
            committee,
            vec![MultisigMemberSignature::Secp256k1(signature)],
            0b1,
        ));
        crate::multisig::UserSignatureVerifier::new()
            .verify_personal_message(&message, &multisig)
            .unwrap_err();

        // The compressed encoding of the same point verifies.
        bytes[TAG] = 0x02;
        let compressed = UserSignature::from_bytes(&bytes).unwrap();
        Secp256k1Verifier::new()
            .verify_personal_message(&message, &compressed)
            .unwrap();

        let mut key = *public_key.inner();
        for tag in [0x00, 0x04, 0x05, 0x06, 0x07] {
            key[0] = tag;
            Secp256k1VerifyingKey::new(&Secp256k1PublicKey::new(key)).unwrap_err();
        }
    }
}
