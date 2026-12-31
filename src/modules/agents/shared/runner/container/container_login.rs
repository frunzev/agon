use agon_shared::processes::CommandSpecification;

use super::container_network::{ContainerNetwork, list_network_options};
use super::container_options::{
    LOCKED_DOWN, list_hardware_covers, list_home_options, list_start_words,
};
use super::container_shells::describe_engine_command;
use super::sandbox::ContainerSettings;

const TERMINAL_RUN: [&str; 4] = ["run", "--rm", "--interactive", "--tty"];

#[must_use]
pub fn describe_container_login(
    container: &ContainerSettings,
    network: &ContainerNetwork,
    login_words: &[&str],
) -> CommandSpecification {
    let mut options = list_hardware_covers();
    if let ContainerNetwork::Gated { name, .. } = network {
        options.extend(list_home_options(name, None));
    }
    options.extend(list_network_options(network));
    let start_words = list_start_words();

    let mut arguments = TERMINAL_RUN.to_vec();
    arguments.extend(LOCKED_DOWN);
    arguments.extend(options.iter().map(String::as_str));
    arguments.push(&container.image);
    arguments.extend(start_words.iter().map(String::as_str));
    arguments.extend(login_words);
    describe_engine_command(container.engine, &arguments)
}
