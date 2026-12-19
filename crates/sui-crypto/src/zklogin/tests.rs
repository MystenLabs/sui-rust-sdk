use base64ct::Encoding;
use signature::Signer;
use signature::Verifier;
use sui_sdk_types::Ed25519Signature;
use sui_sdk_types::PersonalMessage;
use sui_sdk_types::Secp384r1PublicKey;
use sui_sdk_types::SimpleSignature;
use sui_sdk_types::ZkLoginAuthenticator;
use sui_sdk_types::ZkLoginInputs;

use crate::SuiVerifier;
use crate::ed25519::Ed25519PrivateKey;

use super::*;

/// The ephemeral ed25519 key shared by the zklogin test vectors (generated from seed `[0; 32]`);
/// the pinned proofs bind its public key.
pub(super) fn test_eph_key() -> Ed25519PrivateKey {
    Ed25519PrivateKey::new([
        155, 244, 154, 106, 7, 85, 249, 83, 129, 31, 206, 18, 95, 38, 131, 213, 4, 41, 195, 187,
        73, 224, 116, 20, 126, 0, 137, 165, 46, 174, 21, 95,
    ])
}

/// A `SimpleSignature` carrying the test ephemeral public key and a zeroed signature, for tests
/// that exercise proof verification only (which reads the public key, never the signature bytes).
pub(super) fn test_eph_simple_signature() -> SimpleSignature {
    SimpleSignature::Ed25519 {
        signature: Ed25519Signature::new([0; 64]),
        public_key: test_eph_key().public_key(),
    }
}

/// Returns a valid zklogin material for testing only.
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
#[test]
fn zklogin_verify_oversized_jwk_modulus_returns_error() {
    let message = PersonalMessage(b"hello world".into());

    let (mut jwk, jwk_id, inputs, key, max_epoch) = test_zklogin_material();

    // Replace the modulus with a 257-byte value encoded as base64url; the v1 circuit only
    // supports 2048-bit (256-byte) RSA keys.
    jwk.n = base64ct::Base64UrlUnpadded::encode_string(&[0x42u8; 257]);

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
    use base64ct::Base64UrlUnpadded;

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

#[test]
fn compressed_v2_fastcrypto_fixture() {
    use sui_sdk_types::VersionedZkLoginAuthenticator;
    use sui_sdk_types::ZkLoginInputsV2;
    use sui_sdk_types::ZkLoginSecondSignature;
    use sui_sdk_types::ZkLoginWithEnclave;

    let fixture: serde_json::Value =
        serde_json::from_str(include_str!("proof_v2_2048.json")).unwrap();
    let inputs: ZkLoginInputsV2 = serde_json::from_value(fixture["response"].clone()).unwrap();
    let mut jwk: Jwk = serde_json::from_value(fixture["jwk"].clone()).unwrap();
    assert_eq!(inputs.jwk_id().iss, fixture["issuer"]);
    assert_eq!(inputs.jwk_id().kid, fixture["jwk"]["kid"]);
    let eph =
        base64ct::Base64::decode_vec(fixture["ephemeralPublicKey"].as_str().unwrap()).unwrap();
    let hash = sui_sdk_types::hash::Hasher::digest(eph).into_inner();
    let epoch = fixture["maxEpoch"].as_u64().unwrap();

    let vk = verify::VerifyingKey::new_dev_for(CircuitVersion::V2);
    let modulus = verify::V2Modulus::from_jwk(&jwk).unwrap();
    vk.verify_zklogin_v2(&modulus, &inputs, &hash, epoch)
        .unwrap();
    assert!(
        vk.verify_zklogin_v2(&modulus, &inputs, &hash, epoch + 1)
            .is_err()
    );
    assert!(
        vk.verify_zklogin_v2(&modulus, &inputs, &[0; 32], epoch)
            .is_err()
    );
    let mut bad = fixture["response"].clone();
    bad["compressedProof"] = format!("0x{}", "ff".repeat(128)).into();
    let bad = serde_json::from_value(bad).unwrap();
    assert!(vk.verify_zklogin_v2(&modulus, &bad, &hash, epoch).is_err());

    // End-to-end verification through ZkloginVerifier: dev accepts V2, mainnet rejects V2.
    let message = PersonalMessage(b"zklogin v2 test".into());
    let user_signature = test_eph_key().sign(&message.signing_digest());
    let auth = VersionedZkLoginAuthenticator::V2(ZkLoginWithEnclave {
        inputs: inputs.clone(),
        max_epoch: epoch,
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
    use crate::secp384r1::Secp384r1PrivateKey;
    let guardian = Secp384r1PrivateKey::new([7; 48]);
    let signed = |bytes: &[u8]| {
        let mut indexed = auth.clone();
        let VersionedZkLoginAuthenticator::V2(v2) = &mut indexed;
        v2.second_signature =
            ZkLoginSecondSignature::EnokiEnclave(ZkLoginEnclaveSignature::IndexedP384 {
                key_index: 2,
                sig: guardian.sign(bytes),
            });
        indexed
    };
    // Construct the validator's statement independently from the fixture.
    let statement = |n: Vec<u8>| {
        let mut bytes = vec![1];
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
    let mut n = base64ct::Base64UrlUnpadded::decode_vec(&jwk.n).unwrap();
    let indexed = signed(&statement(n.clone()));
    assert!(dev_verifier.verify(&digest, &indexed).is_err());
    dev_verifier
        .enclave_keys_mut()
        .insert(1, guardian.public_key().into());
    assert!(dev_verifier.verify(&digest, &indexed).is_err());
    dev_verifier
        .enclave_keys_mut()
        .insert(2, guardian.public_key().into());
    dev_verifier.verify(&digest, &indexed).unwrap();
    assert!(dev_verifier.verify(&digest, &signed(&digest)).is_err());
    n[1] ^= 1;
    assert!(
        dev_verifier
            .verify(&digest, &signed(&statement(n)))
            .is_err()
    );
    dev_verifier
        .enclave_keys_mut()
        .insert(2, Secp384r1PrivateKey::new([8; 48]).public_key().into());
    assert!(dev_verifier.verify(&digest, &indexed).is_err());

    let mut padded = vec![0; 4];
    padded.extend(base64ct::Base64UrlUnpadded::decode_vec(&jwk.n).unwrap());
    jwk.n = base64ct::Base64UrlUnpadded::encode_string(&padded);
    assert!(verify::V2Modulus::from_jwk(&jwk).is_err());
}

#[test]
fn guardian_p384_signature_vector() {
    // MystenLabs/zklogin-guardian@9b67c49, tests/unit/login.rs
    // test_statement_signature_vector and tests/vectors/zklogin_v2.json login[0].
    let decode = |s| base64ct::Base64::decode_vec(s).unwrap();
    let key = Secp384r1PublicKey::from_bytes(decode(
        "A8dvIoPdqVzUmw7Z5zPSkER043IW8SThPSyatM8BAhxJrZyrs9C5dJmu8vCrMT+gKA==",
    ))
    .unwrap();
    let mut response = decode(
        "AQMJSpAhyVJSjJe28isfc6byAz8M+pjg+iRUhWMBWF8bsETjBNxMaN49ekjiAMCaz9q6SxUCNwGWSyLs0Yw6i8WnMM35UgCKS4xCDYiBqUxcuNLP5uLt/w66R6BjB+0xlkxZ",
    );
    let enclave = parse_guardian_signature(&response).unwrap();
    let ZkLoginEnclaveSignature::IndexedP384 { key_index, sig } = &enclave;
    assert_eq!(*key_index, 3);
    assert_eq!(
        bcs::to_bytes(&enclave).unwrap(),
        [&[0, 3][..], &response[3..]].concat()
    );
    let modulus = base64ct::Base64UrlUnpadded::decode_vec("whYOFK2Ocbbpb_zVypi9SeKiNUqKQH0zTKN1-6fpCTu6ZalGI82s7XK3tan4dJt90ptUPKD2zvxqTzFNfx4HHHsrYCf2-FMLn1VTJfQazA2BvJqAwcpW1bqRUEty8tS_Yv4hRvWfQPcc2Gc3-_fQOOW57zVy-rNoJc744kb30NjQxdGp03J2S3GLQu7oKtSDDPooQHD38PEMNnITf0pj-KgDPjymkMGoJlO3aKppsjfbt_AH6GGdRghYRLOUwQU-h-ofWHR3lbYiKtXPn5dN24kiHy61e3VAQ9_YAZlwXC_99GGtw_NpghFAuM4P1JDn0DppJldy3PGFC0GfBCZASw").unwrap();
    let message = ZkLoginGuardianStatement {
        eph_pk_hash: decode("Kd+/aIq856tDu45wyuFYrpYRluchRA9RVIL4uhaEOQ8=")
            .try_into()
            .unwrap(),
        max_epoch: 10,
        address_seed: decode("nMPyaKlUvqn6SCZkWyaeFy8PWTF+cDUtmbGDHgq8EZ0=")
            .try_into()
            .unwrap(),
        iss: "https://accounts.google.com",
        modulus: &modulus,
    }
    .to_bytes()
    .unwrap();
    crate::secp384r1::Secp384r1VerifyingKey::new(&key)
        .unwrap()
        .verify(&message, sig)
        .unwrap();

    assert!(parse_guardian_signature(&response[..98]).is_err());
    response[0] = 2;
    assert!(parse_guardian_signature(&response).is_err());
    response[0] = 1;
    response[2] = 0;
    assert!(parse_guardian_signature(&response).is_err());
}
