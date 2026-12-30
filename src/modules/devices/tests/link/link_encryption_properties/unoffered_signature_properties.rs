use std::sync::Arc;

use proptest::prelude::*;
use proptest::sample::select;
use rustls::sign::{Signer, SigningKey};
use rustls::{Error, SignatureAlgorithm, SignatureScheme};

use crate::link::any_secret::any_secret;
use crate::link::link_encryption_properties::device_setup::{
    accept_as_device, dial_as_device, public_key_of,
};
use crate::link::link_encryption_properties::link_lab::{
    HANDSHAKE_CASES, LAB_PROTOCOL, can_link,
};
use crate::link::link_encryption_properties::stranger_setup::{
    QUANTUM_SAFE, accept_as_stranger, dial_as_stranger, show_key_of,
};

const LONGEST_SIGNATURE: usize = 128;
const KNOWN_SCHEMES: [SignatureScheme; 4] = [
    SignatureScheme::ECDSA_NISTP256_SHA256,
    SignatureScheme::RSA_PSS_SHA256,
    SignatureScheme::RSA_PKCS1_SHA256,
    SignatureScheme::ED448,
];

#[derive(Clone, Debug)]
struct UnofferedSignature {
    scheme: SignatureScheme,
    signature: Vec<u8>,
}

impl SigningKey for UnofferedSignature {
    fn choose_scheme(
        &self,
        _offered: &[SignatureScheme],
    ) -> Option<Box<dyn Signer>> {
        Some(Box::new(self.clone()))
    }

    fn algorithm(&self) -> SignatureAlgorithm {
        SignatureAlgorithm::ED25519
    }
}

impl Signer for UnofferedSignature {
    fn sign(&self, _message: &[u8]) -> Result<Vec<u8>, Error> {
        Ok(self.signature.clone())
    }

    fn scheme(&self) -> SignatureScheme {
        self.scheme
    }
}

fn any_unoffered_scheme() -> impl Strategy<Value = SignatureScheme> {
    let any_scheme = any::<u16>().prop_map(SignatureScheme::from);
    prop_oneof![select(KNOWN_SCHEMES.to_vec()), any_scheme]
        .prop_filter("ed25519 is the only scheme a device offers", |scheme| {
            *scheme != SignatureScheme::ED25519
        })
}

prop_compose! {
    fn any_unoffered_signature()(
        scheme in any_unoffered_scheme(),
        signature in prop::collection::vec(
            any::<u8>(),
            0..=LONGEST_SIGNATURE,
        ),
    ) -> UnofferedSignature {
        UnofferedSignature { scheme, signature }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HANDSHAKE_CASES))]

    #[test]
    fn test_configure_dialing_property_an_unoffered_signature_is_refused(
        laptop_secret in any_secret(),
        dialed_secret in any_secret(),
        false_proof in any_unoffered_signature(),
    ) {
        let dialing = dial_as_device(&laptop_secret, &dialed_secret)?;
        let identity = show_key_of(&dialed_secret, Arc::new(false_proof))?;
        let accepting = accept_as_stranger(identity, vec![QUANTUM_SAFE])?;

        prop_assert!(!can_link(dialing, accepting)?);
    }

    #[test]
    fn test_configure_accepting_property_an_unoffered_signature_is_refused(
        home_secret in any_secret(),
        caller_secret in any_secret(),
        false_proof in any_unoffered_signature(),
    ) {
        let identity = show_key_of(&caller_secret, Arc::new(false_proof))?;
        let home_key = public_key_of(&home_secret);
        let dialing =
            dial_as_stranger(Some(identity), vec![QUANTUM_SAFE], home_key)?;
        let accepting = accept_as_device(&home_secret, LAB_PROTOCOL)?;

        prop_assert!(!can_link(dialing, accepting)?);
    }
}
