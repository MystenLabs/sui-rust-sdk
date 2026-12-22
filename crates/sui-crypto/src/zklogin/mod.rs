use std::collections::HashMap;

use crate::SignatureError;
use crate::mldsa65::MlDsa65VerifyingKey;
use crate::secp384r1::Secp384r1VerifyingKey;
use poseidon::POSEIDON;
use signature::Verifier;
use sui_sdk_types::IndexedSignature;
use sui_sdk_types::Jwk;
use sui_sdk_types::JwkId;
use sui_sdk_types::MlDsa65PublicKey;
use sui_sdk_types::Secp384r1PublicKey;
use sui_sdk_types::SignatureScheme;
use sui_sdk_types::UserSignature;
use sui_sdk_types::VersionedEnclaveSignature;
use sui_sdk_types::VersionedZkLoginAuthenticator;
use sui_sdk_types::ZkLoginAuthenticator;
use sui_sdk_types::ZkLoginGuardianStatement;
use sui_sdk_types::ZkLoginSecondSignature;
use verify::CircuitVersion;

mod poseidon;
mod verify;

#[cfg(test)]
mod tests;

/// The active public key in one slot of the zkLogin guardian registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardianPublicKey {
    Secp384r1(Secp384r1VerifyingKey),
    MlDsa65(MlDsa65VerifyingKey),
}

impl GuardianPublicKey {
    /// Registry keys use Sui signature flags. Guardian responses use separate scheme bytes.
    pub fn from_registry_bytes(key: &[u8]) -> Result<Self, SignatureError> {
        let (&flag, bytes) = key
            .split_first()
            .ok_or_else(|| SignatureError::from_source("empty guardian key"))?;
        match SignatureScheme::from_byte(flag) {
            Ok(SignatureScheme::Secp384r1) => {
                let public_key =
                    Secp384r1PublicKey::from_bytes(bytes).map_err(SignatureError::from_source)?;
                Ok(Self::Secp384r1(Secp384r1VerifyingKey::new(&public_key)?))
            }
            Ok(SignatureScheme::MlDsa65) => {
                let public_key =
                    MlDsa65PublicKey::from_bytes(bytes).map_err(SignatureError::from_source)?;
                Ok(Self::MlDsa65(MlDsa65VerifyingKey::new(&public_key)?))
            }
            _ => Err(SignatureError::from_source(
                "unsupported guardian key scheme",
            )),
        }
    }
}

impl Verifier<IndexedSignature> for GuardianPublicKey {
    fn verify(&self, message: &[u8], signature: &IndexedSignature) -> Result<(), SignatureError> {
        match (self, signature) {
            (Self::Secp384r1(key), IndexedSignature::P384 { sig }) => key.verify(message, sig),
            (Self::MlDsa65(key), IndexedSignature::MLDSA { sig }) => {
                key.verify(message, sig.as_ref())
            }
            _ => Err(SignatureError::from_source("guardian key scheme mismatch")),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ZkloginVerifier {
    proof_verifying_keys: HashMap<CircuitVersion, verify::VerifyingKey>,
    jwks: HashMap<JwkId, Jwk>,
    enclave_keys: HashMap<u8, GuardianPublicKey>,
}

impl ZkloginVerifier {
    fn new(proof_verifying_keys: HashMap<CircuitVersion, verify::VerifyingKey>) -> Self {
        Self {
            proof_verifying_keys,
            jwks: Default::default(),
            enclave_keys: Default::default(),
        }
    }

    pub fn new_mainnet() -> Self {
        Self::new(
            [(CircuitVersion::V1, verify::VerifyingKey::new_mainnet())]
                .into_iter()
                .collect(),
        )
    }

    pub fn new_dev() -> Self {
        Self::new(
            [CircuitVersion::V1, CircuitVersion::V2]
                .into_iter()
                .map(|version| (version, verify::VerifyingKey::new_dev_for(version)))
                .collect(),
        )
    }

    pub fn jwks(&self) -> &HashMap<JwkId, Jwk> {
        &self.jwks
    }

    pub fn jwks_mut(&mut self) -> &mut HashMap<JwkId, Jwk> {
        &mut self.jwks
    }

    /// Trusted active guardian keys by on-chain registry slot. Empty by default.
    pub fn enclave_keys(&self) -> &HashMap<u8, GuardianPublicKey> {
        &self.enclave_keys
    }

    /// Populate from a trusted registry snapshot, removing inactive or rotated keys.
    pub fn enclave_keys_mut(&mut self) -> &mut HashMap<u8, GuardianPublicKey> {
        &mut self.enclave_keys
    }
}

impl Verifier<ZkLoginAuthenticator> for ZkloginVerifier {
    fn verify(
        &self,
        message: &[u8],
        signature: &ZkLoginAuthenticator,
    ) -> Result<(), SignatureError> {
        // 1. check that we have a valid corresponding Jwk
        let jwk_id = signature.inputs.jwk_id();
        let jwk = self.jwks.get(jwk_id).ok_or_else(|| {
            SignatureError::from_source(format!(
                "unable to find corresponding jwk with id '{:?}' for provided authenticator",
                jwk_id,
            ))
        })?;

        // 2. verify that the provided SimpleSignature is valid
        crate::simple::SimpleVerifier.verify(message, &signature.signature)?;

        // 3. verify V1 groth16 proof
        self.proof_verifying_keys
            .get(&CircuitVersion::V1)
            .ok_or_else(|| SignatureError::from_source("no verifying key for circuit V1"))?
            .verify_zklogin_v1(
                jwk,
                &signature.inputs,
                &signature.signature,
                signature.max_epoch,
            )
    }
}

/// Verify the ephemeral signature, optional guardian authorization and V2 proof.
/// As with V1, check the expected address and current epoch separately.
impl Verifier<VersionedZkLoginAuthenticator> for ZkloginVerifier {
    fn verify(
        &self,
        message: &[u8],
        signature: &VersionedZkLoginAuthenticator,
    ) -> Result<(), SignatureError> {
        let VersionedZkLoginAuthenticator::V2(v2) = signature;
        let vk = self
            .proof_verifying_keys
            .get(&CircuitVersion::V2)
            .ok_or_else(|| SignatureError::from_source("no verifying key for circuit V2"))?;
        let id = v2.inputs.jwk_id();
        let jwk = self
            .jwks
            .get(&id)
            .ok_or_else(|| SignatureError::from_source("missing V2 JWK"))?;
        crate::simple::SimpleVerifier.verify(message, &v2.user_signature)?;
        let ephemeral_hash = v2.user_signature.derive_address();
        let modulus = verify::V2Modulus::from_jwk(jwk).map_err(SignatureError::from_source)?;
        match &v2.second_signature {
            ZkLoginSecondSignature::None => {}
            ZkLoginSecondSignature::EnokiEnclave(enclave) => {
                let statement = ZkLoginGuardianStatement {
                    eph_pk_hash: *ephemeral_hash.inner(),
                    max_epoch: v2.inputs.max_epoch(),
                    address_seed: *v2.inputs.address_seed_sha256(),
                    iss: v2.inputs.iss(),
                    modulus: modulus.as_bytes(),
                }
                .to_bytes()
                .map_err(SignatureError::from_source)?;
                let VersionedEnclaveSignature::EnclaveSignatureV0 { index, sig } = enclave;
                self.enclave_keys
                    .get(index)
                    .ok_or_else(|| SignatureError::from_source("inactive guardian key"))?
                    .verify(&statement, sig)?;
            }
        }
        vk.verify_zklogin_v2(&modulus, &v2.inputs, ephemeral_hash.inner())
    }
}

/// Parse the guardian service's `version || key_index || scheme || signature` response.
pub fn parse_guardian_signature(bytes: &[u8]) -> Result<VersionedEnclaveSignature, SignatureError> {
    VersionedEnclaveSignature::from_guardian_bytes(bytes).map_err(SignatureError::from_source)
}

impl Verifier<UserSignature> for ZkloginVerifier {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        match signature {
            UserSignature::ZkLogin(auth) => self.verify(message, auth.as_ref()),
            UserSignature::VersionedZkLogin(auth) => self.verify(message, auth.as_ref()),
            _ => Err(SignatureError::from_source("not a zklogin signature")),
        }
    }
}
