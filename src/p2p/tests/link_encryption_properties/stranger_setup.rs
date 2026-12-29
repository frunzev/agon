use std::sync::Arc;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::raw_key_identity::{
    CallerKeyVerifier, DialedKeyVerifier, build_certified_key,
};
use quinn::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use quinn::{ClientConfig, ServerConfig};
use rustls::client::AlwaysResolvesClientRawPublicKeys;
use rustls::client::danger::ServerCertVerifier;
use rustls::crypto::aws_lc_rs::{default_provider, kx_group};
use rustls::crypto::{CryptoProvider, SupportedKxGroup};
use rustls::server::AlwaysResolvesServerRawPublicKeys;
use rustls::server::danger::ClientCertVerifier;
use rustls::sign::{CertifiedKey, SigningKey};
use rustls::version::TLS13;

use crate::link_encryption_properties::link_lab::LAB_PROTOCOL;

pub type KeyExchange = &'static dyn SupportedKxGroup;

pub const QUANTUM_SAFE: KeyExchange = kx_group::X25519MLKEM768;
pub const CLASSICAL: [KeyExchange; 3] =
    [kx_group::X25519, kx_group::SECP256R1, kx_group::SECP384R1];

pub fn own_identity(
    secret: &EndpointSecret,
) -> Result<Arc<CertifiedKey>, PeerError> {
    build_certified_key(&EndpointKeys::from_secret(secret))
}

pub fn show_key_of(
    victim_secret: &EndpointSecret,
    signing_key: Arc<dyn SigningKey>,
) -> Result<Arc<CertifiedKey>, PeerError> {
    let victim = own_identity(victim_secret)?;
    let shown = CertifiedKey::new(victim.cert.clone(), signing_key);
    Ok(Arc::new(shown))
}

pub fn borrowed_identity(
    victim_secret: &EndpointSecret,
    thief_secret: &EndpointSecret,
) -> Result<Arc<CertifiedKey>, PeerError> {
    let thief = own_identity(thief_secret)?;
    show_key_of(victim_secret, Arc::clone(&thief.key))
}

fn provide(exchanges: Vec<KeyExchange>) -> Arc<CryptoProvider> {
    Arc::new(CryptoProvider {
        kx_groups: exchanges,
        ..default_provider()
    })
}

pub fn dial_as_stranger(
    identity: Option<Arc<CertifiedKey>>,
    exchanges: Vec<KeyExchange>,
    dialed_key: [u8; 32],
) -> Result<ClientConfig, rustls::Error> {
    dial_with_verifier(
        identity,
        exchanges,
        Arc::new(DialedKeyVerifier { dialed_key }),
    )
}

pub fn dial_with_verifier(
    identity: Option<Arc<CertifiedKey>>,
    exchanges: Vec<KeyExchange>,
    verifier: Arc<dyn ServerCertVerifier>,
) -> Result<ClientConfig, rustls::Error> {
    let builder =
        rustls::ClientConfig::builder_with_provider(provide(exchanges))
            .with_protocol_versions(&[&TLS13])?
            .dangerous()
            .with_custom_certificate_verifier(verifier);
    let mut settings = match identity {
        Some(identity) => builder.with_client_cert_resolver(Arc::new(
            AlwaysResolvesClientRawPublicKeys::new(identity),
        )),
        None => builder.with_no_client_auth(),
    };
    settings.alpn_protocols = vec![LAB_PROTOCOL.to_vec()];

    let quic_settings = QuicClientConfig::try_from(settings)
        .map_err(|problem| rustls::Error::General(problem.to_string()))?;
    Ok(ClientConfig::new(Arc::new(quic_settings)))
}

pub fn accept_as_stranger(
    identity: Arc<CertifiedKey>,
    exchanges: Vec<KeyExchange>,
) -> Result<ServerConfig, rustls::Error> {
    accept_with_verifier(identity, exchanges, Arc::new(CallerKeyVerifier))
}

pub fn accept_with_verifier(
    identity: Arc<CertifiedKey>,
    exchanges: Vec<KeyExchange>,
    verifier: Arc<dyn ClientCertVerifier>,
) -> Result<ServerConfig, rustls::Error> {
    let resolver = AlwaysResolvesServerRawPublicKeys::new(identity);
    let mut settings =
        rustls::ServerConfig::builder_with_provider(provide(exchanges))
            .with_protocol_versions(&[&TLS13])?
            .with_client_cert_verifier(verifier)
            .with_cert_resolver(Arc::new(resolver));
    settings.alpn_protocols = vec![LAB_PROTOCOL.to_vec()];

    let quic_settings = QuicServerConfig::try_from(settings)
        .map_err(|problem| rustls::Error::General(problem.to_string()))?;
    Ok(ServerConfig::with_crypto(Arc::new(quic_settings)))
}
