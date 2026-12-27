use std::sync::Arc;

use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::crypto::aws_lc_rs::sign::any_eddsa_type;
use rustls::crypto::verify_tls13_signature_with_raw_key;
use rustls::pki_types::{
    CertificateDer, PrivatePkcs8KeyDer, ServerName, SubjectPublicKeyInfoDer,
    UnixTime,
};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::sign::CertifiedKey;
use rustls::{
    CertificateError, DigitallySignedStruct, DistinguishedName, Error,
    PeerIncompatible, SignatureScheme,
};
use zeroize::Zeroizing;

use ed25519_dalek::VerifyingKey;

use crate::endpoint_keys::EndpointKeys;
use crate::peer_error::PeerError;

const PUBLIC_KEY_FRAME: [u8; 12] = [
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x03, 0x21, 0x00,
];
const SECRET_KEY_FRAME: [u8; 16] = [
    0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70,
    0x04, 0x22, 0x04, 0x20,
];

pub fn build_certified_key(
    keys: &EndpointKeys,
) -> Result<Arc<CertifiedKey>, PeerError> {
    let signing_key = keys.signing_key();
    let framed_secret = Zeroizing::new(
        [&SECRET_KEY_FRAME[..], signing_key.as_bytes()].concat(),
    );
    let handshake_signer =
        any_eddsa_type(&PrivatePkcs8KeyDer::from(framed_secret.as_slice()))?;

    let public_key = signing_key.verifying_key().to_bytes();
    let certificate =
        CertificateDer::from([&PUBLIC_KEY_FRAME[..], &public_key].concat());
    let certified = CertifiedKey::new(vec![certificate], handshake_signer);
    Ok(Arc::new(certified))
}

pub fn read_certificate_key(
    certificate: &CertificateDer<'_>,
) -> Result<[u8; ENDPOINT_PUBLIC_KEY_LENGTH], Error> {
    let refused = || Error::from(CertificateError::BadEncoding);
    let key_bytes = certificate
        .strip_prefix(&PUBLIC_KEY_FRAME)
        .ok_or_else(refused)?;
    let public_key: [u8; ENDPOINT_PUBLIC_KEY_LENGTH] =
        key_bytes.try_into().map_err(|_| refused())?;

    let verifying_key =
        VerifyingKey::from_bytes(&public_key).map_err(|_| refused())?;
    if verifying_key.is_weak() {
        return Err(refused());
    }
    Ok(public_key)
}

fn read_only_certificate_key(
    certificate: &CertificateDer<'_>,
    extra_certificates: &[CertificateDer<'_>],
) -> Result<[u8; ENDPOINT_PUBLIC_KEY_LENGTH], Error> {
    if !extra_certificates.is_empty() {
        return Err(CertificateError::BadEncoding.into());
    }
    read_certificate_key(certificate)
}

fn verify_raw_key_signature(
    message: &[u8],
    certificate: &CertificateDer<'_>,
    signature: &DigitallySignedStruct,
) -> Result<HandshakeSignatureValid, Error> {
    if signature.scheme != SignatureScheme::ED25519 {
        return Err(CertificateError::BadSignature.into());
    }
    verify_tls13_signature_with_raw_key(
        message,
        &SubjectPublicKeyInfoDer::from(certificate.as_ref()),
        signature,
        &default_provider().signature_verification_algorithms,
    )
}

macro_rules! accept_only_raw_key_signatures {
    () => {
        fn verify_tls12_signature(
            &self,
            _message: &[u8],
            _certificate: &CertificateDer<'_>,
            _signature: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, Error> {
            Err(PeerIncompatible::Tls13RequiredForQuic.into())
        }

        fn verify_tls13_signature(
            &self,
            message: &[u8],
            certificate: &CertificateDer<'_>,
            signature: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, Error> {
            verify_raw_key_signature(message, certificate, signature)
        }

        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            vec![SignatureScheme::ED25519]
        }

        fn requires_raw_public_keys(&self) -> bool {
            true
        }
    };
}

#[derive(Debug)]
pub struct DialedKeyVerifier {
    pub dialed_key: [u8; ENDPOINT_PUBLIC_KEY_LENGTH],
}

impl ServerCertVerifier for DialedKeyVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        let shown_key = read_only_certificate_key(end_entity, intermediates)?;
        if shown_key != self.dialed_key {
            return Err(
                CertificateError::ApplicationVerificationFailure.into()
            );
        }
        Ok(ServerCertVerified::assertion())
    }

    accept_only_raw_key_signatures!();
}

#[derive(Debug)]
pub struct CallerKeyVerifier;

impl ClientCertVerifier for CallerKeyVerifier {
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        read_only_certificate_key(end_entity, intermediates)?;
        Ok(ClientCertVerified::assertion())
    }

    accept_only_raw_key_signatures!();
}
