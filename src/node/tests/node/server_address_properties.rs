use std::net::{Ipv4Addr, Ipv6Addr};

use orchestration_core::peer_address::{NO_COURIER, PeerAddress};
use orchestration_node::server_address::{PEER_SCHEME_PREFIX, ServerAddress};
use proptest::prelude::*;

use crate::support::address_strategies::server_address_strategy;
use crate::support::peer_samples::{any_peer_address, any_places};

const INVALID_ADDRESS_START: &str = "the server address";
const FOREIGN_SCHEME_PATTERN: &str = "(ftp|ws|file|mailto)://[a-z]{1,12}";
const SHORT_KEY_PATTERN: &str = "peer://[0-9a-f]{2,62}";
const UNKNOWN_FIELD_PATTERN: &str = "[b-ce-qs-z][a-z]{0,8}";
const REMOTE_HOST_PATTERN: &str = "[a-z]{1,12}\\.(example|test)\\.(com|org)";
const LOOPBACK_NAMES: [&str; 2] = ["localhost", "LOCALHOST"];
const UNENCRYPTED_PROBLEM_PART: &str = "is not encrypted";
const UNENCRYPTED_EXAMPLE: &str = "http://work.example.com";

fn port_strategy() -> impl Strategy<Value = String> {
    prop::option::of(1..u16::MAX).prop_map(|port| {
        port.map(|port| format!(":{port}")).unwrap_or_default()
    })
}

fn remote_host_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        REMOTE_HOST_PATTERN,
        any::<[u8; 4]>()
            .prop_map(Ipv4Addr::from)
            .prop_filter("the host is another computer", |address| {
                !address.is_loopback()
            })
            .prop_map(|address| address.to_string()),
        any::<[u8; 16]>()
            .prop_map(Ipv6Addr::from)
            .prop_filter("the host is another computer", |address| {
                !address.is_loopback()
            })
            .prop_map(|address| format!("[{address}]")),
    ]
}

fn loopback_host_strategy() -> impl Strategy<Value = String> {
    prop_oneof![
        prop::sample::select(LOOPBACK_NAMES.to_vec()).prop_map(str::to_owned),
        any::<[u8; 3]>().prop_map(|[second, third, fourth]| {
            Ipv4Addr::new(127, second, third, fourth).to_string()
        }),
        Just(format!("[{}]", Ipv6Addr::LOCALHOST)),
    ]
}

fn is_unencrypted_refusal(parsed: &Result<ServerAddress, String>) -> bool {
    parsed.as_ref().is_err_and(|problem| {
        problem.starts_with(INVALID_ADDRESS_START)
            && problem.contains(UNENCRYPTED_PROBLEM_PART)
    })
}

fn forget_courier(address: ServerAddress) -> ServerAddress {
    match address {
        ServerAddress::Peer(address) => ServerAddress::Peer(PeerAddress {
            courier_public_key: NO_COURIER,
            ..address
        }),
        ServerAddress::Web(address) => ServerAddress::Web(address),
    }
}

fn parse_describing(text: &str) -> Result<ServerAddress, String> {
    ServerAddress::parse(text).map_err(|problem| problem.to_string())
}

proptest! {
    #[test]
    fn test_parse_property_remote_http_is_refused_as_unencrypted(
        host in remote_host_strategy(),
        port in port_strategy(),
    ) {
        let text = format!("http://{host}{port}");

        let parsed = parse_describing(&text);

        prop_assert!(is_unencrypted_refusal(&parsed), "{:?}", parsed);
    }

    #[test]
    fn test_parse_property_http_to_this_computer_is_kept(
        host in loopback_host_strategy(),
        port in port_strategy(),
    ) {
        let text = format!("http://{host}{port}");

        let parsed = parse_describing(&text);

        let is_web = matches!(parsed, Ok(ServerAddress::Web(_)));
        prop_assert!(is_web, "{:?}", parsed);
    }

    #[test]
    fn test_parse_property_https_to_any_host_is_kept(
        host in remote_host_strategy(),
        port in port_strategy(),
    ) {
        let text = format!("https://{host}{port}");

        let parsed = parse_describing(&text);

        let is_web = matches!(parsed, Ok(ServerAddress::Web(_)));
        prop_assert!(is_web, "{:?}", parsed);
    }

    #[test]
    fn test_parse_property_a_rendered_address_parses_back_to_itself(
        address in server_address_strategy(),
    ) {
        let rendered = address.to_string();

        let parsed = ServerAddress::parse(&rendered);

        let parsed_text = parsed.map_err(|error| error.to_string());
        prop_assert_eq!(parsed_text, Ok(address));
    }

    #[test]
    fn test_parse_property_peer_addresses_use_their_own_scheme(
        peer_address in any_peer_address(),
    ) {
        let rendered = ServerAddress::Peer(peer_address).to_string();

        prop_assert!(rendered.starts_with(PEER_SCHEME_PREFIX), "{}", rendered);
        prop_assert!(!rendered.starts_with("http"), "{}", rendered);
    }

    #[test]
    fn test_with_direct_addresses_property_splitting_and_joining_round_trips(
        address in server_address_strategy(),
    ) {
        let bare = address.without_places();
        let joined =
            bare.clone().with_direct_addresses(address.direct_addresses());

        prop_assert!(bare.direct_addresses().is_empty());
        prop_assert_eq!(joined, forget_courier(address));
    }

    #[test]
    fn test_with_direct_addresses_property_extra_places_come_last(
        peer_address in any_peer_address(),
        extra_addresses in any_places(),
    ) {
        let address = ServerAddress::Peer(peer_address.clone());

        let extended = address.with_direct_addresses(&extra_addresses);

        let mut expected = peer_address.direct_addresses;
        expected.extend(extra_addresses);
        prop_assert_eq!(extended.direct_addresses(), expected.as_slice());
    }

    #[test]
    fn test_parse_property_foreign_schemes_give_a_defined_error(
        text in FOREIGN_SCHEME_PATTERN,
    ) {
        let parsed = ServerAddress::parse(&text);

        let problem = parsed.err().map(|error| error.to_string());
        let is_defined = problem
            .as_ref()
            .is_some_and(|text| text.starts_with(INVALID_ADDRESS_START));
        prop_assert!(is_defined, "{:?}", problem);
    }

    #[test]
    fn test_parse_property_a_short_peer_key_is_refused(
        text in SHORT_KEY_PATTERN,
    ) {
        prop_assert!(ServerAddress::parse(&text).is_err());
    }

    #[test]
    fn test_parse_property_unknown_peer_fields_are_refused(
        peer_address in any_peer_address(),
        field in UNKNOWN_FIELD_PATTERN,
    ) {
        let rendered = ServerAddress::Peer(peer_address).to_string();
        let separator = if rendered.contains('?') { '&' } else { '?' };
        let with_unknown = format!("{rendered}{separator}{field}=1");

        prop_assert!(ServerAddress::parse(&with_unknown).is_err());
    }

    #[test]
    fn test_parse_property_arbitrary_text_never_panics(
        text in "\\PC{0,120}",
    ) {
        let parsed = ServerAddress::parse(&text);

        if let Err(problem) = parsed {
            let problem_text = problem.to_string();
            prop_assert!(problem_text.starts_with(INVALID_ADDRESS_START));
        }
    }
}

#[test]
fn test_parse_property_a_web_address_loses_its_trailing_slash() {
    let parsed = ServerAddress::parse("https://server.example.org/");

    assert_eq!(
        parsed.map(|address| address.to_string()).ok(),
        Some("https://server.example.org".to_owned())
    );
}

#[test]
fn test_parse_property_an_unencrypted_refusal_names_the_address() {
    let parsed = parse_describing(UNENCRYPTED_EXAMPLE);

    let problem = parsed.err().unwrap_or_default();
    assert!(problem.contains(UNENCRYPTED_EXAMPLE), "{problem}");
    assert!(problem.contains(UNENCRYPTED_PROBLEM_PART), "{problem}");
}

#[test]
fn test_parse_property_loopback_http_keeps_its_port() {
    let parsed = ServerAddress::parse("http://127.0.0.1:8731/");

    assert_eq!(
        parsed.map(|address| address.to_string()).ok(),
        Some("http://127.0.0.1:8731".to_owned())
    );
}
