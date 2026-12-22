use crate::SignatureError;
use p256::ecdsa::SigningKey;
use p256::ecdsa::VerifyingKey;
use p256::elliptic_curve::group::GroupEncoding;
use p256::elliptic_curve::scalar::IsHigh;
use signature::Signer;
use signature::Verifier;
use sui_sdk_types::Secp256r1PublicKey;
use sui_sdk_types::Secp256r1Signature;
use sui_sdk_types::SignatureScheme;
use sui_sdk_types::SimpleSignature;
use sui_sdk_types::UserSignature;

#[derive(Clone)]
pub struct Secp256r1PrivateKey(SigningKey);

impl std::fmt::Debug for Secp256r1PrivateKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Secp256r1PrivateKey")
            .field(&"__elided__")
            .finish()
    }
}

#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Secp256r1PrivateKey {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::strategy::Strategy;

        proptest::arbitrary::any::<[u8; Self::LENGTH]>()
            .prop_map(Self::new)
            .boxed()
    }
}

impl Secp256r1PrivateKey {
    /// The length of an secp256r1 private key in bytes.
    pub const LENGTH: usize = 32;

    pub fn new(bytes: [u8; Self::LENGTH]) -> Self {
        Self(SigningKey::from_bytes(&bytes.into()).unwrap())
    }

    pub fn scheme(&self) -> SignatureScheme {
        SignatureScheme::Secp256r1
    }

    pub fn verifying_key(&self) -> Secp256r1VerifyingKey {
        let verifying_key = self.0.verifying_key();
        Secp256r1VerifyingKey(*verifying_key)
    }

    pub fn public_key(&self) -> Secp256r1PublicKey {
        Secp256r1PublicKey::new(self.0.verifying_key().as_ref().to_bytes().into())
    }

    pub fn generate<R>(mut rng: R) -> Self
    where
        R: rand_core::RngCore + rand_core::CryptoRng,
    {
        let mut buf: [u8; Self::LENGTH] = [0; Self::LENGTH];
        rng.fill_bytes(&mut buf);
        Self::new(buf)
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Deserialize PKCS#8 private key from ASN.1 DER-encoded data (binary format).
    pub fn from_der(bytes: &[u8]) -> Result<Self, SignatureError> {
        p256::pkcs8::DecodePrivateKey::from_pkcs8_der(bytes)
            .map(Self)
            .map_err(SignatureError::from_source)
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Serialize this private key as DER-encoded PKCS#8
    pub fn to_der(&self) -> Result<Vec<u8>, SignatureError> {
        use p256::pkcs8::EncodePrivateKey;

        self.0
            .to_pkcs8_der()
            .map_err(SignatureError::from_source)
            .map(|der| der.as_bytes().to_owned())
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Deserialize PKCS#8-encoded private key from PEM.
    pub fn from_pem(s: &str) -> Result<Self, SignatureError> {
        p256::pkcs8::DecodePrivateKey::from_pkcs8_pem(s)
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
    pub(crate) fn from_p256(private_key: SigningKey) -> Self {
        Self(private_key)
    }

    /// Build a key from the scheme flag and key bytes of a decoded
    /// `flag || private_key` payload.
    ///
    /// Unlike [`Self::new`] this does not panic on key bytes that do not
    /// form a valid secp256r1 scalar, since the payload is untrusted input.
    pub(crate) fn from_flagged_key_bytes(
        scheme: SignatureScheme,
        key: Vec<u8>,
    ) -> Result<Self, SignatureError> {
        if scheme != SignatureScheme::Secp256r1 {
            return Err(SignatureError::from_source(format!(
                "private key scheme flag is `{}`, expected `secp256r1`",
                scheme.name(),
            )));
        }
        let bytes: [u8; Self::LENGTH] = key.try_into().map_err(|_: Vec<u8>| {
            SignatureError::from_source("private key has invalid length for secp256r1")
        })?;
        SigningKey::from_bytes(&bytes.into())
            .map(Self)
            .map_err(SignatureError::from_source)
    }

    #[cfg(feature = "bech32")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "bech32")))]
    /// Decode a Bech32 `suiprivkey` string produced by the Sui CLI.
    ///
    /// Returns an error if the string does not have the `suiprivkey` HRP, has
    /// an invalid Bech32 (BIP-173) checksum, has a flag byte that is not
    /// Secp256r1, has the wrong number of key bytes, or carries bytes that do
    /// not form a valid secp256r1 scalar.
    pub fn from_suiprivkey(s: &str) -> Result<Self, SignatureError> {
        let (scheme, key) = crate::suipriv::decode(s)?;
        Self::from_flagged_key_bytes(scheme, key)
    }

    #[cfg(feature = "bech32")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "bech32")))]
    /// Encode this private key as a Bech32 `suiprivkey` string.
    pub fn to_suiprivkey(&self) -> Result<String, SignatureError> {
        let bytes = self.0.to_bytes();
        crate::suipriv::encode(SignatureScheme::Secp256r1, &bytes)
    }

    /// Decode a Base64 `flag || private_key` string, the legacy keystore
    /// format used for entries of the Sui CLI's `sui.keystore` file.
    ///
    /// Returns an error if the string is not valid Base64, has a flag byte
    /// that is not Secp256r1, has the wrong number of key bytes, or carries
    /// bytes that do not form a valid secp256r1 scalar.
    pub fn from_base64(s: &str) -> Result<Self, SignatureError> {
        let (scheme, key) = crate::suipriv::decode_base64(s)?;
        Self::from_flagged_key_bytes(scheme, key)
    }

    /// Encode this private key as a Base64 `flag || private_key` string, the
    /// legacy keystore format used for entries of the Sui CLI's
    /// `sui.keystore` file.
    pub fn to_base64(&self) -> String {
        let bytes = self.0.to_bytes();
        crate::suipriv::encode_base64(SignatureScheme::Secp256r1, &bytes)
    }
}

impl Signer<Secp256r1Signature> for Secp256r1PrivateKey {
    /// Sign the SHA-256 hash of `message` with an RFC 6979 nonce. The signature always has a
    /// low `s` (`s <= n / 2`), as Sui requires.
    fn try_sign(&self, message: &[u8]) -> Result<Secp256r1Signature, SignatureError> {
        let signature: p256::ecdsa::Signature = self.0.try_sign(message)?;
        let signature = signature.normalize_s().unwrap_or(signature);
        Ok(Secp256r1Signature::new(signature.to_bytes().into()))
    }
}

impl Signer<SimpleSignature> for Secp256r1PrivateKey {
    fn try_sign(&self, msg: &[u8]) -> Result<SimpleSignature, SignatureError> {
        <Self as Signer<Secp256r1Signature>>::try_sign(self, msg).map(|signature| {
            SimpleSignature::Secp256r1 {
                signature,
                public_key: self.public_key(),
            }
        })
    }
}

impl Signer<UserSignature> for Secp256r1PrivateKey {
    fn try_sign(&self, msg: &[u8]) -> Result<UserSignature, SignatureError> {
        <Self as Signer<SimpleSignature>>::try_sign(self, msg).map(UserSignature::Simple)
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Secp256r1VerifyingKey(VerifyingKey);

impl Secp256r1VerifyingKey {
    /// Parse a public key.
    ///
    /// Returns an error unless the bytes are the SEC1 compressed encoding of a point on the
    /// curve: a `0x02` or `0x03` tag and an x-coordinate below the field modulus. The `p256`
    /// decoder also takes the compact encoding (tag `0x05`), which Sui rejects.
    pub fn new(public_key: &Secp256r1PublicKey) -> Result<Self, SignatureError> {
        let bytes = public_key.inner();
        if !matches!(bytes[0], 0x02 | 0x03) {
            return Err(SignatureError::from_source(
                "secp256r1 public key is not SEC1 compressed",
            ));
        }
        VerifyingKey::from_sec1_bytes(bytes).map(Self)
    }

    pub fn public_key(&self) -> Secp256r1PublicKey {
        Secp256r1PublicKey::new(self.0.as_ref().to_bytes().into())
    }

    #[cfg(feature = "pem")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
    /// Deserialize public key from ASN.1 DER-encoded data (binary format).
    pub fn from_der(bytes: &[u8]) -> Result<Self, SignatureError> {
        p256::pkcs8::DecodePublicKey::from_public_key_der(bytes)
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
        p256::pkcs8::DecodePublicKey::from_public_key_pem(s)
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
    pub(crate) fn from_p256(verifying_key: VerifyingKey) -> Self {
        Self(verifying_key)
    }
}

impl Verifier<Secp256r1Signature> for Secp256r1VerifyingKey {
    /// Verify a signature on the SHA-256 hash of `message`.
    ///
    /// Returns an error if `r` or `s` is zero or not below the group order, or if `s` is high
    /// (`s > n / 2`), as Sui does.
    fn verify(&self, message: &[u8], signature: &Secp256r1Signature) -> Result<(), SignatureError> {
        let signature = p256::ecdsa::Signature::from_bytes(signature.inner().into())?;
        if bool::from(signature.s().is_high()) {
            return Err(SignatureError::from_source(
                "secp256r1 signature has a high s",
            ));
        }
        self.0.verify(message, &signature)
    }
}

impl Verifier<SimpleSignature> for Secp256r1VerifyingKey {
    fn verify(&self, message: &[u8], signature: &SimpleSignature) -> Result<(), SignatureError> {
        let SimpleSignature::Secp256r1 {
            signature,
            public_key,
        } = signature
        else {
            return Err(SignatureError::from_source("not a secp256r1 signature"));
        };

        if public_key.inner() != self.public_key().inner() {
            return Err(SignatureError::from_source(
                "public_key in signature does not match",
            ));
        }

        <Self as Verifier<Secp256r1Signature>>::verify(self, message, signature)
    }
}

impl Verifier<UserSignature> for Secp256r1VerifyingKey {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        let UserSignature::Simple(signature) = signature else {
            return Err(SignatureError::from_source("not a secp256r1 signature"));
        };

        <Self as Verifier<SimpleSignature>>::verify(self, message, signature)
    }
}

#[derive(Default, Clone, Debug)]
pub struct Secp256r1Verifier {}

impl Secp256r1Verifier {
    pub fn new() -> Self {
        Self {}
    }
}

impl Verifier<SimpleSignature> for Secp256r1Verifier {
    fn verify(&self, message: &[u8], signature: &SimpleSignature) -> Result<(), SignatureError> {
        let SimpleSignature::Secp256r1 {
            signature,
            public_key,
        } = signature
        else {
            return Err(SignatureError::from_source("not a secp256r1 signature"));
        };

        let verifying_key = Secp256r1VerifyingKey::new(public_key)?;

        verifying_key.verify(message, signature)
    }
}

impl Verifier<UserSignature> for Secp256r1Verifier {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        let UserSignature::Simple(signature) = signature else {
            return Err(SignatureError::from_source("not a secp256r1 signature"));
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
    // fn transaction_signing(signer: Secp256r1PrivateKey, transaction: Transaction) {
    //     let signature = signer.sign_transaction(&transaction).unwrap();
    //     let verifier = signer.public_key();
    //     verifier
    //         .verify_transaction(&transaction, &signature)
    //         .unwrap();
    // }

    #[proptest]
    fn personal_message_signing(signer: Secp256r1PrivateKey, message: Vec<u8>) {
        let message = PersonalMessage(message.into());
        let signature = signer.sign_personal_message(&message).unwrap();
        let verifying_key = signer.verifying_key();
        verifying_key
            .verify_personal_message(&message, &signature)
            .unwrap();

        let verifier = Secp256r1Verifier::default();
        verifier
            .verify_personal_message(&message, &signature)
            .unwrap();
    }

    #[test]
    fn personal_message_signing_fixture() {
        let key = [
            167, 44, 116, 0, 51, 221, 254, 179, 210, 44, 93, 196, 125, 155, 85, 94, 29, 41, 13, 60,
            59, 132, 69, 84, 176, 217, 77, 49, 25, 113, 118, 125,
        ];
        let signer = Secp256r1PrivateKey::new(key);

        let message = PersonalMessage(b"hello".into());
        let sig = signer.sign_personal_message(&message).unwrap();
        let external_sig = "AlqWPdkIE2bZAUquKv2Tdh9i+Ih+rVSQXH/YsgvwkmeOJR0YLjL/kadivoPtiQkvZBQ1ZI8eDZxe8SaLniwoT88Dh+/vAuGf1UrouFTdefpBEWn3apy8x3EexN5c5ESzGDc=";
        let b64 = sig.to_base64();
        assert_eq!(external_sig, b64);
    }

    const KEY: [u8; Secp256r1PrivateKey::LENGTH] = [
        167, 44, 116, 0, 51, 221, 254, 179, 210, 44, 93, 196, 125, 155, 85, 94, 29, 41, 13, 60, 59,
        132, 69, 84, 176, 217, 77, 49, 25, 113, 118, 125,
    ];
    /// The signature of Sui's signer for `KEY` over the personal message `hello4`. The RFC 6979
    /// signature for this key and message has a high `s`, and Sui's signer returns the low-`s`
    /// form.
    const LOW_S: &str = "AnGwDCgv5ABNec4M6egGdphfgJFs/xxUzNffmJp60SPPCfUdspYOAl1NdNwL6m2NLoA4Fn7y8/TV0B72ZLyylhIDh+/vAuGf1UrouFTdefpBEWn3apy8x3EexN5c5ESzGDc=";
    /// `LOW_S` with `s` replaced by `n - s`. Sui rejects it.
    const HIGH_S: &str = "AnGwDCgv5ABNec4M6egGdphfgJFs/xxUzNffmJp60SPP9griTGnx/aOyiyP0FZJy0Tyu5C60I6mvI5rUXj+wjz8Dh+/vAuGf1UrouFTdefpBEWn3apy8x3EexN5c5ESzGDc=";

    fn base64(s: &str) -> Vec<u8> {
        use base64ct::Encoding;
        base64ct::Base64::decode_vec(s).unwrap()
    }

    fn is_high_s(signature: &UserSignature) -> bool {
        let UserSignature::Simple(SimpleSignature::Secp256r1 { signature, .. }) = signature else {
            panic!("not a secp256r1 signature");
        };
        let signature = p256::ecdsa::Signature::from_bytes(signature.inner().into()).unwrap();
        signature.s().is_high().into()
    }

    #[test]
    fn signer_returns_low_s() {
        let signer = Secp256r1PrivateKey::new(KEY);
        let message = PersonalMessage(b"hello4".into());
        let signature = signer.sign_personal_message(&message).unwrap();
        assert_eq!(signature.to_base64(), LOW_S);
    }

    #[proptest]
    fn signer_never_returns_high_s(signer: Secp256r1PrivateKey, message: Vec<u8>) {
        let message = PersonalMessage(message.into());
        let signature = signer.sign_personal_message(&message).unwrap();
        assert!(!is_high_s(&signature));
    }

    /// A signature with a high `s` is valid under plain ECDSA. Sui rejects it, so that a
    /// signature has a single encoding that verifies.
    #[test]
    fn rejects_high_s() {
        let message = PersonalMessage(b"hello4".into());
        let low_s = UserSignature::from_base64(LOW_S).unwrap();
        let high_s = UserSignature::from_base64(HIGH_S).unwrap();
        assert!(!is_high_s(&low_s));
        assert!(is_high_s(&high_s));

        let verifying_key = Secp256r1PrivateKey::new(KEY).verifying_key();
        verifying_key
            .verify_personal_message(&message, &low_s)
            .unwrap();
        let err = verifying_key
            .verify_personal_message(&message, &high_s)
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "signature error: secp256r1 signature has a high s"
        );

        Secp256r1Verifier::new()
            .verify_personal_message(&message, &low_s)
            .unwrap();
        Secp256r1Verifier::new()
            .verify_personal_message(&message, &high_s)
            .unwrap_err();
        crate::simple::SimpleVerifier
            .verify_personal_message(&message, &low_s)
            .unwrap();
        crate::simple::SimpleVerifier
            .verify_personal_message(&message, &high_s)
            .unwrap_err();
        crate::multisig::UserSignatureVerifier::new()
            .verify_personal_message(&message, &high_s)
            .unwrap_err();
    }

    /// A personal message signature with a high `s` from another key, which Sui rejects. Its
    /// low-`s` form verifies.
    #[test]
    fn rejects_high_s_fixture() {
        let message =
            PersonalMessage(base64("hfE2Nvx33mhndm04zEGXTO2gfm3kKkgK+RMYMxNFsyI=").into());
        let high_s = UserSignature::from_base64("AgB/L7v0pY3F/0JnmGP9JUjKw4PJGiEHxmGToQmrb2RwnRtjz32lA6bmpALHPBsFwFPQIxkF7IH0ZgoS95Z6+9QDLZHThvwKvc8Bsg9erZBCSzIrflwT27aomSb0bI1xBFA=").unwrap();
        assert!(is_high_s(&high_s));
        Secp256r1Verifier::new()
            .verify_personal_message(&message, &high_s)
            .unwrap_err();

        let UserSignature::Simple(SimpleSignature::Secp256r1 {
            signature,
            public_key,
        }) = high_s
        else {
            panic!("not a secp256r1 signature");
        };
        let low_s = p256::ecdsa::Signature::from_bytes(signature.inner().into())
            .unwrap()
            .normalize_s()
            .unwrap();
        let low_s = UserSignature::Simple(SimpleSignature::Secp256r1 {
            signature: Secp256r1Signature::new(low_s.to_bytes().into()),
            public_key,
        });
        Secp256r1Verifier::new()
            .verify_personal_message(&message, &low_s)
            .unwrap();
    }

    /// Sui accepts a secp256r1 public key only in the SEC1 compressed encoding. The `p256`
    /// decoder also takes the compact encoding (tag `0x05`), which would give a point a second
    /// 33-byte encoding and a second address.
    #[test]
    fn rejects_public_keys_that_are_not_compressed() {
        use sui_sdk_types::MultisigAggregatedSignature;
        use sui_sdk_types::MultisigCommittee;
        use sui_sdk_types::MultisigMember;
        use sui_sdk_types::MultisigMemberPublicKey;
        use sui_sdk_types::MultisigMemberSignature;

        const TAG: usize = 1 + Secp256r1Signature::LENGTH;

        // A personal message signature that verifies under the point that the compact key
        // decodes to. Sui rejects it.
        let message =
            PersonalMessage(base64("/UFpY1bbtjefGLnIBZu8DkOc0FXmZ/3eNuXDkM8KM5Y=").into());
        let mut bytes = base64(
            "AhlPxjl73SCxUfZo4Cg9JLGjpEcD+/YnwmtNszMTTLFqTjtE8/xwQhFO56wN7quX+HFuc90QZZVacN3ax9NbFfoFwpIQZ9QzG9sp683+HbuELdx/ZCwnFpN7RZPLwqf/sp4=",
        );
        assert_eq!(bytes[TAG], 0x05);
        let compact = UserSignature::from_bytes(&bytes).unwrap();
        Secp256r1Verifier::new()
            .verify_personal_message(&message, &compact)
            .unwrap_err();
        crate::simple::SimpleVerifier
            .verify_personal_message(&message, &compact)
            .unwrap_err();
        crate::multisig::UserSignatureVerifier::new()
            .verify_personal_message(&message, &compact)
            .unwrap_err();

        // The same key and signature as the only member of a multisig.
        let UserSignature::Simple(SimpleSignature::Secp256r1 {
            signature,
            public_key,
        }) = compact
        else {
            panic!("not a secp256r1 signature");
        };
        let committee = MultisigCommittee::new(
            vec![MultisigMember::new(
                MultisigMemberPublicKey::Secp256r1(public_key),
                1,
            )],
            1,
        );
        let multisig = UserSignature::Multisig(MultisigAggregatedSignature::new(
            committee,
            vec![MultisigMemberSignature::Secp256r1(signature)],
            0b1,
        ));
        crate::multisig::UserSignatureVerifier::new()
            .verify_personal_message(&message, &multisig)
            .unwrap_err();

        // The compressed encoding of the same point verifies.
        bytes[TAG] = 0x03;
        let compressed = UserSignature::from_bytes(&bytes).unwrap();
        Secp256r1Verifier::new()
            .verify_personal_message(&message, &compressed)
            .unwrap();

        let mut key = *public_key.inner();
        for tag in [0x00, 0x04, 0x05, 0x06, 0x07] {
            key[0] = tag;
            Secp256r1VerifyingKey::new(&Secp256r1PublicKey::new(key)).unwrap_err();
        }
    }
}
