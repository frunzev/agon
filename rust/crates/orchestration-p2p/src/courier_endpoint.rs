use std::io;
use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use iroh::endpoint::{
    Connection, PortmapperConfig, QuicTransportConfig, VarInt, presets,
};
use iroh::{
    Endpoint, EndpointAddr, EndpointId, RelayMap, RelayMode,
    RelayProtocolVersion, RelayUrl, SecretKey, TransportAddr,
};
use tokio::time::timeout;

use crate::link_encryption::choose_ciphers;

// A listener can read this name, so it is one that many programs use.
const UNMARKED_PROTOCOL_NAME: &[u8] = b"h3";
const LETTERS_UNDER_WAY: u32 = 1024;
const ROOM_PER_LETTER: u32 = 2048;
// More would only wait at the relay, which passes on some 56 KB a second.
const MOST_BYTES_UNDER_WAY: u64 = 64 * 1024;
const NONE: u32 = 0;
const ANY_PORT: u16 = 0;
// A relay loses what it gets for a device that is not there yet, so a call is
// repeated soon and then begun anew instead of waiting longer every time.
const FIRST_ANSWER_TIME: Duration = Duration::from_millis(200);
const LONGEST_CALL: Duration = Duration::from_secs(3);
// A program that dies says no goodbye, and its letters would go nowhere until
// iroh notices the silence.
const PULSE: Duration = Duration::from_secs(1);
const LONGEST_SILENCE_MILLISECONDS: u32 = 4_000;

pub(crate) async fn open_courier_endpoint(
    secret_key: &SecretKey,
    relays: RelayMap,
    door_ip: IpAddr,
) -> io::Result<Endpoint> {
    let mut endpoint = Endpoint::builder(presets::Empty)
        .crypto_provider(choose_ciphers())
        .secret_key(secret_key.clone())
        .alpns(vec![UNMARKED_PROTOCOL_NAME.to_vec()])
        .relay_mode(RelayMode::Custom(relays))
        .min_relay_protocol_version(RelayProtocolVersion::V3)
        .portmapper_config(PortmapperConfig::Disabled)
        .transport_config(configure_transport());
    // iroh listens on every network card unless it is told otherwise.
    if door_ip.is_loopback() {
        let own_place = SocketAddr::new(door_ip, ANY_PORT);
        endpoint = endpoint
            .clear_ip_transports()
            .bind_addr(own_place)
            .map_err(io::Error::other)?;
    }
    endpoint.bind().await.map_err(io::Error::other)
}

pub(crate) async fn call_customer(
    endpoint: &Endpoint,
    key: EndpointId,
    relays: &RelayMap,
) -> Option<Connection> {
    // The customer waits at the relay nearest to it, whichever that is.
    let relay_urls: Vec<RelayUrl> = relays.urls();
    let places = relay_urls.into_iter().map(TransportAddr::Relay);
    let address = EndpointAddr::from_parts(key, places);
    let calling = endpoint.connect(address, UNMARKED_PROTOCOL_NAME);
    timeout(LONGEST_CALL, calling).await.ok()?.ok()
}

fn configure_transport() -> QuicTransportConfig {
    let longest_silence = VarInt::from_u32(LONGEST_SILENCE_MILLISECONDS);
    let longest_silence_on_a_path =
        Duration::from_millis(LONGEST_SILENCE_MILLISECONDS.into());
    QuicTransportConfig::builder()
        .initial_rtt(FIRST_ANSWER_TIME)
        .keep_alive_interval(PULSE)
        .max_idle_timeout(Some(longest_silence.into()))
        .default_path_keep_alive_interval(PULSE)
        .default_path_max_idle_timeout(longest_silence_on_a_path)
        .max_concurrent_bidi_streams(NONE.into())
        .max_concurrent_uni_streams(LETTERS_UNDER_WAY.into())
        .stream_receive_window(ROOM_PER_LETTER.into())
        .send_window(MOST_BYTES_UNDER_WAY)
        .datagram_receive_buffer_size(None)
        .pad_to_mtu(true)
        .allow_spin(false)
        .build()
}
