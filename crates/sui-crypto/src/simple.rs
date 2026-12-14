use crate::SignatureError;
use signature::Verifier;
use sui_sdk_types::SimpleSignature;
use sui_sdk_types::UserSignature;

pub struct SimpleVerifier;

impl Verifier<SimpleSignature> for SimpleVerifier {
    #[allow(unused_variables)]
    fn verify(&self, message: &[u8], signature: &SimpleSignature) -> Result<(), SignatureError> {
        match signature {
            #[cfg(feature = "ed25519")]
            SimpleSignature::Ed25519 {
                signature,
                public_key,
            } => {
                let verifying_key = crate::ed25519::Ed25519VerifyingKey::new(public_key)?;
                verifying_key.verify(message, signature)
            }
            #[cfg(not(feature = "ed25519"))]
            SimpleSignature::Ed25519 { .. } => Err(SignatureError::from_source(
                "support for ed25519 is not enabled",
            )),
            #[cfg(feature = "secp256k1")]
            SimpleSignature::Secp256k1 {
                signature,
                public_key,
            } => {
                let verifying_key = crate::secp256k1::Secp256k1VerifyingKey::new(public_key)?;
                verifying_key.verify(message, signature)
            }
            #[cfg(not(feature = "secp256k1"))]
            SimpleSignature::Secp256k1 { .. } => Err(SignatureError::from_source(
                "support for secp256k1 is not enabled",
            )),
            #[cfg(feature = "secp256r1")]
            SimpleSignature::Secp256r1 {
                signature,
                public_key,
            } => {
                let verifying_key = crate::secp256r1::Secp256r1VerifyingKey::new(public_key)?;
                verifying_key.verify(message, signature)
            }
            #[cfg(not(feature = "secp256r1"))]
            SimpleSignature::Secp256r1 { .. } => Err(SignatureError::from_source(
                "support for secp256r1 is not enabled",
            )),
            #[cfg(feature = "mldsa65")]
            SimpleSignature::MlDsa65 {
                signature,
                public_key,
            } => {
                let verifying_key = crate::mldsa65::MlDsa65VerifyingKey::new(public_key)?;
                verifying_key.verify(message, signature.as_ref())
            }
            #[cfg(not(feature = "mldsa65"))]
            SimpleSignature::MlDsa65 { .. } => Err(SignatureError::from_source(
                "support for mldsa65 is not enabled",
            )),
            #[cfg(feature = "secp384r1")]
            SimpleSignature::Secp384r1 {
                signature,
                public_key,
            } => {
                let verifying_key = crate::secp384r1::Secp384r1VerifyingKey::new(public_key)?;
                verifying_key.verify(message, signature)
            }
            #[cfg(not(feature = "secp384r1"))]
            SimpleSignature::Secp384r1 { .. } => Err(SignatureError::from_source(
                "support for secp384r1 is not enabled",
            )),
            _ => Err(SignatureError::from_source("unknown signature scheme")),
        }
    }
}

impl Verifier<UserSignature> for SimpleVerifier {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        let UserSignature::Simple(signature) = signature else {
            return Err(SignatureError::from_source("not a simple signature"));
        };

        <Self as Verifier<SimpleSignature>>::verify(self, message, signature)
    }
}

#[cfg(any(
    feature = "ed25519",
    feature = "secp256r1",
    feature = "secp384r1",
    feature = "secp256k1",
    feature = "mldsa65",
))]
#[cfg_attr(
    doc_cfg,
    doc(cfg(any(
        feature = "ed25519",
        feature = "secp256r1",
        feature = "secp384r1",
        feature = "secp256k1",
        feature = "mldsa65",
    )))
)]
#[rustfmt::skip]
pub use keypair::{SimpleKeypair, SimpleVerifiyingKey};

#[cfg(any(
    feature = "ed25519",
    feature = "secp256r1",
    feature = "secp384r1",
    feature = "secp256k1",
    feature = "mldsa65",
))]
#[cfg_attr(
    doc_cfg,
    doc(cfg(any(
        feature = "ed25519",
        feature = "secp256r1",
        feature = "secp384r1",
        feature = "secp256k1",
        feature = "mldsa65",
    )))
)]
mod keypair {
    use crate::SignatureError;
    use signature::Signer;
    use signature::Verifier;
    use sui_sdk_types::MultisigMemberPublicKey;
    use sui_sdk_types::SignatureScheme;
    use sui_sdk_types::SimpleSignature;
    use sui_sdk_types::UserSignature;

    #[derive(Debug, Clone)]
    pub struct SimpleKeypair {
        inner: InnerKeypair,
    }

    #[derive(Debug, Clone)]
    enum InnerKeypair {
        #[cfg(feature = "ed25519")]
        Ed25519(crate::ed25519::Ed25519PrivateKey),
        #[cfg(feature = "secp256k1")]
        Secp256k1(crate::secp256k1::Secp256k1PrivateKey),
        #[cfg(feature = "secp256r1")]
        Secp256r1(crate::secp256r1::Secp256r1PrivateKey),
        #[cfg(feature = "secp384r1")]
        Secp384r1(crate::secp384r1::Secp384r1PrivateKey),
        #[cfg(feature = "mldsa65")]
        MlDsa65(crate::mldsa65::MlDsa65PrivateKey),
    }

    impl SimpleKeypair {
        pub fn scheme(&self) -> SignatureScheme {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerKeypair::Ed25519(private_key) => private_key.scheme(),
                #[cfg(feature = "secp256k1")]
                InnerKeypair::Secp256k1(private_key) => private_key.scheme(),
                #[cfg(feature = "secp256r1")]
                InnerKeypair::Secp256r1(private_key) => private_key.scheme(),
                #[cfg(feature = "secp384r1")]
                InnerKeypair::Secp384r1(private_key) => private_key.scheme(),
                #[cfg(feature = "mldsa65")]
                InnerKeypair::MlDsa65(private_key) => private_key.scheme(),
            }
        }

        pub fn verifying_key(&self) -> SimpleVerifiyingKey {
            let verifying_key = match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerKeypair::Ed25519(private_key) => {
                    InnerVerifyingKey::Ed25519(private_key.verifying_key())
                }
                #[cfg(feature = "secp256k1")]
                InnerKeypair::Secp256k1(private_key) => {
                    InnerVerifyingKey::Secp256k1(private_key.verifying_key())
                }
                #[cfg(feature = "secp256r1")]
                InnerKeypair::Secp256r1(private_key) => {
                    InnerVerifyingKey::Secp256r1(private_key.verifying_key())
                }
                #[cfg(feature = "secp384r1")]
                InnerKeypair::Secp384r1(private_key) => {
                    InnerVerifyingKey::Secp384r1(private_key.verifying_key())
                }
                #[cfg(feature = "mldsa65")]
                InnerKeypair::MlDsa65(private_key) => {
                    InnerVerifyingKey::MlDsa65(private_key.verifying_key())
                }
            };

            SimpleVerifiyingKey {
                inner: verifying_key,
            }
        }

        pub fn public_key(&self) -> MultisigMemberPublicKey {
            self.verifying_key().public_key()
        }

        #[cfg(feature = "pem")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
        /// Deserialize PKCS#8 private key from ASN.1 DER-encoded data (binary format).
        pub fn from_der(bytes: &[u8]) -> Result<Self, SignatureError> {
            let private_key =
                pkcs8::PrivateKeyInfo::try_from(bytes).map_err(SignatureError::from_source)?;

            match private_key
                .algorithm
                .oids()
                .map_err(SignatureError::from_source)?
            {
                #[cfg(feature = "ed25519")]
                (ed25519_dalek::pkcs8::ALGORITHM_OID, None) => private_key
                    .try_into()
                    .map(crate::ed25519::Ed25519PrivateKey::from_dalek)
                    .map(InnerKeypair::Ed25519)
                    .map_err(SignatureError::from_source),

                #[cfg(feature = "secp256r1")]
                (
                    p256::elliptic_curve::ALGORITHM_OID,
                    Some(<p256::NistP256 as pkcs8::AssociatedOid>::OID),
                ) => private_key
                    .try_into()
                    .map(crate::secp256r1::Secp256r1PrivateKey::from_p256)
                    .map(InnerKeypair::Secp256r1)
                    .map_err(SignatureError::from_source),

                #[cfg(feature = "secp256k1")]
                (
                    k256::elliptic_curve::ALGORITHM_OID,
                    Some(<k256::Secp256k1 as pkcs8::AssociatedOid>::OID),
                ) => private_key
                    .try_into()
                    .map(crate::secp256k1::Secp256k1PrivateKey::from_k256)
                    .map(InnerKeypair::Secp256k1)
                    .map_err(SignatureError::from_source),

                _ => Err(SignatureError::from_source(
                    "unsupported or invalid private key type",
                )),
            }
            .map(|inner| Self { inner })
        }

        #[cfg(feature = "pem")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
        /// Serialize this private key as DER-encoded PKCS#8
        pub fn to_der(&self) -> Result<Vec<u8>, SignatureError> {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerKeypair::Ed25519(private_key) => private_key.to_der(),
                #[cfg(feature = "secp256k1")]
                InnerKeypair::Secp256k1(private_key) => private_key.to_der(),
                #[cfg(feature = "secp256r1")]
                InnerKeypair::Secp256r1(private_key) => private_key.to_der(),
                #[cfg(feature = "secp384r1")]
                InnerKeypair::Secp384r1(_) => Err(SignatureError::from_source(
                    "pem encoding is not supported for secp384r1",
                )),
                #[cfg(feature = "mldsa65")]
                InnerKeypair::MlDsa65(_) => Err(SignatureError::from_source(
                    "pem encoding is not supported for mldsa65",
                )),
            }
        }

        #[cfg(feature = "pem")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
        /// Deserialize PKCS#8-encoded private key from PEM.
        pub fn from_pem(s: &str) -> Result<Self, SignatureError> {
            use pkcs8::der::pem::PemLabel;

            let (label, doc) =
                pkcs8::SecretDocument::from_pem(s).map_err(SignatureError::from_source)?;
            pkcs8::PrivateKeyInfo::validate_pem_label(label)
                .map_err(SignatureError::from_source)?;
            Self::from_der(doc.as_bytes())
        }

        #[cfg(feature = "pem")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
        /// Serialize this private key as DER-encoded PKCS#8
        pub fn to_pem(&self) -> Result<String, SignatureError> {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerKeypair::Ed25519(private_key) => private_key.to_pem(),
                #[cfg(feature = "secp256k1")]
                InnerKeypair::Secp256k1(private_key) => private_key.to_pem(),
                #[cfg(feature = "secp256r1")]
                InnerKeypair::Secp256r1(private_key) => private_key.to_pem(),
                #[cfg(feature = "secp384r1")]
                InnerKeypair::Secp384r1(_) => Err(SignatureError::from_source(
                    "pem encoding is not supported for secp384r1",
                )),
                #[cfg(feature = "mldsa65")]
                InnerKeypair::MlDsa65(_) => Err(SignatureError::from_source(
                    "pem encoding is not supported for mldsa65",
                )),
            }
        }

        /// Build a keypair from the scheme flag and key bytes of a decoded
        /// `flag || private_key` payload.
        ///
        /// Only the simple schemes (Ed25519, Secp256k1, Secp256r1, ML-DSA-65,
        /// Secp384r1) are accepted, matching the upstream `sui-types` parser.
        fn from_flagged_key_bytes(
            scheme: SignatureScheme,
            key: Vec<u8>,
        ) -> Result<Self, SignatureError> {
            let inner = match scheme {
                #[cfg(feature = "ed25519")]
                SignatureScheme::Ed25519 => InnerKeypair::Ed25519(
                    crate::ed25519::Ed25519PrivateKey::from_flagged_key_bytes(scheme, key)?,
                ),
                #[cfg(feature = "secp256k1")]
                SignatureScheme::Secp256k1 => InnerKeypair::Secp256k1(
                    crate::secp256k1::Secp256k1PrivateKey::from_flagged_key_bytes(scheme, key)?,
                ),
                #[cfg(feature = "secp256r1")]
                SignatureScheme::Secp256r1 => InnerKeypair::Secp256r1(
                    crate::secp256r1::Secp256r1PrivateKey::from_flagged_key_bytes(scheme, key)?,
                ),
                #[cfg(feature = "secp384r1")]
                SignatureScheme::Secp384r1 => InnerKeypair::Secp384r1(
                    crate::secp384r1::Secp384r1PrivateKey::from_flagged_key_bytes(scheme, key)?,
                ),
                #[cfg(feature = "mldsa65")]
                SignatureScheme::MlDsa65 => InnerKeypair::MlDsa65(
                    crate::mldsa65::MlDsa65PrivateKey::from_flagged_key_bytes(scheme, key)?,
                ),
                other => {
                    return Err(SignatureError::from_source(format!(
                        "unsupported scheme `{}` in private key encoding",
                        other.name(),
                    )));
                }
            };
            Ok(Self { inner })
        }

        #[cfg(feature = "bech32")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "bech32")))]
        /// Decode a Bech32 `suiprivkey` string produced by the Sui CLI.
        ///
        /// The leading flag byte selects the scheme. Only the simple schemes
        /// (Ed25519, Secp256k1, Secp256r1, ML-DSA-65, Secp384r1) are accepted,
        /// matching the upstream `sui-types` parser.
        pub fn from_suiprivkey(s: &str) -> Result<Self, SignatureError> {
            let (scheme, key) = crate::suipriv::decode(s)?;
            Self::from_flagged_key_bytes(scheme, key)
        }

        #[cfg(feature = "bech32")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "bech32")))]
        /// Encode this private key as a Bech32 `suiprivkey` string.
        pub fn to_suiprivkey(&self) -> Result<String, SignatureError> {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerKeypair::Ed25519(private_key) => private_key.to_suiprivkey(),
                #[cfg(feature = "secp256k1")]
                InnerKeypair::Secp256k1(private_key) => private_key.to_suiprivkey(),
                #[cfg(feature = "secp256r1")]
                InnerKeypair::Secp256r1(private_key) => private_key.to_suiprivkey(),
                #[cfg(feature = "secp384r1")]
                InnerKeypair::Secp384r1(private_key) => private_key.to_suiprivkey(),
                #[cfg(feature = "mldsa65")]
                InnerKeypair::MlDsa65(private_key) => private_key.to_suiprivkey(),
            }
        }

        /// Decode a Base64 `flag || private_key` string, the legacy keystore
        /// format used for entries of the Sui CLI's `sui.keystore` file.
        ///
        /// The leading flag byte selects the scheme. Only the simple schemes
        /// (Ed25519, Secp256k1, Secp256r1, ML-DSA-65, Secp384r1) are accepted,
        /// matching the upstream `sui-types` parser.
        pub fn from_base64(s: &str) -> Result<Self, SignatureError> {
            let (scheme, key) = crate::suipriv::decode_base64(s)?;
            Self::from_flagged_key_bytes(scheme, key)
        }

        /// Encode this private key as a Base64 `flag || private_key` string,
        /// the legacy keystore format used for entries of the Sui CLI's
        /// `sui.keystore` file.
        pub fn to_base64(&self) -> String {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerKeypair::Ed25519(private_key) => private_key.to_base64(),
                #[cfg(feature = "secp256k1")]
                InnerKeypair::Secp256k1(private_key) => private_key.to_base64(),
                #[cfg(feature = "secp256r1")]
                InnerKeypair::Secp256r1(private_key) => private_key.to_base64(),
                #[cfg(feature = "secp384r1")]
                InnerKeypair::Secp384r1(private_key) => private_key.to_base64(),
                #[cfg(feature = "mldsa65")]
                InnerKeypair::MlDsa65(private_key) => private_key.to_base64(),
            }
        }
    }

    impl Signer<SimpleSignature> for SimpleKeypair {
        /// Signs with the underlying classical scheme.
        ///
        /// ML-DSA-65 cannot use this interface because signing requires fresh
        /// per-signature randomness. Since `SimpleKeypair` hides the concrete
        /// scheme, this is checked at runtime and ML-DSA users must use
        /// [`signature::RandomizedSigner`] instead.
        //
        // When only `mldsa65` is enabled, `message` is unused because the only
        // match arm returns the error above.
        #[cfg_attr(
            not(any(
                feature = "ed25519",
                feature = "secp256k1",
                feature = "secp256r1",
                feature = "secp384r1"
            )),
            allow(unused_variables)
        )]
        fn try_sign(&self, message: &[u8]) -> Result<SimpleSignature, SignatureError> {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerKeypair::Ed25519(private_key) => private_key.try_sign(message),
                #[cfg(feature = "secp256k1")]
                InnerKeypair::Secp256k1(private_key) => private_key.try_sign(message),
                #[cfg(feature = "secp256r1")]
                InnerKeypair::Secp256r1(private_key) => private_key.try_sign(message),
                #[cfg(feature = "secp384r1")]
                InnerKeypair::Secp384r1(private_key) => private_key.try_sign(message),
                #[cfg(feature = "mldsa65")]
                InnerKeypair::MlDsa65(_) => Err(SignatureError::from_source(
                    "mldsa65 signing requires randomness; sign with RandomizedSigner",
                )),
            }
        }
    }

    /// Signs with any scheme; the deterministic ones ignore `rng`. Use this
    /// when the scheme is only known at run time, e.g. a key loaded from
    /// `suiprivkey`.
    #[cfg(feature = "mldsa65")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "mldsa65")))]
    impl signature::RandomizedSigner<SimpleSignature> for SimpleKeypair {
        fn try_sign_with_rng(
            &self,
            rng: &mut impl rand_core::CryptoRngCore,
            message: &[u8],
        ) -> Result<SimpleSignature, SignatureError> {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerKeypair::Ed25519(private_key) => private_key.try_sign(message),
                #[cfg(feature = "secp256k1")]
                InnerKeypair::Secp256k1(private_key) => private_key.try_sign(message),
                #[cfg(feature = "secp256r1")]
                InnerKeypair::Secp256r1(private_key) => private_key.try_sign(message),
                #[cfg(feature = "secp384r1")]
                InnerKeypair::Secp384r1(private_key) => private_key.try_sign(message),
                InnerKeypair::MlDsa65(private_key) => {
                    signature::RandomizedSigner::try_sign_with_rng(private_key, rng, message)
                }
            }
        }
    }

    #[cfg(feature = "mldsa65")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "mldsa65")))]
    impl signature::RandomizedSigner<UserSignature> for SimpleKeypair {
        fn try_sign_with_rng(
            &self,
            rng: &mut impl rand_core::CryptoRngCore,
            msg: &[u8],
        ) -> Result<UserSignature, SignatureError> {
            <Self as signature::RandomizedSigner<SimpleSignature>>::try_sign_with_rng(
                self, rng, msg,
            )
            .map(UserSignature::Simple)
        }
    }

    impl Signer<UserSignature> for SimpleKeypair {
        fn try_sign(&self, msg: &[u8]) -> Result<UserSignature, SignatureError> {
            <Self as Signer<SimpleSignature>>::try_sign(self, msg).map(UserSignature::Simple)
        }
    }

    #[cfg(feature = "ed25519")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "ed25519")))]
    impl From<crate::ed25519::Ed25519PrivateKey> for SimpleKeypair {
        fn from(private_key: crate::ed25519::Ed25519PrivateKey) -> Self {
            Self {
                inner: InnerKeypair::Ed25519(private_key),
            }
        }
    }

    #[cfg(feature = "secp256r1")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "secp256r1")))]
    impl From<crate::secp256r1::Secp256r1PrivateKey> for SimpleKeypair {
        fn from(private_key: crate::secp256r1::Secp256r1PrivateKey) -> Self {
            Self {
                inner: InnerKeypair::Secp256r1(private_key),
            }
        }
    }

    #[cfg(feature = "secp256k1")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "secp256k1")))]
    impl From<crate::secp256k1::Secp256k1PrivateKey> for SimpleKeypair {
        fn from(private_key: crate::secp256k1::Secp256k1PrivateKey) -> Self {
            Self {
                inner: InnerKeypair::Secp256k1(private_key),
            }
        }
    }

    #[cfg(feature = "secp384r1")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "secp384r1")))]
    impl From<crate::secp384r1::Secp384r1PrivateKey> for SimpleKeypair {
        fn from(private_key: crate::secp384r1::Secp384r1PrivateKey) -> Self {
            Self {
                inner: InnerKeypair::Secp384r1(private_key),
            }
        }
    }

    #[cfg(feature = "mldsa65")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "mldsa65")))]
    impl From<crate::mldsa65::MlDsa65PrivateKey> for SimpleKeypair {
        fn from(private_key: crate::mldsa65::MlDsa65PrivateKey) -> Self {
            Self {
                inner: InnerKeypair::MlDsa65(private_key),
            }
        }
    }

    #[derive(Debug, Clone, Eq, PartialEq)]
    pub struct SimpleVerifiyingKey {
        inner: InnerVerifyingKey,
    }

    #[derive(Debug, Clone, Eq, PartialEq)]
    enum InnerVerifyingKey {
        #[cfg(feature = "ed25519")]
        Ed25519(crate::ed25519::Ed25519VerifyingKey),
        #[cfg(feature = "secp256k1")]
        Secp256k1(crate::secp256k1::Secp256k1VerifyingKey),
        #[cfg(feature = "secp256r1")]
        Secp256r1(crate::secp256r1::Secp256r1VerifyingKey),
        #[cfg(feature = "secp384r1")]
        Secp384r1(crate::secp384r1::Secp384r1VerifyingKey),
        #[cfg(feature = "mldsa65")]
        MlDsa65(crate::mldsa65::MlDsa65VerifyingKey),
    }

    impl SimpleVerifiyingKey {
        pub fn scheme(&self) -> SignatureScheme {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerVerifyingKey::Ed25519(verifying_key) => verifying_key.public_key().scheme(),
                #[cfg(feature = "secp256k1")]
                InnerVerifyingKey::Secp256k1(verifying_key) => verifying_key.public_key().scheme(),
                #[cfg(feature = "secp256r1")]
                InnerVerifyingKey::Secp256r1(verifying_key) => verifying_key.public_key().scheme(),
                #[cfg(feature = "secp384r1")]
                InnerVerifyingKey::Secp384r1(verifying_key) => verifying_key.public_key().scheme(),
                #[cfg(feature = "mldsa65")]
                InnerVerifyingKey::MlDsa65(verifying_key) => verifying_key.public_key().scheme(),
            }
        }

        pub fn public_key(&self) -> MultisigMemberPublicKey {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerVerifyingKey::Ed25519(verifying_key) => {
                    MultisigMemberPublicKey::Ed25519(verifying_key.public_key())
                }
                #[cfg(feature = "secp256k1")]
                InnerVerifyingKey::Secp256k1(verifying_key) => {
                    MultisigMemberPublicKey::Secp256k1(verifying_key.public_key())
                }
                #[cfg(feature = "secp256r1")]
                InnerVerifyingKey::Secp256r1(verifying_key) => {
                    MultisigMemberPublicKey::Secp256r1(verifying_key.public_key())
                }
                #[cfg(feature = "secp384r1")]
                InnerVerifyingKey::Secp384r1(verifying_key) => {
                    MultisigMemberPublicKey::Secp384r1(verifying_key.public_key())
                }
                #[cfg(feature = "mldsa65")]
                InnerVerifyingKey::MlDsa65(verifying_key) => {
                    MultisigMemberPublicKey::MlDsa65(Box::new(verifying_key.public_key()))
                }
            }
        }

        /// Derive the `Address` that corresponds to this public key.
        pub fn derive_address(&self) -> sui_sdk_types::Address {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerVerifyingKey::Ed25519(verifying_key) => {
                    verifying_key.public_key().derive_address()
                }
                #[cfg(feature = "secp256k1")]
                InnerVerifyingKey::Secp256k1(verifying_key) => {
                    verifying_key.public_key().derive_address()
                }
                #[cfg(feature = "secp256r1")]
                InnerVerifyingKey::Secp256r1(verifying_key) => {
                    verifying_key.public_key().derive_address()
                }
                #[cfg(feature = "secp384r1")]
                InnerVerifyingKey::Secp384r1(verifying_key) => {
                    verifying_key.public_key().derive_address()
                }
                #[cfg(feature = "mldsa65")]
                InnerVerifyingKey::MlDsa65(verifying_key) => {
                    verifying_key.public_key().derive_address()
                }
            }
        }

        #[cfg(feature = "pem")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
        /// Deserialize public key from ASN.1 DER-encoded data (binary format).
        pub fn from_der(bytes: &[u8]) -> Result<Self, SignatureError> {
            let public_key = pkcs8::SubjectPublicKeyInfoRef::try_from(bytes)
                .map_err(SignatureError::from_source)?;

            match public_key
                .algorithm
                .oids()
                .map_err(SignatureError::from_source)?
            {
                #[cfg(feature = "ed25519")]
                (ed25519_dalek::pkcs8::ALGORITHM_OID, None) => public_key
                    .try_into()
                    .map(crate::ed25519::Ed25519VerifyingKey::from_dalek)
                    .map(InnerVerifyingKey::Ed25519)
                    .map_err(SignatureError::from_source),

                #[cfg(feature = "secp256r1")]
                (
                    p256::elliptic_curve::ALGORITHM_OID,
                    Some(<p256::NistP256 as pkcs8::AssociatedOid>::OID),
                ) => public_key
                    .try_into()
                    .map(crate::secp256r1::Secp256r1VerifyingKey::from_p256)
                    .map(InnerVerifyingKey::Secp256r1)
                    .map_err(SignatureError::from_source),

                #[cfg(feature = "secp256k1")]
                (
                    k256::elliptic_curve::ALGORITHM_OID,
                    Some(<k256::Secp256k1 as pkcs8::AssociatedOid>::OID),
                ) => public_key
                    .try_into()
                    .map(crate::secp256k1::Secp256k1VerifyingKey::from_k256)
                    .map(InnerVerifyingKey::Secp256k1)
                    .map_err(SignatureError::from_source),

                _ => Err(SignatureError::from_source(
                    "unsupported or invalid public key type",
                )),
            }
            .map(|inner| Self { inner })
        }

        #[cfg(feature = "pem")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
        /// Serialize this public key as DER-encoded data
        pub fn to_der(&self) -> Result<Vec<u8>, SignatureError> {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerVerifyingKey::Ed25519(verifying_key) => verifying_key.to_der(),
                #[cfg(feature = "secp256k1")]
                InnerVerifyingKey::Secp256k1(verifying_key) => verifying_key.to_der(),
                #[cfg(feature = "secp256r1")]
                InnerVerifyingKey::Secp256r1(verifying_key) => verifying_key.to_der(),
                #[cfg(feature = "secp384r1")]
                InnerVerifyingKey::Secp384r1(_) => Err(SignatureError::from_source(
                    "pem encoding is not supported for secp384r1",
                )),
                #[cfg(feature = "mldsa65")]
                InnerVerifyingKey::MlDsa65(_) => Err(SignatureError::from_source(
                    "pem encoding is not supported for mldsa65",
                )),
            }
        }

        #[cfg(feature = "pem")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
        /// Deserialize public key from PEM.
        pub fn from_pem(s: &str) -> Result<Self, SignatureError> {
            use pkcs8::der::pem::PemLabel;

            let (label, doc) = pkcs8::Document::from_pem(s).map_err(SignatureError::from_source)?;
            pkcs8::SubjectPublicKeyInfoRef::validate_pem_label(label)
                .map_err(SignatureError::from_source)?;
            Self::from_der(doc.as_bytes())
        }

        #[cfg(feature = "pem")]
        #[cfg_attr(doc_cfg, doc(cfg(feature = "pem")))]
        /// Serialize this public key as PEM
        pub fn to_pem(&self) -> Result<String, SignatureError> {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerVerifyingKey::Ed25519(verifying_key) => verifying_key.to_pem(),
                #[cfg(feature = "secp256k1")]
                InnerVerifyingKey::Secp256k1(verifying_key) => verifying_key.to_pem(),
                #[cfg(feature = "secp256r1")]
                InnerVerifyingKey::Secp256r1(verifying_key) => verifying_key.to_pem(),
                #[cfg(feature = "secp384r1")]
                InnerVerifyingKey::Secp384r1(_) => Err(SignatureError::from_source(
                    "pem encoding is not supported for secp384r1",
                )),
                #[cfg(feature = "mldsa65")]
                InnerVerifyingKey::MlDsa65(_) => Err(SignatureError::from_source(
                    "pem encoding is not supported for mldsa65",
                )),
            }
        }
    }

    impl Verifier<SimpleSignature> for SimpleVerifiyingKey {
        fn verify(
            &self,
            message: &[u8],
            signature: &SimpleSignature,
        ) -> Result<(), SignatureError> {
            match &self.inner {
                #[cfg(feature = "ed25519")]
                InnerVerifyingKey::Ed25519(verifying_key) => {
                    verifying_key.verify(message, signature)
                }
                #[cfg(feature = "secp256k1")]
                InnerVerifyingKey::Secp256k1(verifying_key) => {
                    verifying_key.verify(message, signature)
                }
                #[cfg(feature = "secp256r1")]
                InnerVerifyingKey::Secp256r1(verifying_key) => {
                    verifying_key.verify(message, signature)
                }
                #[cfg(feature = "secp384r1")]
                InnerVerifyingKey::Secp384r1(verifying_key) => {
                    verifying_key.verify(message, signature)
                }
                #[cfg(feature = "mldsa65")]
                InnerVerifyingKey::MlDsa65(verifying_key) => {
                    verifying_key.verify(message, signature)
                }
            }
        }
    }

    impl Verifier<UserSignature> for SimpleVerifiyingKey {
        fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
            let UserSignature::Simple(signature) = signature else {
                return Err(SignatureError::from_source("not a simple signature"));
            };

            <Self as Verifier<SimpleSignature>>::verify(self, message, signature)
        }
    }

    #[cfg(feature = "ed25519")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "ed25519")))]
    impl From<crate::ed25519::Ed25519VerifyingKey> for SimpleVerifiyingKey {
        fn from(verifying_key: crate::ed25519::Ed25519VerifyingKey) -> Self {
            Self {
                inner: InnerVerifyingKey::Ed25519(verifying_key),
            }
        }
    }

    #[cfg(feature = "secp256r1")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "secp256r1")))]
    impl From<crate::secp256r1::Secp256r1VerifyingKey> for SimpleVerifiyingKey {
        fn from(verifying_key: crate::secp256r1::Secp256r1VerifyingKey) -> Self {
            Self {
                inner: InnerVerifyingKey::Secp256r1(verifying_key),
            }
        }
    }

    #[cfg(feature = "secp256k1")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "secp256k1")))]
    impl From<crate::secp256k1::Secp256k1VerifyingKey> for SimpleVerifiyingKey {
        fn from(verifying_key: crate::secp256k1::Secp256k1VerifyingKey) -> Self {
            Self {
                inner: InnerVerifyingKey::Secp256k1(verifying_key),
            }
        }
    }

    #[cfg(feature = "secp384r1")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "secp384r1")))]
    impl From<crate::secp384r1::Secp384r1VerifyingKey> for SimpleVerifiyingKey {
        fn from(verifying_key: crate::secp384r1::Secp384r1VerifyingKey) -> Self {
            Self {
                inner: InnerVerifyingKey::Secp384r1(verifying_key),
            }
        }
    }

    #[cfg(feature = "mldsa65")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "mldsa65")))]
    impl From<crate::mldsa65::MlDsa65VerifyingKey> for SimpleVerifiyingKey {
        fn from(verifying_key: crate::mldsa65::MlDsa65VerifyingKey) -> Self {
            Self {
                inner: InnerVerifyingKey::MlDsa65(verifying_key),
            }
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::ed25519::Ed25519PrivateKey;
    use crate::ed25519::Ed25519VerifyingKey;
    use crate::mldsa65::MlDsa65PrivateKey;
    use crate::secp256k1::Secp256k1PrivateKey;
    use crate::secp256k1::Secp256k1VerifyingKey;
    use crate::secp256r1::Secp256r1PrivateKey;
    use crate::secp256r1::Secp256r1VerifyingKey;
    use crate::secp384r1::Secp384r1PrivateKey;
    use test_strategy::proptest;

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    #[proptest]
    fn ed25519_pem_der(signer: Ed25519PrivateKey) {
        //
        // Private Key
        //
        let public_key = signer.public_key();
        let ed25519_der = signer.to_der().unwrap();
        let ed25519_pem = signer.to_pem().unwrap();

        // der and pem round-trip
        let from_der = Ed25519PrivateKey::from_der(&ed25519_der).unwrap();
        assert_eq!(from_der.public_key(), public_key);
        let from_pem = Ed25519PrivateKey::from_pem(&ed25519_pem).unwrap();
        assert_eq!(from_pem.public_key(), public_key);

        // der and pem bytes don't convert to secp256r1 or secp256k1
        Secp256r1PrivateKey::from_der(&ed25519_der).unwrap_err();
        Secp256r1PrivateKey::from_pem(&ed25519_pem).unwrap_err();
        Secp256k1PrivateKey::from_der(&ed25519_der).unwrap_err();
        Secp256k1PrivateKey::from_pem(&ed25519_pem).unwrap_err();

        // SimpleKeypair parses
        let keypair_from_der = SimpleKeypair::from_der(&ed25519_der).unwrap();
        assert_eq!(ed25519_der, keypair_from_der.to_der().unwrap());
        let keypair_from_pem = SimpleKeypair::from_pem(&ed25519_pem).unwrap();
        assert_eq!(ed25519_pem, keypair_from_pem.to_pem().unwrap());

        //
        // Verifying Key
        //
        let verifying_key = signer.verifying_key();
        let der = verifying_key.to_der().unwrap();
        let pem = verifying_key.to_pem().unwrap();

        // der and pem round-trip
        let from_der = Ed25519VerifyingKey::from_der(&der).unwrap();
        assert_eq!(from_der.public_key(), public_key);
        let from_pem = Ed25519VerifyingKey::from_pem(&pem).unwrap();
        assert_eq!(from_pem.public_key(), public_key);

        // der and pem bytes don't convert to secp256r1 or secp256k1
        Secp256r1VerifyingKey::from_der(&der).unwrap_err();
        Secp256r1VerifyingKey::from_pem(&pem).unwrap_err();
        Secp256k1VerifyingKey::from_der(&der).unwrap_err();
        Secp256k1VerifyingKey::from_pem(&pem).unwrap_err();

        // SimpleKeypair parses
        let from_der = SimpleVerifiyingKey::from_der(&der).unwrap();
        assert_eq!(der, from_der.to_der().unwrap());
        let from_pem = SimpleVerifiyingKey::from_pem(&pem).unwrap();
        assert_eq!(pem, from_pem.to_pem().unwrap());
    }

    #[proptest]
    fn secp256r1_pem_der(signer: Secp256r1PrivateKey) {
        //
        // Private Key
        //
        let public_key = signer.public_key();
        let secp256r1_der = signer.to_der().unwrap();
        let secp256r1_pem = signer.to_pem().unwrap();

        // der and pem round-trip
        let from_der = Secp256r1PrivateKey::from_der(&secp256r1_der).unwrap();
        assert_eq!(from_der.public_key(), public_key);
        let from_pem = Secp256r1PrivateKey::from_pem(&secp256r1_pem).unwrap();
        assert_eq!(from_pem.public_key(), public_key);

        // der and pem bytes don't convert to ed25519 or secp256k1
        Ed25519PrivateKey::from_der(&secp256r1_der).unwrap_err();
        Ed25519PrivateKey::from_pem(&secp256r1_pem).unwrap_err();
        Secp256k1PrivateKey::from_der(&secp256r1_der).unwrap_err();
        Secp256k1PrivateKey::from_pem(&secp256r1_pem).unwrap_err();

        // SimpleKeypair parses
        let keypair_from_der = SimpleKeypair::from_der(&secp256r1_der).unwrap();
        assert_eq!(secp256r1_der, keypair_from_der.to_der().unwrap());
        let keypair_from_pem = SimpleKeypair::from_pem(&secp256r1_pem).unwrap();
        assert_eq!(secp256r1_pem, keypair_from_pem.to_pem().unwrap());

        //
        // Verifying Key
        //
        let verifying_key = signer.verifying_key();
        let der = verifying_key.to_der().unwrap();
        let pem = verifying_key.to_pem().unwrap();

        // der and pem round-trip
        let from_der = Secp256r1VerifyingKey::from_der(&der).unwrap();
        assert_eq!(from_der.public_key(), public_key);
        let from_pem = Secp256r1VerifyingKey::from_pem(&pem).unwrap();
        assert_eq!(from_pem.public_key(), public_key);

        // der and pem bytes don't convert to ed25519 or secp256k1
        Ed25519VerifyingKey::from_der(&der).unwrap_err();
        Ed25519VerifyingKey::from_pem(&pem).unwrap_err();
        Secp256k1VerifyingKey::from_der(&der).unwrap_err();
        Secp256k1VerifyingKey::from_pem(&pem).unwrap_err();

        // SimpleKeypair parses
        let from_der = SimpleVerifiyingKey::from_der(&der).unwrap();
        assert_eq!(der, from_der.to_der().unwrap());
        let from_pem = SimpleVerifiyingKey::from_pem(&pem).unwrap();
        assert_eq!(pem, from_pem.to_pem().unwrap());
    }

    #[proptest]
    fn secp256k1_pem_der(signer: Secp256k1PrivateKey) {
        //
        // Private Key
        //
        let public_key = signer.public_key();
        let secp256k1_der = signer.to_der().unwrap();
        let secp256k1_pem = signer.to_pem().unwrap();

        // der and pem round-trip
        let from_der = Secp256k1PrivateKey::from_der(&secp256k1_der).unwrap();
        assert_eq!(from_der.public_key(), public_key);
        let from_pem = Secp256k1PrivateKey::from_pem(&secp256k1_pem).unwrap();
        assert_eq!(from_pem.public_key(), public_key);

        // der and pem bytes don't convert to secp256r1 or ed25519
        Ed25519PrivateKey::from_der(&secp256k1_der).unwrap_err();
        Ed25519PrivateKey::from_pem(&secp256k1_pem).unwrap_err();
        Secp256r1PrivateKey::from_der(&secp256k1_der).unwrap_err();
        Secp256r1PrivateKey::from_pem(&secp256k1_pem).unwrap_err();

        // SimpleKeypair parses
        let keypair_from_der = SimpleKeypair::from_der(&secp256k1_der).unwrap();
        assert_eq!(secp256k1_der, keypair_from_der.to_der().unwrap());
        let keypair_from_pem = SimpleKeypair::from_pem(&secp256k1_pem).unwrap();
        assert_eq!(secp256k1_pem, keypair_from_pem.to_pem().unwrap());

        //
        // Verifying Key
        //
        let verifying_key = signer.verifying_key();
        let der = verifying_key.to_der().unwrap();
        let pem = verifying_key.to_pem().unwrap();

        // der and pem round-trip
        let from_der = Secp256k1VerifyingKey::from_der(&der).unwrap();
        assert_eq!(from_der.public_key(), public_key);
        let from_pem = Secp256k1VerifyingKey::from_pem(&pem).unwrap();
        assert_eq!(from_pem.public_key(), public_key);

        // der and pem bytes don't convert to ed25519 or secp256r1
        Ed25519VerifyingKey::from_der(&der).unwrap_err();
        Ed25519VerifyingKey::from_pem(&pem).unwrap_err();
        Secp256r1VerifyingKey::from_der(&der).unwrap_err();
        Secp256r1VerifyingKey::from_pem(&pem).unwrap_err();

        // SimpleKeypair parses
        let from_der = SimpleVerifiyingKey::from_der(&der).unwrap();
        assert_eq!(der, from_der.to_der().unwrap());
        let from_pem = SimpleVerifiyingKey::from_pem(&pem).unwrap();
        assert_eq!(pem, from_pem.to_pem().unwrap());
    }

    #[test]
    fn mldsa65_pem_der_unsupported() {
        let keypair = SimpleKeypair::from(MlDsa65PrivateKey::new([2; 32]));
        keypair.to_der().unwrap_err();
        keypair.to_pem().unwrap_err();

        let verifying_key = keypair.verifying_key();
        verifying_key.to_der().unwrap_err();
        verifying_key.to_pem().unwrap_err();
    }

    #[test]
    fn secp384r1_pem_der_unsupported() {
        let keypair = SimpleKeypair::from(Secp384r1PrivateKey::new([1; 48]));
        keypair.to_der().unwrap_err();
        keypair.to_pem().unwrap_err();

        let verifying_key = keypair.verifying_key();
        verifying_key.to_der().unwrap_err();
        verifying_key.to_pem().unwrap_err();
    }

    #[proptest]
    fn mldsa65_sign_and_verify(signer: MlDsa65PrivateKey, message: Vec<u8>, seed: u64) {
        use crate::test_util::TestRng;
        use signature::RandomizedSigner;
        use signature::Signer;

        let keypair = SimpleKeypair::from(signer.clone());
        assert_eq!(keypair.scheme(), sui_sdk_types::SignatureScheme::MlDsa65);
        assert_eq!(
            keypair.verifying_key(),
            SimpleVerifiyingKey::from(signer.verifying_key())
        );

        // `Signer` takes no rng, so ML-DSA-65 keys must sign through
        // `RandomizedSigner` instead.
        Signer::<SimpleSignature>::try_sign(&keypair, &message).unwrap_err();
        Signer::<UserSignature>::try_sign(&keypair, &message).unwrap_err();

        let signature: UserSignature = keypair
            .try_sign_with_rng(&mut TestRng(seed), &message)
            .unwrap();
        keypair
            .verifying_key()
            .verify(&message, &signature)
            .unwrap();
        SimpleVerifier.verify(&message, &signature).unwrap();

        // The signature is bound to both the message and the key.
        let mut other_message = message.clone();
        other_message.push(0);
        keypair
            .verifying_key()
            .verify(&other_message, &signature)
            .unwrap_err();
        let mut other_seed = *signer.seed();
        other_seed[0] ^= 1;
        SimpleKeypair::from(MlDsa65PrivateKey::new(other_seed))
            .verifying_key()
            .verify(&message, &signature)
            .unwrap_err();
    }

    // The classical schemes sign deterministically, so signing a
    // `SimpleKeypair` through `RandomizedSigner` must ignore the rng and
    // produce the same signature as `Signer`.
    #[proptest]
    fn randomized_signer_matches_signer_for_deterministic_schemes(
        ed25519: Ed25519PrivateKey,
        secp256k1: Secp256k1PrivateKey,
        secp256r1: Secp256r1PrivateKey,
        message: Vec<u8>,
        seed: u64,
    ) {
        use crate::test_util::TestRng;
        use signature::RandomizedSigner;
        use signature::Signer;

        for keypair in [
            SimpleKeypair::from(ed25519),
            SimpleKeypair::from(secp256k1),
            SimpleKeypair::from(secp256r1),
        ] {
            let expected: UserSignature = keypair.try_sign(&message).unwrap();
            let signature: UserSignature = keypair
                .try_sign_with_rng(&mut TestRng(seed), &message)
                .unwrap();
            assert_eq!(signature, expected);
        }
    }

    #[proptest]
    fn simple_verifying_key_derives_matching_address(
        ed25519: Ed25519PrivateKey,
        secp256k1: Secp256k1PrivateKey,
        secp256r1: Secp256r1PrivateKey,
        mldsa65: MlDsa65PrivateKey,
    ) {
        // SimpleVerifiyingKey::derive_address must agree with the address
        // derived from the scheme-specific public key.
        let expected = ed25519.public_key().derive_address();
        let keypair = SimpleKeypair::from(ed25519);
        assert_eq!(keypair.verifying_key().derive_address(), expected);

        let expected = secp256k1.public_key().derive_address();
        let keypair = SimpleKeypair::from(secp256k1);
        assert_eq!(keypair.verifying_key().derive_address(), expected);

        let expected = secp256r1.public_key().derive_address();
        let keypair = SimpleKeypair::from(secp256r1);
        assert_eq!(keypair.verifying_key().derive_address(), expected);

        let expected = mldsa65.public_key().derive_address();
        let keypair = SimpleKeypair::from(mldsa65);
        assert_eq!(keypair.verifying_key().derive_address(), expected);
    }

    // The two checks above for secp384r1, in a test of their own: P-384 is
    // slow in debug builds, so it runs fewer cases.
    #[proptest(cases = 32)]
    fn secp384r1_simple_keypair(signer: Secp384r1PrivateKey, message: Vec<u8>, seed: u64) {
        use crate::test_util::TestRng;
        use signature::RandomizedSigner;
        use signature::Signer;

        let expected = signer.public_key().derive_address();
        let keypair = SimpleKeypair::from(signer);
        assert_eq!(keypair.verifying_key().derive_address(), expected);

        let expected: UserSignature = keypair.try_sign(&message).unwrap();
        let signature: UserSignature = keypair
            .try_sign_with_rng(&mut TestRng(seed), &message)
            .unwrap();
        assert_eq!(signature, expected);
    }

    // Round-trip and rejection tests for the suiprivkey Bech32 format.
    //
    // These mirror the format produced by the Sui CLI and the upstream
    // `sui-types` crate. `EXPECTED_ED25519_VECTOR` is taken directly from
    // `crates/sui-types/src/unit_tests/crypto_tests.rs` in the main sui repo
    // and is included as a regression vector against any future encoding
    // drift.
    #[cfg(feature = "bech32")]
    mod bech32 {
        use super::*;
        use sui_sdk_types::SignatureScheme;

        #[cfg(target_arch = "wasm32")]
        use wasm_bindgen_test::wasm_bindgen_test as test;

        // Upstream test vector: `Ed25519KeyPair::generate(&mut StdRng::from_seed([0; 32]))`
        // encoded with `SuiKeyPair::encode()` produces this string. The leading
        // flag byte is 0x00 (Ed25519); the remaining 32 bytes are the private
        // key.
        const UPSTREAM_ED25519_SUIPRIVKEY: &str =
            "suiprivkey1qzdlfxn2qa2lj5uprl8pyhexs02sg2wrhdy7qaq50cqgnffw4c2477kg9h3";

        #[proptest]
        fn ed25519_round_trip(signer: Ed25519PrivateKey) {
            let encoded = signer.to_suiprivkey().unwrap();
            let decoded = Ed25519PrivateKey::from_suiprivkey(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            // SimpleKeypair dispatch agrees.
            let keypair = SimpleKeypair::from_suiprivkey(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(encoded, keypair.to_suiprivkey().unwrap());
        }

        #[proptest]
        fn secp256k1_round_trip(signer: Secp256k1PrivateKey) {
            let encoded = signer.to_suiprivkey().unwrap();
            let decoded = Secp256k1PrivateKey::from_suiprivkey(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            let keypair = SimpleKeypair::from_suiprivkey(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(encoded, keypair.to_suiprivkey().unwrap());
        }

        #[proptest]
        fn secp256r1_round_trip(signer: Secp256r1PrivateKey) {
            let encoded = signer.to_suiprivkey().unwrap();
            let decoded = Secp256r1PrivateKey::from_suiprivkey(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            let keypair = SimpleKeypair::from_suiprivkey(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(encoded, keypair.to_suiprivkey().unwrap());
        }

        #[proptest]
        fn mldsa65_round_trip(signer: MlDsa65PrivateKey) {
            let encoded = signer.to_suiprivkey().unwrap();
            let decoded = MlDsa65PrivateKey::from_suiprivkey(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            let keypair = SimpleKeypair::from_suiprivkey(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(
                keypair.verifying_key(),
                SimpleVerifiyingKey::from(signer.verifying_key())
            );
            assert_eq!(encoded, keypair.to_suiprivkey().unwrap());

            // Wrong-scheme per-scheme decoders reject it.
            Ed25519PrivateKey::from_suiprivkey(&encoded).unwrap_err();
            Secp256k1PrivateKey::from_suiprivkey(&encoded).unwrap_err();
            Secp256r1PrivateKey::from_suiprivkey(&encoded).unwrap_err();
        }

        // P-384 is slow in debug builds, so this runs fewer cases.
        #[proptest(cases = 32)]
        fn secp384r1_round_trip(signer: Secp384r1PrivateKey) {
            let encoded = signer.to_suiprivkey().unwrap();
            let decoded = Secp384r1PrivateKey::from_suiprivkey(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            let keypair = SimpleKeypair::from_suiprivkey(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(
                keypair.verifying_key(),
                SimpleVerifiyingKey::from(signer.verifying_key())
            );
            assert_eq!(encoded, keypair.to_suiprivkey().unwrap());

            // Wrong-scheme per-scheme decoders reject it.
            Secp256r1PrivateKey::from_suiprivkey(&encoded).unwrap_err();
            MlDsa65PrivateKey::from_suiprivkey(&encoded).unwrap_err();
        }

        #[test]
        fn upstream_ed25519_vector_round_trips() {
            let keypair = SimpleKeypair::from_suiprivkey(UPSTREAM_ED25519_SUIPRIVKEY).unwrap();
            assert_eq!(keypair.scheme(), SignatureScheme::Ed25519);
            assert_eq!(
                keypair.to_suiprivkey().unwrap(),
                UPSTREAM_ED25519_SUIPRIVKEY
            );

            // Per-scheme decoder accepts it too.
            Ed25519PrivateKey::from_suiprivkey(UPSTREAM_ED25519_SUIPRIVKEY).unwrap();
            // Wrong-scheme per-scheme decoders reject it.
            Secp256k1PrivateKey::from_suiprivkey(UPSTREAM_ED25519_SUIPRIVKEY).unwrap_err();
            Secp256r1PrivateKey::from_suiprivkey(UPSTREAM_ED25519_SUIPRIVKEY).unwrap_err();
            MlDsa65PrivateKey::from_suiprivkey(UPSTREAM_ED25519_SUIPRIVKEY).unwrap_err();
        }

        #[test]
        fn rejects_wrong_hrp() {
            // Same payload as the upstream Ed25519 vector but encoded with a
            // different HRP — must fail.
            let bytes = ::bech32::primitives::decode::CheckedHrpstring::new::<::bech32::Bech32>(
                UPSTREAM_ED25519_SUIPRIVKEY,
            )
            .unwrap()
            .byte_iter()
            .collect::<Vec<_>>();
            let wrong_hrp = ::bech32::Hrp::parse("notsui").unwrap();
            let encoded = ::bech32::encode::<::bech32::Bech32>(wrong_hrp, &bytes).unwrap();

            SimpleKeypair::from_suiprivkey(&encoded).unwrap_err();
            Ed25519PrivateKey::from_suiprivkey(&encoded).unwrap_err();
        }

        #[test]
        fn rejects_bech32m_checksum() {
            // Re-encode the upstream Ed25519 payload using the Bech32m
            // checksum variant. A correctly-implemented decoder must reject
            // this, since the suipriv format uses BIP-173 Bech32 only.
            let bytes = ::bech32::primitives::decode::CheckedHrpstring::new::<::bech32::Bech32>(
                UPSTREAM_ED25519_SUIPRIVKEY,
            )
            .unwrap()
            .byte_iter()
            .collect::<Vec<_>>();
            let hrp = ::bech32::Hrp::parse("suiprivkey").unwrap();
            let bech32m = ::bech32::encode::<::bech32::Bech32m>(hrp, &bytes).unwrap();
            assert_ne!(bech32m, UPSTREAM_ED25519_SUIPRIVKEY);

            SimpleKeypair::from_suiprivkey(&bech32m).unwrap_err();
            Ed25519PrivateKey::from_suiprivkey(&bech32m).unwrap_err();
        }
    }

    // Round-trip and rejection tests for the legacy Base64 keystore format.
    //
    // The payload is the same `flag || private_key` bytes as the Bech32
    // `suiprivkey` format, encoded as plain Base64 instead. This is the
    // encoding used for entries of the Sui CLI's `sui.keystore` file.
    mod base64 {
        use super::*;
        use sui_sdk_types::SignatureScheme;

        #[cfg(target_arch = "wasm32")]
        use wasm_bindgen_test::wasm_bindgen_test as test;

        // The same payload as the bech32 module's upstream Ed25519 vector
        // (`Ed25519KeyPair::generate(&mut StdRng::from_seed([0; 32]))`),
        // Base64-encoded: 0x00 flag byte followed by the 32 private key
        // bytes.
        const UPSTREAM_ED25519_BASE64: &str = "AJv0mmoHVflTgR/OEl8mg9UEKcO7SeB0FH4AiaUurhVf";

        #[proptest]
        fn ed25519_round_trip(signer: Ed25519PrivateKey) {
            let encoded = signer.to_base64();
            let decoded = Ed25519PrivateKey::from_base64(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            // SimpleKeypair dispatch agrees.
            let keypair = SimpleKeypair::from_base64(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(encoded, keypair.to_base64());
        }

        #[proptest]
        fn secp256k1_round_trip(signer: Secp256k1PrivateKey) {
            let encoded = signer.to_base64();
            let decoded = Secp256k1PrivateKey::from_base64(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            let keypair = SimpleKeypair::from_base64(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(encoded, keypair.to_base64());
        }

        #[proptest]
        fn secp256r1_round_trip(signer: Secp256r1PrivateKey) {
            let encoded = signer.to_base64();
            let decoded = Secp256r1PrivateKey::from_base64(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            let keypair = SimpleKeypair::from_base64(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(encoded, keypair.to_base64());
        }

        #[proptest]
        fn mldsa65_round_trip(signer: MlDsa65PrivateKey) {
            let encoded = signer.to_base64();
            let decoded = MlDsa65PrivateKey::from_base64(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            let keypair = SimpleKeypair::from_base64(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(
                keypair.verifying_key(),
                SimpleVerifiyingKey::from(signer.verifying_key())
            );
            assert_eq!(encoded, keypair.to_base64());

            // Wrong-scheme per-scheme decoders reject it.
            Ed25519PrivateKey::from_base64(&encoded).unwrap_err();
            Secp256k1PrivateKey::from_base64(&encoded).unwrap_err();
            Secp256r1PrivateKey::from_base64(&encoded).unwrap_err();
        }

        // P-384 is slow in debug builds, so this runs fewer cases.
        #[proptest(cases = 32)]
        fn secp384r1_round_trip(signer: Secp384r1PrivateKey) {
            let encoded = signer.to_base64();
            let decoded = Secp384r1PrivateKey::from_base64(&encoded).unwrap();
            assert_eq!(decoded.public_key(), signer.public_key());

            let keypair = SimpleKeypair::from_base64(&encoded).unwrap();
            assert_eq!(keypair.scheme(), signer.scheme());
            assert_eq!(encoded, keypair.to_base64());

            // Wrong-scheme per-scheme decoders reject it.
            Secp256r1PrivateKey::from_base64(&encoded).unwrap_err();
            MlDsa65PrivateKey::from_base64(&encoded).unwrap_err();
        }

        #[test]
        fn upstream_ed25519_vector_round_trips() {
            let keypair = SimpleKeypair::from_base64(UPSTREAM_ED25519_BASE64).unwrap();
            assert_eq!(keypair.scheme(), SignatureScheme::Ed25519);
            assert_eq!(keypair.to_base64(), UPSTREAM_ED25519_BASE64);

            // Per-scheme decoder accepts it too.
            Ed25519PrivateKey::from_base64(UPSTREAM_ED25519_BASE64).unwrap();
            // Wrong-scheme per-scheme decoders reject it.
            Secp256k1PrivateKey::from_base64(UPSTREAM_ED25519_BASE64).unwrap_err();
            Secp256r1PrivateKey::from_base64(UPSTREAM_ED25519_BASE64).unwrap_err();
            MlDsa65PrivateKey::from_base64(UPSTREAM_ED25519_BASE64).unwrap_err();
        }

        #[cfg(feature = "bech32")]
        #[test]
        fn agrees_with_suiprivkey_encoding() {
            // Both encodings carry the same payload, so converting between
            // them must be lossless.
            let keypair = SimpleKeypair::from_base64(UPSTREAM_ED25519_BASE64).unwrap();
            let suiprivkey = keypair.to_suiprivkey().unwrap();
            let round_tripped = SimpleKeypair::from_suiprivkey(&suiprivkey).unwrap();
            assert_eq!(round_tripped.to_base64(), UPSTREAM_ED25519_BASE64);
        }

        #[test]
        fn rejects_invalid_input() {
            // Not Base64 at all.
            SimpleKeypair::from_base64("not base64!").unwrap_err();
            Ed25519PrivateKey::from_base64("not base64!").unwrap_err();

            // Valid Base64 but an empty payload (no flag byte).
            SimpleKeypair::from_base64("").unwrap_err();

            // Valid Base64 but an unknown scheme flag (0xff).
            use base64ct::Encoding;
            let payload = base64ct::Base64::decode_vec(UPSTREAM_ED25519_BASE64).unwrap();
            let mut bad_flag_payload = payload.clone();
            bad_flag_payload[0] = 0xff;
            let bad_flag = base64ct::Base64::encode_string(&bad_flag_payload);
            SimpleKeypair::from_base64(&bad_flag).unwrap_err();

            // Valid Base64 and flag but truncated key bytes.
            let truncated = base64ct::Base64::encode_string(&payload[..16]);
            SimpleKeypair::from_base64(&truncated).unwrap_err();

            // The ML-DSA-65 flag with a seed one byte short.
            let mut short_seed = vec![SignatureScheme::MlDsa65.to_u8()];
            short_seed.extend_from_slice(&[0; MlDsa65PrivateKey::LENGTH - 1]);
            let short_seed = base64ct::Base64::encode_string(&short_seed);
            SimpleKeypair::from_base64(&short_seed).unwrap_err();
            MlDsa65PrivateKey::from_base64(&short_seed).unwrap_err();
        }

        #[test]
        fn rejects_invalid_ecdsa_scalar() {
            // Zero is not a valid secp256k1, secp256r1 or secp384r1 private
            // key. The payload is untrusted input, so decoding must return an
            // error rather than panic.
            use base64ct::Encoding;
            for (scheme, length) in [
                (SignatureScheme::Secp256k1, 32),
                (SignatureScheme::Secp256r1, 32),
                (SignatureScheme::Secp384r1, 48),
            ] {
                let mut payload = vec![scheme.to_u8()];
                payload.extend_from_slice(&vec![0; length]);
                let encoded = base64ct::Base64::encode_string(&payload);

                SimpleKeypair::from_base64(&encoded).unwrap_err();
            }
            // A secp384r1 key one byte short is rejected rather than padded.
            let mut payload = vec![SignatureScheme::Secp384r1.to_u8()];
            payload.extend_from_slice(&[1; Secp384r1PrivateKey::LENGTH - 1]);
            let encoded = base64ct::Base64::encode_string(&payload);
            Secp384r1PrivateKey::from_base64(&encoded).unwrap_err();
        }
    }
}
