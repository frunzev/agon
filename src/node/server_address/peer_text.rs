use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
use orchestration_security::peer_address_check::check_peer_address;
use reqwest::Url;
use url::form_urlencoded::Serializer;

use super::PEER_SCHEME_PREFIX;

const DOOR_FIELD: &str = "door";
const COURIER_FIELD: &str = "courier";
const DIRECT_FIELD: &str = "direct";
const QUERY_START: char = '?';

pub(super) fn parse_peer_address(parsed: &Url) -> Option<PeerAddress> {
    let has_extra_parts = parsed.port().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.fragment().is_some()
        || !parsed.path().is_empty();
    if has_extra_parts {
        return None;
    }

    let mut door_public_key = None;
    let mut courier_public_key = None;
    let mut direct_addresses = Vec::new();
    for (field, value) in parsed.query_pairs() {
        match field.as_ref() {
            DOOR_FIELD if door_public_key.is_none() => {
                door_public_key = Some(parse_key(&value)?);
            }
            COURIER_FIELD if courier_public_key.is_none() => {
                courier_public_key = Some(parse_key(&value)?);
            }
            DIRECT_FIELD => direct_addresses.push(value.parse().ok()?),
            _ => return None,
        }
    }

    let peer_address = PeerAddress {
        endpoint_public_key: parse_key(parsed.host_str()?)?,
        door_public_key: door_public_key?,
        courier_public_key: courier_public_key.unwrap_or(NO_COURIER),
        direct_addresses,
    };
    check_peer_address(&peer_address).ok()?;
    Some(peer_address)
}

pub(super) fn render_peer_address(peer_address: &PeerAddress) -> String {
    let endpoint_key = hex::encode(peer_address.endpoint_public_key);
    let door_key = hex::encode(peer_address.door_public_key);
    let mut query = Serializer::new(String::new());
    query.append_pair(DOOR_FIELD, &door_key);
    if peer_address.courier_public_key != NO_COURIER {
        let courier_key = hex::encode(peer_address.courier_public_key);
        query.append_pair(COURIER_FIELD, &courier_key);
    }
    for direct_address in &peer_address.direct_addresses {
        query.append_pair(DIRECT_FIELD, &direct_address.to_string());
    }

    let query_text = query.finish();
    format!("{PEER_SCHEME_PREFIX}{endpoint_key}{QUERY_START}{query_text}")
}

fn parse_key<const LENGTH: usize>(text: &str) -> Option<[u8; LENGTH]> {
    hex::decode(text).ok()?.try_into().ok()
}
