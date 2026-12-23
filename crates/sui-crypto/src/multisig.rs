use crate::SignatureError;
use crate::Verifier;
use sui_sdk_types::MultisigAggregatedSignature;
use sui_sdk_types::MultisigCommittee;
use sui_sdk_types::MultisigMemberPublicKey;
use sui_sdk_types::MultisigMemberSignature;
use sui_sdk_types::UserSignature;

#[derive(Default, Debug, Clone, PartialEq)]
pub struct MultisigVerifier {
    #[cfg(feature = "zklogin")]
    zklogin_verifier: Option<crate::zklogin::ZkloginVerifier>,
}

impl MultisigVerifier {
    pub fn new() -> Self {
        Default::default()
    }

    fn verify_member_signature(
        &self,
        message: &[u8],
        member_public_key: &MultisigMemberPublicKey,
        signature: &MultisigMemberSignature,
    ) -> Result<(), SignatureError> {
        match (member_public_key, signature) {
            #[cfg(not(feature = "ed25519"))]
            (MultisigMemberPublicKey::Ed25519(_), MultisigMemberSignature::Ed25519(_)) => Err(
                SignatureError::from_source("support for ed25519 is not enabled"),
            ),
            #[cfg(feature = "ed25519")]
            (
                MultisigMemberPublicKey::Ed25519(ed25519_public_key),
                MultisigMemberSignature::Ed25519(ed25519_signature),
            ) => crate::ed25519::Ed25519VerifyingKey::new(ed25519_public_key)?
                .verify(message, ed25519_signature),

            #[cfg(not(feature = "secp256k1"))]
            (MultisigMemberPublicKey::Secp256k1(_), MultisigMemberSignature::Secp256k1(_)) => Err(
                SignatureError::from_source("support for secp256k1 is not enabled"),
            ),
            #[cfg(feature = "secp256k1")]
            (
                MultisigMemberPublicKey::Secp256k1(k1_public_key),
                MultisigMemberSignature::Secp256k1(k1_signature),
            ) => crate::secp256k1::Secp256k1VerifyingKey::new(k1_public_key)?
                .verify(message, k1_signature),

            #[cfg(not(feature = "secp256r1"))]
            (MultisigMemberPublicKey::Secp256r1(_), MultisigMemberSignature::Secp256r1(_)) => Err(
                SignatureError::from_source("support for secp256r1 is not enabled"),
            ),
            #[cfg(feature = "secp256r1")]
            (
                MultisigMemberPublicKey::Secp256r1(r1_public_key),
                MultisigMemberSignature::Secp256r1(r1_signature),
            ) => crate::secp256r1::Secp256r1VerifyingKey::new(r1_public_key)?
                .verify(message, r1_signature),

            #[cfg(not(feature = "secp384r1"))]
            (MultisigMemberPublicKey::Secp384r1(_), MultisigMemberSignature::Secp384r1(_)) => Err(
                SignatureError::from_source("support for secp384r1 is not enabled"),
            ),
            #[cfg(feature = "secp384r1")]
            (
                MultisigMemberPublicKey::Secp384r1(public_key),
                MultisigMemberSignature::Secp384r1(signature),
            ) => {
                crate::secp384r1::Secp384r1VerifyingKey::new(public_key)?.verify(message, signature)
            }

            #[cfg(not(feature = "zklogin"))]
            (MultisigMemberPublicKey::ZkLogin(_), MultisigMemberSignature::ZkLogin(_)) => Err(
                SignatureError::from_source("support for zklogin is not enabled"),
            ),
            #[cfg(feature = "zklogin")]
            (
                MultisigMemberPublicKey::ZkLogin(zklogin_identifier),
                MultisigMemberSignature::ZkLogin(zklogin_authenticator),
            ) => {
                let zklogin_verifier = self
                    .zklogin_verifier()
                    .ok_or_else(|| SignatureError::from_source("no zklogin verifier provided"))?;

                // verify that the member identifier and the authenticator match
                if zklogin_identifier != zklogin_authenticator.inputs.public_identifier() {
                    return Err(SignatureError::from_source(
                        "member zklogin identifier does not match signature",
                    ));
                }

                zklogin_verifier.verify(message, zklogin_authenticator.as_ref())
            }

            #[cfg(not(feature = "zklogin"))]
            (
                MultisigMemberPublicKey::VersionedZkLogin(_),
                MultisigMemberSignature::VersionedZkLogin(_),
            ) => Err(SignatureError::from_source(
                "support for zklogin is not enabled",
            )),
            #[cfg(feature = "zklogin")]
            (
                MultisigMemberPublicKey::VersionedZkLogin(id),
                MultisigMemberSignature::VersionedZkLogin(auth),
            ) => {
                if *id != auth.public_identifier() {
                    return Err(SignatureError::from_source("V2 member identifier mismatch"));
                }
                self.zklogin_verifier()
                    .ok_or_else(|| SignatureError::from_source("no zklogin verifier provided"))?
                    .verify(message, auth.as_ref())
            }

            #[cfg(not(feature = "passkey"))]
            (MultisigMemberPublicKey::Passkey(_), MultisigMemberSignature::Passkey(_)) => Err(
                SignatureError::from_source("support for passkey is not enabled"),
            ),
            #[cfg(feature = "passkey")]
            (
                MultisigMemberPublicKey::Passkey(passkey_public_key),
                MultisigMemberSignature::Passkey(passkey_authenticator),
            ) => {
                // Verify that the member pubkey matches the authenticator
                if passkey_public_key != &passkey_authenticator.public_key() {
                    return Err(SignatureError::from_source(
                        "member passkey public_key does not match authenticator",
                    ));
                }

                crate::passkey::PasskeyVerifier::default().verify(message, passkey_authenticator)
            }

            #[cfg(not(feature = "mldsa65"))]
            (MultisigMemberPublicKey::MlDsa65(_), MultisigMemberSignature::MlDsa65(_)) => Err(
                SignatureError::from_source("support for mldsa65 is not enabled"),
            ),
            #[cfg(feature = "mldsa65")]
            (
                MultisigMemberPublicKey::MlDsa65(public_key),
                MultisigMemberSignature::MlDsa65(signature),
            ) => crate::mldsa65::MlDsa65VerifyingKey::new(public_key)?
                .verify(message, signature.as_ref()),
            _ => Err(SignatureError::from_source(
                "member and signature scheme do not match",
            )),
        }
    }
}

/// Check the member keys that Sui decodes for every member of a committee, including a member
/// that does not sign.
///
/// Sui rejects a multisig whose committee has a secp384r1 member with bytes that are not a
/// secp384r1 public key. For an Ed25519, secp256k1 or secp256r1 member, Sui decodes the key only
/// when the member signs or when the multisig is in the legacy format.
fn verify_member_public_keys(committee: &MultisigCommittee) -> Result<(), SignatureError> {
    committee
        .members()
        .iter()
        .try_for_each(|member| match member.public_key() {
            #[cfg(feature = "secp384r1")]
            MultisigMemberPublicKey::Secp384r1(public_key) => {
                crate::secp384r1::Secp384r1VerifyingKey::new(public_key)
                    .map(|_| ())
                    .map_err(|_| {
                        SignatureError::from_source(
                            "invalid secp384r1 member public key in multisig",
                        )
                    })
            }
            #[cfg(not(feature = "secp384r1"))]
            MultisigMemberPublicKey::Secp384r1(_) => Err(SignatureError::from_source(
                "support for secp384r1 is not enabled",
            )),
            _ => Ok(()),
        })
}

/// Check a member key of a multisig in the legacy format.
///
/// Sui decodes every member key when it parses a multisig in the legacy format. A key that does
/// not decode makes the signature invalid, even when that member does not sign. In the current
/// format, Sui decodes a member key only when that member signs.
///
/// Each arm applies the check of Sui's parser for the legacy format. For secp256r1 that parser
/// takes the compact encoding (tag `0x05`), which `Secp256r1VerifyingKey::new` rejects, so the
/// secp256r1 arm calls the `p256` decoder. A member that signs also goes through
/// `Secp256r1VerifyingKey::new`.
fn verify_legacy_member_public_key(
    public_key: &MultisigMemberPublicKey,
) -> Result<(), SignatureError> {
    let is_valid = match public_key {
        #[cfg(feature = "ed25519")]
        MultisigMemberPublicKey::Ed25519(public_key) => {
            Ok(crate::ed25519::Ed25519VerifyingKey::new(public_key).is_ok())
        }
        #[cfg(not(feature = "ed25519"))]
        MultisigMemberPublicKey::Ed25519(_) => Err("support for ed25519 is not enabled"),

        #[cfg(feature = "secp256k1")]
        MultisigMemberPublicKey::Secp256k1(public_key) => {
            Ok(crate::secp256k1::Secp256k1VerifyingKey::new(public_key).is_ok())
        }
        #[cfg(not(feature = "secp256k1"))]
        MultisigMemberPublicKey::Secp256k1(_) => Err("support for secp256k1 is not enabled"),

        #[cfg(feature = "secp256r1")]
        MultisigMemberPublicKey::Secp256r1(public_key) => {
            Ok(p256::ecdsa::VerifyingKey::from_sec1_bytes(public_key.inner()).is_ok())
        }
        #[cfg(not(feature = "secp256r1"))]
        MultisigMemberPublicKey::Secp256r1(_) => Err("support for secp256r1 is not enabled"),

        _ => Err("member is not representable in legacy multisig"),
    };

    match is_valid {
        Ok(true) => Ok(()),
        Ok(false) => Err(SignatureError::from_source(
            "invalid member public key in legacy multisig",
        )),
        Err(reason) => Err(SignatureError::from_source(reason)),
    }
}

#[cfg(feature = "zklogin")]
#[cfg_attr(doc_cfg, doc(cfg(feature = "zklogin")))]
impl MultisigVerifier {
    pub fn with_zklogin_verifier(&mut self, zklogin_verifier: crate::zklogin::ZkloginVerifier) {
        self.zklogin_verifier = Some(zklogin_verifier);
    }

    pub fn zklogin_verifier(&self) -> Option<&crate::zklogin::ZkloginVerifier> {
        self.zklogin_verifier.as_ref()
    }

    pub fn zklogin_verifier_mut(&mut self) -> Option<&mut crate::zklogin::ZkloginVerifier> {
        self.zklogin_verifier.as_mut()
    }
}

impl Verifier<MultisigAggregatedSignature> for MultisigVerifier {
    fn verify(
        &self,
        message: &[u8],
        signature: &MultisigAggregatedSignature,
    ) -> Result<(), SignatureError> {
        if !signature.committee().is_valid() {
            return Err(SignatureError::from_source("invalid MultisigCommittee"));
        }

        verify_member_public_keys(signature.committee())?;

        if signature.legacy_bitmap().is_some() {
            for member in signature.committee().members() {
                verify_legacy_member_public_key(member.public_key())?;
            }
        }

        if signature.signatures().len() != signature.bitmap().count_ones() as usize {
            return Err(SignatureError::from_source(
                "number of signatures does not match bitmap",
            ));
        }

        if signature.signatures().len() > signature.committee().members().len() {
            return Err(SignatureError::from_source(
                "more signatures than committee members",
            ));
        }

        let weight = BitmapIndices::new(signature.bitmap())
            .map(|member_idx| {
                signature
                    .committee()
                    .members()
                    .get(member_idx as usize)
                    .ok_or_else(|| SignatureError::from_source("invalid bitmap"))
            })
            .zip(signature.signatures())
            .map(|(maybe_member, signature)| {
                let member = maybe_member?;
                self.verify_member_signature(message, member.public_key(), signature)
                    .map(|()| member.weight() as u16)
            })
            .sum::<Result<u16, SignatureError>>()?;

        if weight >= signature.committee().threshold() {
            Ok(())
        } else {
            Err(SignatureError::from_source(
                "signature weight does not exceed threshold",
            ))
        }
    }
}

impl Verifier<UserSignature> for MultisigVerifier {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        let UserSignature::Multisig(signature) = signature else {
            return Err(SignatureError::from_source("not a multisig signature"));
        };

        self.verify(message, signature)
    }
}

/// Interpret a bitmap of 01s as a list of indices that is set to 1s.
/// e.g. 22 = 0b10110, then the result is [1, 2, 4].
struct BitmapIndices {
    bitmap: u16,
    range: std::ops::Range<u8>,
}

impl BitmapIndices {
    pub fn new(bitmap: u16) -> Self {
        Self {
            bitmap,
            range: 0..(u16::BITS as u8),
        }
    }
}

impl Iterator for BitmapIndices {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        #[allow(clippy::while_let_on_iterator)]
        while let Some(i) = self.range.next() {
            if self.bitmap & (1 << i) != 0 {
                return Some(i);
            }
        }

        None
    }
}

/// Verifier that will verify all UserSignature variants
#[derive(Default, Debug, Clone, PartialEq)]
pub struct UserSignatureVerifier {
    inner: MultisigVerifier,
}

impl UserSignatureVerifier {
    pub fn new() -> Self {
        Default::default()
    }
}

#[cfg(feature = "zklogin")]
#[cfg_attr(doc_cfg, doc(cfg(feature = "zklogin")))]
impl UserSignatureVerifier {
    pub fn with_zklogin_verifier(&mut self, zklogin_verifier: crate::zklogin::ZkloginVerifier) {
        self.inner.with_zklogin_verifier(zklogin_verifier);
    }

    pub fn zklogin_verifier(&self) -> Option<&crate::zklogin::ZkloginVerifier> {
        self.inner.zklogin_verifier()
    }

    pub fn zklogin_verifier_mut(&mut self) -> Option<&mut crate::zklogin::ZkloginVerifier> {
        self.inner.zklogin_verifier_mut()
    }
}

impl Verifier<UserSignature> for UserSignatureVerifier {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        match signature {
            UserSignature::Simple(simple_signature) => {
                crate::simple::SimpleVerifier.verify(message, simple_signature)
            }
            UserSignature::Multisig(multisig) => self.inner.verify(message, multisig),
            #[cfg(not(feature = "zklogin"))]
            UserSignature::ZkLogin(_) | UserSignature::VersionedZkLogin(_) => Err(
                SignatureError::from_source("support for zklogin is not enabled"),
            ),
            #[cfg(feature = "zklogin")]
            UserSignature::ZkLogin(_) | UserSignature::VersionedZkLogin(_) => self
                .zklogin_verifier()
                .ok_or_else(|| SignatureError::from_source("no zklogin verifier provided"))?
                .verify(message, signature),
            #[cfg(not(feature = "passkey"))]
            UserSignature::Passkey(_) => Err(SignatureError::from_source(
                "support for passkey is not enabled",
            )),
            #[cfg(feature = "passkey")]
            UserSignature::Passkey(passkey_authenticator) => {
                crate::passkey::PasskeyVerifier::default().verify(message, passkey_authenticator)
            }
            _ => Err(SignatureError::from_source("unknown signature scheme")),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MultisigAggregator {
    committee: MultisigCommittee,
    signatures: std::collections::BTreeMap<usize, MultisigMemberSignature>,
    signed_weight: u16,
    message: Vec<u8>,
    verifier: MultisigVerifier,
}

impl MultisigAggregator {
    pub fn new_with_transaction(
        committee: MultisigCommittee,
        transaction: &sui_sdk_types::Transaction,
    ) -> Self {
        Self {
            committee,
            signatures: Default::default(),
            signed_weight: 0,
            message: transaction.signing_digest().to_vec(),
            verifier: Default::default(),
        }
    }

    pub fn new_with_message(
        committee: MultisigCommittee,
        message: &sui_sdk_types::PersonalMessage<'_>,
    ) -> Self {
        Self {
            committee,
            signatures: Default::default(),
            signed_weight: 0,
            message: message.signing_digest().to_vec(),
            verifier: Default::default(),
        }
    }

    pub fn verifier(&self) -> &MultisigVerifier {
        &self.verifier
    }

    pub fn verifier_mut(&mut self) -> &mut MultisigVerifier {
        &mut self.verifier
    }

    /// Verify `signature` and add it to the set of member signatures.
    ///
    /// Returns an error if the committee has a secp384r1 member with bytes that are not a
    /// secp384r1 public key, because Sui rejects every multisig of such a committee.
    pub fn add_signature(&mut self, signature: UserSignature) -> Result<(), SignatureError> {
        use std::collections::btree_map::Entry;

        verify_member_public_keys(&self.committee)?;

        let (public_key, signature) = multisig_pubkey_and_signature_from_user_signature(signature)?;
        let member_idx = self
            .committee
            .members()
            .iter()
            .position(|member| member.public_key() == &public_key)
            .ok_or_else(|| {
                SignatureError::from_source(
                    "provided signature does not belong to committee member",
                )
            })?;

        self.verifier()
            .verify_member_signature(&self.message, &public_key, &signature)?;

        match self.signatures.entry(member_idx) {
            Entry::Vacant(v) => {
                v.insert(signature);
            }
            Entry::Occupied(_) => {
                return Err(SignatureError::from_source(
                    "duplicate signature from same committee member",
                ));
            }
        }

        self.signed_weight += self.committee.members()[member_idx].weight() as u16;

        Ok(())
    }

    /// Build the multisig from the signatures added so far.
    ///
    /// Returns an error if the weight of the signers is below the threshold, or if the committee
    /// has a secp384r1 member with bytes that are not a secp384r1 public key.
    pub fn finish(&self) -> Result<MultisigAggregatedSignature, SignatureError> {
        verify_member_public_keys(&self.committee)?;

        if self.signed_weight < self.committee.threshold() {
            return Err(SignatureError::from_source(
                "insufficient signature weight to reach threshold",
            ));
        }

        let (signatures, bitmap) = self.signatures.clone().into_iter().fold(
            (Vec::new(), 0),
            |(mut signatures, mut bitmap), (member_idx, signature)| {
                bitmap |= 1 << member_idx;
                signatures.push(signature);
                (signatures, bitmap)
            },
        );

        Ok(MultisigAggregatedSignature::new(
            self.committee.clone(),
            signatures,
            bitmap,
        ))
    }
}

fn multisig_pubkey_and_signature_from_user_signature(
    signature: UserSignature,
) -> Result<(MultisigMemberPublicKey, MultisigMemberSignature), SignatureError> {
    use sui_sdk_types::SimpleSignature;
    match signature {
        UserSignature::Simple(SimpleSignature::Ed25519 {
            signature,
            public_key,
        }) => Ok((
            MultisigMemberPublicKey::Ed25519(public_key),
            MultisigMemberSignature::Ed25519(signature),
        )),
        UserSignature::Simple(SimpleSignature::Secp256k1 {
            signature,
            public_key,
        }) => Ok((
            MultisigMemberPublicKey::Secp256k1(public_key),
            MultisigMemberSignature::Secp256k1(signature),
        )),
        UserSignature::Simple(SimpleSignature::Secp256r1 {
            signature,
            public_key,
        }) => Ok((
            MultisigMemberPublicKey::Secp256r1(public_key),
            MultisigMemberSignature::Secp256r1(signature),
        )),
        UserSignature::Simple(SimpleSignature::MlDsa65 {
            signature,
            public_key,
        }) => Ok((
            MultisigMemberPublicKey::MlDsa65(public_key),
            MultisigMemberSignature::MlDsa65(signature),
        )),
        UserSignature::Simple(SimpleSignature::Secp384r1 {
            signature,
            public_key,
        }) => Ok((
            MultisigMemberPublicKey::Secp384r1(public_key),
            MultisigMemberSignature::Secp384r1(signature),
        )),

        #[cfg(not(feature = "zklogin"))]
        UserSignature::ZkLogin(_) | UserSignature::VersionedZkLogin(_) => Err(
            SignatureError::from_source("support for zklogin is not enabled"),
        ),
        #[cfg(feature = "zklogin")]
        UserSignature::VersionedZkLogin(auth) => Ok((
            MultisigMemberPublicKey::VersionedZkLogin(auth.public_identifier()),
            MultisigMemberSignature::VersionedZkLogin(auth),
        )),
        #[cfg(feature = "zklogin")]
        UserSignature::ZkLogin(zklogin_authenticator) => {
            let zklogin_identifier = zklogin_authenticator.inputs.public_identifier().to_owned();
            Ok((
                MultisigMemberPublicKey::ZkLogin(zklogin_identifier),
                MultisigMemberSignature::ZkLogin(zklogin_authenticator),
            ))
        }

        #[cfg(not(feature = "passkey"))]
        UserSignature::Passkey(_) => Err(SignatureError::from_source(
            "support for passkey is not enabled",
        )),
        #[cfg(feature = "passkey")]
        UserSignature::Passkey(passkey_authenticator) => Ok((
            MultisigMemberPublicKey::Passkey(passkey_authenticator.public_key()),
            MultisigMemberSignature::Passkey(passkey_authenticator),
        )),

        UserSignature::Multisig(_) => Err(SignatureError::from_source("invalid siganture scheme")),

        _ => Err(SignatureError::from_source("unknown siganture scheme")),
    }
}

#[cfg(all(
    test,
    feature = "ed25519",
    feature = "secp256k1",
    feature = "secp256r1",
    feature = "secp384r1"
))]
mod test {
    use super::*;
    use crate::SuiSigner;
    use crate::SuiVerifier;
    use crate::ed25519::Ed25519PrivateKey;
    use crate::secp256k1::Secp256k1PrivateKey;
    use crate::secp256r1::Secp256r1PrivateKey;
    use sui_sdk_types::Ed25519PublicKey;
    use sui_sdk_types::MultisigMember;
    use sui_sdk_types::PersonalMessage;
    use sui_sdk_types::Secp256k1PublicKey;
    use sui_sdk_types::Secp256r1PublicKey;
    use sui_sdk_types::SimpleSignature;

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    fn base64(s: &str) -> Vec<u8> {
        use base64ct::Encoding;
        base64ct::Base64::decode_vec(s).unwrap()
    }

    fn message() -> PersonalMessage<'static> {
        PersonalMessage(b"hello".as_slice().into())
    }

    /// A multisig over `message()` in the current format. The committee has two members of
    /// weight 1 and threshold 1: an Ed25519 key, which signs, and `idle`, which does not.
    fn multisig_with_idle_member(idle: MultisigMemberPublicKey) -> MultisigAggregatedSignature {
        let signer = Ed25519PrivateKey::new([1; Ed25519PrivateKey::LENGTH]);
        let committee = MultisigCommittee::new(
            vec![
                MultisigMember::new(MultisigMemberPublicKey::Ed25519(signer.public_key()), 1),
                MultisigMember::new(idle, 1),
            ],
            1,
        );
        let UserSignature::Simple(SimpleSignature::Ed25519 { signature, .. }) =
            signer.sign_personal_message(&message()).unwrap()
        else {
            panic!("not an ed25519 signature");
        };
        MultisigAggregatedSignature::new(
            committee,
            vec![MultisigMemberSignature::Ed25519(signature)],
            0b01,
        )
    }

    /// The same multisig in the legacy format.
    fn legacy(mut multisig: MultisigAggregatedSignature) -> MultisigAggregatedSignature {
        let bitmap = (0..u16::BITS)
            .filter(|i| multisig.bitmap() & (1 << i) != 0)
            .collect();
        multisig.try_with_legacy_bitmap(bitmap).unwrap();
        multisig
    }

    /// Verify `multisig` over `message()` after a round trip through its serialized bytes.
    fn verify(multisig: MultisigAggregatedSignature) -> Result<(), SignatureError> {
        let bytes = UserSignature::Multisig(multisig).to_bytes();
        let signature = UserSignature::from_bytes(&bytes).unwrap();
        UserSignatureVerifier::new().verify_personal_message(&message(), &signature)
    }

    /// Sui decodes every member key of a multisig in the legacy format, so a key that does not
    /// decode makes the signature invalid even when that member does not sign. In the current
    /// format Sui decodes a member key only when the member signs.
    #[test]
    fn legacy_format_checks_idle_member_keys() {
        let ed25519 = |bytes| MultisigMemberPublicKey::Ed25519(Ed25519PublicKey::new(bytes));
        let secp256k1 = |tag, x: [u8; 32]| {
            let mut bytes = [tag; Secp256k1PublicKey::LENGTH];
            bytes[1..].copy_from_slice(&x);
            MultisigMemberPublicKey::Secp256k1(Secp256k1PublicKey::new(bytes))
        };
        let secp256r1 = |tag, x: [u8; 32]| {
            let mut bytes = [tag; Secp256r1PublicKey::LENGTH];
            bytes[1..].copy_from_slice(&x);
            MultisigMemberPublicKey::Secp256r1(Secp256r1PublicKey::new(bytes))
        };
        // The little-endian encoding of an Ed25519 y-coordinate below 256.
        let y = |y| {
            let mut bytes = [0; Ed25519PublicKey::LENGTH];
            bytes[0] = y;
            bytes
        };
        // The Ed25519 field modulus p = 2^255 - 19, little-endian.
        let mut p = [0xff; Ed25519PublicKey::LENGTH];
        p[0] = 0xed;
        p[31] = 0x7f;
        let mut p_plus_one = p;
        p_plus_one[0] = 0xee;
        // The big-endian encoding of the x-coordinate 1.
        let mut x_one = [0; 32];
        x_one[31] = 1;

        let ed25519_key = Ed25519PrivateKey::new([2; Ed25519PrivateKey::LENGTH]).public_key();
        let k1_key = Secp256k1PrivateKey::new([3; Secp256k1PrivateKey::LENGTH])
            .unwrap()
            .public_key();
        let k1_x: [u8; 32] = k1_key.inner()[1..].try_into().unwrap();
        let r1_key = Secp256r1PrivateKey::new([4; Secp256r1PrivateKey::LENGTH]).public_key();
        let r1_x: [u8; 32] = r1_key.inner()[1..].try_into().unwrap();

        // A member key, and whether Sui accepts it for a member of a legacy multisig that does
        // not sign.
        let cases = [
            (MultisigMemberPublicKey::Ed25519(ed25519_key), true),
            // The identity, and the encodings with y = p and y = p + 1. Sui applies neither a
            // small-order rule nor a canonical-encoding rule to a member key.
            (ed25519(y(1)), true),
            (ed25519(p), true),
            (ed25519(p_plus_one), true),
            // No point on the curve has y = 2.
            (ed25519(y(2)), false),
            (MultisigMemberPublicKey::Secp256k1(k1_key), true),
            // No point on secp256k1 has x = 0.
            (secp256k1(0x02, [0; 32]), false),
            (secp256k1(0x00, k1_x), false),
            (secp256k1(0x04, k1_x), false),
            (secp256k1(0x05, k1_x), false),
            (MultisigMemberPublicKey::Secp256r1(r1_key), true),
            // Sui's parser for the legacy format takes the compact encoding (tag `0x05`) of a
            // secp256r1 key. Sui rejects that encoding when the member signs.
            (secp256r1(0x05, r1_x), true),
            // No point on secp256r1 has x = 1.
            (secp256r1(0x02, x_one), false),
            (secp256r1(0x05, x_one), false),
            (secp256r1(0x00, r1_x), false),
            (secp256r1(0x04, r1_x), false),
        ];

        for (idle, valid_in_legacy_format) in cases {
            let multisig = multisig_with_idle_member(idle.clone());
            verify(multisig.clone()).unwrap();
            assert_eq!(
                verify(legacy(multisig)).is_ok(),
                valid_in_legacy_format,
                "{idle:?}"
            );
        }
    }

    /// A legacy multisig that Sui rejects. The Ed25519 member and the secp256r1 member sign.
    /// The secp256k1 member does not sign, and its key bytes are not a point on the curve.
    #[test]
    fn legacy_multisig_with_invalid_idle_member_fixture() {
        let message =
            PersonalMessage(base64("j3wCt05SkRBOSJ3UnlizPvUCNmtZtBdA2zqueCo+V7o=").into());
        let signature = UserSignature::from_base64("AwIASe7lmIjQMpf4worw9vtfd8tppRzfIrisJBVM4T3RRtSDkfO1Org1aWaRelAHVLuEU8FsX636KB7PO+WfTIkwCAKLJfHMxt9d4ltjapentnVZ06Gr0eBVrKNPsOzGPTn9/ggiUKEay7a6Nzc1gU1dE/s77sKJ4tbLPNejUiszB3LLFDowAAABAAAAAAABABAAAAAAAAIAAyxBRnV6VjNaTzUzRWIweDJpOGVRblpLK0ZEZFFPZWl6QTVTdFhtUGNzMFAyWgEwQVFLQnA1d0h1MjNXd2l2cjl6eFpxL200MjhQVUF0SkZ1d205SXowODl1TEhVQT09ATBBZ00vSUtONHI2bFZiRWpmVDVEeE4veEd0MTJZNWdSSzFoUWtzNFl5NzVoNWdRPT0BAgA=").unwrap();
        let UserSignature::Multisig(legacy) = &signature else {
            panic!("not a multisig");
        };
        assert!(legacy.legacy_bitmap().is_some());
        UserSignatureVerifier::new()
            .verify_personal_message(&message, &signature)
            .unwrap_err();

        // The same committee and signatures in the current format verify, so the member key is
        // the only reason for the rejection.
        let current = UserSignature::Multisig(MultisigAggregatedSignature::new(
            legacy.committee().clone(),
            legacy.signatures().to_vec(),
            legacy.bitmap(),
        ));
        UserSignatureVerifier::new()
            .verify_personal_message(&message, &current)
            .unwrap();
    }

    /// Sui's parser for the legacy format takes the compact encoding of a secp256r1 key, and
    /// Sui then rejects that encoding when the member signs.
    #[test]
    fn legacy_format_rejects_compact_key_of_a_signer() {
        let message =
            PersonalMessage(base64("/UFpY1bbtjefGLnIBZu8DkOc0FXmZ/3eNuXDkM8KM5Y=").into());
        // A secp256r1 signature over `message` with the key in the compact encoding. The compact
        // encoding and the compressed encoding with tag `0x03` name the same point.
        let UserSignature::Simple(SimpleSignature::Secp256r1 {
            signature,
            public_key: compact,
        }) = UserSignature::from_base64("AhlPxjl73SCxUfZo4Cg9JLGjpEcD+/YnwmtNszMTTLFqTjtE8/xwQhFO56wN7quX+HFuc90QZZVacN3ax9NbFfoFwpIQZ9QzG9sp683+HbuELdx/ZCwnFpN7RZPLwqf/sp4=").unwrap()
        else {
            panic!("not a secp256r1 signature");
        };
        assert_eq!(compact.inner()[0], 0x05);
        let mut compressed = *compact.inner();
        compressed[0] = 0x03;
        let compressed = Secp256r1PublicKey::new(compressed);

        let multisig = |public_key| {
            let committee = MultisigCommittee::new(
                vec![MultisigMember::new(
                    MultisigMemberPublicKey::Secp256r1(public_key),
                    1,
                )],
                1,
            );
            let multisig = legacy(MultisigAggregatedSignature::new(
                committee,
                vec![MultisigMemberSignature::Secp256r1(signature)],
                0b1,
            ));
            UserSignature::Multisig(multisig)
        };
        UserSignatureVerifier::new()
            .verify_personal_message(&message, &multisig(compressed))
            .unwrap();
        UserSignatureVerifier::new()
            .verify_personal_message(&message, &multisig(compact))
            .unwrap_err();
    }

    /// The legacy format has no encoding for a secp384r1 member, so a signature that has such a
    /// member and a legacy bitmap cannot be serialized.
    #[test]
    fn legacy_bitmap_with_unrepresentable_member_is_rejected() {
        use crate::secp384r1::Secp384r1PrivateKey;

        let idle = Secp384r1PrivateKey::new([5; Secp384r1PrivateKey::LENGTH]).public_key();
        let mut multisig = multisig_with_idle_member(MultisigMemberPublicKey::Secp384r1(idle));
        verify(multisig.clone()).unwrap();

        #[allow(deprecated)]
        multisig.with_legacy_bitmap([0].into_iter().collect());
        let err = UserSignatureVerifier::new()
            .verify_personal_message(&message(), &UserSignature::Multisig(multisig))
            .unwrap_err();
        assert_eq!(
            err.to_string(),
            "signature error: member is not representable in legacy multisig"
        );
    }

    /// Sui rejects a multisig whose committee has a secp384r1 member with bytes that are not a
    /// secp384r1 public key, also when that member does not sign.
    #[test]
    fn rejects_invalid_secp384r1_member_keys() {
        use crate::secp384r1::Secp384r1PrivateKey;
        use sui_sdk_types::Secp384r1PublicKey;

        const ERROR: &str = "signature error: invalid secp384r1 member public key in multisig";

        let secp384r1 = |tag, x: [u8; 48]| {
            let mut bytes = [tag; Secp384r1PublicKey::LENGTH];
            bytes[1..].copy_from_slice(&x);
            MultisigMemberPublicKey::Secp384r1(Secp384r1PublicKey::new(bytes))
        };
        let key = Secp384r1PrivateKey::new([5; Secp384r1PrivateKey::LENGTH]).public_key();
        let tag = key.inner()[0];
        let x: [u8; 48] = key.inner()[1..].try_into().unwrap();
        // The big-endian encoding of the x-coordinate 1.
        let mut x_one = [0; 48];
        x_one[47] = 1;
        // The field modulus p = 2^384 - 2^128 - 2^96 + 2^32 - 1, big-endian.
        let mut p = [0xff; 48];
        p[31] = 0xfe;
        p[36..44].fill(0);

        let signer = Ed25519PrivateKey::new([1; Ed25519PrivateKey::LENGTH]);
        let signature = signer.sign_personal_message(&message()).unwrap();
        let aggregator = |idle: &MultisigMemberPublicKey| {
            let multisig = multisig_with_idle_member(idle.clone());
            MultisigAggregator::new_with_message(multisig.committee().clone(), &message())
        };

        for idle in [
            secp384r1(tag, x),
            // The other point with the same x-coordinate.
            secp384r1(tag ^ 1, x),
            secp384r1(0x02, [0; 48]),
        ] {
            verify(multisig_with_idle_member(idle.clone())).unwrap();

            let mut aggregator = aggregator(&idle);
            aggregator.add_signature(signature.clone()).unwrap();
            verify(aggregator.finish().unwrap()).unwrap();
        }

        for idle in [
            // No point on secp384r1 has x = 1.
            secp384r1(0x02, x_one),
            // The x-coordinate 0 is on the curve, and p is another encoding of 0 modulo p.
            secp384r1(0x02, p),
            secp384r1(0x00, x),
            secp384r1(0x04, x),
            secp384r1(0x05, x),
            secp384r1(0x00, [0; 48]),
        ] {
            let err = verify(multisig_with_idle_member(idle.clone())).unwrap_err();
            assert_eq!(err.to_string(), ERROR, "{idle:?}");

            let mut aggregator = aggregator(&idle);
            let err = aggregator.add_signature(signature.clone()).unwrap_err();
            assert_eq!(err.to_string(), ERROR, "{idle:?}");
            let err = aggregator.finish().unwrap_err();
            assert_eq!(err.to_string(), ERROR, "{idle:?}");
        }
    }
}
