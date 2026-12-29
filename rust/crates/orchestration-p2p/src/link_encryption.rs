use std::sync::Arc;
use std::time::Duration;

use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use quinn::crypto::rustls::{QuicClientConfig, QuicServerConfig};
use quinn::{
    ClientConfig, Connection, EndpointConfig, IdleTimeout, MtuDiscoveryConfig,
    NoneTokenStore, ServerConfig, TransportConfig, ValidationTokenConfig,
    VarInt,
};
use rustls::client::{AlwaysResolvesClientRawPublicKeys, Resumption};
use rustls::crypto::CryptoProvider;
use rustls::crypto::aws_lc_rs::{cipher_suite, default_provider, kx_group};
use rustls::pki_types::CertificateDer;
use rustls::server::{
    AlwaysResolvesServerRawPublicKeys, NoServerSessionStorage,
};
use rustls::version::TLS13;

use crate::endpoint_keys::EndpointKeys;
use crate::peer_error::PeerError;
use crate::raw_key_identity::{
    CallerKeyVerifier, DialedKeyVerifier, build_certified_key,
    read_certificate_key,
};

const QUIC_VERSION: u32 = 1;
const KEEP_ALIVE_INTERVAL: Duration = Duration::from_secs(5);
const SILENCE_LIMIT_MILLISECONDS: u32 = 15_000;
pub(crate) const LARGEST_PACKET: u16 = 1420;
const UNREAD_BYTES_PER_LINK: u32 = 1024 * 1024;
pub(crate) const UNREAD_BYTES_PER_STREAM: u32 = UNREAD_BYTES_PER_LINK / 4;
const UNSENT_BYTES_PER_LINK: u64 = 1024 * 1024;
const WAITING_CALLER_LIMIT: usize = 64;
const WAITING_CALLER_BYTES: u64 = 64 * 1024;
const NONE: u32 = 0;

#[must_use]
pub fn configure_endpoint() -> EndpointConfig {
    let mut settings = EndpointConfig::default();
    settings
        .supported_versions(vec![QUIC_VERSION])
        .grease_quic_bit(false);
    settings
}

pub fn configure_dialing(
    keys: &EndpointKeys,
    dialed_key: [u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    protocol: &[u8],
) -> Result<ClientConfig, PeerError> {
    let own_proof =
        AlwaysResolvesClientRawPublicKeys::new(build_certified_key(keys)?);
    let mut encryption =
        rustls::ClientConfig::builder_with_provider(choose_ciphers())
            .with_protocol_versions(&[&TLS13])?
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(DialedKeyVerifier {
                dialed_key,
            }))
            .with_client_cert_resolver(Arc::new(own_proof));
    encryption.alpn_protocols = vec![protocol.to_vec()];
    encryption.resumption = Resumption::disabled();
    encryption.enable_sni = false;

    let encryption = QuicClientConfig::try_from(encryption)?;
    let mut settings = ClientConfig::new(Arc::new(encryption));
    settings
        .transport_config(Arc::new(configure_transport(NONE)))
        .token_store(Arc::new(NoneTokenStore));
    Ok(settings)
}

pub fn configure_accepting(
    keys: &EndpointKeys,
    protocols: Vec<Vec<u8>>,
    streams_per_link: u32,
) -> Result<ServerConfig, PeerError> {
    let own_proof =
        AlwaysResolvesServerRawPublicKeys::new(build_certified_key(keys)?);
    let mut encryption =
        rustls::ServerConfig::builder_with_provider(choose_ciphers())
            .with_protocol_versions(&[&TLS13])?
            .with_client_cert_verifier(Arc::new(CallerKeyVerifier))
            .with_cert_resolver(Arc::new(own_proof));
    encryption.alpn_protocols = protocols;
    encryption.session_storage = Arc::new(NoServerSessionStorage {});
    encryption.send_tls13_tickets = 0;

    let encryption = QuicServerConfig::try_from(encryption)?;
    let mut return_tokens = ValidationTokenConfig::default();
    return_tokens.sent(NONE);
    let mut settings = ServerConfig::with_crypto(Arc::new(encryption));
    settings
        .transport_config(Arc::new(configure_transport(streams_per_link)))
        .validation_token_config(return_tokens)
        .migration(false)
        .max_incoming(WAITING_CALLER_LIMIT)
        .incoming_buffer_size(WAITING_CALLER_BYTES);
    Ok(settings)
}

pub fn read_remote_key(
    connection: &Connection,
) -> Result<[u8; ENDPOINT_PUBLIC_KEY_LENGTH], PeerError> {
    let proof = connection
        .peer_identity()
        .ok_or(PeerError::InvalidPublicKey)?;
    let certificates = proof
        .downcast::<Vec<CertificateDer<'static>>>()
        .map_err(|_| PeerError::InvalidPublicKey)?;
    let [certificate] = <[CertificateDer<'_>; 1]>::try_from(*certificates)
        .map_err(|_| PeerError::InvalidPublicKey)?;
    Ok(read_certificate_key(&certificate)?)
}

pub(crate) fn choose_ciphers() -> Arc<CryptoProvider> {
    Arc::new(CryptoProvider {
        cipher_suites: vec![
            cipher_suite::TLS13_AES_256_GCM_SHA384,
            cipher_suite::TLS13_CHACHA20_POLY1305_SHA256,
            cipher_suite::TLS13_AES_128_GCM_SHA256,
        ],
        kx_groups: vec![kx_group::X25519MLKEM768],
        ..default_provider()
    })
}

fn configure_transport(incoming_stream_limit: u32) -> TransportConfig {
    let mut packet_growth = MtuDiscoveryConfig::default();
    packet_growth.upper_bound(LARGEST_PACKET);
    let silence_limit =
        IdleTimeout::from(VarInt::from_u32(SILENCE_LIMIT_MILLISECONDS));

    let mut transport = TransportConfig::default();
    transport
        .max_concurrent_bidi_streams(incoming_stream_limit.into())
        .max_concurrent_uni_streams(NONE.into())
        .datagram_receive_buffer_size(None)
        .receive_window(UNREAD_BYTES_PER_LINK.into())
        .stream_receive_window(UNREAD_BYTES_PER_STREAM.into())
        .send_window(UNSENT_BYTES_PER_LINK)
        .keep_alive_interval(Some(KEEP_ALIVE_INTERVAL))
        .max_idle_timeout(Some(silence_limit))
        .mtu_discovery_config(Some(packet_growth));
    transport
}
