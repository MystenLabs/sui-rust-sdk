use base64ct::Base64;
use base64ct::Base64UrlUnpadded;
use base64ct::Encoding;
use serde_json::Value;
#[cfg(feature = "ed25519")]
use signature::RandomizedSigner;
#[cfg(feature = "ed25519")]
use signature::Signer;
use signature::Verifier;
use sui_sdk_types::Ed25519Signature;
#[cfg(feature = "ed25519")]
use sui_sdk_types::PersonalMessage;
use sui_sdk_types::SimpleSignature;
use sui_sdk_types::VersionedZkLoginPublicIdentifier;
#[cfg(feature = "ed25519")]
use sui_sdk_types::ZkLoginAuthenticator;
use sui_sdk_types::ZkLoginInputs;
use sui_sdk_types::ZkLoginInputsV2;
use sui_sdk_types::ZkLoginPublicIdentifierV2;
use sui_sdk_types::ZkLoginSecondSignatureKind;
#[cfg(feature = "ed25519")]
use sui_sdk_types::ZkLoginWithEnclave;
use sui_sdk_types::hash::Hasher;

#[cfg(feature = "ed25519")]
use crate::SuiVerifier;
#[cfg(feature = "ed25519")]
use crate::ed25519::Ed25519PrivateKey;
#[cfg(feature = "ed25519")]
use crate::mldsa65::MlDsa65PrivateKey;
#[cfg(feature = "ed25519")]
use crate::secp384r1::Secp384r1PrivateKey;
#[cfg(feature = "ed25519")]
use crate::test_util::TestRng;

use super::*;

/// The ephemeral ed25519 key shared by the zklogin test vectors (generated from seed `[0; 32]`);
/// the pinned proofs bind its public key.
#[cfg(feature = "ed25519")]
pub(super) fn test_eph_key() -> Ed25519PrivateKey {
    Ed25519PrivateKey::new([
        155, 244, 154, 106, 7, 85, 249, 83, 129, 31, 206, 18, 95, 38, 131, 213, 4, 41, 195, 187,
        73, 224, 116, 20, 126, 0, 137, 165, 46, 174, 21, 95,
    ])
}

/// A `SimpleSignature` carrying the test ephemeral public key and a zeroed signature, for tests
/// that exercise proof verification only (which reads the public key, never the signature bytes).
pub(super) fn test_eph_simple_signature() -> SimpleSignature {
    let fixture: Value = serde_json::from_str(include_str!("proof_v2_2048.json")).unwrap();
    let key = Base64::decode_vec(fixture["ephemeralPublicKey"].as_str().unwrap()).unwrap();
    assert_eq!(key[0], SignatureScheme::Ed25519.to_u8());
    SimpleSignature::Ed25519 {
        signature: Ed25519Signature::new([0; 64]),
        public_key: sui_sdk_types::Ed25519PublicKey::from_bytes(&key[1..]).unwrap(),
    }
}

/// Returns a valid zklogin material for testing only.
#[cfg(feature = "ed25519")]
fn test_zklogin_material() -> (Jwk, JwkId, ZkLoginInputs, Ed25519PrivateKey, u64) {
    let inputs = serde_json::json!({
        "proof_points": {
            "a": [
                "17318089125952421736342263717932719437717844282410187957984751939942898251250",
                "11373966645469122582074082295985388258840681618268593976697325892280915681207",
                "1"
            ],
            "b": [
                [
                    "5939871147348834997361720122238980177152303274311047249905942384915768690895",
                    "4533568271134785278731234570361482651996740791888285864966884032717049811708"
                ],
                [
                    "10564387285071555469753990661410840118635925466597037018058770041347518461368",
                    "12597323547277579144698496372242615368085801313343155735511330003884767957854"
                ],
                ["1","0"]
            ],
            "c": [
                "15791589472556826263231644728873337629015269984699404073623603352537678813171",
                "4547866499248881449676161158024748060485373250029423904113017422539037162527",
                "1"
            ]
        },
        "iss_base64_details": {
            "value": "wiaXNzIjoiaHR0cHM6Ly9pZC50d2l0Y2gudHYvb2F1dGgyIiw",
            "index_mod_4": 2
        },
        "header_base64": "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCIsImtpZCI6IjEifQ",
        "address_seed": "20794788559620669596206457022966176986688727876128223628113916380927502737911"
    });

    let zklogin_inputs: ZkLoginInputs = serde_json::from_value(inputs).unwrap();

    let key = test_eph_key();

    let jwk: Jwk = serde_json::from_str(r#"{"alg":"RS256","e":"AQAB","kid":"1","kty":"RSA","n":"6lq9MQ-q6hcxr7kOUp-tHlHtdcDsVLwVIw13iXUCvuDOeCi0VSuxCCUY6UmMjy53dX00ih2E4Y4UvlrmmurK0eG26b-HMNNAvCGsVXHU3RcRhVoHDaOwHwU72j7bpHn9XbP3Q3jebX6KIfNbei2MiR0Wyb8RZHE-aZhRYO8_-k9G2GycTpvc-2GBsP8VHLUKKfAs2B6sW3q3ymU6M0L-cFXkZ9fHkn9ejs-sqZPhMJxtBPBxoUIUQFTgv4VXTSv914f_YkNw-EjuwbgwXMvpyr06EyfImxHoxsZkFYB-qBYHtaMxTnFsZBr6fn8Ha2JqT1hoP7Z5r5wxDu3GQhKkHw","use":"sig"}"#).unwrap();
    let jwk_id = JwkId {
        iss: "https://id.twitch.tv/oauth2".to_string(),
        kid: "1".to_string(),
    };
    let max_epoch = 10;
    (jwk, jwk_id, zklogin_inputs, key, max_epoch)
}

#[cfg(feature = "ed25519")]
#[test]
fn zklogin_sign_personal_message() {
    let message = PersonalMessage(b"hello world".into());

    let (jwk, jwk_id, inputs, key, max_epoch) = test_zklogin_material();
    let signature = key.sign(&message.signing_digest());
    let zklogin_authenticator = ZkLoginAuthenticator {
        inputs,
        max_epoch,
        signature,
    };
    let mut verifier = ZkloginVerifier::new_dev();
    verifier.jwks_mut().insert(jwk_id, jwk);

    verifier
        .verify(&message.signing_digest(), &zklogin_authenticator)
        .unwrap();

    let user_signature = UserSignature::ZkLogin(zklogin_authenticator.into());
    verifier
        .verify_personal_message(&message, &user_signature)
        .unwrap();
}

/// The address seed shared by both pinned proofs.
const PINNED_PROOF_ADDRESS_SEED: &str =
    "1930628255822123795956154519923524356793387287437090556144422698180443693114";

/// Pinned v1-circuit proof (from prover-dev, over a TestIssuer JWT) using the test ephemeral key,
/// max_epoch 10, and `PINNED_PROOF_ADDRESS_SEED`.
fn pinned_v1_proof_material() -> (ZkloginVerifier, ZkLoginInputs) {
    let v1_inputs: ZkLoginInputs = serde_json::from_value(serde_json::json!({
        "proof_points": {
            "a": [
                "3010136044534492475575413496484577590932720513683681989179363462925612714982",
                "5652552440722407852175866026012563042753395701135168680885840271325003476209",
                "1"
            ],
            "b": [
                [
                    "4134651808856881772397689190468686413285935393238712522589459332601848471034",
                    "20925849764837854473271908435319609501643424506601952398791677633465938999818"
                ],
                [
                    "16706593113195287380129955552431425955520047611810267551522210853347280177225",
                    "8975261226848675342214968602342036744422056685641356205140655491003281432470"
                ],
                ["1","0"]
            ],
            "c": [
                "14516934896859103165306714687867025901326990259356520077875194067697843674675",
                "12419034695817580775970400081639888434145575090674091981609146109263143679873",
                "1"
            ]
        },
        "iss_base64_details": {
            "value": "wiaXNzIjoiaHR0cHM6Ly9vYXV0aC5zdWkuaW8iLC",
            "index_mod_4": 2
        },
        "header_base64": "eyJraWQiOiJzdWkta2V5LWlkIiwidHlwIjoiSldUIiwiYWxnIjoiUlMyNTYifQ",
        "address_seed": PINNED_PROOF_ADDRESS_SEED
    }))
    .unwrap();

    let v1_jwk: Jwk = serde_json::from_str(r#"{"kty":"RSA","e":"AQAB","n":"wdar6dBP7b88u6o190uXBK4yPS76OxFjiHDPwOyJwJiiAE3YRq8y_pfyQVua9nEasgrPfEBzVoC5QCld8NAC88uvbNKyoLZ6w5KlFjp88q2Sfy7nAzh3I-AnjsL6zl43NZrKep4_Nmb5nJeafcEi6B5MsYYDWW1Nn26O7ob9IWRNWcaTKhOhqDzbiN_66azN-NgaP_uHjlu1xuMV0kRt-luLSTXJS3S2n8PVNCxr3Gr2oViUpP8kSa-0i5vsg3gNtSfBY97AbChwOnyazj_PoaVD6zbEC4L5gvRZJA6vyoAWF_ZumvkwC3fxcFIBnSKMlGzS_Z-bUyQDCQy_BG9AOw","alg":"RS256"}"#).unwrap();

    let mut verifier = ZkloginVerifier::new_dev();
    verifier.jwks_mut().insert(
        JwkId {
            iss: "https://oauth.sui.io".to_string(),
            kid: "sui-key-id".to_string(),
        },
        v1_jwk,
    );

    (verifier, v1_inputs)
}

/// Regression test: an oversized JWK modulus (> 256 bytes) must return an
/// error instead of panicking via `unwrap()`.
#[cfg(feature = "ed25519")]
#[test]
fn zklogin_verify_oversized_jwk_modulus_returns_error() {
    let message = PersonalMessage(b"hello world".into());

    let (mut jwk, jwk_id, inputs, key, max_epoch) = test_zklogin_material();

    // Replace the modulus with a 257-byte value encoded as base64url; the v1 circuit only
    // supports 2048-bit (256-byte) RSA keys.
    jwk.n = Base64UrlUnpadded::encode_string(&[0x42u8; 257]);

    let signature = key.sign(&message.signing_digest());
    let zklogin_authenticator = ZkLoginAuthenticator {
        inputs,
        max_epoch,
        signature,
    };
    let mut verifier = ZkloginVerifier::new_dev();
    verifier.jwks_mut().insert(jwk_id, jwk);

    let result = verifier.verify(&message.signing_digest(), &zklogin_authenticator);
    assert!(
        result.is_err(),
        "expected error for oversized modulus, got Ok"
    );
}

#[test]
fn zklogin_all_inputs_hash_v1_matches_fastcrypto() {
    let (verifier, v1_inputs) = pinned_v1_proof_material();
    let signature = test_eph_simple_signature();

    let jwk = verifier
        .jwks()
        .get(&JwkId {
            iss: "https://oauth.sui.io".to_string(),
            kid: "sui-key-id".to_string(),
        })
        .unwrap();
    let modulus = Base64UrlUnpadded::decode_vec(&jwk.n).unwrap();
    let hash = verify::calculate_all_inputs_hash_v1(&v1_inputs, &signature, &modulus, 10).unwrap();
    assert_eq!(
        hash.to_string(),
        "10694871766605632598609552840913903724536924605230723954224229765332817156326"
    );
}

// test/vectors/v2.json from MystenLabs/zklogin-circuits at c0e285aa, also used by fastcrypto d39bd506.
const V2_VECTORS: &str = include_str!("zklogin_v2_vectors.json");

fn bytes(value: &Value) -> Vec<u8> {
    let hex = value.as_str().unwrap().strip_prefix("0x").unwrap();
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

#[test]
fn v2_address_and_login_vectors() {
    let vectors: Value = serde_json::from_str(V2_VECTORS).unwrap();
    for section in ["address", "login", "nonce"] {
        let cases = vectors[section].as_array().unwrap();
        assert!(!cases.is_empty());
        for case in cases {
            let name = &case["name"];
            let (input, expected) = (&case["inputs"], &case["expected"]);
            let (issuer, kind) = if section == "address" {
                let kind = match input["secondSignatureKind"].as_u64().unwrap() {
                    0 => ZkLoginSecondSignatureKind::None,
                    1 => ZkLoginSecondSignatureKind::EnokiEnclave,
                    _ => panic!("unknown signer in {name}"),
                };
                (input["iss"].as_str().unwrap().to_owned(), kind)
            } else {
                let eph = Hasher::digest(bytes(&input["ephemeralPublicKey"])).into_inner();
                assert_eq!(eph.as_slice(), bytes(&expected["ephPubkeyHash"]), "{name}");
                if section == "nonce" {
                    continue;
                }
                // Login cases pin the public inputs, independent of the proof bytes.
                let inputs = ZkLoginInputsV2::new(
                    [0; 128],
                    expected["extIssAscii"].as_str().unwrap().to_owned(),
                    expected["headerJson"].as_str().unwrap().to_owned(),
                    bytes(&expected["addressSeedSha256"]).try_into().unwrap(),
                    input["maxEpoch"].as_str().unwrap().parse().unwrap(),
                )
                .unwrap();
                let jwk: Jwk = serde_json::from_value(input["jwk"].clone()).unwrap();
                let modulus = verify::V2Modulus::from_jwk(&jwk).unwrap();
                let hash = verify::calculate_all_inputs_hash_v2(&modulus, &inputs, &eph).unwrap();
                assert_eq!(hash.to_string(), expected["publicInputsHash"], "{name}");
                assert_eq!(inputs.iss(), expected["iss"], "{name}");
                assert_eq!(inputs.jwk_id().kid, input["jwk"]["kid"], "{name}");
                (inputs.iss().to_owned(), ZkLoginSecondSignatureKind::None)
            };
            let id = ZkLoginPublicIdentifierV2::new(
                issuer,
                bytes(&expected["addressSeedSha256"]).try_into().unwrap(),
                kind,
            )
            .unwrap();
            let address = VersionedZkLoginPublicIdentifier::V2(id).derive_address();
            assert_eq!(address.to_string(), expected["address"], "{name}");
        }
    }
}

#[test]
fn v2_inputs_json_and_bcs_round_trip() {
    let vectors: Value = serde_json::from_str(V2_VECTORS).unwrap();
    let bundles = vectors["zkpBundle"].as_array().unwrap();
    assert!(!bundles.is_empty());
    for case in bundles {
        let json = &case["expected"];
        let bundle = Base64::decode_vec(json["zkpBundleBcs"].as_str().unwrap()).unwrap();
        let inputs: ZkLoginInputsV2 = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(inputs.zkp_bundle_bcs(), bundle);
        assert_eq!(
            inputs.max_epoch(),
            case["inputs"]["maxEpoch"]
                .as_str()
                .unwrap()
                .parse::<u64>()
                .unwrap()
        );
        assert_eq!(inputs.ext_iss_ascii(), case["inputs"]["extIssAscii"]);
        assert_eq!(inputs.header_json(), case["inputs"]["headerJson"]);
        assert_eq!(
            inputs.compressed_proof(),
            bytes(&case["inputs"]["compressedProof"])
        );
        assert_eq!(
            inputs.address_seed_sha256().as_slice(),
            bytes(&case["inputs"]["addressSeedSha256"])
        );
        let reconstructed = ZkLoginInputsV2::new(
            inputs.compressed_proof().try_into().unwrap(),
            inputs.ext_iss_ascii().to_owned(),
            inputs.header_json().to_owned(),
            *inputs.address_seed_sha256(),
            inputs.max_epoch(),
        )
        .unwrap();
        assert_eq!(reconstructed.zkp_bundle_bcs(), bundle);
        assert_eq!(serde_json::to_value(&inputs).unwrap(), *json);
        let bytes = bcs::to_bytes(&inputs).unwrap();
        assert_eq!(bytes, bcs::to_bytes(&bundle).unwrap());
        assert_eq!(bcs::from_bytes::<ZkLoginInputsV2>(&bytes).unwrap(), inputs);
        let mut bad = bundle.clone();
        bad[0] = 1;
        assert!(ZkLoginInputsV2::from_zkp_bundle_bcs(bad).is_err());
        assert!(ZkLoginInputsV2::from_zkp_bundle_bcs(bundle[..bundle.len() - 1].to_vec()).is_err());
        let mut extra = bundle;
        extra.push(0);
        assert!(ZkLoginInputsV2::from_zkp_bundle_bcs(extra).is_err());
    }
}

#[test]
fn compressed_v2_fastcrypto_fixture() {
    let fixture: Value = serde_json::from_str(include_str!("proof_v2_2048.json")).unwrap();
    let inputs: ZkLoginInputsV2 = serde_json::from_value(fixture["response"].clone()).unwrap();
    let jwk: Jwk = serde_json::from_value(fixture["jwk"].clone()).unwrap();
    assert_eq!(inputs.jwk_id().iss, fixture["issuer"]);
    assert_eq!(inputs.jwk_id().kid, fixture["jwk"]["kid"]);
    let eph = Base64::decode_vec(fixture["ephemeralPublicKey"].as_str().unwrap()).unwrap();
    let hash = Hasher::digest(eph).into_inner();
    let epoch = inputs.max_epoch();
    assert_eq!(epoch, 10);
    let vk = verify::VerifyingKey::new_dev_for(CircuitVersion::V2);
    let modulus = verify::V2Modulus::from_jwk(&jwk).unwrap();
    vk.verify_zklogin_v2(&modulus, &inputs, &hash).unwrap();
    assert!(vk.verify_zklogin_v2(&modulus, &inputs, &[0; 32]).is_err());
    let mut wrong_epoch = inputs.zkp_bundle_bcs().to_vec();
    let start = wrong_epoch.len() - 8;
    wrong_epoch[start..].copy_from_slice(&(epoch + 1).to_le_bytes());
    let mut invalid_proof = inputs.zkp_bundle_bcs().to_vec();
    invalid_proof[1..129].fill(0xff);
    for bytes in [wrong_epoch, invalid_proof] {
        let bad = ZkLoginInputsV2::from_zkp_bundle_bcs(bytes).unwrap();
        assert!(vk.verify_zklogin_v2(&modulus, &bad, &hash).is_err());
    }

    assert_eq!(test_eph_simple_signature().derive_address().inner(), &hash);
}

#[cfg(feature = "ed25519")]
#[test]
fn v2_guardian_rotation() {
    let fixture: Value = serde_json::from_str(include_str!("proof_v2_2048.json")).unwrap();
    let inputs: ZkLoginInputsV2 = serde_json::from_value(fixture["response"].clone()).unwrap();
    let mut jwk: Jwk = serde_json::from_value(fixture["jwk"].clone()).unwrap();
    let epoch = inputs.max_epoch();
    let hash = test_eph_key().public_key().derive_address().into_inner();
    // End-to-end verification through ZkloginVerifier: dev accepts V2, mainnet rejects V2.
    let message = PersonalMessage(b"zklogin v2 test".into());
    let user_signature = test_eph_key().sign(&message.signing_digest());
    let auth = VersionedZkLoginAuthenticator::V2(ZkLoginWithEnclave {
        inputs: inputs.clone(),
        user_signature,
        second_signature: ZkLoginSecondSignature::None,
    });
    let mut dev_verifier = ZkloginVerifier::new_dev();
    dev_verifier.jwks_mut().insert(inputs.jwk_id(), jwk.clone());
    dev_verifier
        .verify(&message.signing_digest(), &auth)
        .unwrap();

    let mut mainnet_verifier = ZkloginVerifier::new_mainnet();
    mainnet_verifier
        .jwks_mut()
        .insert(inputs.jwk_id(), jwk.clone());
    assert!(
        mainnet_verifier
            .verify(&message.signing_digest(), &auth)
            .is_err()
    );

    let digest = message.signing_digest();
    let guardian = Secp384r1PrivateKey::new([7; 48]);
    let signed = |bytes: &[u8]| {
        let mut indexed = auth.clone();
        let VersionedZkLoginAuthenticator::V2(v2) = &mut indexed;
        v2.second_signature =
            ZkLoginSecondSignature::EnokiEnclave(VersionedEnclaveSignature::EnclaveSignatureV0 {
                index: 2,
                sig: IndexedSignature::P384 {
                    sig: guardian.sign(bytes),
                },
            });
        indexed
    };
    // Construct the validator's statement independently from the fixture.
    let statement = |n: Vec<u8>| {
        let mut bytes = vec![0];
        bcs::serialize_into(
            &mut bytes,
            &(
                hash,
                epoch,
                inputs.address_seed_sha256(),
                fixture["issuer"].as_str().unwrap(),
                n,
            ),
        )
        .unwrap();
        bytes
    };
    let mut n = Base64UrlUnpadded::decode_vec(&jwk.n).unwrap();
    let guardian_message = statement(n.clone());
    let indexed = signed(&guardian_message);
    assert!(dev_verifier.verify(&digest, &indexed).is_err());
    dev_verifier
        .enclave_keys_mut()
        .insert(1, GuardianPublicKey::Secp384r1(guardian.verifying_key()));
    assert!(dev_verifier.verify(&digest, &indexed).is_err());
    dev_verifier
        .enclave_keys_mut()
        .insert(2, GuardianPublicKey::Secp384r1(guardian.verifying_key()));
    dev_verifier.verify(&digest, &indexed).unwrap();
    assert!(dev_verifier.verify(&digest, &signed(&digest)).is_err());
    n[1] ^= 1;
    assert!(
        dev_verifier
            .verify(&digest, &signed(&statement(n)))
            .is_err()
    );
    dev_verifier.enclave_keys_mut().insert(
        2,
        GuardianPublicKey::Secp384r1(Secp384r1PrivateKey::new([8; 48]).verifying_key()),
    );
    assert!(dev_verifier.verify(&digest, &indexed).is_err());

    // A slot rotation changes which scheme and key can authorize the same proof.
    let mldsa = MlDsa65PrivateKey::new([9; 32]);
    let mut rotated = auth.clone();
    let VersionedZkLoginAuthenticator::V2(v2) = &mut rotated;
    v2.second_signature =
        ZkLoginSecondSignature::EnokiEnclave(VersionedEnclaveSignature::EnclaveSignatureV0 {
            index: 2,
            sig: IndexedSignature::MLDSA {
                sig: Box::new(mldsa.sign_with_rng(&mut TestRng(7), &guardian_message)),
            },
        });
    assert!(dev_verifier.verify(&digest, &rotated).is_err());
    dev_verifier
        .enclave_keys_mut()
        .insert(2, GuardianPublicKey::MlDsa65(mldsa.verifying_key()));
    dev_verifier.verify(&digest, &rotated).unwrap();
    assert!(dev_verifier.verify(&digest, &indexed).is_err());
    dev_verifier.enclave_keys_mut().remove(&2);
    assert!(dev_verifier.verify(&digest, &rotated).is_err());

    let mut padded = vec![0; 4];
    padded.extend(Base64UrlUnpadded::decode_vec(&jwk.n).unwrap());
    jwk.n = Base64UrlUnpadded::encode_string(&padded);
    assert!(verify::V2Modulus::from_jwk(&jwk).is_err());
}

#[test]
fn guardian_vectors() {
    fn message(statement: &Value) -> Vec<u8> {
        ZkLoginGuardianStatement {
            eph_pk_hash: bytes(&statement["ephPkHash"]).try_into().unwrap(),
            max_epoch: statement["maxEpoch"].as_str().unwrap().parse().unwrap(),
            address_seed: bytes(&statement["addressSeed"]).try_into().unwrap(),
            iss: statement["iss"].as_str().unwrap(),
            modulus: &bytes(&statement["modulus"]),
        }
        .to_bytes()
        .unwrap()
    }

    fn verify(response: &[u8], key: &[u8], message: &[u8]) -> Result<(), SignatureError> {
        let VersionedEnclaveSignature::EnclaveSignatureV0 { sig, .. } =
            parse_guardian_signature(response)?;
        GuardianPublicKey::from_registry_bytes(key)?.verify(message, &sig)
    }

    let vectors: Value = serde_json::from_str(include_str!("guardian_vectors.json")).unwrap();
    for case in vectors["accept"].as_array().unwrap() {
        let inputs = &case["inputs"];
        let expected = &case["expected"];
        let message = message(&inputs["statement"]);
        assert_eq!(message, bytes(&expected["message"]));
        assert_eq!(message[1..], bytes(&expected["statementBcs"]));
        let response = bytes(&expected["signature"]);
        let enclave = parse_guardian_signature(&response).unwrap();
        assert_eq!(
            u64::from(enclave.key_index()),
            inputs["keyIndex"].as_u64().unwrap()
        );
        assert_eq!(enclave.to_guardian_bytes(), response);
        assert_eq!(bcs::to_bytes(&enclave).unwrap(), response);
        let second = ZkLoginSecondSignature::EnokiEnclave(enclave);
        assert_eq!(
            bcs::to_bytes(&second).unwrap(),
            [&[1][..], &response].concat()
        );
        verify(&response, &bytes(&expected["publicKey"]), &message).unwrap();
    }
    for case in vectors["refuse"].as_array().unwrap() {
        let inputs = &case["inputs"];
        assert!(
            verify(
                &bytes(&inputs["signature"]),
                &bytes(&inputs["publicKey"]),
                &message(&inputs["statement"])
            )
            .is_err(),
            "{}",
            case["name"]
        );
    }
}

#[test]
fn guardian_from_registry_bytes_validates_key_eagerly() {
    // Reject non-compressed SEC1 prefix (e.g. 0x05 compact tag) even when length is 49.
    let mut non_compressed = vec![SignatureScheme::Secp384r1.to_u8(), 0x05];
    non_compressed.extend_from_slice(&[1u8; 48]);
    assert!(GuardianPublicKey::from_registry_bytes(&non_compressed).is_err());

    // Reject a 0x02-prefixed P-384 key whose x-coordinate is not on the curve (>= field modulus).
    let mut off_curve = vec![SignatureScheme::Secp384r1.to_u8(), 0x02];
    off_curve.extend_from_slice(&[0xffu8; 48]);
    assert!(GuardianPublicKey::from_registry_bytes(&off_curve).is_err());

    // Reject empty, unsupported scheme, and truncated keys.
    assert!(GuardianPublicKey::from_registry_bytes(&[]).is_err());
    assert!(
        GuardianPublicKey::from_registry_bytes(&[SignatureScheme::Ed25519.to_u8(); 33]).is_err()
    );
    assert!(
        GuardianPublicKey::from_registry_bytes(&[SignatureScheme::MlDsa65.to_u8(), 0]).is_err()
    );
}
