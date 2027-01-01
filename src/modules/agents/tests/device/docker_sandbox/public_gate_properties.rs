use std::io::{Error, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::time::Duration;

use agon_modules::agents::{PublicGate, is_public_address};
use proptest::prelude::*;

use crate::support::property_failure::fail;

const GATE_CASES: u32 = 24;
const ANSWER_LIMIT: Duration = Duration::from_secs(10);
const QUIET_LIMIT: Duration = Duration::from_millis(50);
const CROWD_PAUSE: Duration = Duration::from_millis(300);
const MOST_TUNNELS: usize = 64;
const CROWD_CASES: u32 = 4;
const REFUSAL_START: &str = "HTTP/1.1 403 ";
const WEB_ADDRESS_START: &str = "http://";

fn call_gate(gate: &PublicGate) -> Result<TcpStream, Error> {
    let address = gate.address();
    TcpStream::connect(address.trim_start_matches(WEB_ADDRESS_START))
}

fn ask_gate(gate: &PublicGate, request: &str) -> Result<String, Error> {
    let mut connection = call_gate(gate)?;
    connection.set_read_timeout(Some(ANSWER_LIMIT))?;
    connection.write_all(request.as_bytes())?;
    let mut answer = String::new();
    connection.read_to_string(&mut answer)?;
    Ok(answer)
}

fn any_private_address() -> impl Strategy<Value = Ipv4Addr> {
    prop_oneof![
        any::<[u8; 3]>().prop_map(|[b, c, d]| Ipv4Addr::new(10, b, c, d)),
        any::<[u8; 3]>().prop_map(|[b, c, d]| Ipv4Addr::new(127, b, c, d)),
        any::<[u8; 3]>().prop_map(|[b, c, d]| Ipv4Addr::new(0, b, c, d)),
        (16..32_u8, any::<[u8; 2]>())
            .prop_map(|(b, [c, d])| Ipv4Addr::new(172, b, c, d)),
        any::<[u8; 2]>().prop_map(|[c, d]| Ipv4Addr::new(192, 168, c, d)),
        any::<[u8; 2]>().prop_map(|[c, d]| Ipv4Addr::new(169, 254, c, d)),
        (64..128_u8, any::<[u8; 2]>())
            .prop_map(|(b, [c, d])| Ipv4Addr::new(100, b, c, d)),
        (224..=255_u8, any::<[u8; 3]>())
            .prop_map(|(a, [b, c, d])| Ipv4Addr::new(a, b, c, d)),
    ]
}

proptest! {
    #[test]
    fn test_is_public_address_property_no_near_place_is_public(
        address in any_private_address(),
    ) {
        prop_assert!(!is_public_address(address));
    }

    #[test]
    fn test_is_public_address_property_agrees_with_the_standard_library(
        bits in any::<u32>(),
    ) {
        let address = Ipv4Addr::from_bits(bits);
        let is_near = address.is_private()
            || address.is_loopback()
            || address.is_link_local()
            || address.is_multicast()
            || address.is_broadcast()
            || address.is_documentation()
            || address.is_unspecified();

        prop_assert!(!(is_near && is_public_address(address)));
    }
}

#[test]
fn test_is_public_address_keeps_known_sites_reachable() {
    for address in [
        Ipv4Addr::new(1, 1, 1, 1),
        Ipv4Addr::new(9, 9, 9, 9),
        Ipv4Addr::new(100, 128, 0, 1),
        Ipv4Addr::new(172, 32, 0, 1),
        Ipv4Addr::new(192, 169, 0, 1),
        Ipv4Addr::new(223, 255, 255, 1),
    ] {
        assert!(is_public_address(address), "{address}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GATE_CASES))]

    #[test]
    fn test_gate_property_nothing_near_is_ever_reached(
        address in any_private_address(),
    ) {
        let gate = PublicGate::open().map_err(fail)?;
        let request =
            format!("CONNECT {address}:443 HTTP/1.1\r\nHost: a\r\n\r\n");

        let answer = ask_gate(&gate, &request).map_err(fail)?;

        prop_assert!(answer.starts_with(REFUSAL_START), "{}", answer);
    }

    #[test]
    fn test_gate_property_a_name_of_this_computer_leads_nowhere(
        name in prop_oneof![Just("localhost"), Just("LOCALHOST")],
        port in prop_oneof![Just(443_u16), 1..1024_u16],
        method in prop_oneof![Just("CONNECT"), Just("GET"), Just("POST")],
    ) {
        let service = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .map_err(fail)?;
        service.set_nonblocking(true).map_err(fail)?;
        let service_port = service.local_addr().map_err(fail)?.port();
        let gate = PublicGate::open().map_err(fail)?;

        for wanted_port in [port, service_port] {
            let request =
                format!("{method} {name}:{wanted_port} HTTP/1.1\r\n\r\n");
            let answer = ask_gate(&gate, &request).map_err(fail)?;
            prop_assert!(answer.starts_with(REFUSAL_START), "{}", answer);
        }

        std::thread::sleep(QUIET_LIMIT);
        prop_assert!(service.accept().is_err());
    }

    #[test]
    fn test_gate_property_any_other_request_is_refused(
        request_line in "[A-Za-z0-9 :/.]{0,60}",
    ) {
        let asks_for_a_site = request_line.starts_with("CONNECT ")
            && request_line.contains(":443");
        prop_assume!(!asks_for_a_site);
        let gate = PublicGate::open().map_err(fail)?;

        let answer =
            ask_gate(&gate, &format!("{request_line}\r\n\r\n"))
                .map_err(fail)?;

        prop_assert!(answer.starts_with(REFUSAL_START), "{}", answer);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CROWD_CASES))]

    #[test]
    fn test_gate_property_serves_only_so_many_at_once(
        crowd in MOST_TUNNELS..MOST_TUNNELS + 20,
    ) {
        let gate = PublicGate::open().map_err(fail)?;
        let mut silent_callers = Vec::new();
        for _caller in 0..crowd {
            silent_callers.push(call_gate(&gate).map_err(fail)?);
        }
        let mut waiting = call_gate(&gate).map_err(fail)?;
        waiting.write_all(b"GET / HTTP/1.1\r\n\r\n").map_err(fail)?;
        waiting.set_read_timeout(Some(CROWD_PAUSE)).map_err(fail)?;
        let mut answer = [0; REFUSAL_START.len()];
        prop_assert!(waiting.read_exact(&mut answer).is_err());

        drop(silent_callers);

        waiting.set_read_timeout(Some(ANSWER_LIMIT)).map_err(fail)?;
        waiting.read_exact(&mut answer).map_err(fail)?;
        prop_assert_eq!(&answer, REFUSAL_START.as_bytes());
    }
}

#[test]
fn test_gate_closes_with_its_owner() -> Result<(), Error> {
    let gate = PublicGate::open()?;
    let address = gate.address();
    drop(gate);

    let place = address.trim_start_matches(WEB_ADDRESS_START);
    let is_closed = (0..100).any(|_attempt| {
        std::thread::sleep(QUIET_LIMIT);
        TcpStream::connect(place).is_err()
    });

    assert!(is_closed);
    Ok(())
}
