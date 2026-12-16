use std::collections::HashMap;

use crate::SignatureError;
use poseidon::POSEIDON;
use signature::Verifier;
use sui_sdk_types::Jwk;
use sui_sdk_types::JwkId;
use sui_sdk_types::UserSignature;
use sui_sdk_types::ZkLoginAuthenticator;
use sui_sdk_types::ZkLoginEnclavePublicKey;
use sui_sdk_types::ZkLoginEnclaveSignature;
use verify::CircuitVersion;

mod poseidon;
mod verify;

#[cfg(test)]
mod tests;

#[derive(Debug, Clone, PartialEq)]
pub struct ZkloginVerifier {
    proof_verifying_keys: HashMap<CircuitVersion, verify::VerifyingKey>,
    jwks: HashMap<JwkId, Jwk>,
    enclave_keys: HashMap<u8, ZkLoginEnclavePublicKey>,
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
    pub fn enclave_keys(&self) -> &HashMap<u8, ZkLoginEnclavePublicKey> {
        &self.enclave_keys
    }

    /// Populate from a trusted registry snapshot, removing inactive or rotated keys.
    pub fn enclave_keys_mut(&mut self) -> &mut HashMap<u8, ZkLoginEnclavePublicKey> {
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
impl Verifier<sui_sdk_types::VersionedZkLoginAuthenticator> for ZkloginVerifier {
    fn verify(
        &self,
        message: &[u8],
        signature: &sui_sdk_types::VersionedZkLoginAuthenticator,
    ) -> Result<(), SignatureError> {
        let sui_sdk_types::VersionedZkLoginAuthenticator::V2(v2) = signature;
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
        let modulus = verify::V2Modulus::from_jwk(jwk)?;
        match &v2.second_signature {
            sui_sdk_types::ZkLoginSecondSignature::None => {}
            sui_sdk_types::ZkLoginSecondSignature::EnokiEnclave(enclave) => {
                let statement = guardian_message(
                    ephemeral_hash.inner(),
                    v2.max_epoch,
                    v2.inputs.address_seed_sha256(),
                    v2.inputs.iss(),
                    modulus.as_bytes(),
                )?;
                match enclave {
                    ZkLoginEnclaveSignature::IndexedP384 { key_index, sig } => {
                        let Some(ZkLoginEnclavePublicKey::Secp384r1(key)) =
                            self.enclave_keys.get(key_index)
                        else {
                            return Err(SignatureError::from_source("inactive guardian key"));
                        };
                        crate::secp384r1::Secp384r1VerifyingKey::new(key)?
                            .verify(&statement, sig)?;
                    }
                }
            }
        }
        vk.verify_zklogin_v2(&modulus, &v2.inputs, ephemeral_hash.inner(), v2.max_epoch)
    }
}

// zklogin-guardian/src/login/statement.rs uses this version for both the
// signed message and the service response. The SDK's combined flag is separate.
const GUARDIAN_VERSION: u8 = 1;

/// Convert the guardian service's `version || key_index || flag || signature`
/// into a typed `ZkLoginEnclaveSignature`. This parses the response without verifying it.
pub fn parse_guardian_signature(bytes: &[u8]) -> Result<ZkLoginEnclaveSignature, SignatureError> {
    let [GUARDIAN_VERSION, key_index, scheme, raw @ ..] = bytes else {
        return Err(SignatureError::from_source(
            "invalid guardian signature header",
        ));
    };
    let scheme = sui_sdk_types::SignatureScheme::from_byte(*scheme)
        .map_err(|_| SignatureError::from_source("unsupported guardian signature scheme"))?;
    match scheme {
        sui_sdk_types::SignatureScheme::Secp384r1 => Ok(ZkLoginEnclaveSignature::IndexedP384 {
            key_index: *key_index,
            sig: sui_sdk_types::Secp384r1Signature::from_bytes(raw)
                .map_err(SignatureError::from_source)?,
        }),
        _ => Err(SignatureError::from_source(
            "unsupported guardian signature scheme",
        )),
    }
}

fn guardian_message(
    ephemeral_hash: &[u8; 32],
    max_epoch: u64,
    address_seed: &[u8; 32],
    issuer: &str,
    modulus: &[u8],
) -> Result<Vec<u8>, SignatureError> {
    // Use the decoded JWT issuer and the unpadded big-endian RSA modulus.
    let mut message = vec![GUARDIAN_VERSION];
    bcs::serialize_into(
        &mut message,
        &(ephemeral_hash, max_epoch, address_seed, issuer, modulus),
    )
    .map_err(SignatureError::from_source)?;
    Ok(message)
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
