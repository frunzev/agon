use std::net::SocketAddr;

use super::proxy_variables::describe_proxy_variables;
use super::run_network_commands::describe_run_label;

const NETWORK_OPTION: &str = "--network";
const NO_NETWORK: &str = "none";
const LABEL_OPTION: &str = "--label";
const NAME_SERVER_OPTION: &str = "--dns";
const SILENT_NAME_SERVER: &str = "127.0.0.1";
const SEARCHED_DOMAIN_OPTION: &str = "--dns-search";
const NO_SEARCHED_DOMAIN: &str = ".";
const ENVIRONMENT_OPTION: &str = "--env";
const UNPROXIED_HOSTS_VARIABLES: [&str; 2] = ["NO_PROXY", "no_proxy"];
const CONTAINER_ITSELF: &str = "localhost,127.0.0.1,::1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContainerNetwork {
    Closed,
    Gated { name: String, gate: SocketAddr },
}

#[must_use]
pub fn list_network_options(network: &ContainerNetwork) -> Vec<String> {
    let ContainerNetwork::Gated { name, gate } = network else {
        return vec![NETWORK_OPTION.to_owned(), NO_NETWORK.to_owned()];
    };

    let mut options = vec![
        NETWORK_OPTION.to_owned(),
        name.clone(),
        LABEL_OPTION.to_owned(),
        describe_run_label(name),
        NAME_SERVER_OPTION.to_owned(),
        SILENT_NAME_SERVER.to_owned(),
        SEARCHED_DOMAIN_OPTION.to_owned(),
        NO_SEARCHED_DOMAIN.to_owned(),
    ];
    let mut variables = describe_proxy_variables(*gate);
    for variable in UNPROXIED_HOSTS_VARIABLES {
        variables.insert(variable.to_owned(), CONTAINER_ITSELF.to_owned());
    }
    for (variable, setting) in variables {
        options.push(ENVIRONMENT_OPTION.to_owned());
        options.push(format!("{variable}={setting}"));
    }
    options
}
