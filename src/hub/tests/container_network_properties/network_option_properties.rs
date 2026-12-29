use std::net::SocketAddr;

use orchestration_hub::container_network::{
    ContainerNetwork, list_network_options,
};
use orchestration_hub::proxy_variables::describe_proxy_variables;
use proptest::prelude::*;

use crate::sandbox_support::any_network;

const PROXY_VARIABLES: [&str; 6] = [
    "ALL_PROXY",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "all_proxy",
    "http_proxy",
    "https_proxy",
];
const PROXY_SCHEME: &str = "http://";

fn list_values_of(options: &[String], wanted: &str) -> Vec<String> {
    let mut values = Vec::new();
    let (option_pairs, _unpaired) = options.as_chunks::<2>();
    for [option, value] in option_pairs {
        if option == wanted {
            values.push(value.clone());
        }
    }
    values
}

proptest! {
    #[test]
    fn test_describe_proxy_variables_property_programs_read_the_proxy_back(
        address in any::<([u8; 4], u16)>().prop_map(SocketAddr::from),
    ) {
        let variables = describe_proxy_variables(address);

        let names: Vec<&str> = variables.keys().map(String::as_str).collect();
        prop_assert_eq!(names, PROXY_VARIABLES);
        let expected = format!("{PROXY_SCHEME}{address}");
        for shown in variables.values() {
            prop_assert_eq!(shown, &expected);
        }
    }

    #[test]
    fn test_list_network_options_property_joins_no_network_but_the_gated_one(
        network in any_network(),
    ) {
        let options = list_network_options(&network);

        let joined = list_values_of(&options, "--network");
        let expected = match &network {
            ContainerNetwork::Closed => "none",
            ContainerNetwork::Gated { name, .. } => name,
        };
        prop_assert_eq!(joined, [expected]);
    }

    #[test]
    fn test_list_network_options_property_only_the_gate_leads_outside(
        network in any_network(),
    ) {
        let options = list_network_options(&network);
        let ContainerNetwork::Gated { gate, .. } = network else {
            prop_assert_eq!(options.len(), 2);
            return Ok(());
        };

        let name_servers = list_values_of(&options, "--dns");
        let mut assignments = list_values_of(&options, "--env");
        for (name, value) in describe_proxy_variables(gate) {
            let assignment = format!("{name}={value}");
            prop_assert!(assignments.contains(&assignment));
            assignments.retain(|shown| *shown != assignment);
        }
        prop_assert_eq!(name_servers, ["127.0.0.1"]);
        for unproxied in assignments {
            let hosts = unproxied.to_lowercase();
            prop_assert_eq!(hosts, "no_proxy=localhost,127.0.0.1,::1");
        }
    }
}
