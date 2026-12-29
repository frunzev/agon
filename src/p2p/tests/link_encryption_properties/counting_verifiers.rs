use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use orchestration_p2p::raw_key_identity::{
    CallerKeyVerifier, DialedKeyVerifier,
};
use rustls::client::danger::{
    HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier,
};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{
    DigitallySignedStruct, DistinguishedName, Error, SignatureScheme,
};

macro_rules! leave_signatures_to_the_verifier {
    () => {
        fn verify_tls12_signature(
            &self,
            message: &[u8],
            certificate: &CertificateDer<'_>,
            signed: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, Error> {
            self.verifier
                .verify_tls12_signature(message, certificate, signed)
        }

        fn verify_tls13_signature(
            &self,
            message: &[u8],
            certificate: &CertificateDer<'_>,
            signed: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, Error> {
            let older_proof =
                self.verify_tls12_signature(message, certificate, signed);
            if older_proof.is_ok() {
                self.accepted_older_proof_count
                    .fetch_add(1, Ordering::Relaxed);
            }
            self.verifier
                .verify_tls13_signature(message, certificate, signed)
        }

        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            self.verifier.supported_verify_schemes()
        }

        fn requires_raw_public_keys(&self) -> bool {
            self.verifier.requires_raw_public_keys()
        }
    };
}

#[derive(Debug)]
pub struct CountedCallers {
    pub verifier: CallerKeyVerifier,
    pub proof_count: Arc<AtomicUsize>,
    pub accepted_older_proof_count: Arc<AtomicUsize>,
}

#[derive(Debug)]
pub struct CountedHosts {
    pub verifier: DialedKeyVerifier,
    pub proof_count: Arc<AtomicUsize>,
    pub accepted_older_proof_count: Arc<AtomicUsize>,
}

impl ClientCertVerifier for CountedCallers {
    leave_signatures_to_the_verifier!();

    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        self.verifier.root_hint_subjects()
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        self.proof_count.fetch_add(1, Ordering::Relaxed);
        self.verifier
            .verify_client_cert(end_entity, intermediates, now)
    }
}

impl ServerCertVerifier for CountedHosts {
    leave_signatures_to_the_verifier!();

    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        self.proof_count.fetch_add(1, Ordering::Relaxed);
        self.verifier.verify_server_cert(
            end_entity,
            intermediates,
            server_name,
            ocsp_response,
            now,
        )
    }
}
