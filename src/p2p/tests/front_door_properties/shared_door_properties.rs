use std::net::UdpSocket;
use std::time::Duration;

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::front_door::FrontDoor;
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::own_machine::inside_own_machine;
use crate::town::{ANY_PORT, Machine, any_own_ip, build_runtime};

const SHARING_CASES: u32 = 8;
const SEARCHING_TIME: Duration = Duration::from_millis(300);
const LONGEST_DATAGRAM: usize = 2048;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SHARING_CASES))]

    #[test]
    fn test_find_known_devices_property_every_endpoint_searches_its_own(
        own_secrets in [any_secret(), any_secret()],
        absent_secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
    ) {
        prop_assume!(own_secrets[0] != own_secrets[1]);
        let mut absent_devices = Vec::new();
        let mut waiting_sockets = Vec::new();
        for absent_secret in &absent_secrets {
            let socket = UdpSocket::bind((ip.to_canonical(), ANY_PORT))?;
            socket.set_nonblocking(true)?;
            absent_devices.push(
                EndpointKeys::from_secret(absent_secret)
                    .address_at(vec![socket.local_addr()?]),
            );
            waiting_sockets.push(socket);
        }

        build_runtime()?.block_on(async {
            let first = Machine::open(&own_secrets[0], ip)?;
            let front_door = first.front_door.clone();
            let second =
                Machine::open_behind(front_door.clone(), &own_secrets[1])?;
            first.endpoint.know_only(&absent_devices[..1])?;
            second.endpoint.know_only(&absent_devices[1..])?;
            let searching = front_door.find_known_devices();
            let _is_ended = timeout(SEARCHING_TIME, searching).await;
            Ok::<_, PeerError>(())
        })?;

        for socket in &waiting_sockets {
            prop_assert!(socket.recv(&mut [0; LONGEST_DATAGRAM]).is_ok());
        }
    }

    #[test]
    fn test_open_property_one_secret_never_waits_twice_for_links(
        secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let runtime = build_runtime()?;
        let _inside_runtime = runtime.enter();
        let front_door = FrontDoor::open(ip, &[], inside_own_machine())?;
        let _first = PeerEndpoint::open(&front_door, &secret)?;

        let second = PeerEndpoint::open(&front_door, &secret);

        prop_assert!(matches!(second, Err(PeerError::KeyInUse)));
    }
}
