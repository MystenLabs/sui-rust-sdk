use super::*;
use crate::field::FieldMaskTree;
use crate::merge::Merge;
use crate::proto::TryFromProtoError;
use tap::Pipe;

//
// ValidatorAggregatedSignature
//

impl From<sui_sdk_types::ValidatorAggregatedSignature> for ValidatorAggregatedSignature {
    fn from(value: sui_sdk_types::ValidatorAggregatedSignature) -> Self {
        let mut bitmap = Vec::new();
        value.bitmap.serialize_into(&mut bitmap).unwrap();

        Self {
            epoch: Some(value.epoch),
            signature: Some(value.signature.as_bytes().to_vec().into()),
            bitmap: Some(bitmap.into()),
        }
    }
}

impl TryFrom<&ValidatorAggregatedSignature> for sui_sdk_types::ValidatorAggregatedSignature {
    type Error = TryFromProtoError;

    fn try_from(value: &ValidatorAggregatedSignature) -> Result<Self, Self::Error> {
        let epoch = value
            .epoch
            .ok_or_else(|| TryFromProtoError::missing("epoch"))?;
        let signature = value
            .signature
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("signature"))?
            .as_ref()
            .pipe(sui_sdk_types::Bls12381Signature::from_bytes)
            .map_err(|e| {
                TryFromProtoError::invalid(ValidatorAggregatedSignature::SIGNATURE_FIELD, e)
            })?;
        let bitmap = sui_sdk_types::Bitmap::deserialize_from(value.bitmap()).map_err(|e| {
            TryFromProtoError::invalid(ValidatorAggregatedSignature::BITMAP_FIELD, e)
        })?;

        Ok(Self {
            epoch,
            signature,
            bitmap,
        })
    }
}

//
// ValidatorCommitteeMember
//

impl From<sui_sdk_types::ValidatorCommitteeMember> for ValidatorCommitteeMember {
    fn from(value: sui_sdk_types::ValidatorCommitteeMember) -> Self {
        Self {
            public_key: Some(value.public_key.as_bytes().to_vec().into()),
            weight: Some(value.stake),
        }
    }
}

impl TryFrom<&ValidatorCommitteeMember> for sui_sdk_types::ValidatorCommitteeMember {
    type Error = TryFromProtoError;

    fn try_from(
        ValidatorCommitteeMember { public_key, weight }: &ValidatorCommitteeMember,
    ) -> Result<Self, Self::Error> {
        let public_key = public_key
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("public_key"))?
            .as_ref()
            .pipe(sui_sdk_types::Bls12381PublicKey::from_bytes)
            .map_err(|e| {
                TryFromProtoError::invalid(ValidatorCommitteeMember::PUBLIC_KEY_FIELD, e)
            })?;
        let stake = weight.ok_or_else(|| TryFromProtoError::missing("weight"))?;
        Ok(Self { public_key, stake })
    }
}

//
// ValidatorCommittee
//

impl From<sui_sdk_types::ValidatorCommittee> for ValidatorCommittee {
    fn from(value: sui_sdk_types::ValidatorCommittee) -> Self {
        Self {
            epoch: Some(value.epoch),
            members: value.members.into_iter().map(Into::into).collect(),
        }
    }
}

impl TryFrom<&ValidatorCommittee> for sui_sdk_types::ValidatorCommittee {
    type Error = TryFromProtoError;

    fn try_from(value: &ValidatorCommittee) -> Result<Self, Self::Error> {
        let epoch = value
            .epoch
            .ok_or_else(|| TryFromProtoError::missing("epoch"))?;
        Ok(Self {
            epoch,
            members: value
                .members
                .iter()
                .map(TryInto::try_into)
                .collect::<Result<_, _>>()?,
        })
    }
}

//
// CircomG1
//

impl From<sui_sdk_types::CircomG1> for CircomG1 {
    fn from(value: sui_sdk_types::CircomG1) -> Self {
        let [e0, e1, e2] = value.0;

        Self {
            e0: Some(e0.to_string()),
            e1: Some(e1.to_string()),
            e2: Some(e2.to_string()),
        }
    }
}

impl TryFrom<&CircomG1> for sui_sdk_types::CircomG1 {
    type Error = TryFromProtoError;

    fn try_from(value: &CircomG1) -> Result<Self, Self::Error> {
        let e0 = value
            .e0
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("e0"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(CircomG1::E0_FIELD, e))?;
        let e1 = value
            .e1
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("e1"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(CircomG1::E1_FIELD, e))?;
        let e2 = value
            .e2
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("e2"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(CircomG1::E2_FIELD, e))?;

        Ok(Self([e0, e1, e2]))
    }
}

//
// CircomG2
//

impl From<sui_sdk_types::CircomG2> for CircomG2 {
    fn from(value: sui_sdk_types::CircomG2) -> Self {
        let [[e00, e01], [e10, e11], [e20, e21]] = value.0;

        Self {
            e00: Some(e00.to_string()),
            e01: Some(e01.to_string()),
            e10: Some(e10.to_string()),
            e11: Some(e11.to_string()),
            e20: Some(e20.to_string()),
            e21: Some(e21.to_string()),
        }
    }
}

impl TryFrom<&CircomG2> for sui_sdk_types::CircomG2 {
    type Error = TryFromProtoError;

    fn try_from(value: &CircomG2) -> Result<Self, Self::Error> {
        let e00 = value
            .e00
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("e00"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(CircomG2::E00_FIELD, e))?;
        let e01 = value
            .e01
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("e01"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(CircomG2::E01_FIELD, e))?;

        let e10 = value
            .e10
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("e10"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(CircomG2::E10_FIELD, e))?;
        let e11 = value
            .e11
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("e11"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(CircomG2::E11_FIELD, e))?;

        let e20 = value
            .e20
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("e20"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(CircomG2::E20_FIELD, e))?;
        let e21 = value
            .e21
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("e21"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(CircomG2::E21_FIELD, e))?;

        Ok(Self([[e00, e01], [e10, e11], [e20, e21]]))
    }
}

//
// ZkLoginClaim
//

impl From<sui_sdk_types::ZkLoginClaim> for ZkLoginClaim {
    fn from(
        sui_sdk_types::ZkLoginClaim { value, index_mod_4 }: sui_sdk_types::ZkLoginClaim,
    ) -> Self {
        Self {
            value: Some(value),
            index_mod_4: Some(index_mod_4.into()),
        }
    }
}

impl TryFrom<&ZkLoginClaim> for sui_sdk_types::ZkLoginClaim {
    type Error = TryFromProtoError;

    fn try_from(ZkLoginClaim { value, index_mod_4 }: &ZkLoginClaim) -> Result<Self, Self::Error> {
        let value = value
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("value"))?
            .into();
        let index_mod_4 = index_mod_4
            .ok_or_else(|| TryFromProtoError::missing("index_mod_4"))?
            .try_into()
            .map_err(|e| TryFromProtoError::invalid(ZkLoginClaim::INDEX_MOD_4_FIELD, e))?;

        Ok(Self { value, index_mod_4 })
    }
}

//
// ZkLoginProof
//

impl From<sui_sdk_types::ZkLoginProof> for ZkLoginProof {
    fn from(value: sui_sdk_types::ZkLoginProof) -> Self {
        Self {
            a: Some(value.a.into()),
            b: Some(value.b.into()),
            c: Some(value.c.into()),
        }
    }
}

impl TryFrom<&ZkLoginProof> for sui_sdk_types::ZkLoginProof {
    type Error = TryFromProtoError;

    fn try_from(value: &ZkLoginProof) -> Result<Self, Self::Error> {
        let a = value
            .a
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("a"))?
            .try_into()?;
        let b = value
            .b
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("b"))?
            .try_into()?;
        let c = value
            .c
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("c"))?
            .try_into()?;

        Ok(Self { a, b, c })
    }
}

//
// ZkLoginInputs
//

impl From<sui_sdk_types::ZkLoginInputs> for ZkLoginInputs {
    fn from(value: sui_sdk_types::ZkLoginInputs) -> Self {
        Self {
            proof_points: Some(value.proof_points().clone().into()),
            iss_base64_details: Some(value.iss_base64_details().clone().into()),
            header_base64: Some(value.header_base64().into()),
            address_seed: Some(value.address_seed().to_string()),
        }
    }
}

impl TryFrom<&ZkLoginInputs> for sui_sdk_types::ZkLoginInputs {
    type Error = TryFromProtoError;

    fn try_from(value: &ZkLoginInputs) -> Result<Self, Self::Error> {
        let proof_points = value
            .proof_points
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("proof_points"))?
            .try_into()?;
        let iss_base64_details = value
            .iss_base64_details
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("iss_base64_details"))?
            .try_into()?;
        let header_base64 = value
            .header_base64
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("header_base64"))?
            .into();
        let address_seed = value
            .address_seed
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("address_seed"))?
            .parse()
            .map_err(|e| TryFromProtoError::invalid(ZkLoginInputs::ADDRESS_SEED_FIELD, e))?;

        Self::new(
            proof_points,
            iss_base64_details,
            header_base64,
            address_seed,
        )
        .map_err(|e| TryFromProtoError::invalid("inputs", e))
    }
}

//
// ZkLoginAuthenticator
//

impl From<sui_sdk_types::ZkLoginAuthenticator> for ZkLoginAuthenticator {
    fn from(value: sui_sdk_types::ZkLoginAuthenticator) -> Self {
        let public_identifier = Some(value.inputs.public_identifier().into());
        let jwk_id = Some(value.inputs.jwk_id().into());
        Self {
            inputs: Some(value.inputs.into()),
            max_epoch: Some(value.max_epoch),
            signature: Some(value.signature.into()),
            public_identifier,
            jwk_id,
        }
    }
}

impl TryFrom<&ZkLoginAuthenticator> for sui_sdk_types::ZkLoginAuthenticator {
    type Error = TryFromProtoError;

    fn try_from(value: &ZkLoginAuthenticator) -> Result<Self, Self::Error> {
        let inputs = value
            .inputs
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("inputs"))?
            .try_into()?;
        let max_epoch = value
            .max_epoch
            .ok_or_else(|| TryFromProtoError::missing("max_epoch"))?;
        let signature = value
            .signature
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("signature"))?
            .try_into()?;

        Ok(Self {
            inputs,
            max_epoch,
            signature,
        })
    }
}

impl From<sui_sdk_types::ZkLoginInputsV2> for ZkLoginInputsV2 {
    fn from(value: sui_sdk_types::ZkLoginInputsV2) -> Self {
        Self {
            compressed_proof: Some(value.compressed_proof().to_vec().into()),
            ext_iss_ascii: Some(value.ext_iss_ascii().to_owned()),
            header_json: Some(value.header_json().to_owned()),
            address_seed_sha256: Some(value.address_seed_sha256().to_vec().into()),
        }
    }
}

impl TryFrom<&ZkLoginInputsV2> for sui_sdk_types::ZkLoginInputsV2 {
    type Error = TryFromProtoError;

    fn try_from(value: &ZkLoginInputsV2) -> Result<Self, Self::Error> {
        let proof = value
            .compressed_proof_opt()
            .ok_or_else(|| TryFromProtoError::missing("compressed_proof"))?
            .try_into()
            .map_err(|e| TryFromProtoError::invalid("compressed_proof", e))?;
        let seed = value
            .address_seed_sha256_opt()
            .ok_or_else(|| TryFromProtoError::missing("address_seed_sha256"))?
            .try_into()
            .map_err(|e| TryFromProtoError::invalid("address_seed_sha256", e))?;
        Self::new(
            proof,
            value
                .ext_iss_ascii
                .clone()
                .ok_or_else(|| TryFromProtoError::missing("ext_iss_ascii"))?,
            value
                .header_json
                .clone()
                .ok_or_else(|| TryFromProtoError::missing("header_json"))?,
            seed,
        )
        .map_err(|e| TryFromProtoError::invalid("inputs", e))
    }
}

impl From<sui_sdk_types::ZkLoginSecondSignatureKind> for zk_login_second_signature::Kind {
    fn from(kind: sui_sdk_types::ZkLoginSecondSignatureKind) -> Self {
        use sui_sdk_types::ZkLoginSecondSignatureKind as Mode;
        match kind {
            Mode::None => Self::None,
            Mode::EnokiEnclave => Self::EnokiEnclave,
        }
    }
}

impl TryFrom<zk_login_second_signature::Kind> for sui_sdk_types::ZkLoginSecondSignatureKind {
    type Error = TryFromProtoError;
    fn try_from(kind: zk_login_second_signature::Kind) -> Result<Self, Self::Error> {
        use zk_login_second_signature::Kind;
        match kind {
            Kind::None => Ok(Self::None),
            Kind::EnokiEnclave => Ok(Self::EnokiEnclave),
            Kind::Unknown => Err(TryFromProtoError::invalid("kind", "unknown second signer")),
        }
    }
}

impl From<&sui_sdk_types::ZkLoginPublicIdentifierV2> for ZkLoginPublicIdentifierV2 {
    fn from(id: &sui_sdk_types::ZkLoginPublicIdentifierV2) -> Self {
        Self {
            iss: Some(id.iss().to_owned()),
            address_seed_sha256: Some(id.address_seed_sha256.to_vec().into()),
            second_signature_kind: Some(zk_login_second_signature::Kind::from(
                id.second_signature_kind,
            ) as i32),
        }
    }
}

impl TryFrom<&ZkLoginPublicIdentifierV2> for sui_sdk_types::ZkLoginPublicIdentifierV2 {
    type Error = TryFromProtoError;

    fn try_from(v: &ZkLoginPublicIdentifierV2) -> Result<Self, Self::Error> {
        let seed = v
            .address_seed_sha256
            .as_deref()
            .ok_or_else(|| TryFromProtoError::missing("address_seed_sha256"))?
            .try_into()
            .map_err(|e| TryFromProtoError::invalid("address_seed_sha256", e))?;
        Self::new(
            v.iss
                .clone()
                .ok_or_else(|| TryFromProtoError::missing("iss"))?,
            seed,
            v.second_signature_kind().try_into()?,
        )
        .ok_or_else(|| TryFromProtoError::invalid("iss", "invalid issuer"))
    }
}

impl From<&sui_sdk_types::VersionedZkLoginPublicIdentifier> for VersionedZkLoginPublicIdentifier {
    fn from(id: &sui_sdk_types::VersionedZkLoginPublicIdentifier) -> Self {
        let sui_sdk_types::VersionedZkLoginPublicIdentifier::V2(id) = id;
        Self {
            identifier: Some(versioned_zk_login_public_identifier::Identifier::V2(
                id.into(),
            )),
        }
    }
}

impl TryFrom<&VersionedZkLoginPublicIdentifier>
    for sui_sdk_types::VersionedZkLoginPublicIdentifier
{
    type Error = TryFromProtoError;

    fn try_from(id: &VersionedZkLoginPublicIdentifier) -> Result<Self, Self::Error> {
        let versioned_zk_login_public_identifier::Identifier::V2(v) = id
            .identifier
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("identifier"))?;
        Ok(Self::V2(v.try_into()?))
    }
}

impl From<sui_sdk_types::ZkLoginEnclaveSignature> for ZkLoginEnclaveSignature {
    fn from(value: sui_sdk_types::ZkLoginEnclaveSignature) -> Self {
        let signature = match value {
            sui_sdk_types::ZkLoginEnclaveSignature::IndexedP384 { key_index, sig } => {
                zk_login_enclave_signature::Signature::IndexedP384(ZkLoginEnclaveIndexedP384 {
                    key_index: Some(key_index.into()),
                    signature: Some(sig.as_bytes().to_vec().into()),
                })
            }
        };
        Self {
            signature: Some(signature),
        }
    }
}

impl TryFrom<&ZkLoginEnclaveSignature> for sui_sdk_types::ZkLoginEnclaveSignature {
    type Error = TryFromProtoError;

    fn try_from(value: &ZkLoginEnclaveSignature) -> Result<Self, Self::Error> {
        use zk_login_enclave_signature::Signature as EnclaveSig;
        match value.signature.as_ref() {
            Some(EnclaveSig::IndexedP384(p384)) => {
                let index = p384
                    .key_index
                    .ok_or_else(|| TryFromProtoError::missing("key_index"))?;
                let sig = p384
                    .signature
                    .as_deref()
                    .ok_or_else(|| TryFromProtoError::missing("signature"))?;
                Ok(Self::IndexedP384 {
                    key_index: index
                        .try_into()
                        .map_err(|e| TryFromProtoError::invalid("key_index", e))?,
                    sig: sui_sdk_types::Secp384r1Signature::from_bytes(sig)
                        .map_err(|e| TryFromProtoError::invalid("signature", e))?,
                })
            }
            None => Err(TryFromProtoError::missing("signature")),
        }
    }
}

impl From<sui_sdk_types::ZkLoginSecondSignature> for ZkLoginSecondSignature {
    fn from(value: sui_sdk_types::ZkLoginSecondSignature) -> Self {
        match value {
            sui_sdk_types::ZkLoginSecondSignature::None => Self {
                kind: Some(zk_login_second_signature::Kind::None as i32),
                enclave_signature: None,
            },
            sui_sdk_types::ZkLoginSecondSignature::EnokiEnclave(enclave) => Self {
                kind: Some(zk_login_second_signature::Kind::EnokiEnclave as i32),
                enclave_signature: Some(enclave.into()),
            },
        }
    }
}

impl TryFrom<&ZkLoginSecondSignature> for sui_sdk_types::ZkLoginSecondSignature {
    type Error = TryFromProtoError;

    fn try_from(second: &ZkLoginSecondSignature) -> Result<Self, Self::Error> {
        use zk_login_second_signature::Kind;
        match (second.kind(), second.enclave_signature.as_ref()) {
            (Kind::None, None) => Ok(Self::None),
            (Kind::EnokiEnclave, Some(enclave)) => Ok(Self::EnokiEnclave(enclave.try_into()?)),
            _ => Err(TryFromProtoError::invalid(
                "second_signature",
                "invalid kind or enclave signature",
            )),
        }
    }
}

impl From<sui_sdk_types::ZkLoginWithEnclave> for ZkLoginWithEnclave {
    fn from(v2: sui_sdk_types::ZkLoginWithEnclave) -> Self {
        let id = ZkLoginPublicIdentifierV2::from(&v2.public_identifier());
        Self {
            jwk_id: Some((&v2.inputs.jwk_id()).into()),
            inputs: Some(v2.inputs.into()),
            max_epoch: Some(v2.max_epoch),
            user_signature: Some(v2.user_signature.into()),
            second_signature: Some(v2.second_signature.into()),
            public_identifier: Some(id),
        }
    }
}

impl TryFrom<&ZkLoginWithEnclave> for sui_sdk_types::ZkLoginWithEnclave {
    type Error = TryFromProtoError;

    fn try_from(v2: &ZkLoginWithEnclave) -> Result<Self, Self::Error> {
        let second_signature = v2
            .second_signature
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("second_signature"))?
            .try_into()?;
        let result = Self {
            inputs: v2
                .inputs
                .as_ref()
                .ok_or_else(|| TryFromProtoError::missing("inputs"))?
                .try_into()?,
            max_epoch: v2
                .max_epoch
                .ok_or_else(|| TryFromProtoError::missing("max_epoch"))?,
            user_signature: v2
                .user_signature
                .as_ref()
                .ok_or_else(|| TryFromProtoError::missing("user_signature"))?
                .try_into()?,
            second_signature,
        };
        if v2
            .public_identifier
            .as_ref()
            .is_some_and(|id| *id != ZkLoginPublicIdentifierV2::from(&result.public_identifier()))
        {
            return Err(TryFromProtoError::invalid(
                "public_identifier",
                "does not match proof inputs",
            ));
        }
        if v2
            .jwk_id
            .as_ref()
            .is_some_and(|id| *id != JwkId::from(&result.inputs.jwk_id()))
        {
            return Err(TryFromProtoError::invalid(
                "jwk_id",
                "does not match proof inputs",
            ));
        }
        Ok(result)
    }
}

impl From<sui_sdk_types::VersionedZkLoginAuthenticator> for VersionedZkLoginAuthenticator {
    fn from(value: sui_sdk_types::VersionedZkLoginAuthenticator) -> Self {
        let sui_sdk_types::VersionedZkLoginAuthenticator::V2(v2) = value;
        Self {
            authenticator: Some(versioned_zk_login_authenticator::Authenticator::V2(
                v2.into(),
            )),
        }
    }
}

impl TryFrom<&VersionedZkLoginAuthenticator> for sui_sdk_types::VersionedZkLoginAuthenticator {
    type Error = TryFromProtoError;

    fn try_from(value: &VersionedZkLoginAuthenticator) -> Result<Self, Self::Error> {
        let versioned_zk_login_authenticator::Authenticator::V2(v2) = value
            .authenticator
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("authenticator"))?;
        Ok(Self::V2(v2.try_into()?))
    }
}

//
// ZkLoginPublicIdentifier
//

impl From<&sui_sdk_types::ZkLoginPublicIdentifier> for ZkLoginPublicIdentifier {
    fn from(value: &sui_sdk_types::ZkLoginPublicIdentifier) -> Self {
        Self {
            iss: Some(value.iss().to_owned()),
            address_seed: Some(value.address_seed().to_string()),
        }
    }
}

impl TryFrom<&ZkLoginPublicIdentifier> for sui_sdk_types::ZkLoginPublicIdentifier {
    type Error = TryFromProtoError;

    fn try_from(value: &ZkLoginPublicIdentifier) -> Result<Self, Self::Error> {
        let iss = value
            .iss
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("iss"))?
            .into();
        let address_seed = value
            .address_seed
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("address_seed"))?
            .parse()
            .map_err(|e| {
                TryFromProtoError::invalid(ZkLoginPublicIdentifier::ADDRESS_SEED_FIELD, e)
            })?;

        Self::new(iss, address_seed)
            .ok_or_else(|| {
                TryFromProtoError::invalid(ZkLoginPublicIdentifier::ISS_FIELD, "invalid iss")
            })?
            .pipe(Ok)
    }
}

//
// SignatureScheme
//

impl TryFrom<&SignatureScheme> for sui_sdk_types::SignatureScheme {
    type Error = TryFromProtoError;

    fn try_from(value: &SignatureScheme) -> Result<Self, Self::Error> {
        use SignatureScheme::*;

        match value {
            Ed25519 => Self::Ed25519,
            Secp256k1 => Self::Secp256k1,
            Secp256r1 => Self::Secp256r1,
            Multisig => Self::Multisig,
            Bls12381 => Self::Bls12381,
            Zklogin => Self::ZkLogin,
            Passkey => Self::Passkey,
            Mldsa65 => Self::MlDsa65,
            VersionedZklogin => Self::VersionedZkLogin,
            Secp384r1 => Self::Secp384r1,
        }
        .pipe(Ok)
    }
}

//
// SimpleSignature
//

impl From<sui_sdk_types::SimpleSignature> for SimpleSignature {
    fn from(value: sui_sdk_types::SimpleSignature) -> Self {
        let (signature, public_key) = match &value {
            sui_sdk_types::SimpleSignature::Ed25519 {
                signature,
                public_key,
            } => (signature.as_bytes(), public_key.as_bytes()),
            sui_sdk_types::SimpleSignature::Secp256k1 {
                signature,
                public_key,
            } => (signature.as_bytes(), public_key.as_bytes()),
            sui_sdk_types::SimpleSignature::Secp256r1 {
                signature,
                public_key,
            } => (signature.as_bytes(), public_key.as_bytes()),
            sui_sdk_types::SimpleSignature::MlDsa65 {
                signature,
                public_key,
            } => (signature.as_bytes(), public_key.as_bytes()),
            sui_sdk_types::SimpleSignature::Secp384r1 {
                signature,
                public_key,
            } => (signature.as_bytes(), public_key.as_bytes()),
            _ => return Self::default(),
        };

        Self {
            scheme: Some(value.scheme().to_u8().into()),
            signature: Some(signature.to_vec().into()),
            public_key: Some(public_key.to_vec().into()),
        }
    }
}

impl TryFrom<&SimpleSignature> for sui_sdk_types::SimpleSignature {
    type Error = TryFromProtoError;

    fn try_from(value: &SimpleSignature) -> Result<Self, Self::Error> {
        use SignatureScheme;
        use sui_sdk_types::Ed25519PublicKey;
        use sui_sdk_types::Ed25519Signature;
        use sui_sdk_types::Secp256k1PublicKey;
        use sui_sdk_types::Secp256k1Signature;
        use sui_sdk_types::Secp256r1PublicKey;
        use sui_sdk_types::Secp256r1Signature;
        use sui_sdk_types::Secp384r1PublicKey;
        use sui_sdk_types::Secp384r1Signature;

        let scheme = value
            .scheme
            .ok_or_else(|| TryFromProtoError::missing("scheme"))?
            .pipe(SignatureScheme::try_from)
            .map_err(|e| TryFromProtoError::invalid(SimpleSignature::SCHEME_FIELD, e))?;
        let signature = value
            .signature
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("signature"))?;
        let public_key = value
            .public_key
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("public_key"))?;

        match scheme {
            SignatureScheme::Ed25519 => Self::Ed25519 {
                signature: Ed25519Signature::from_bytes(signature)
                    .map_err(|e| TryFromProtoError::invalid(SimpleSignature::SIGNATURE_FIELD, e))?,
                public_key: Ed25519PublicKey::from_bytes(public_key).map_err(|e| {
                    TryFromProtoError::invalid(SimpleSignature::PUBLIC_KEY_FIELD, e)
                })?,
            },
            SignatureScheme::Secp256k1 => Self::Secp256k1 {
                signature: Secp256k1Signature::from_bytes(signature)
                    .map_err(|e| TryFromProtoError::invalid(SimpleSignature::SIGNATURE_FIELD, e))?,
                public_key: Secp256k1PublicKey::from_bytes(public_key).map_err(|e| {
                    TryFromProtoError::invalid(SimpleSignature::PUBLIC_KEY_FIELD, e)
                })?,
            },
            SignatureScheme::Secp256r1 => Self::Secp256r1 {
                signature: Secp256r1Signature::from_bytes(signature)
                    .map_err(|e| TryFromProtoError::invalid(SimpleSignature::SIGNATURE_FIELD, e))?,
                public_key: Secp256r1PublicKey::from_bytes(public_key).map_err(|e| {
                    TryFromProtoError::invalid(SimpleSignature::PUBLIC_KEY_FIELD, e)
                })?,
            },
            SignatureScheme::Mldsa65 => Self::MlDsa65 {
                signature: Box::new(
                    sui_sdk_types::MlDsa65Signature::from_bytes(signature).map_err(|e| {
                        TryFromProtoError::invalid(SimpleSignature::SIGNATURE_FIELD, e)
                    })?,
                ),
                public_key: Box::new(
                    sui_sdk_types::MlDsa65PublicKey::from_bytes(public_key).map_err(|e| {
                        TryFromProtoError::invalid(SimpleSignature::PUBLIC_KEY_FIELD, e)
                    })?,
                ),
            },
            SignatureScheme::Secp384r1 => Self::Secp384r1 {
                signature: Secp384r1Signature::from_bytes(signature)
                    .map_err(|e| TryFromProtoError::invalid(SimpleSignature::SIGNATURE_FIELD, e))?,
                public_key: Secp384r1PublicKey::from_bytes(public_key).map_err(|e| {
                    TryFromProtoError::invalid(SimpleSignature::PUBLIC_KEY_FIELD, e)
                })?,
            },
            SignatureScheme::Multisig
            | SignatureScheme::Bls12381
            | SignatureScheme::Zklogin
            | SignatureScheme::VersionedZklogin
            | SignatureScheme::Passkey => {
                return Err(TryFromProtoError::invalid(
                    SimpleSignature::SCHEME_FIELD,
                    "invalid or unknown signature scheme",
                ));
            }
        }
        .pipe(Ok)
    }
}

//
// PasskeyAuthenticator
//

impl From<sui_sdk_types::PasskeyAuthenticator> for PasskeyAuthenticator {
    fn from(value: sui_sdk_types::PasskeyAuthenticator) -> Self {
        Self {
            authenticator_data: Some(value.authenticator_data().to_vec().into()),
            client_data_json: Some(value.client_data_json().to_owned()),
            signature: Some(value.signature().into()),
        }
    }
}

impl TryFrom<&PasskeyAuthenticator> for sui_sdk_types::PasskeyAuthenticator {
    type Error = TryFromProtoError;

    fn try_from(value: &PasskeyAuthenticator) -> Result<Self, Self::Error> {
        let authenticator_data = value
            .authenticator_data
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("authenticator_data"))?
            .to_vec();
        let client_data_json = value
            .client_data_json
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("client_data_json"))?
            .into();

        let signature = value
            .signature
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("signature"))?
            .try_into()?;

        Self::new(authenticator_data, client_data_json, signature).ok_or_else(|| {
            TryFromProtoError::invalid(
                PasskeyAuthenticator::CLIENT_DATA_JSON_FIELD,
                "invalid passkey",
            )
        })
    }
}

//
// MultisigMemberPublicKey
//

impl From<&sui_sdk_types::MultisigMemberPublicKey> for MultisigMemberPublicKey {
    fn from(value: &sui_sdk_types::MultisigMemberPublicKey) -> Self {
        use sui_sdk_types::MultisigMemberPublicKey::*;

        let mut message = Self::default();

        let scheme = match value {
            Ed25519(public_key) => {
                message.public_key = Some(public_key.as_bytes().to_vec().into());
                SignatureScheme::Ed25519
            }
            Secp256k1(public_key) => {
                message.public_key = Some(public_key.as_bytes().to_vec().into());
                SignatureScheme::Secp256k1
            }
            Secp256r1(public_key) => {
                message.public_key = Some(public_key.as_bytes().to_vec().into());
                SignatureScheme::Secp256r1
            }
            VersionedZkLogin(zklogin_id) => {
                message.versioned_zklogin = Some(zklogin_id.into());
                SignatureScheme::VersionedZklogin
            }
            ZkLogin(zklogin_id) => {
                message.zklogin = Some(zklogin_id.into());
                SignatureScheme::Zklogin
            }
            Passkey(public_key) => {
                message.public_key = Some(public_key.inner().as_bytes().to_vec().into());
                SignatureScheme::Passkey
            }
            MlDsa65(public_key) => {
                message.public_key = Some(public_key.as_bytes().to_vec().into());
                SignatureScheme::Mldsa65
            }
            Secp384r1(public_key) => {
                message.public_key = Some(public_key.as_bytes().to_vec().into());
                SignatureScheme::Secp384r1
            }
            _ => return Self::default(),
        };

        message.set_scheme(scheme);
        message
    }
}

impl TryFrom<&MultisigMemberPublicKey> for sui_sdk_types::MultisigMemberPublicKey {
    type Error = TryFromProtoError;

    fn try_from(value: &MultisigMemberPublicKey) -> Result<Self, Self::Error> {
        use sui_sdk_types::Ed25519PublicKey;
        use sui_sdk_types::Secp256k1PublicKey;
        use sui_sdk_types::Secp256r1PublicKey;

        match value.scheme() {
            SignatureScheme::Ed25519 => Self::Ed25519(
                Ed25519PublicKey::from_bytes(value.public_key()).map_err(|e| {
                    TryFromProtoError::invalid(MultisigMemberPublicKey::PUBLIC_KEY_FIELD, e)
                })?,
            ),
            SignatureScheme::Secp256k1 => {
                Self::Secp256k1(Secp256k1PublicKey::from_bytes(value.public_key()).map_err(
                    |e| TryFromProtoError::invalid(MultisigMemberPublicKey::PUBLIC_KEY_FIELD, e),
                )?)
            }
            SignatureScheme::Secp256r1 => {
                Self::Secp256r1(Secp256r1PublicKey::from_bytes(value.public_key()).map_err(
                    |e| TryFromProtoError::invalid(MultisigMemberPublicKey::PUBLIC_KEY_FIELD, e),
                )?)
            }
            SignatureScheme::VersionedZklogin => Self::VersionedZkLogin(
                value
                    .versioned_zklogin
                    .as_ref()
                    .ok_or_else(|| TryFromProtoError::missing("versioned_zklogin"))?
                    .try_into()?,
            ),
            SignatureScheme::Zklogin => Self::ZkLogin(
                value
                    .zklogin
                    .as_ref()
                    .ok_or_else(|| TryFromProtoError::missing("zklogin"))?
                    .try_into()?,
            ),
            SignatureScheme::Passkey => Self::Passkey(sui_sdk_types::PasskeyPublicKey::new(
                Secp256r1PublicKey::from_bytes(value.public_key()).map_err(|e| {
                    TryFromProtoError::invalid(MultisigMemberPublicKey::PUBLIC_KEY_FIELD, e)
                })?,
            )),
            SignatureScheme::Mldsa65 => Self::MlDsa65(Box::new(
                sui_sdk_types::MlDsa65PublicKey::from_bytes(value.public_key()).map_err(|e| {
                    TryFromProtoError::invalid(MultisigMemberPublicKey::PUBLIC_KEY_FIELD, e)
                })?,
            )),
            SignatureScheme::Secp384r1 => Self::Secp384r1(
                sui_sdk_types::Secp384r1PublicKey::from_bytes(value.public_key()).map_err(|e| {
                    TryFromProtoError::invalid(MultisigMemberPublicKey::PUBLIC_KEY_FIELD, e)
                })?,
            ),
            SignatureScheme::Multisig | SignatureScheme::Bls12381 => {
                return Err(TryFromProtoError::invalid(
                    MultisigMemberPublicKey::SCHEME_FIELD,
                    "invalid MultisigMemberPublicKey scheme",
                ));
            }
        }
        .pipe(Ok)
    }
}

//
// MultisigMember
//

impl From<&sui_sdk_types::MultisigMember> for MultisigMember {
    fn from(value: &sui_sdk_types::MultisigMember) -> Self {
        Self {
            public_key: Some(value.public_key().into()),
            weight: Some(value.weight().into()),
        }
    }
}

impl TryFrom<&MultisigMember> for sui_sdk_types::MultisigMember {
    type Error = TryFromProtoError;

    fn try_from(value: &MultisigMember) -> Result<Self, Self::Error> {
        let public_key = value
            .public_key
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("public_key"))?
            .try_into()?;
        let weight = value
            .weight
            .ok_or_else(|| TryFromProtoError::missing("weight"))?
            .try_into()
            .map_err(|e| TryFromProtoError::invalid(MultisigMember::WEIGHT_FIELD, e))?;

        Ok(Self::new(public_key, weight))
    }
}

//
// MultisigCommittee
//

impl From<&sui_sdk_types::MultisigCommittee> for MultisigCommittee {
    fn from(value: &sui_sdk_types::MultisigCommittee) -> Self {
        Self {
            members: value.members().iter().map(Into::into).collect(),
            threshold: Some(value.threshold().into()),
        }
    }
}

impl TryFrom<&MultisigCommittee> for sui_sdk_types::MultisigCommittee {
    type Error = TryFromProtoError;

    fn try_from(value: &MultisigCommittee) -> Result<Self, Self::Error> {
        let members = value
            .members
            .iter()
            .map(TryInto::try_into)
            .collect::<Result<_, _>>()?;
        let threshold = value
            .threshold
            .ok_or_else(|| TryFromProtoError::missing("threshold"))?
            .try_into()
            .map_err(|e| TryFromProtoError::invalid(MultisigCommittee::THRESHOLD_FIELD, e))?;

        Ok(Self::new(members, threshold))
    }
}

//
// MultisigMemberSignature
//

impl From<&sui_sdk_types::MultisigMemberSignature> for MultisigMemberSignature {
    fn from(value: &sui_sdk_types::MultisigMemberSignature) -> Self {
        use sui_sdk_types::MultisigMemberSignature::*;

        let mut message = Self::default();

        let scheme = match value {
            Ed25519(signature) => {
                message.signature = Some(signature.as_bytes().to_vec().into());
                SignatureScheme::Ed25519
            }
            Secp256k1(signature) => {
                message.signature = Some(signature.as_bytes().to_vec().into());
                SignatureScheme::Secp256k1
            }
            Secp256r1(signature) => {
                message.signature = Some(signature.as_bytes().to_vec().into());
                SignatureScheme::Secp256r1
            }
            VersionedZkLogin(zklogin_id) => {
                message.versioned_zklogin = Some((**zklogin_id).clone().into());
                SignatureScheme::VersionedZklogin
            }
            ZkLogin(zklogin_id) => {
                message.zklogin = Some((**zklogin_id).clone().into());
                SignatureScheme::Zklogin
            }
            Passkey(p) => {
                message.passkey = Some(p.clone().into());
                SignatureScheme::Passkey
            }
            MlDsa65(signature) => {
                message.signature = Some(signature.as_bytes().to_vec().into());
                SignatureScheme::Mldsa65
            }
            Secp384r1(signature) => {
                message.signature = Some(signature.as_bytes().to_vec().into());
                SignatureScheme::Secp384r1
            }
            _ => return Self::default(),
        };

        message.set_scheme(scheme);
        message
    }
}

impl TryFrom<&MultisigMemberSignature> for sui_sdk_types::MultisigMemberSignature {
    type Error = TryFromProtoError;

    fn try_from(value: &MultisigMemberSignature) -> Result<Self, Self::Error> {
        use sui_sdk_types::Ed25519Signature;
        use sui_sdk_types::Secp256k1Signature;
        use sui_sdk_types::Secp256r1Signature;

        match value.scheme() {
            SignatureScheme::Ed25519 => Self::Ed25519(
                Ed25519Signature::from_bytes(value.signature()).map_err(|e| {
                    TryFromProtoError::invalid(MultisigMemberSignature::SIGNATURE_FIELD, e)
                })?,
            ),
            SignatureScheme::Secp256k1 => Self::Secp256k1(
                Secp256k1Signature::from_bytes(value.signature()).map_err(|e| {
                    TryFromProtoError::invalid(MultisigMemberSignature::SIGNATURE_FIELD, e)
                })?,
            ),
            SignatureScheme::Secp256r1 => Self::Secp256r1(
                Secp256r1Signature::from_bytes(value.signature()).map_err(|e| {
                    TryFromProtoError::invalid(MultisigMemberSignature::SIGNATURE_FIELD, e)
                })?,
            ),
            SignatureScheme::VersionedZklogin => Self::VersionedZkLogin(Box::new(
                value
                    .versioned_zklogin
                    .as_ref()
                    .ok_or_else(|| TryFromProtoError::missing("versioned_zklogin"))?
                    .try_into()?,
            )),
            SignatureScheme::Zklogin => Self::ZkLogin(Box::new(
                value
                    .zklogin
                    .as_ref()
                    .ok_or_else(|| TryFromProtoError::missing("zklogin"))?
                    .try_into()?,
            )),
            SignatureScheme::Passkey => Self::Passkey(
                value
                    .passkey
                    .as_ref()
                    .ok_or_else(|| TryFromProtoError::missing("passkey"))?
                    .try_into()?,
            ),
            SignatureScheme::Mldsa65 => Self::MlDsa65(Box::new(
                sui_sdk_types::MlDsa65Signature::from_bytes(value.signature()).map_err(|e| {
                    TryFromProtoError::invalid(MultisigMemberSignature::SIGNATURE_FIELD, e)
                })?,
            )),
            SignatureScheme::Secp384r1 => Self::Secp384r1(
                sui_sdk_types::Secp384r1Signature::from_bytes(value.signature()).map_err(|e| {
                    TryFromProtoError::invalid(MultisigMemberSignature::SIGNATURE_FIELD, e)
                })?,
            ),
            SignatureScheme::Multisig | SignatureScheme::Bls12381 => {
                return Err(TryFromProtoError::invalid(
                    MultisigMemberSignature::SCHEME_FIELD,
                    "invalid MultisigMemberSignature scheme",
                ));
            }
        }
        .pipe(Ok)
    }
}

//
// MultisigAggregatedSignature
//

impl From<&sui_sdk_types::MultisigAggregatedSignature> for MultisigAggregatedSignature {
    fn from(value: &sui_sdk_types::MultisigAggregatedSignature) -> Self {
        Self {
            signatures: value.signatures().iter().map(Into::into).collect(),
            bitmap: Some(value.bitmap().into()),
            legacy_bitmap: value.legacy_bitmap().map(|roaring| {
                let mut bitmap = Vec::new();
                roaring.serialize_into(&mut bitmap).unwrap();
                bitmap.into()
            }),
            committee: Some(value.committee().into()),
        }
    }
}

impl TryFrom<&MultisigAggregatedSignature> for sui_sdk_types::MultisigAggregatedSignature {
    type Error = TryFromProtoError;

    fn try_from(value: &MultisigAggregatedSignature) -> Result<Self, Self::Error> {
        let signatures = value
            .signatures
            .iter()
            .map(TryInto::try_into)
            .collect::<Result<_, _>>()?;
        let bitmap = value
            .bitmap
            .ok_or_else(|| TryFromProtoError::missing("bitmap"))?
            .try_into()
            .map_err(|e| {
                TryFromProtoError::invalid(MultisigAggregatedSignature::BITMAP_FIELD, e)
            })?;
        let committee = value
            .committee
            .as_ref()
            .ok_or_else(|| TryFromProtoError::missing("committee"))?
            .try_into()?;

        let mut signature = Self::new(committee, signatures, bitmap);

        if let Some(legacy_bitmap) = value.legacy_bitmap_opt() {
            let legacy_bitmap =
                sui_sdk_types::Bitmap::deserialize_from(legacy_bitmap).map_err(|e| {
                    TryFromProtoError::invalid(MultisigAggregatedSignature::LEGACY_BITMAP_FIELD, e)
                })?;
            signature
                .try_with_legacy_bitmap(legacy_bitmap)
                .map_err(|e| {
                    TryFromProtoError::invalid(MultisigAggregatedSignature::LEGACY_BITMAP_FIELD, e)
                })?;
        }

        Ok(signature)
    }
}

//
// UserSignature
//

impl From<sui_sdk_types::UserSignature> for UserSignature {
    fn from(value: sui_sdk_types::UserSignature) -> Self {
        Self::merge_from(value, &FieldMaskTree::new_wildcard())
    }
}

impl Merge<sui_sdk_types::UserSignature> for UserSignature {
    fn merge(&mut self, source: sui_sdk_types::UserSignature, mask: &FieldMaskTree) {
        use sui_sdk_types::UserSignature::*;
        use user_signature::Signature;

        if mask.contains(Self::BCS_FIELD.name) {
            self.bcs = Some(Bcs {
                name: Some("UserSignatureBytes".to_owned()),
                value: Some(source.to_bytes().into()),
            });
        }

        if mask.contains(Self::SCHEME_FIELD.name) {
            self.scheme = Some(source.scheme().to_u8().into());
        }

        match source {
            Simple(simple) if mask.contains(Self::SIMPLE_FIELD.name) => {
                self.signature = Some(Signature::Simple(simple.into()));
            }
            Multisig(ref multisig) if mask.contains(Self::MULTISIG_FIELD.name) => {
                self.signature = Some(Signature::Multisig(multisig.into()));
            }
            ZkLogin(zklogin) if mask.contains(Self::ZKLOGIN_FIELD.name) => {
                self.signature = Some(Signature::Zklogin((*zklogin).into()));
            }
            VersionedZkLogin(zklogin) if mask.contains(Self::VERSIONED_ZKLOGIN_FIELD.name) => {
                self.signature = Some(Signature::VersionedZklogin((*zklogin).into()));
            }
            Passkey(passkey) if mask.contains(Self::PASSKEY_FIELD.name) => {
                self.signature = Some(Signature::Passkey(passkey.into()));
            }
            _ => {}
        }
    }
}

impl Merge<&UserSignature> for UserSignature {
    fn merge(&mut self, source: &UserSignature, mask: &FieldMaskTree) {
        use user_signature::Signature;

        let UserSignature {
            bcs,
            scheme,
            signature,
        } = source;

        if mask.contains(Self::BCS_FIELD.name) {
            self.bcs = bcs.clone();
        }

        if mask.contains(Self::SCHEME_FIELD.name) {
            self.scheme = *scheme;
        }

        if matches!(signature, Some(Signature::Simple(_))) && mask.contains(Self::SIMPLE_FIELD.name)
            || matches!(signature, Some(Signature::Multisig(_)))
                && mask.contains(Self::MULTISIG_FIELD.name)
            || matches!(signature, Some(Signature::Zklogin(_)))
                && mask.contains(Self::ZKLOGIN_FIELD.name)
            || matches!(signature, Some(Signature::VersionedZklogin(_)))
                && mask.contains(Self::VERSIONED_ZKLOGIN_FIELD.name)
            || matches!(signature, Some(Signature::Passkey(_)))
                && mask.contains(Self::PASSKEY_FIELD.name)
        {
            self.signature = signature.clone();
        }
    }
}

impl TryFrom<&UserSignature> for sui_sdk_types::UserSignature {
    type Error = TryFromProtoError;

    fn try_from(value: &UserSignature) -> Result<Self, Self::Error> {
        use user_signature::Signature;

        if let Some(bcs) = &value.bcs {
            if let Ok(sig) = Self::from_bytes(bcs.value()) {
                return Ok(sig);
            } else {
                return bcs
                    .deserialize()
                    .map_err(|e| TryFromProtoError::invalid(UserSignature::BCS_FIELD, e));
            }
        }

        let scheme = value
            .scheme
            .ok_or_else(|| TryFromProtoError::missing("scheme"))?
            .pipe(SignatureScheme::try_from)
            .map_err(|e| TryFromProtoError::invalid(UserSignature::SCHEME_FIELD, e))?;

        if (scheme == SignatureScheme::VersionedZklogin)
            != matches!(value.signature, Some(Signature::VersionedZklogin(_)))
        {
            return Err(TryFromProtoError::invalid(
                "scheme",
                "versioned zkLogin scheme mismatch",
            ));
        }

        match &value.signature {
            Some(Signature::Simple(simple)) => Self::Simple(simple.try_into()?),
            Some(Signature::Multisig(multisig)) => Self::Multisig(multisig.try_into()?),
            Some(Signature::Zklogin(zklogin)) => Self::ZkLogin(Box::new(zklogin.try_into()?)),
            Some(Signature::VersionedZklogin(zklogin)) => {
                Self::VersionedZkLogin(Box::new(zklogin.try_into()?))
            }
            Some(Signature::Passkey(passkey)) => Self::Passkey(passkey.try_into()?),
            None => {
                return Err(TryFromProtoError::invalid(
                    "signature",
                    "invalid or unknown signature scheme",
                ));
            }
        }
        .pipe(Ok)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versioned_zklogin_structured_roundtrip() {
        use prost::Message;
        use sdk::ZkLoginSecondSignature as Second;
        use sui_sdk_types as sdk;
        let signature = sdk::SimpleSignature::Ed25519 {
            signature: sdk::Ed25519Signature::new([1; 64]),
            public_key: sdk::Ed25519PublicKey::new([2; 32]),
        };
        for second_signature in [
            Second::None,
            Second::EnokiEnclave(sdk::ZkLoginEnclaveSignature::IndexedP384 {
                key_index: 0,
                sig: sdk::Secp384r1Signature::new([9; 96]),
            }),
        ] {
            let v2 = sdk::ZkLoginWithEnclave {
                inputs: sdk::ZkLoginInputsV2::new(
                    [3; 128],
                    r#""iss":"issuer","#.into(),
                    r#"{"alg":"RS256","kid":"key"}"#.into(),
                    [4; 32],
                )
                .unwrap(),
                max_epoch: 10,
                user_signature: signature.clone(),
                second_signature,
            };
            let kind = match v2.second_signature {
                Second::None => 1,
                Second::EnokiEnclave(_) => 2,
            };
            let auth = sdk::VersionedZkLoginAuthenticator::V2(v2);
            let pk = sdk::MultisigMemberPublicKey::VersionedZkLogin(auth.public_identifier());
            let sig = sdk::MultisigMemberSignature::VersionedZkLogin(Box::new(auth.clone()));
            assert_eq!(
                sdk::MultisigMemberPublicKey::try_from(&MultisigMemberPublicKey::from(&pk))
                    .unwrap(),
                pk
            );
            assert_eq!(
                sdk::MultisigMemberSignature::try_from(&MultisigMemberSignature::from(&sig))
                    .unwrap(),
                sig
            );
            let original = sdk::UserSignature::VersionedZkLogin(Box::new(auth));
            let mut proto = UserSignature::from(original.clone());
            assert_eq!(proto.scheme, Some(8));
            proto.bcs = None;
            let mut decoded = UserSignature::decode(proto.encode_to_vec().as_slice()).unwrap();
            assert_eq!(sdk::UserSignature::try_from(&decoded).unwrap(), original);
            decoded.scheme = Some(5);
            assert!(sdk::UserSignature::try_from(&decoded).is_err());
            decoded.scheme = Some(8);
            let Some(user_signature::Signature::VersionedZklogin(auth)) = &mut decoded.signature
            else {
                panic!()
            };
            let Some(versioned_zk_login_authenticator::Authenticator::V2(v2)) =
                &mut auth.authenticator
            else {
                panic!()
            };
            assert_eq!(v2.second_signature.as_ref().unwrap().kind, Some(kind));
            assert_eq!(
                v2.public_identifier.as_ref().unwrap().second_signature_kind,
                Some(kind)
            );
            assert_eq!(v2.jwk_id.as_ref().unwrap().kid.as_deref(), Some("key"));
            let mut invalid = v2.clone();
            invalid.second_signature.as_mut().unwrap().kind = Some(0);
            let check = |v| {
                sdk::VersionedZkLoginAuthenticator::try_from(&VersionedZkLoginAuthenticator {
                    authenticator: Some(versioned_zk_login_authenticator::Authenticator::V2(v)),
                })
            };
            assert!(check(invalid).is_err());
            let mut invalid = v2.clone();
            invalid.second_signature.as_mut().unwrap().enclave_signature =
                Some(ZkLoginEnclaveSignature {
                    signature: Some(zk_login_enclave_signature::Signature::IndexedP384(
                        ZkLoginEnclaveIndexedP384 {
                            key_index: Some(256),
                            signature: Some(vec![9; 96].into()),
                        },
                    )),
                });
            assert!(check(invalid).is_err());
            let mut invalid = v2.clone();
            invalid.second_signature.as_mut().unwrap().enclave_signature =
                Some(ZkLoginEnclaveSignature {
                    signature: Some(zk_login_enclave_signature::Signature::IndexedP384(
                        ZkLoginEnclaveIndexedP384 {
                            key_index: Some(0),
                            signature: Some(Default::default()),
                        },
                    )),
                });
            assert!(check(invalid).is_err());
            let mut invalid = v2.clone();
            invalid.second_signature.as_mut().unwrap().enclave_signature =
                Some(ZkLoginEnclaveSignature { signature: None });
            assert!(check(invalid).is_err());
            if kind == 2 {
                let mut invalid = v2.clone();
                invalid.second_signature.as_mut().unwrap().enclave_signature = None;
                assert!(check(invalid).is_err());
            }
            let mut invalid = v2.clone();
            invalid.jwk_id.as_mut().unwrap().kid = Some("other".into());
            assert!(check(invalid).is_err());
            let mut invalid = v2.clone();
            invalid
                .public_identifier
                .as_mut()
                .unwrap()
                .second_signature_kind = Some(3 - kind);
            assert!(check(invalid).is_err());
            let inputs = v2.inputs.as_mut().unwrap();
            inputs.compressed_proof = Some(vec![0; 127].into());
            assert!(sdk::ZkLoginInputsV2::try_from(&*inputs).is_err());
            inputs.compressed_proof = Some(vec![0; 128].into());
            inputs.address_seed_sha256 = Some(vec![0; 33].into());
            assert!(sdk::ZkLoginInputsV2::try_from(&*inputs).is_err());
            inputs.address_seed_sha256 = Some(vec![0; 32].into());
            v2.second_signature = None;
            assert!(sdk::UserSignature::try_from(&decoded).is_err());
        }
    }

    fn legacy_bitmap_bytes(indices: &[u32]) -> prost::bytes::Bytes {
        let bitmap: sui_sdk_types::Bitmap = indices.iter().copied().collect();
        let mut bytes = Vec::new();
        bitmap.serialize_into(&mut bytes).unwrap();
        bytes.into()
    }

    /// A proto multisig whose single-member committee has signed, per
    /// `bitmap`, with no `legacy_bitmap` set yet.
    fn single_member_multisig(
        public_key: sui_sdk_types::MultisigMemberPublicKey,
    ) -> MultisigAggregatedSignature {
        let committee = sui_sdk_types::MultisigCommittee::new(
            vec![sui_sdk_types::MultisigMember::new(public_key, 1)],
            1,
        );
        let signature = sui_sdk_types::MultisigAggregatedSignature::new(committee, Vec::new(), 0b1);
        MultisigAggregatedSignature::from(&signature)
    }

    fn assert_invalid_legacy_bitmap(proto: &MultisigAggregatedSignature, description: &str) {
        let err = sui_sdk_types::MultisigAggregatedSignature::try_from(proto).unwrap_err();
        let violation = err.field_violation();
        assert_eq!(
            violation.field,
            MultisigAggregatedSignature::LEGACY_BITMAP_FIELD.name
        );
        assert_eq!(violation.description, description);
    }

    // Regression test: a `legacy_bitmap` on a committee with a member that
    // the legacy format cannot encode used to convert successfully, and the
    // resulting signature then panicked on its first `to_bytes()`.
    #[test]
    fn legacy_bitmap_with_unrepresentable_member_is_rejected() {
        let public_key = sui_sdk_types::MultisigMemberPublicKey::MlDsa65(Box::new(
            sui_sdk_types::MlDsa65PublicKey::new([0; sui_sdk_types::MlDsa65PublicKey::LENGTH]),
        ));
        let mut proto = single_member_multisig(public_key);
        proto.legacy_bitmap = Some(legacy_bitmap_bytes(&[0]));

        assert_invalid_legacy_bitmap(
            &proto,
            "mldsa65 member is not representable in legacy multisig",
        );
    }

    // secp384r1 survives the proto round trip as a simple signature and as a
    // multisig member, so gRPC `ExecuteTransaction` can carry it.
    #[test]
    fn secp384r1_round_trips_through_proto() {
        let public_key = sui_sdk_types::Secp384r1PublicKey::new([3; 49]);
        let signature = sui_sdk_types::Secp384r1Signature::new([4; 96]);

        let simple = sui_sdk_types::SimpleSignature::Secp384r1 {
            signature,
            public_key,
        };
        let proto = SimpleSignature::from(simple.clone());
        assert_eq!(proto.scheme(), SignatureScheme::Secp384r1);
        assert_eq!(proto.scheme, Some(9));
        assert_eq!(
            sui_sdk_types::SimpleSignature::try_from(&proto).unwrap(),
            simple
        );

        let member_key = sui_sdk_types::MultisigMemberPublicKey::Secp384r1(public_key);
        let proto = MultisigMemberPublicKey::from(&member_key);
        assert_eq!(proto.scheme(), SignatureScheme::Secp384r1);
        assert_eq!(
            sui_sdk_types::MultisigMemberPublicKey::try_from(&proto).unwrap(),
            member_key
        );

        let member_signature = sui_sdk_types::MultisigMemberSignature::Secp384r1(signature);
        let proto = MultisigMemberSignature::from(&member_signature);
        assert_eq!(proto.scheme(), SignatureScheme::Secp384r1);
        assert_eq!(
            sui_sdk_types::MultisigMemberSignature::try_from(&proto).unwrap(),
            member_signature
        );
    }

    // Regression test: `bitmap` and `legacy_bitmap` used to be accepted
    // even when they named different signers, so `bitmap()` and
    // `to_bytes()` disagreed on who signed.
    #[test]
    fn legacy_bitmap_must_match_bitmap() {
        let public_key = sui_sdk_types::MultisigMemberPublicKey::Ed25519(
            sui_sdk_types::Ed25519PublicKey::new([1; sui_sdk_types::Ed25519PublicKey::LENGTH]),
        );
        let mut proto = single_member_multisig(public_key);

        proto.legacy_bitmap = Some(legacy_bitmap_bytes(&[1]));
        assert_invalid_legacy_bitmap(&proto, "bitmap does not match legacy_bitmap");

        proto.legacy_bitmap = Some(legacy_bitmap_bytes(&[0]));
        let signature = sui_sdk_types::MultisigAggregatedSignature::try_from(&proto).unwrap();
        let expected: sui_sdk_types::Bitmap = [0].into_iter().collect();
        assert_eq!(signature.legacy_bitmap(), Some(&expected));

        let signature = sui_sdk_types::UserSignature::Multisig(signature);
        let bytes = signature.to_bytes();
        assert_eq!(
            sui_sdk_types::UserSignature::from_bytes(&bytes).unwrap(),
            signature
        );
    }
}
