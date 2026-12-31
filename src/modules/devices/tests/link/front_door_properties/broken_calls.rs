use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::{PeerAddress, PeerError};
use futures_util::{SinkExt, StreamExt};
use iroh::dns::DnsResolver;
use iroh::{EndpointId, RelayMap, RelayUrl, SecretKey};
use iroh_relay::client::{Client, ClientBuilder};
use iroh_relay::protos::relay::{
    ClientToRelayMsg, Datagrams, RelayToClientMsg,
};
use iroh_relay::tls::CaTlsConfig;
use proptest::collection::vec;
use proptest::prelude::*;
use rustls::crypto::aws_lc_rs::default_provider;
use tokio::time::timeout;

use crate::link::front_door_properties::false_courier::{
    fail, read_courier_key,
};

pub const LONGEST_REFUSAL: usize = 100;
const MOST_CALLS: usize = 20;
const LONGEST_CALL: usize = 1200;
const LONGEST_CONNECTION_NAME: usize = 20;
const LONG_CALL_MARK: u8 = 0xc0;
const SHORT_CALL_MARK: u8 = 0x40;
const LISTENING_TIME: Duration = Duration::from_millis(700);

pub fn any_broken_calls() -> impl Strategy<Value = Vec<Vec<u8>>> {
    vec(any_broken_call(), 1..=MOST_CALLS)
}

fn any_broken_call() -> impl Strategy<Value = Vec<u8>> {
    prop_oneof![
        any_long_call(),
        any_noise()
            .prop_map(|noise| [&[SHORT_CALL_MARK], &noise[..]].concat()),
        any_noise(),
    ]
}

fn any_noise() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 1..LONGEST_CALL)
}

fn any_long_call() -> impl Strategy<Value = Vec<u8>> {
    let any_version = prop_oneof![Just(1_u32), any::<u32>()];
    let any_name = || vec(any::<u8>(), 0..=LONGEST_CONNECTION_NAME);
    (any_version, any_name(), any_name(), any_noise()).prop_map(
        |(version, called, calling, noise)| {
            let mut call = vec![LONG_CALL_MARK];
            call.extend(version.to_be_bytes());
            for name in [called, calling] {
                call.push(name.len().to_le_bytes()[0]);
                call.extend(name);
            }
            call.extend(noise);
            call.resize(LONGEST_CALL, 0);
            call
        },
    )
}

pub async fn collect_refusals(
    stranger_secret: [u8; 32],
    relays: &RelayMap,
    home: &PeerAddress,
    calls: &[Vec<u8>],
) -> Result<Vec<Vec<u8>>, PeerError> {
    let home_key = read_courier_key(home)?;
    let mut stranger = open_relay_client(stranger_secret, relays).await?;
    for call in calls {
        let message = ClientToRelayMsg::Datagrams {
            dst_endpoint_id: home_key,
            datagrams: Datagrams::from(call),
        };
        stranger.send(message).await.map_err(fail)?;
    }

    let mut refusals = Vec::new();
    let listening = listen_to(&mut stranger, home_key, &mut refusals);
    let _is_relay_gone = timeout(LISTENING_TIME, listening).await.is_ok();
    Ok(refusals)
}

async fn listen_to(
    stranger: &mut Client,
    home_key: EndpointId,
    refusals: &mut Vec<Vec<u8>>,
) {
    while let Some(Ok(message)) = stranger.next().await {
        if let RelayToClientMsg::Datagrams {
            remote_endpoint_id,
            datagrams,
        } = message
            && remote_endpoint_id == home_key
        {
            refusals.push(datagrams.contents.to_vec());
        }
    }
}

async fn open_relay_client(
    secret: [u8; 32],
    relays: &RelayMap,
) -> Result<Client, PeerError> {
    let urls: Vec<RelayUrl> = relays.urls();
    let [url] = urls.as_slice() else {
        return Err(PeerError::Unreachable);
    };
    let tls = CaTlsConfig::default()
        .client_config(Arc::new(default_provider()))
        .map_err(fail)?;
    let secret = SecretKey::from_bytes(&secret);
    ClientBuilder::new(url.clone(), secret, DnsResolver::new())
        .tls_client_config(tls)
        .connect()
        .await
        .map_err(fail)
}
