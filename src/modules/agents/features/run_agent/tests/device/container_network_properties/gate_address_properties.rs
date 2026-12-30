use std::net::{Ipv4Addr, Ipv6Addr};

use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::run_agent::device::container_network_properties::gate_process::{
    AddressesByName, GateProcess, to_case_error,
};

const GATE_CASES: u32 = 12;
const ALLOWED_HOST: &str = "allowed.example";
const REQUEST: &[u8] = b"CONNECT allowed.example:443 HTTP/1.1\r\n\r\n";
const ANSWERING_ADDRESS: &str = "203.0.113.10";
const GATE_ADDRESS: &str = "127.0.0.1";
const OPENED_START: &[u8] = b"HTTP/1.1 200 ";
const UNREACHABLE_START: &[u8] = b"HTTP/1.1 502 ";
const PRIVATE_RANGES: [([u8; 4], u32); 10] = [
    ([0, 0, 0, 0], 8),
    ([10, 0, 0, 0], 8),
    ([100, 64, 0, 0], 10),
    ([127, 0, 0, 0], 8),
    ([169, 254, 0, 0], 16),
    ([172, 16, 0, 0], 12),
    ([192, 0, 0, 0], 24),
    ([192, 168, 0, 0], 16),
    ([198, 18, 0, 0], 15),
    ([224, 0, 0, 0], 3),
];

#[derive(Clone, Debug)]
struct KnownAddress {
    text: String,
    is_public: bool,
}

fn any_private_address() -> impl Strategy<Value = KnownAddress> {
    let range = select(PRIVATE_RANGES.to_vec());
    let private = (range, any::<u32>()).prop_map(
        |((first_address, prefix_length), host_bits)| {
            let first_address = u32::from_be_bytes(first_address);
            let host_bits = host_bits >> prefix_length;
            Ipv4Addr::from(first_address | host_bits)
        },
    );
    let mapped = private.clone().prop_map(|private| KnownAddress {
        text: private.to_ipv6_mapped().to_string(),
        is_public: false,
    });
    let plain = private.prop_map(|private| KnownAddress {
        text: private.to_string(),
        is_public: false,
    });
    let longer = any::<u128>().prop_map(|bits| KnownAddress {
        text: Ipv6Addr::from(bits).to_string(),
        is_public: false,
    });
    let the_gate_itself = Just(KnownAddress {
        text: GATE_ADDRESS.to_owned(),
        is_public: false,
    });
    prop_oneof![3 => plain, 1 => mapped, 1 => longer, 1 => the_gate_itself]
}

fn any_public_address() -> impl Strategy<Value = KnownAddress> {
    let silent = any::<u8>().prop_map(|last| format!("198.51.100.{last}"));
    let answering = Just(ANSWERING_ADDRESS.to_owned());
    prop_oneof![silent, answering].prop_map(|text| KnownAddress {
        text,
        is_public: true,
    })
}

fn expect_visits(addresses: &[KnownAddress]) -> Vec<String> {
    let mut visits = vec![ALLOWED_HOST.to_owned()];
    for address in addresses {
        if address.is_public {
            visits.push(format!("{}:443", address.text));
        }
        if address.text == ANSWERING_ADDRESS {
            break;
        }
    }
    visits
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GATE_CASES))]

    #[test]
    fn test_find_public_addresses_property_private_ones_are_never_tried(
        addresses in vec(
            prop_oneof![any_private_address(), any_public_address()],
            0..8,
        ),
    ) {
        let mut texts = Vec::new();
        for address in &addresses {
            texts.push(address.text.clone());
        }
        let answers = texts.iter().any(|text| text == ANSWERING_ADDRESS);
        let names = AddressesByName::from([(ALLOWED_HOST.to_owned(), texts)]);
        let gate = GateProcess::start(&[ALLOWED_HOST.to_owned()], &names)
            .map_err(to_case_error)?;

        let answer = gate.exchange(REQUEST)?;

        let expected_start =
            if answers { OPENED_START } else { UNREACHABLE_START };
        prop_assert!(answer.starts_with(expected_start));
        prop_assert_eq!(gate.list_visits()?, expect_visits(&addresses));
    }

    #[test]
    fn test_find_public_addresses_property_allowed_private_literals_stay_shut(
        private in any_private_address(),
        is_bracketed in any::<bool>(),
    ) {
        let literal = if is_bracketed {
            format!("[{}]", private.text)
        } else {
            private.text
        };
        let allowed_hosts = [literal.clone()];
        let gate = GateProcess::start(&allowed_hosts, &AddressesByName::new())
            .map_err(to_case_error)?;

        let request = format!("CONNECT {literal}:443 HTTP/1.1\r\n\r\n");
        let answer = gate.exchange(request.as_bytes())?;

        prop_assert!(!answer.starts_with(OPENED_START));
        prop_assert_eq!(gate.list_visits()?, allowed_hosts);
    }
}
