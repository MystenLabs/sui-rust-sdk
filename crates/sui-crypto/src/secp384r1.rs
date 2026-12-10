//! secp384r1 (NIST P-384) ECDSA signatures over SHA-384.
//!
//! This follows the rules Sui validators apply through fastcrypto's `secp384r1` module:
//!
//! - Signing hashes the message with SHA-384, takes the nonce from RFC 6979, and always returns
//!   a low `s` (`s <= n / 2`).
//! - Verification rejects a high `s`, so each signature has a single encoding that verifies.
//! - Public keys are only accepted in the 49-byte SEC1 compressed encoding (`0x02` or `0x03`
//!   followed by the x-coordinate), so each key has a single encoding and a single address.
//!
//! As for the other schemes, the message signed for a transaction or personal message is the
//! 32-byte Blake2b-256 digest of the intent message.

use crate::SignatureError;
use p384::ecdsa::SigningKey;
use p384::ecdsa::VerifyingKey;
use p384::elliptic_curve::scalar::IsHigh;
use signature::Signer;
use signature::Verifier;
use sui_sdk_types::Secp384r1PublicKey;
use sui_sdk_types::Secp384r1Signature;
use sui_sdk_types::SignatureScheme;
use sui_sdk_types::SimpleSignature;
use sui_sdk_types::UserSignature;

#[derive(Clone)]
pub struct Secp384r1PrivateKey(SigningKey);

impl std::fmt::Debug for Secp384r1PrivateKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Secp384r1PrivateKey")
            .field(&"__elided__")
            .finish()
    }
}

#[cfg(test)]
impl proptest::arbitrary::Arbitrary for Secp384r1PrivateKey {
    type Parameters = ();
    type Strategy = proptest::strategy::BoxedStrategy<Self>;
    fn arbitrary_with(_: Self::Parameters) -> Self::Strategy {
        use proptest::strategy::Strategy;

        proptest::arbitrary::any::<[u8; Self::LENGTH]>()
            .prop_map(Self::new)
            .boxed()
    }
}

impl Secp384r1PrivateKey {
    /// The length of a secp384r1 private key in bytes.
    pub const LENGTH: usize = 48;

    /// Build a key from its 48-byte big-endian scalar.
    ///
    /// # Panics
    ///
    /// Panics if the bytes are zero or not smaller than the group order. Use
    /// [`Self::from_base64`] or [`Self::from_suiprivkey`] for untrusted input.
    pub fn new(bytes: [u8; Self::LENGTH]) -> Self {
        Self(SigningKey::from_slice(&bytes).unwrap())
    }

    pub fn scheme(&self) -> SignatureScheme {
        SignatureScheme::Secp384r1
    }

    pub fn verifying_key(&self) -> Secp384r1VerifyingKey {
        Secp384r1VerifyingKey(*self.0.verifying_key())
    }

    pub fn public_key(&self) -> Secp384r1PublicKey {
        compressed_public_key(self.0.verifying_key())
    }

    pub fn generate<R>(mut rng: R) -> Self
    where
        R: rand_core::RngCore + rand_core::CryptoRng,
    {
        Self(SigningKey::random(&mut rng))
    }

    /// Build a key from the scheme flag and key bytes of a decoded
    /// `flag || private_key` payload.
    ///
    /// Unlike [`Self::new`] this does not panic on key bytes that do not
    /// form a valid secp384r1 scalar, since the payload is untrusted input.
    pub(crate) fn from_flagged_key_bytes(
        scheme: SignatureScheme,
        key: Vec<u8>,
    ) -> Result<Self, SignatureError> {
        if scheme != SignatureScheme::Secp384r1 {
            return Err(SignatureError::from_source(format!(
                "private key scheme flag is `{}`, expected `secp384r1`",
                scheme.name(),
            )));
        }
        // `SigningKey::from_slice` also accepts shorter keys and pads them, so
        // check the length first, as Sui does.
        let bytes: [u8; Self::LENGTH] = key.try_into().map_err(|_: Vec<u8>| {
            SignatureError::from_source("private key has invalid length for secp384r1")
        })?;
        SigningKey::from_slice(&bytes)
            .map(Self)
            .map_err(SignatureError::from_source)
    }

    #[cfg(feature = "bech32")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "bech32")))]
    /// Decode a Bech32 `suiprivkey` string produced by the Sui CLI.
    ///
    /// Returns an error if the string does not have the `suiprivkey` HRP, has
    /// an invalid Bech32 (BIP-173) checksum, has a flag byte that is not
    /// Secp384r1, has the wrong number of key bytes, or carries bytes that do
    /// not form a valid secp384r1 scalar.
    pub fn from_suiprivkey(s: &str) -> Result<Self, SignatureError> {
        let (scheme, key) = crate::suipriv::decode(s)?;
        Self::from_flagged_key_bytes(scheme, key)
    }

    #[cfg(feature = "bech32")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "bech32")))]
    /// Encode this private key as a Bech32 `suiprivkey` string.
    pub fn to_suiprivkey(&self) -> Result<String, SignatureError> {
        let bytes = self.0.to_bytes();
        crate::suipriv::encode(SignatureScheme::Secp384r1, &bytes)
    }

    /// Decode a Base64 `flag || private_key` string, the legacy keystore
    /// format used for entries of the Sui CLI's `sui.keystore` file.
    ///
    /// Returns an error if the string is not valid Base64, has a flag byte
    /// that is not Secp384r1, has the wrong number of key bytes, or carries
    /// bytes that do not form a valid secp384r1 scalar.
    pub fn from_base64(s: &str) -> Result<Self, SignatureError> {
        let (scheme, key) = crate::suipriv::decode_base64(s)?;
        Self::from_flagged_key_bytes(scheme, key)
    }

    /// Encode this private key as a Base64 `flag || private_key` string, the
    /// legacy keystore format used for entries of the Sui CLI's
    /// `sui.keystore` file.
    pub fn to_base64(&self) -> String {
        let bytes = self.0.to_bytes();
        crate::suipriv::encode_base64(SignatureScheme::Secp384r1, &bytes)
    }
}

impl Signer<Secp384r1Signature> for Secp384r1PrivateKey {
    /// Sign the SHA-384 hash of `message` with an RFC 6979 nonce. The signature always has a
    /// low `s`.
    fn try_sign(&self, message: &[u8]) -> Result<Secp384r1Signature, SignatureError> {
        let signature: p384::ecdsa::Signature = self.0.try_sign(message)?;
        let signature = signature.normalize_s().unwrap_or(signature);
        let mut bytes = [0; Secp384r1Signature::LENGTH];
        bytes.copy_from_slice(&signature.to_bytes());
        Ok(Secp384r1Signature::new(bytes))
    }
}

impl Signer<SimpleSignature> for Secp384r1PrivateKey {
    fn try_sign(&self, msg: &[u8]) -> Result<SimpleSignature, SignatureError> {
        <Self as Signer<Secp384r1Signature>>::try_sign(self, msg).map(|signature| {
            SimpleSignature::Secp384r1 {
                signature,
                public_key: self.public_key(),
            }
        })
    }
}

impl Signer<UserSignature> for Secp384r1PrivateKey {
    fn try_sign(&self, msg: &[u8]) -> Result<UserSignature, SignatureError> {
        <Self as Signer<SimpleSignature>>::try_sign(self, msg).map(UserSignature::Simple)
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Secp384r1VerifyingKey(VerifyingKey);

impl Secp384r1VerifyingKey {
    /// Parse a public key.
    ///
    /// Returns an error unless the bytes are the SEC1 compressed encoding of a point on the
    /// curve: a `0x02` or `0x03` tag and an x-coordinate below the field modulus.
    pub fn new(public_key: &Secp384r1PublicKey) -> Result<Self, SignatureError> {
        let bytes = public_key.inner();
        if !matches!(bytes[0], 0x02 | 0x03) {
            return Err(SignatureError::from_source(
                "secp384r1 public key is not SEC1 compressed",
            ));
        }
        VerifyingKey::from_sec1_bytes(bytes).map(Self)
    }

    pub fn public_key(&self) -> Secp384r1PublicKey {
        compressed_public_key(&self.0)
    }
}

fn compressed_public_key(verifying_key: &VerifyingKey) -> Secp384r1PublicKey {
    let mut bytes = [0; Secp384r1PublicKey::LENGTH];
    bytes.copy_from_slice(verifying_key.to_encoded_point(true).as_bytes());
    Secp384r1PublicKey::new(bytes)
}

impl Verifier<Secp384r1Signature> for Secp384r1VerifyingKey {
    /// Verify a signature on the SHA-384 hash of `message`.
    ///
    /// Returns an error if `r` or `s` is zero or not below the group order, or if `s` is high
    /// (`s > n / 2`), as Sui does.
    fn verify(&self, message: &[u8], signature: &Secp384r1Signature) -> Result<(), SignatureError> {
        let signature = p384::ecdsa::Signature::from_slice(signature.inner())?;
        if bool::from(signature.s().is_high()) {
            return Err(SignatureError::from_source(
                "secp384r1 signature has a high s",
            ));
        }
        self.0.verify(message, &signature)
    }
}

impl Verifier<SimpleSignature> for Secp384r1VerifyingKey {
    fn verify(&self, message: &[u8], signature: &SimpleSignature) -> Result<(), SignatureError> {
        let SimpleSignature::Secp384r1 {
            signature,
            public_key,
        } = signature
        else {
            return Err(SignatureError::from_source("not a secp384r1 signature"));
        };

        if public_key.inner() != self.public_key().inner() {
            return Err(SignatureError::from_source(
                "public_key in signature does not match",
            ));
        }

        <Self as Verifier<Secp384r1Signature>>::verify(self, message, signature)
    }
}

impl Verifier<UserSignature> for Secp384r1VerifyingKey {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        let UserSignature::Simple(signature) = signature else {
            return Err(SignatureError::from_source("not a secp384r1 signature"));
        };

        <Self as Verifier<SimpleSignature>>::verify(self, message, signature)
    }
}

#[derive(Default, Clone, Debug)]
pub struct Secp384r1Verifier {}

impl Secp384r1Verifier {
    pub fn new() -> Self {
        Self {}
    }
}

impl Verifier<SimpleSignature> for Secp384r1Verifier {
    fn verify(&self, message: &[u8], signature: &SimpleSignature) -> Result<(), SignatureError> {
        let SimpleSignature::Secp384r1 {
            signature,
            public_key,
        } = signature
        else {
            return Err(SignatureError::from_source("not a secp384r1 signature"));
        };

        let verifying_key = Secp384r1VerifyingKey::new(public_key)?;

        verifying_key.verify(message, signature)
    }
}

impl Verifier<UserSignature> for Secp384r1Verifier {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        let UserSignature::Simple(signature) = signature else {
            return Err(SignatureError::from_source("not a secp384r1 signature"));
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

    // Sui's secp384r1 test vector, checked against OpenSSL.
    const SECRET_KEY: &str = "0102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f30";
    const PUBLIC_KEY: &str = "03c76f2283dda95cd49b0ed9e733d2904474e37216f124e13d2c9ab4cf01021c49ad9cabb3d0b97499aef2f0ab313fa028";
    const ADDRESS: &str = "0x3afe846236a702e67412ff8203f99670b721a23aff328063a00df9a35524b3ba";
    /// Blake2b-256 of the TransactionData intent `[0, 0, 0]` followed by the
    /// BCS bytes of the string "p384".
    const DIGEST: &str = "f890f3fd04bcb51117a8af945f49648455a5370af0c6cfe241f9296e88eae8ff";
    /// `r || s` from Sui's signer over `DIGEST`.
    const SIGNATURE: &str = "6f9440773a4a0780d4f9b1ccbabfe51aa06130a273fa568eca66c28abd74281061f0687e1d6489cf919dd4c218cbb1bc06cb047bf4e787ae05fa1cebccace922bb90e2cb29274ae4eef8b87675a6703fa63595579170c796e1f8ecc7ad0bddf1";
    /// An OpenSSL signature over `DIGEST` with a low `s`, and its twin with
    /// `s` replaced by `n - s`.
    const OPENSSL_LOW_S: &str = "5b53cb70b3957131ca6b96939e752857820f5962030b25f7ab9f0212207be39973792dfc82619e63196347fb8ab336a762b1101498b0e06eab730fac284bf7ddeaf9d6a32fa4505b4ea95d5d9db65d3ab38a0f0372394408b80b7db3a83c9bfd";
    const OPENSSL_HIGH_S: &str = "5b53cb70b3957131ca6b96939e752857820f5962030b25f7ab9f0212207be39973792dfc82619e63196347fb8ab336a79d4eefeb674f1f91548cf053d7b408221506295cd05bafa478b9f0245680d0a4a48ffeaed677637234e09bb724888d76";

    fn hex<const N: usize>(s: &str) -> [u8; N] {
        assert_eq!(s.len(), 2 * N);
        let mut bytes = [0; N];
        for (i, byte) in bytes.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
        }
        bytes
    }

    fn digest() -> [u8; 32] {
        let mut hasher = sui_sdk_types::hash::Hasher::new();
        hasher.update([0, 0, 0]);
        hasher.update([4, b'p', b'3', b'8', b'4']);
        hasher.finalize().into_inner()
    }

    fn simple(signature: &str) -> UserSignature {
        UserSignature::Simple(SimpleSignature::Secp384r1 {
            signature: Secp384r1Signature::new(hex(signature)),
            public_key: Secp384r1PublicKey::new(hex(PUBLIC_KEY)),
        })
    }

    /// Signing Sui's vector gives exactly Sui's signature, under Sui's
    /// public key and address.
    #[test]
    fn sui_vector() {
        let key = Secp384r1PrivateKey::new(hex(SECRET_KEY));
        assert_eq!(key.public_key(), Secp384r1PublicKey::new(hex(PUBLIC_KEY)));
        assert_eq!(key.public_key().derive_address().to_string(), ADDRESS);
        assert_eq!(digest(), hex(DIGEST));

        let signature: Secp384r1Signature = key.try_sign(&digest()).unwrap();
        assert_eq!(signature, Secp384r1Signature::new(hex(SIGNATURE)));
        key.verifying_key().verify(&digest(), &signature).unwrap();
        crate::simple::SimpleVerifier
            .verify(&digest(), &simple(SIGNATURE))
            .unwrap();
    }

    #[cfg(feature = "bech32")]
    #[test]
    fn suiprivkey_matches_sui_keytool() {
        const SUIPRIVKEY: &str = "suiprivkey1pqqsyqcyq5rqwzqfpg9scrgwpugpzysnzs23v9ccrydpk8qarc0jqgfzyvjz2f389q5j52ev95hz7vq6ejgws";
        let key = Secp384r1PrivateKey::from_suiprivkey(SUIPRIVKEY).unwrap();
        assert_eq!(key.public_key().derive_address().to_string(), ADDRESS);
        assert_eq!(key.to_suiprivkey().unwrap(), SUIPRIVKEY);
        let keypair = crate::simple::SimpleKeypair::from_suiprivkey(SUIPRIVKEY).unwrap();
        assert_eq!(keypair.scheme(), SignatureScheme::Secp384r1);
    }

    /// A standard ECDSA signature with a low `s` verifies; its high-`s` twin,
    /// equally valid under plain ECDSA, is rejected as Sui rejects it.
    #[test]
    fn rejects_high_s() {
        let verifying_key =
            Secp384r1VerifyingKey::new(&Secp384r1PublicKey::new(hex(PUBLIC_KEY))).unwrap();
        let low_s = Secp384r1Signature::new(hex(OPENSSL_LOW_S));
        let high_s = Secp384r1Signature::new(hex(OPENSSL_HIGH_S));

        verifying_key.verify(&digest(), &low_s).unwrap();
        let err = verifying_key.verify(&digest(), &high_s).unwrap_err();
        assert_eq!(
            err.to_string(),
            "signature error: secp384r1 signature has a high s"
        );

        crate::simple::SimpleVerifier
            .verify(&digest(), &simple(OPENSSL_LOW_S))
            .unwrap();
        crate::simple::SimpleVerifier
            .verify(&digest(), &simple(OPENSSL_HIGH_S))
            .unwrap_err();
    }

    /// Only the SEC1 compressed encoding of a point on the curve is accepted.
    #[test]
    fn rejects_bad_public_keys() {
        let mut bytes: [u8; Secp384r1PublicKey::LENGTH] = hex(PUBLIC_KEY);
        for tag in [0x00, 0x04, 0x05, 0x06, 0x07] {
            bytes[0] = tag;
            let public_key = Secp384r1PublicKey::new(bytes);
            Secp384r1VerifyingKey::new(&public_key).unwrap_err();

            let signature = UserSignature::Simple(SimpleSignature::Secp384r1 {
                signature: Secp384r1Signature::new(hex(SIGNATURE)),
                public_key,
            });
            crate::simple::SimpleVerifier
                .verify(&digest(), &signature)
                .unwrap_err();
        }

        // An x-coordinate that is not below the field modulus.
        let mut bytes = [0xff; Secp384r1PublicKey::LENGTH];
        bytes[0] = 0x02;
        Secp384r1VerifyingKey::new(&Secp384r1PublicKey::new(bytes)).unwrap_err();
    }

    #[cfg(feature = "ed25519")]
    #[test]
    fn multisig_with_ed25519() {
        use crate::multisig::MultisigAggregator;
        use crate::multisig::UserSignatureVerifier;
        use sui_sdk_types::MultisigCommittee;
        use sui_sdk_types::MultisigMember;
        use sui_sdk_types::MultisigMemberPublicKey;

        let ed_key = crate::ed25519::Ed25519PrivateKey::new([1; 32]);
        let key = Secp384r1PrivateKey::new(hex(SECRET_KEY));
        // Weight 1 each, threshold 2: both schemes must sign.
        let committee = MultisigCommittee::new(
            vec![
                MultisigMember::new(MultisigMemberPublicKey::Ed25519(ed_key.public_key()), 1),
                MultisigMember::new(MultisigMemberPublicKey::Secp384r1(key.public_key()), 1),
            ],
            2,
        );
        let message = PersonalMessage(b"hello".as_slice().into());

        let mut aggregator = MultisigAggregator::new_with_message(committee, &message);
        aggregator
            .add_signature(key.sign_personal_message(&message).unwrap())
            .unwrap();
        aggregator.finish().unwrap_err();
        aggregator
            .add_signature(ed_key.sign_personal_message(&message).unwrap())
            .unwrap();
        let multisig = UserSignature::Multisig(aggregator.finish().unwrap());

        UserSignatureVerifier::new()
            .verify_personal_message(&message, &multisig)
            .unwrap();
        let other = PersonalMessage(b"bye".as_slice().into());
        UserSignatureVerifier::new()
            .verify_personal_message(&other, &multisig)
            .unwrap_err();
        let bytes = multisig.to_bytes();
        assert_eq!(multisig, UserSignature::from_bytes(&bytes).unwrap());
    }

    #[proptest]
    fn personal_message_signing(signer: Secp384r1PrivateKey, message: Vec<u8>) {
        let message = PersonalMessage(message.into());
        let signature = signer.sign_personal_message(&message).unwrap();
        let UserSignature::Simple(SimpleSignature::Secp384r1 {
            signature: raw_signature,
            ..
        }) = &signature
        else {
            panic!("expected a secp384r1 signature");
        };
        let raw_signature = p384::ecdsa::Signature::from_slice(raw_signature.inner()).unwrap();
        assert!(!bool::from(raw_signature.s().is_high()));

        signer
            .verifying_key()
            .verify_personal_message(&message, &signature)
            .unwrap();
        Secp384r1Verifier::new()
            .verify_personal_message(&message, &signature)
            .unwrap();
    }
}
