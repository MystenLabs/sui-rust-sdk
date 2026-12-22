use crate::Address;
use crate::Digest;

use blake2::Digest as DigestTrait;

type Blake2b256 = blake2::Blake2b<blake2::digest::consts::U32>;

/// A Blake2b256 Hasher
#[derive(Debug, Default)]
pub struct Hasher(Blake2b256);

impl Hasher {
    /// Initialize a new Blake2b256 Hasher instance.
    pub fn new() -> Self {
        Self(Blake2b256::new())
    }

    /// Process the provided data, updating internal state.
    pub fn update<T: AsRef<[u8]>>(&mut self, data: T) {
        self.0.update(data)
    }

    /// Finalize hashing, consuming the Hasher instance and returning the resultant hash or
    /// `Digest`.
    pub fn finalize(self) -> Digest {
        let mut buf = [0; Digest::LENGTH];
        let result = self.0.finalize();

        buf.copy_from_slice(result.as_ref());

        Digest::new(buf)
    }

    /// Convenience function for creating a new Hasher instance, hashing the provided data, and
    /// returning the resultant `Digest`
    pub fn digest<T: AsRef<[u8]>>(data: T) -> Digest {
        let mut hasher = Self::new();
        hasher.update(data);
        hasher.finalize()
    }
}

impl std::io::Write for Hasher {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.write(buf)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}

impl crate::Ed25519PublicKey {
    /// Derive an `Address` from this Public Key
    ///
    /// An `Address` can be derived from an `Ed25519PublicKey` by hashing the bytes of the public
    /// key prefixed with the Ed25519 `SignatureScheme` flag (`0x00`).
    ///
    /// `hash( 0x00 || 32-byte ed25519 public key)`
    ///
    /// ```
    /// use sui_sdk_types::Address;
    /// use sui_sdk_types::Ed25519PublicKey;
    /// use sui_sdk_types::hash::Hasher;
    ///
    /// let public_key_bytes = [0; 32];
    /// let mut hasher = Hasher::new();
    /// hasher.update([0x00]); // The SignatureScheme flag for Ed25519 is `0`
    /// hasher.update(public_key_bytes);
    /// let address = Address::new(hasher.finalize().into_inner());
    /// println!("Address: {}", address);
    ///
    /// let public_key = Ed25519PublicKey::new(public_key_bytes);
    /// assert_eq!(address, public_key.derive_address());
    /// ```
    pub fn derive_address(&self) -> Address {
        let mut hasher = Hasher::new();
        self.write_into_hasher(&mut hasher);
        let digest = hasher.finalize();
        Address::new(digest.into_inner())
    }

    fn write_into_hasher(&self, hasher: &mut Hasher) {
        hasher.update([self.scheme().to_u8()]);
        hasher.update(self.inner());
    }
}

impl crate::Secp256k1PublicKey {
    /// Derive an `Address` from this Public Key
    ///
    /// An `Address` can be derived from a `Secp256k1PublicKey` by hashing the bytes of the public
    /// key prefixed with the Secp256k1 `SignatureScheme` flag (`0x01`).
    ///
    /// `hash( 0x01 || 33-byte secp256k1 public key)`
    ///
    /// ```
    /// use sui_sdk_types::Address;
    /// use sui_sdk_types::Secp256k1PublicKey;
    /// use sui_sdk_types::hash::Hasher;
    ///
    /// let public_key_bytes = [0; 33];
    /// let mut hasher = Hasher::new();
    /// hasher.update([0x01]); // The SignatureScheme flag for Secp256k1 is `1`
    /// hasher.update(public_key_bytes);
    /// let address = Address::new(hasher.finalize().into_inner());
    /// println!("Address: {}", address);
    ///
    /// let public_key = Secp256k1PublicKey::new(public_key_bytes);
    /// assert_eq!(address, public_key.derive_address());
    /// ```
    pub fn derive_address(&self) -> Address {
        let mut hasher = Hasher::new();
        self.write_into_hasher(&mut hasher);
        let digest = hasher.finalize();
        Address::new(digest.into_inner())
    }

    fn write_into_hasher(&self, hasher: &mut Hasher) {
        hasher.update([self.scheme().to_u8()]);
        hasher.update(self.inner());
    }
}

impl crate::Secp256r1PublicKey {
    /// Derive an `Address` from this Public Key
    ///
    /// An `Address` can be derived from a `Secp256r1PublicKey` by hashing the bytes of the public
    /// key prefixed with the Secp256r1 `SignatureScheme` flag (`0x02`).
    ///
    /// `hash( 0x02 || 33-byte secp256r1 public key)`
    ///
    /// ```
    /// use sui_sdk_types::Address;
    /// use sui_sdk_types::Secp256r1PublicKey;
    /// use sui_sdk_types::hash::Hasher;
    ///
    /// let public_key_bytes = [0; 33];
    /// let mut hasher = Hasher::new();
    /// hasher.update([0x02]); // The SignatureScheme flag for Secp256r1 is `2`
    /// hasher.update(public_key_bytes);
    /// let address = Address::new(hasher.finalize().into_inner());
    /// println!("Address: {}", address);
    ///
    /// let public_key = Secp256r1PublicKey::new(public_key_bytes);
    /// assert_eq!(address, public_key.derive_address());
    /// ```
    pub fn derive_address(&self) -> Address {
        let mut hasher = Hasher::new();
        self.write_into_hasher(&mut hasher);
        let digest = hasher.finalize();
        Address::new(digest.into_inner())
    }

    fn write_into_hasher(&self, hasher: &mut Hasher) {
        hasher.update([self.scheme().to_u8()]);
        hasher.update(self.inner());
    }
}

impl crate::Secp384r1PublicKey {
    /// Derive an `Address` from this Public Key
    ///
    /// An `Address` can be derived from a `Secp384r1PublicKey` by hashing the bytes of the public
    /// key prefixed with the Secp384r1 `SignatureScheme` flag (`0x09`).
    ///
    /// `hash( 0x09 || 49-byte secp384r1 public key)`
    ///
    /// ```
    /// use sui_sdk_types::Address;
    /// use sui_sdk_types::Secp384r1PublicKey;
    /// use sui_sdk_types::hash::Hasher;
    ///
    /// let public_key_bytes = [0; 49];
    /// let mut hasher = Hasher::new();
    /// hasher.update([0x09]); // The SignatureScheme flag for Secp384r1 is `9`
    /// hasher.update(public_key_bytes);
    /// let address = Address::new(hasher.finalize().into_inner());
    /// println!("Address: {}", address);
    ///
    /// let public_key = Secp384r1PublicKey::new(public_key_bytes);
    /// assert_eq!(address, public_key.derive_address());
    /// ```
    pub fn derive_address(&self) -> Address {
        let mut hasher = Hasher::new();
        self.write_into_hasher(&mut hasher);
        let digest = hasher.finalize();
        Address::new(digest.into_inner())
    }

    fn write_into_hasher(&self, hasher: &mut Hasher) {
        hasher.update([self.scheme().to_u8()]);
        hasher.update(self.inner());
    }
}

impl crate::ZkLoginPublicIdentifier {
    /// Derive an `Address` from this `ZkLoginPublicIdentifier` by hashing the byte length of the
    /// `iss` followed by the `iss` bytes themselves and the full 32 byte `address_seed` value, all
    /// prefixed with the zklogin `SignatureScheme` flag (`0x05`).
    ///
    /// `hash( 0x05 || iss_bytes_len || iss_bytes || 32_byte_address_seed )`
    pub fn derive_address_padded(&self) -> Address {
        let mut hasher = Hasher::new();
        self.write_into_hasher_padded(&mut hasher);
        let digest = hasher.finalize();
        Address::new(digest.into_inner())
    }

    fn write_into_hasher_padded(&self, hasher: &mut Hasher) {
        hasher.update([self.scheme().to_u8()]);
        hasher.update([self.iss().len() as u8]); // TODO enforce iss is less than 255 bytes
        hasher.update(self.iss());
        hasher.update(self.address_seed().padded());
    }

    /// Derive an `Address` from this `ZkLoginPublicIdentifier` by hashing the byte length of the
    /// `iss` followed by the `iss` bytes themselves and the `address_seed` bytes with any leading
    /// zero-bytes stripped, all prefixed with the zklogin `SignatureScheme` flag (`0x05`).
    ///
    /// `hash( 0x05 || iss_bytes_len || iss_bytes || unpadded_32_byte_address_seed )`
    pub fn derive_address_unpadded(&self) -> Address {
        let mut hasher = Hasher::new();
        hasher.update([self.scheme().to_u8()]);
        hasher.update([self.iss().len() as u8]); // TODO enforce iss is less than 255 bytes
        hasher.update(self.iss());
        hasher.update(self.address_seed().unpadded());
        let digest = hasher.finalize();
        Address::new(digest.into_inner())
    }

    /// Provides an iterator over the addresses that correspond to this zklogin authenticator.
    ///
    /// In the majority of instances this will only yield a single address, except for the
    /// instances where the `address_seed` value has a leading zero-byte, in such cases the
    /// returned iterator will yield two addresses.
    pub fn derive_address(&self) -> impl ExactSizeIterator<Item = Address> {
        self.internal_derive_addresses()
    }

    // Private internal function
    fn internal_derive_addresses(&self) -> DerivedAddressIter {
        let primary = self.derive_address_padded();
        let mut addresses = DerivedAddressIter::new(primary);

        // If address_seed starts with a zero byte then we know that this zklogin authenticator has
        // two addresses
        if self.address_seed().padded()[0] == 0 {
            let secondary_address = self.derive_address_unpadded();

            addresses.extra = Some(secondary_address);
        }

        addresses
    }
}

impl crate::ZkLoginAuthenticator {
    pub fn derive_address_padded(&self) -> Address {
        self.inputs.public_identifier().derive_address_padded()
    }

    pub fn derive_address_unpadded(&self) -> Address {
        self.inputs.public_identifier().derive_address_unpadded()
    }

    pub fn derive_address(&self) -> impl ExactSizeIterator<Item = Address> {
        self.inputs.public_identifier().derive_address()
    }
}

impl crate::MlDsa65PublicKey {
    /// Derive an `Address` from this Public Key
    ///
    /// `hash( 0x07 || 1952-byte ml-dsa-65 public key)`
    pub fn derive_address(&self) -> Address {
        let mut hasher = Hasher::new();
        self.write_into_hasher(&mut hasher);
        let digest = hasher.finalize();
        Address::new(digest.into_inner())
    }

    fn write_into_hasher(&self, hasher: &mut Hasher) {
        hasher.update([self.scheme().to_u8()]);
        hasher.update(self.inner());
    }
}

impl crate::PasskeyPublicKey {
    /// Derive an `Address` from this Passkey Public Key
    ///
    /// An `Address` can be derived from a `PasskeyPublicKey` by hashing the bytes of the
    /// `Secp256r1PublicKey` that corresponds to this passkey prefixed with the Passkey
    /// `SignatureScheme` flag (`0x06`).
    ///
    /// `hash( 0x06 || 33-byte secp256r1-public-key)`
    pub fn derive_address(&self) -> Address {
        let mut hasher = Hasher::new();
        self.write_into_hasher(&mut hasher);
        let digest = hasher.finalize();
        Address::new(digest.into_inner())
    }

    fn write_into_hasher(&self, hasher: &mut Hasher) {
        hasher.update([self.scheme().to_u8()]);
        hasher.update(self.inner().inner());
    }
}

impl crate::PasskeyAuthenticator {
    pub fn derive_address(&self) -> Address {
        self.public_key().derive_address()
    }
}

impl crate::MultisigCommittee {
    /// Derive an `Address` from this MultisigCommittee.
    ///
    /// A MultiSig address
    /// is defined as the 32-byte Blake2b hash of serializing the `SignatureScheme` flag (0x03), the
    /// threshold (in little endian), and the concatenation of all n flag, public keys and
    /// its weight.
    ///
    /// `hash(0x03 || threshold || flag_1 || pk_1 || weight_1
    /// || ... || flag_n || pk_n || weight_n)`.
    ///
    /// When flag_i is ZkLogin, the pk_i for the [`ZkLoginPublicIdentifier`] refers to the same
    /// input used when deriving the address using the
    /// [`ZkLoginPublicIdentifier::derive_address_padded`] method (using the full 32-byte
    /// `address_seed` value).
    ///
    /// [`ZkLoginPublicIdentifier`]: crate::ZkLoginPublicIdentifier
    /// [`ZkLoginPublicIdentifier::derive_address_padded`]: crate::ZkLoginPublicIdentifier::derive_address_padded
    pub fn derive_address(&self) -> Address {
        use crate::MultisigMemberPublicKey::*;

        let mut hasher = Hasher::new();
        hasher.update([self.scheme().to_u8()]);
        hasher.update(self.threshold().to_le_bytes());

        for member in self.members() {
            match member.public_key() {
                Ed25519(p) => p.write_into_hasher(&mut hasher),
                Secp256k1(p) => p.write_into_hasher(&mut hasher),
                Secp256r1(p) => p.write_into_hasher(&mut hasher),
                ZkLogin(p) => p.write_into_hasher_padded(&mut hasher),
                VersionedZkLogin(p) => p.write_into_hasher(&mut hasher),
                Passkey(p) => p.write_into_hasher(&mut hasher),
                MlDsa65(p) => p.write_into_hasher(&mut hasher),
                Secp384r1(p) => p.write_into_hasher(&mut hasher),
            }

            hasher.update(member.weight().to_le_bytes());
        }

        let digest = hasher.finalize();
        Address::new(digest.into_inner())
    }
}

impl crate::MultisigAggregatedSignature {
    pub fn derive_address(&self) -> Address {
        self.committee().derive_address()
    }
}

impl crate::SimpleSignature {
    pub fn derive_address(&self) -> Address {
        match self {
            crate::SimpleSignature::Ed25519 { public_key, .. } => public_key.derive_address(),
            crate::SimpleSignature::Secp256k1 { public_key, .. } => public_key.derive_address(),
            crate::SimpleSignature::Secp256r1 { public_key, .. } => public_key.derive_address(),
            crate::SimpleSignature::MlDsa65 { public_key, .. } => public_key.derive_address(),
            crate::SimpleSignature::Secp384r1 { public_key, .. } => public_key.derive_address(),
        }
    }
}

impl crate::UserSignature {
    pub fn derive_address(&self) -> Address {
        self.derive_addresses().next().unwrap()
    }

    pub fn derive_addresses(&self) -> impl ExactSizeIterator<Item = Address> {
        match self {
            crate::UserSignature::Simple(simple) => {
                DerivedAddressIter::new(simple.derive_address())
            }
            crate::UserSignature::Multisig(multisig) => {
                DerivedAddressIter::new(multisig.derive_address())
            }
            crate::UserSignature::ZkLogin(zk) => {
                zk.inputs.public_identifier().internal_derive_addresses()
            }
            crate::UserSignature::VersionedZkLogin(zk) => {
                DerivedAddressIter::new(zk.public_identifier().derive_address())
            }
            crate::UserSignature::Passkey(passkey) => {
                DerivedAddressIter::new(passkey.derive_address())
            }
        }
    }
}

struct DerivedAddressIter {
    primary: Option<Address>,
    extra: Option<Address>,
}

impl DerivedAddressIter {
    fn new(primary: Address) -> Self {
        Self {
            primary: Some(primary),
            extra: None,
        }
    }
}

impl ExactSizeIterator for DerivedAddressIter {}
impl Iterator for DerivedAddressIter {
    type Item = Address;

    fn next(&mut self) -> Option<Self::Item> {
        if self.primary.is_some() {
            self.primary.take()
        } else if self.extra.is_some() {
            self.extra.take()
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.primary.iter().len() + self.extra.iter().len();
        (len, Some(len))
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
mod type_digest {
    use super::Hasher;
    use crate::Digest;

    impl crate::Object {
        /// Calculate the digest of this `Object`
        ///
        /// This is done by hashing the BCS bytes of this `Object` prefixed
        pub fn digest(&self) -> Digest {
            const SALT: &str = "Object::";
            type_digest(SALT, self)
        }
    }

    impl crate::CheckpointSummary {
        pub fn digest(&self) -> Digest {
            const SALT: &str = "CheckpointSummary::";
            type_digest(SALT, self)
        }
    }

    impl crate::CheckpointContents {
        pub fn digest(&self) -> Digest {
            const SALT: &str = "CheckpointContents::";
            type_digest(SALT, self)
        }
    }

    impl crate::Transaction {
        pub fn digest(&self) -> Digest {
            const SALT: &str = "TransactionData::";
            type_digest(SALT, self)
        }
    }

    impl crate::TransactionEffects {
        pub fn digest(&self) -> Digest {
            const SALT: &str = "TransactionEffects::";
            type_digest(SALT, self)
        }
    }

    impl crate::TransactionEvents {
        pub fn digest(&self) -> Digest {
            const SALT: &str = "TransactionEvents::";
            type_digest(SALT, self)
        }
    }

    impl crate::Event {
        /// Per-event digest used as the leaf input for authenticated event
        /// stream commitments.
        ///
        /// Unlike the [`TransactionEvents`] digest above, this is **not**
        /// salted with the type name: the framework computes it as the bare
        /// `BLAKE2b-256` over the BCS-encoded `Event`. Two events with
        /// identical contents share a digest; their merkle leaves remain
        /// distinct because the surrounding `EventCommitment` also pins each
        /// event to its `(checkpoint_seq, transaction_idx, event_idx)`
        /// position.
        ///
        /// [`TransactionEvents`]: crate::TransactionEvents
        pub fn digest(&self) -> Digest {
            let mut hasher = Hasher::new();
            bcs::serialize_into(&mut hasher, self).unwrap();
            hasher.finalize()
        }
    }

    fn type_digest<T: serde::Serialize>(salt: &str, ty: &T) -> Digest {
        let mut hasher = Hasher::new();
        hasher.update(salt);
        bcs::serialize_into(&mut hasher, ty).unwrap();
        hasher.finalize()
    }
}

#[cfg(feature = "serde")]
#[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
mod signing_message {
    use crate::Digest;
    use crate::Intent;
    use crate::IntentAppId;
    use crate::IntentScope;
    use crate::IntentVersion;
    use crate::PersonalMessage;
    use crate::SigningDigest;
    use crate::Transaction;
    use crate::hash::Hasher;

    impl Transaction {
        pub fn signing_digest(&self) -> SigningDigest {
            const INTENT: Intent = Intent {
                scope: IntentScope::TransactionData,
                version: IntentVersion::V0,
                app_id: IntentAppId::Sui,
            };
            let digest = signing_digest(INTENT, self);
            digest.into_inner()
        }
    }

    fn signing_digest<T: serde::Serialize + ?Sized>(intent: Intent, ty: &T) -> Digest {
        let mut hasher = Hasher::new();
        hasher.update(intent.to_bytes());
        bcs::serialize_into(&mut hasher, ty).unwrap();
        hasher.finalize()
    }

    impl PersonalMessage<'_> {
        pub fn signing_digest(&self) -> SigningDigest {
            const INTENT: Intent = Intent {
                scope: IntentScope::PersonalMessage,
                version: IntentVersion::V0,
                app_id: IntentAppId::Sui,
            };
            let digest = signing_digest(INTENT, &self.0);
            digest.into_inner()
        }
    }

    impl crate::CheckpointSummary {
        pub fn signing_message(&self) -> Vec<u8> {
            const INTENT: Intent = Intent {
                scope: IntentScope::CheckpointSummary,
                version: IntentVersion::V0,
                app_id: IntentAppId::Sui,
            };
            let mut message = Vec::new();
            message.extend(INTENT.to_bytes());
            bcs::serialize_into(&mut message, self).unwrap();
            bcs::serialize_into(&mut message, &self.epoch).unwrap();
            message
        }
    }
}

/// A 1-byte domain separator for deriving `ObjectId`s in Sui. It is starting from `0xf0` to ensure
/// no hashing collision for any ObjectId vs Address which is derived as the hash of `flag ||
/// pubkey`.
#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash)]
#[cfg_attr(feature = "proptest", derive(test_strategy::Arbitrary))]
#[repr(u8)]
enum HashingIntent {
    #[cfg(feature = "serde")]
    ChildObjectId = 0xf0,
    RegularObjectId = 0xf1,
}

impl crate::Address {
    /// Create an ObjectId from `TransactionDigest` and `count`.
    ///
    /// `count` is the number of objects that have been created during a transactions.
    pub fn derive_id(digest: crate::Digest, count: u64) -> Self {
        let mut hasher = Hasher::new();
        hasher.update([HashingIntent::RegularObjectId as u8]);
        hasher.update(digest);
        hasher.update(count.to_le_bytes());
        let digest = hasher.finalize();
        Self::new(digest.into_inner())
    }

    /// Derive an ObjectId for a Dynamic Child Object.
    ///
    /// hash(parent || len(key) || key || key_type_tag)
    #[cfg(feature = "serde")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
    pub fn derive_dynamic_child_id(&self, key_type_tag: &crate::TypeTag, key_bytes: &[u8]) -> Self {
        let mut hasher = Hasher::new();
        hasher.update([HashingIntent::ChildObjectId as u8]);
        hasher.update(self);
        hasher.update(
            u64::try_from(key_bytes.len())
                .expect("key_bytes must fit into a u64")
                .to_le_bytes(),
        );
        hasher.update(key_bytes);
        bcs::serialize_into(&mut hasher, key_type_tag)
            .expect("bcs serialization of `TypeTag` cannot fail");
        let digest = hasher.finalize();

        Self::new(digest.into_inner())
    }

    /// Derive the address of a `derived_object`
    ///
    /// hash(parent || len(key) || key || DerivedObjectKey(key_type_tag))
    #[cfg(feature = "serde")]
    #[cfg_attr(doc_cfg, doc(cfg(feature = "serde")))]
    pub fn derive_object_id(&self, key_type_tag: &crate::TypeTag, key_bytes: &[u8]) -> Self {
        use crate::Identifier;
        use crate::StructTag;

        let struct_tag = StructTag::new(
            Address::from_static("0x2"),
            Identifier::from_static("derived_object"),
            Identifier::from_static("DerivedObjectKey"),
            vec![key_type_tag.clone()],
        );

        self.derive_dynamic_child_id(&struct_tag.into(), key_bytes)
    }
}

impl crate::VersionedZkLoginPublicIdentifier {
    /// Hash the same identity bytes for standalone and multisig signers.
    fn write_into_hasher(&self, hasher: &mut Hasher) {
        let Self::V2(id) = self;
        // The authenticator's BCS variant is independent of the account identity.
        hasher.update([self.scheme().to_u8(), id.iss().len() as u8]);
        hasher.update(id.iss().as_bytes());
        hasher.update([id.second_signature_kind as u8]);
        hasher.update(id.address_seed_sha256);
    }

    /// Derive the V2 address as
    /// `BLAKE2b-256(0x08 || iss.len() as u8 || iss || second_signature_kind || address_seed_sha256)`.
    pub fn derive_address(&self) -> Address {
        let mut h = Hasher::new();
        self.write_into_hasher(&mut h);
        Address::new(h.finalize().into_inner())
    }
}

impl crate::VersionedZkLoginAuthenticator {
    /// Derive the address corresponding to this versioned zkLogin authenticator.
    pub fn derive_address(&self) -> Address {
        self.public_identifier().derive_address()
    }
}

#[cfg(test)]
mod test {
    use super::HashingIntent;
    use crate::Address;
    use crate::SignatureScheme;
    use crate::TypeTag;
    use test_strategy::proptest;

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    impl HashingIntent {
        fn from_byte(byte: u8) -> Result<Self, u8> {
            match byte {
                0xf0 => Ok(Self::ChildObjectId),
                0xf1 => Ok(Self::RegularObjectId),
                invalid => Err(invalid),
            }
        }
    }

    #[proptest]
    fn hashing_intent_does_not_overlap_with_signature_scheme(intent: HashingIntent) {
        SignatureScheme::from_byte(intent as u8).unwrap_err();
    }

    #[proptest]
    fn signature_scheme_does_not_overlap_with_hashing_intent(scheme: SignatureScheme) {
        HashingIntent::from_byte(scheme.to_u8()).unwrap_err();
    }

    #[proptest]
    fn roundtrip_hashing_intent(intent: HashingIntent) {
        assert_eq!(Ok(intent), HashingIntent::from_byte(intent as u8));
    }

    // `Event::digest` must hash the bare BCS encoding without a salt — the
    // framework relies on the unsalted digest as the leaf input for
    // authenticated event stream commitments. If anyone reaches for the
    // salted `type_digest` helper later by mistake, this test catches it.
    #[test]
    #[cfg(feature = "serde")]
    fn event_digest_is_unsalted() {
        use crate::Event;
        use crate::Identifier;
        use crate::StructTag;
        use crate::hash::Hasher;

        let event = Event {
            package_id: Address::TWO,
            module: Identifier::from_static("clock"),
            sender: Address::TWO,
            type_: StructTag::new(
                Address::TWO,
                Identifier::from_static("clock"),
                Identifier::from_static("Tick"),
                vec![],
            ),
            contents: vec![0xde, 0xad, 0xbe, 0xef],
        };

        let expected = Hasher::digest(bcs::to_bytes(&event).unwrap());
        assert_eq!(event.digest(), expected);
    }

    // Snapshot tests that match the on-chain `derive_address` logic.
    // These snapshots can also be found in `derived_object_tests.move` unit tests.
    #[test]
    #[cfg(feature = "serde")]
    fn test_derive_object_snapshot() {
        // Our key is `UID, Vec<u8>, b"foo"`
        let key_bytes = bcs::to_bytes("foo").unwrap();
        let key_type_tag = TypeTag::Vector(Box::new(TypeTag::U8));

        let id = Address::from_hex("0x2")
            .unwrap()
            .derive_object_id(&key_type_tag, &key_bytes);

        assert_eq!(
            id,
            Address::from_hex("0xa2b411aa9588c398d8e3bc97dddbdd430b5ded7f81545d05e33916c3ca0f30c3")
                .unwrap()
        );
    }
}
