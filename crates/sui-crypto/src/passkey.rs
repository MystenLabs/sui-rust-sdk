use crate::SignatureError;
use crate::secp256r1::Secp256r1VerifyingKey;
use signature::Verifier;
use sui_sdk_types::PasskeyAuthenticator;
use sui_sdk_types::SimpleSignature;
use sui_sdk_types::UserSignature;

#[derive(Default, Clone, Debug)]
pub struct PasskeyVerifier {}

impl PasskeyVerifier {
    pub fn new() -> Self {
        Self {}
    }
}

impl Verifier<PasskeyAuthenticator> for PasskeyVerifier {
    fn verify(
        &self,
        message: &[u8],
        authenticator: &PasskeyAuthenticator,
    ) -> Result<(), SignatureError> {
        let SimpleSignature::Secp256r1 {
            signature,
            public_key,
        } = authenticator.signature()
        else {
            return Err(SignatureError::from_source("not a secp256r1 signature"));
        };

        if message != authenticator.challenge() {
            return Err(SignatureError::from_source(
                "passkey challenge does not match expected message",
            ));
        }

        // Construct passkey signing message = authenticator_data || sha256(client_data_json).
        let mut message = authenticator.authenticator_data().to_owned();
        let client_data_hash = {
            use sha2::Digest;

            let mut hasher = sha2::Sha256::new();
            hasher.update(authenticator.client_data_json().as_bytes());
            hasher.finalize()
        };
        message.extend_from_slice(&client_data_hash);

        let verifying_key = Secp256r1VerifyingKey::new(&public_key)?;

        verifying_key.verify(&message, &signature)
    }
}

impl Verifier<UserSignature> for PasskeyVerifier {
    fn verify(&self, message: &[u8], signature: &UserSignature) -> Result<(), SignatureError> {
        let UserSignature::Passkey(authenticator) = signature else {
            return Err(SignatureError::from_source("not a passkey authenticator"));
        };

        <Self as Verifier<PasskeyAuthenticator>>::verify(self, message, authenticator)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::SuiVerifier;
    use sui_sdk_types::Transaction;

    #[cfg(target_arch = "wasm32")]
    use wasm_bindgen_test::wasm_bindgen_test as test;

    fn fixture() -> (Transaction, UserSignature) {
        let transaction = "AAAAACdZawPnpJRjmVcwDu6xrIumtq5NLO+6GHbs0iGdCoD7AQ0T0TolicYERdSvyCRjSSduDZLbSpBsZBoib+lF48EBcgAAAAAAAAAgpQr/Mudl9BdzyBdkbqTlqBw4/aJ21kAD/jpJKa05im4nWWsD56SUY5lXMA7usayLprauTSzvuhh27NIhnQqA++gDAAAAAAAAgIQeAAAAAAAA";
        let signature = "BiVJlg3liA6MaHQ0Fw9kdmBbj+SuuaKGMseZXPO6gx2XYx0AAAAAhgF7InR5cGUiOiJ3ZWJhdXRobi5nZXQiLCJjaGFsbGVuZ2UiOiJXellBZmVvbHcweU15bEFheDRvbzNjVC1rdEVaM0xmenZXcURqakxKZVRvIiwib3JpZ2luIjoiaHR0cDovL2xvY2FsaG9zdDo1MTczIiwiY3Jvc3NPcmlnaW4iOmZhbHNlfWICfOgpQ38QYao9Gj0/bqmWYNkuxvbuN3lz4uzFcXeVMEVivX41eC9H+tk+UnvUvKzThtf+uMLFzerU0zZLi8le4QJJsAUcyjsP/1UPAesax8UOC14M62FjAqtqaR46wR7jCg==";

        let transaction: Transaction = {
            use base64ct::Encoding;
            let bytes = base64ct::Base64::decode_vec(transaction).unwrap();
            bcs::from_bytes(&bytes).unwrap()
        };
        let signature = UserSignature::from_base64(signature).unwrap();
        (transaction, signature)
    }

    #[test]
    fn transaction_signing_fixture() {
        let (transaction, signature) = fixture();

        let verifier = PasskeyVerifier::default();
        verifier
            .verify_transaction(&transaction, &signature)
            .unwrap();
    }

    /// Sui rejects a passkey signature with a high `s`.
    #[test]
    fn rejects_high_s() {
        use p256::elliptic_curve::scalar::IsHigh;
        use sui_sdk_types::Secp256r1Signature;

        let (transaction, signature) = fixture();
        let UserSignature::Passkey(authenticator) = signature else {
            panic!("not a passkey authenticator");
        };
        let SimpleSignature::Secp256r1 {
            signature,
            public_key,
        } = authenticator.signature()
        else {
            panic!("not a secp256r1 signature");
        };

        let low_s = p256::ecdsa::Signature::from_bytes(signature.inner().into()).unwrap();
        assert!(!bool::from(low_s.s().is_high()));
        let high_s = p256::ecdsa::Signature::from_scalars(low_s.r(), -*low_s.s()).unwrap();
        assert!(bool::from(high_s.s().is_high()));

        let authenticator = PasskeyAuthenticator::new(
            authenticator.authenticator_data().to_vec(),
            authenticator.client_data_json().to_owned(),
            SimpleSignature::Secp256r1 {
                signature: Secp256r1Signature::new(high_s.to_bytes().into()),
                public_key,
            },
        )
        .unwrap();
        PasskeyVerifier::new()
            .verify_transaction(&transaction, &UserSignature::Passkey(authenticator))
            .unwrap_err();
    }

    /// Sui accepts a passkey public key only in the SEC1 compressed encoding.
    #[test]
    fn rejects_compact_public_key() {
        use crate::secp256r1::Secp256r1PrivateKey;
        use sha2::Digest;
        use signature::Signer;
        use sui_sdk_types::PersonalMessage;
        use sui_sdk_types::Secp256r1PublicKey;
        use sui_sdk_types::Secp256r1Signature;

        let message = PersonalMessage(b"hello".as_slice().into());
        let challenge = <base64ct::Base64UrlUnpadded as base64ct::Encoding>::encode_string(
            &message.signing_digest(),
        );
        let client_data_json = format!(
            r#"{{"type":"webauthn.get","challenge":"{challenge}","origin":"http://localhost:5173","crossOrigin":false}}"#
        );
        let authenticator_data = vec![0; 37];
        let mut signed = authenticator_data.clone();
        signed.extend_from_slice(&sha2::Sha256::digest(client_data_json.as_bytes()));

        let mut same_point = 0;
        for seed in 1..=8 {
            let signer = Secp256r1PrivateKey::new([seed; Secp256r1PrivateKey::LENGTH]);
            let signature: Secp256r1Signature = signer.try_sign(&signed).unwrap();
            let passkey = |public_key| {
                UserSignature::Passkey(
                    PasskeyAuthenticator::new(
                        authenticator_data.clone(),
                        client_data_json.clone(),
                        SimpleSignature::Secp256r1 {
                            signature,
                            public_key,
                        },
                    )
                    .unwrap(),
                )
            };

            let compressed = signer.public_key();
            PasskeyVerifier::new()
                .verify_personal_message(&message, &passkey(compressed))
                .unwrap();

            // The compact encoding names the point with the smaller y-coordinate. For about half
            // of the keys that is the signer's point, and then only the tag differs.
            let mut compact = *compressed.inner();
            compact[0] = 0x05;
            if p256::PublicKey::from_sec1_bytes(&compact).unwrap()
                == p256::PublicKey::from_sec1_bytes(compressed.inner()).unwrap()
            {
                same_point += 1;
            }
            PasskeyVerifier::new()
                .verify_personal_message(&message, &passkey(Secp256r1PublicKey::new(compact)))
                .unwrap_err();
        }
        assert!(same_point > 0);
    }
}
