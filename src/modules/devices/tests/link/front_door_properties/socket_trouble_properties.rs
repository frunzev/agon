use std::io::ErrorKind;
use std::net::IpAddr;
use std::sync::Mutex;

use agon_modules::devices::{EndpointSecret, PeerError};
use proptest::prelude::*;

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::town::{
    any_own_ip, build_runtime, hear_echo,
};
use crate::link::front_door_properties::troubled_socket::{
    Troubles, open_troubled_pair,
};

const TROUBLE_CASES: u32 = 6;
const MESSAGE: &[u8] = b"after the trouble";

pub fn any_failure() -> impl Strategy<Value = ErrorKind> {
    prop_oneof![
        Just(ErrorKind::BrokenPipe),
        Just(ErrorKind::NetworkDown),
        Just(ErrorKind::NotConnected),
        Just(ErrorKind::PermissionDenied),
    ]
}

async fn call_troubled(
    secrets: &[EndpointSecret; 2],
    ip: IpAddr,
    troubles: Troubles,
) -> Result<Option<PeerError>, PeerError> {
    let (troubled_machine, friend) =
        open_troubled_pair(secrets, ip, troubles)?;
    tokio::select! {
        guest = troubled_machine.endpoint.accept() => Ok(guest.err()),
        _ = friend.dial(&troubled_machine.address) => Ok(None),
    }
}

fn has_accepting_ended(
    secrets: &[EndpointSecret; 2],
    ip: IpAddr,
    troubles: Troubles,
) -> Result<bool, TestCaseError> {
    let problem =
        build_runtime()?.block_on(call_troubled(secrets, ip, troubles))?;
    Ok(matches!(problem, Some(PeerError::EndpointClosed)))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TROUBLE_CASES))]

    #[test]
    fn test_connect_property_a_passing_trouble_only_delays_a_link(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
        busy_count in 1_usize..3,
        reset_count in 1_usize..4,
    ) {
        let echo = build_runtime()?.block_on(async {
            let troubles = Troubles {
                sending: Mutex::new(vec![ErrorKind::WouldBlock; busy_count]),
                receiving: Mutex::new(vec![
                    ErrorKind::ConnectionReset;
                    reset_count
                ]),
            };
            let (troubled_machine, friend) =
                open_troubled_pair(&secrets, ip, troubles)?;
            friend.start_echoing();
            let link = troubled_machine.dial(&friend.address).await?;
            hear_echo(&link, MESSAGE).await
        })?;

        prop_assert_eq!(echo, MESSAGE);
    }

    #[test]
    fn test_accept_property_it_ends_when_the_socket_hears_no_more(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
        failure in any_failure(),
    ) {
        let troubles = Troubles {
            receiving: Mutex::new(vec![failure]),
            ..Troubles::default()
        };

        prop_assert!(has_accepting_ended(&secrets, ip, troubles)?);
    }

    #[test]
    fn test_accept_property_it_ends_when_the_socket_sends_no_more(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
        failure in any_failure(),
    ) {
        let troubles = Troubles {
            sending: Mutex::new(vec![failure]),
            ..Troubles::default()
        };

        prop_assert!(has_accepting_ended(&secrets, ip, troubles)?);
    }
}
