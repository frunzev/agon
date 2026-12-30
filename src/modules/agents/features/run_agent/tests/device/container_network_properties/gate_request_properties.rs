use agon_modules::agents::find_allowed_host;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::{Index, select};

use crate::run_agent::device::container_network_properties::gate_process::{
    AddressesByName, GateProcess, to_case_error,
};

const GATE_CASES: u32 = 12;
const HOST_PATTERN: &str = "[a-zA-Z0-9]{1,8}(\\.[a-zA-Z0-9-]{1,8}){0,2}";
const METHODS: [&str; 6] =
    ["CONNECT", "CONNECT", "CONNECT", "connect", "GET", "POST"];
const PORTS: [&str; 6] = ["443", "443", "443", "80", "0443", "4430"];
const HEAD_END: &str = " HTTP/1.1\r\nHost: any\r\n\r\n";
const TUNNEL_OPENED: &[u8] = b"HTTP/1.1 200 Connection Established\r\n\r\n";
const ALLOWED_HOST: &str = "allowed.example";
const ALLOWED_HEAD: &str = "CONNECT allowed.example:443 HTTP/1.1\r\n\r\n";
const OVERSIZED_LENGTH: usize = 20_000;
const SITE_VISIT: &str = "203.0.113.10:443";

#[derive(Clone, Debug)]
struct SiteRequest {
    method: &'static str,
    allowed_position: Index,
    other_host: Option<String>,
    is_shouted: bool,
    port: &'static str,
}

impl SiteRequest {
    fn describe_line(&self, allowed_hosts: &[String]) -> String {
        let host = match &self.other_host {
            Some(other_host) => other_host,
            None => self.allowed_position.get(allowed_hosts),
        };
        let host = if self.is_shouted {
            host.to_ascii_uppercase()
        } else {
            host.clone()
        };
        format!("{} {host}:{}", self.method, self.port)
    }
}

fn any_site_request() -> impl Strategy<Value = SiteRequest> {
    let parts = (
        select(METHODS.to_vec()),
        any::<Index>(),
        proptest::option::weighted(0.3, HOST_PATTERN),
        any::<bool>(),
        select(PORTS.to_vec()),
    );
    parts.prop_map(
        |(method, allowed_position, other_host, is_shouted, port)| {
            SiteRequest {
                method,
                allowed_position,
                other_host,
                is_shouted,
                port,
            }
        },
    )
}

fn any_broken_request() -> impl Strategy<Value = Vec<u8>> {
    let cut_head = (1..ALLOWED_HEAD.len())
        .prop_map(|length| ALLOWED_HEAD.as_bytes()[..length].to_vec());
    let oversized_head = Just(format!(
        "CONNECT {ALLOWED_HOST}:443 HTTP/1.1\r\nLong: {}\r\n\r\n",
        "a".repeat(OVERSIZED_LENGTH)
    ))
    .prop_map(String::into_bytes);
    prop_oneof![vec(any::<u8>(), 0..200), cut_head, oversized_head]
}

fn start_gate_for_allowed_host() -> Result<GateProcess, TestCaseError> {
    let allowed_hosts = [ALLOWED_HOST.to_owned()];
    GateProcess::start(&allowed_hosts, &AddressesByName::new())
        .map_err(to_case_error)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GATE_CASES))]

    #[test]
    fn test_find_allowed_host_property_the_gate_decides_like_the_local_proxy(
        allowed_hosts in vec(HOST_PATTERN, 1..4),
        requests in vec(any_site_request(), 1..10),
    ) {
        let gate = GateProcess::start(&allowed_hosts, &AddressesByName::new())
            .map_err(to_case_error)?;
        let mut expected_visits = Vec::new();

        for request in requests {
            let line = request.describe_line(&allowed_hosts);
            let head = format!("{line}{HEAD_END}");
            let answer = gate.exchange(head.as_bytes())?;

            let allowed_host = find_allowed_host(&line, &allowed_hosts);
            let is_allowed = allowed_host.is_some();
            prop_assert_eq!(answer == TUNNEL_OPENED, is_allowed, "{}", line);
            if let Some(host) = allowed_host {
                expected_visits.push(host.to_lowercase());
                expected_visits.push(SITE_VISIT.to_owned());
            }
        }

        let visits = gate.list_visits()?.join(" ").to_lowercase();
        prop_assert_eq!(visits, expected_visits.join(" "));
    }

    #[test]
    fn test_open_tunnel_property_data_passes_unchanged(
        sent in vec(any::<u8>(), 0..20_000),
    ) {
        let gate = start_gate_for_allowed_host()?;

        let request = [ALLOWED_HEAD.as_bytes(), &sent].concat();
        let answer = gate.exchange(&request)?;

        prop_assert!(answer == [TUNNEL_OPENED, &sent].concat());
    }

    #[test]
    fn test_open_tunnel_property_broken_requests_open_nothing(
        broken_requests in vec(any_broken_request(), 1..10),
    ) {
        let gate = start_gate_for_allowed_host()?;

        for broken_request in broken_requests {
            let answer = gate.exchange(&broken_request).unwrap_or_default();
            prop_assert!(!answer.starts_with(TUNNEL_OPENED));
        }

        prop_assert!(gate.list_visits()?.is_empty());
        let answer = gate.exchange(ALLOWED_HEAD.as_bytes())?;
        prop_assert_eq!(answer, TUNNEL_OPENED);
    }
}
