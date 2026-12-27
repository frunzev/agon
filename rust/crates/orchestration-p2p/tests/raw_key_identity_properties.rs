mod any_secret;

use any_secret::any_secret;
use ed25519_dalek::VerifyingKey;
use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::raw_key_identity::{
    CallerKeyVerifier, DialedKeyVerifier, build_certified_key,
    read_certificate_key,
};
use proptest::prelude::*;
use rustls::SignatureScheme;
use rustls::client::danger::ServerCertVerifier;
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::server::danger::ClientCertVerifier;

const KEY_FRAME_LENGTH: usize = 12;
const CERTIFICATE_LENGTH: usize = 44;
const LONGEST_JUNK: usize = 96;
const SHOWN_NAME: &str = "peer";

fn public_key_of(secret: &EndpointSecret) -> [u8; 32] {
    EndpointKeys::from_secret(secret)
        .address_at(Vec::new())
        .endpoint_public_key
}

fn certificate_of(
    secret: &EndpointSecret,
) -> Result<CertificateDer<'static>, PeerError> {
    let certified = build_certified_key(&EndpointKeys::from_secret(secret))?;
    Ok(certified.cert[0].clone())
}

fn is_accepted_by_dialer(
    dialed_key: [u8; 32],
    certificate: &CertificateDer<'_>,
    extra_certificates: &[CertificateDer<'_>],
) -> Result<bool, TestCaseError> {
    let verifier = DialedKeyVerifier { dialed_key };
    let shown_name = ServerName::try_from(SHOWN_NAME)?;
    let verdict = verifier.verify_server_cert(
        certificate,
        extra_certificates,
        &shown_name,
        &[],
        UnixTime::now(),
    );
    Ok(verdict.is_ok())
}

proptest! {
    #[test]
    fn test_build_certified_key_property_carries_exactly_the_public_key(
        secret in any_secret(),
    ) {
        let certificate = certificate_of(&secret)?;

        let read_key = read_certificate_key(&certificate)?;

        prop_assert_eq!(read_key, public_key_of(&secret));
        prop_assert_eq!(certificate.len(), CERTIFICATE_LENGTH);
    }

    #[test]
    fn test_read_certificate_key_property_refuses_a_changed_frame(
        secret in any_secret(),
        position in 0..KEY_FRAME_LENGTH,
        change in 1_u8..,
    ) {
        let mut changed = certificate_of(&secret)?.to_vec();
        changed[position] ^= change;

        prop_assert!(read_certificate_key(&changed.into()).is_err());
    }

    #[test]
    fn test_read_certificate_key_property_refuses_another_length(
        secret in any_secret(),
        kept_length in 0..CERTIFICATE_LENGTH,
        added in prop::collection::vec(any::<u8>(), 1..LONGEST_JUNK),
    ) {
        let whole = certificate_of(&secret)?.to_vec();
        let shortened = whole[..kept_length].to_vec();
        let lengthened = [whole, added].concat();

        prop_assert!(read_certificate_key(&shortened.into()).is_err());
        prop_assert!(read_certificate_key(&lengthened.into()).is_err());
    }

    #[test]
    fn test_read_certificate_key_property_refuses_junk_without_panic(
        junk in prop::collection::vec(any::<u8>(), 0..LONGEST_JUNK),
    ) {
        prop_assert!(read_certificate_key(&junk.into()).is_err());
    }

    #[test]
    fn test_read_certificate_key_property_only_a_usable_key_passes(
        secret in any_secret(),
        shown_key in any::<[u8; 32]>(),
    ) {
        let mut framed = certificate_of(&secret)?.to_vec();
        framed[KEY_FRAME_LENGTH..].copy_from_slice(&shown_key);
        let is_usable = VerifyingKey::from_bytes(&shown_key)
            .is_ok_and(|key| !key.is_weak());

        let read_key = read_certificate_key(&framed.into());

        prop_assert_eq!(read_key.is_ok(), is_usable);
    }

    #[test]
    fn test_verify_server_cert_property_one_changed_bit_is_refused(
        secret in any_secret(),
        position in 0_usize..32,
        changed_bit in 0..8,
    ) {
        let mut dialed_key = public_key_of(&secret);
        dialed_key[position] ^= 1_u8 << changed_bit;
        let shown = certificate_of(&secret)?;

        prop_assert!(!is_accepted_by_dialer(dialed_key, &shown, &[])?);
    }

    #[test]
    fn test_verify_server_cert_property_only_the_dialed_key_passes(
        dialed_secret in any_secret(),
        other_secret in any_secret(),
    ) {
        prop_assume!(dialed_secret != other_secret);
        let dialed_key = public_key_of(&dialed_secret);
        let dialed = certificate_of(&dialed_secret)?;
        let other = certificate_of(&other_secret)?;

        prop_assert!(is_accepted_by_dialer(dialed_key, &dialed, &[])?);
        prop_assert!(!is_accepted_by_dialer(dialed_key, &other, &[])?);
        prop_assert!(!is_accepted_by_dialer(dialed_key, &dialed, &[other])?);
    }

    #[test]
    fn test_verify_client_cert_property_only_one_real_key_passes(
        secret in any_secret(),
        junk in prop::collection::vec(any::<u8>(), 0..LONGEST_JUNK),
    ) {
        let now = UnixTime::now();
        let real = certificate_of(&secret)?;
        let junk = CertificateDer::from(junk);
        let mut forgeable = real.to_vec();
        forgeable[KEY_FRAME_LENGTH..].fill(0);

        let verify = |shown: &CertificateDer<'_>,
                      extra: &[CertificateDer<'_>]| {
            CallerKeyVerifier.verify_client_cert(shown, extra, now).is_ok()
        };

        prop_assert!(verify(&real, &[]));
        prop_assert!(!verify(&real, std::slice::from_ref(&real)));
        prop_assert!(!verify(&junk, &[]));
        prop_assert!(!verify(&forgeable.into(), &[]));
    }

    #[test]
    fn test_requires_raw_public_keys_property_no_other_proof_is_offered(
        dialed_key in any::<[u8; 32]>(),
    ) {
        let dialing = DialedKeyVerifier { dialed_key };

        prop_assert!(dialing.requires_raw_public_keys());
        prop_assert!(CallerKeyVerifier.requires_raw_public_keys());
        prop_assert!(CallerKeyVerifier.client_auth_mandatory());
        prop_assert!(CallerKeyVerifier.root_hint_subjects().is_empty());
        for schemes in [
            dialing.supported_verify_schemes(),
            CallerKeyVerifier.supported_verify_schemes(),
        ] {
            prop_assert_eq!(schemes, vec![SignatureScheme::ED25519]);
        }
    }
}
