use std::net::IpAddr;
use std::slice::from_ref;
use std::time::Duration;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::visitor_secret::derive_visitor_secret;
use orchestration_security::pairing::PairingCode;
use proptest::prelude::*;
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::town::{Machine, any_own_ip, build_runtime, hear_echo};

const VISITOR_CASES: u32 = 4;
const PATIENCE: Duration = Duration::from_secs(1);
const MESSAGE: &[u8] = b"may I join";

fn any_code() -> impl Strategy<Value = PairingCode> {
    "[0-9A-HJKMNP-TV-Z]{10}"
        .prop_filter_map("a code", |symbols| PairingCode::parse(&symbols).ok())
}

fn show_code(
    code: &PairingCode,
    home_secret: &EndpointSecret,
    ip: IpAddr,
) -> Result<Machine, PeerError> {
    let home = Machine::open(home_secret, ip)?;
    home.start_echoing();
    let shown = derive_visitor_secret(code, &home.address);
    let visitor_keys = EndpointKeys::from_secret(&shown);
    home.endpoint
        .know_only(&[visitor_keys.address_at(Vec::new())])?;
    Ok(home)
}

fn type_code(
    code: &PairingCode,
    home: &Machine,
    ip: IpAddr,
) -> Result<Machine, PeerError> {
    let typed = derive_visitor_secret(code, &home.address);
    let visitor = Machine::open(&typed, ip)?;
    visitor.endpoint.know_only(from_ref(&home.address))?;
    Ok(visitor)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(VISITOR_CASES))]

    #[test]
    fn test_connect_property_whoever_knows_the_code_is_let_in(
        home_secret in any_secret(),
        code in any_code(),
        ip in any_own_ip(),
    ) {
        let echo = build_runtime()?.block_on(async {
            let home = show_code(&code, &home_secret, ip)?;
            let visitor = type_code(&code, &home, ip)?;
            let link = visitor.dial(&home.address).await?;
            hear_echo(&link, MESSAGE).await
        })?;

        prop_assert_eq!(echo, MESSAGE);
    }

    #[test]
    fn test_connect_property_a_wrong_code_hears_nothing(
        home_secret in any_secret(),
        code in any_code(),
        guessed_code in any_code(),
        ip in any_own_ip(),
    ) {
        prop_assume!(code != guessed_code);

        let outcome = build_runtime()?.block_on(async {
            let home = show_code(&code, &home_secret, ip)?;
            let visitor = type_code(&guessed_code, &home, ip)?;
            Ok::<_, PeerError>(visitor.dial_in_vain(&home.address).await)
        })?;

        prop_assert!(matches!(outcome, Err(PeerError::Unreachable)));
    }

    #[test]
    fn test_know_only_property_a_used_code_ends_the_visit(
        home_secret in any_secret(),
        device_secret in any_secret(),
        code in any_code(),
        ip in any_own_ip(),
    ) {
        let (is_cut_off, echo) = build_runtime()?.block_on(async {
            let home = show_code(&code, &home_secret, ip)?;
            let visitor = type_code(&code, &home, ip)?;
            let visit = visitor.dial(&home.address).await?;
            hear_echo(&visit, MESSAGE).await?;

            let device =
                Machine::open_behind(visitor.front_door, &device_secret)?;
            home.endpoint.know_only(from_ref(&device.address))?;
            let talk = timeout(PATIENCE, hear_echo(&visit, MESSAGE)).await;
            let is_cut_off = !matches!(talk, Ok(Ok(_)));

            device.endpoint.know_only(from_ref(&home.address))?;
            let link = device.dial(&home.address).await?;
            Ok::<_, PeerError>((is_cut_off, hear_echo(&link, MESSAGE).await?))
        })?;

        prop_assert!(is_cut_off);
        prop_assert_eq!(echo, MESSAGE);
    }
}
