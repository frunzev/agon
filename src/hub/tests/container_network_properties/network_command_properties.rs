use orchestration_hub::container_network::{
    ContainerNetwork, list_network_options,
};
use orchestration_hub::run_network_commands::{
    describe_container_removal, describe_gate_connection, describe_gate_start,
    describe_network_creations, describe_network_removal,
    describe_network_search, describe_run_search,
};
use orchestration_hub::sandbox::ContainerEngine;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::sandbox_support::{any_engine, any_folder, any_settings};

const NETWORK_PATTERN: &str = "[a-z][a-z0-9-]{0,29}";
const HOST_PATTERN: &str = "-{0,2}[a-z0-9][a-z0-9.-]{0,19}";
const LEAKING_OPTIONS: [&str; 6] = [
    "--env",
    "--env-file",
    "--mount",
    "--privileged",
    "--volume",
    "--publish",
];

fn read_option<'options>(
    arguments: &'options [String],
    wanted: &str,
) -> Option<&'options str> {
    let position = arguments.iter().position(|option| option == wanted)?;
    arguments.get(position + 1).map(String::as_str)
}

fn read_filtered_label(arguments: &[String]) -> Option<&str> {
    read_option(arguments, "--filter")?.strip_prefix("label=")
}

proptest! {
    #[test]
    fn test_describe_network_creations_property_every_network_is_internal(
        (engine, program) in any_engine(),
        network in NETWORK_PATTERN,
        runner_data in any_folder(),
    ) {
        let creations =
            describe_network_creations(engine, &network, &runner_data);

        let strictest = creations[0].arguments.concat();
        let expected_closing = match engine {
            ContainerEngine::Docker => "gateway_mode_ipv4=isolated",
            ContainerEngine::Podman => "--disable-dns",
        };
        prop_assert!(strictest.contains(expected_closing));
        for creation in creations {
            prop_assert_eq!(&creation.program, program);
            prop_assert_eq!(&creation.arguments[..2], ["network", "create"]);
            let is_internal =
                creation.arguments.contains(&"--internal".to_owned());
            prop_assert!(is_internal);
            prop_assert_eq!(creation.arguments.last(), Some(&network));
        }
    }

    #[test]
    fn test_describe_gate_start_property_the_gate_has_no_rights_or_secrets(
        (container, program) in any_settings(),
        network in NETWORK_PATTERN,
        allowed_hosts in vec(HOST_PATTERN, 0..4),
    ) {
        let start = describe_gate_start(&container, &network, &allowed_hosts);

        let program_length = allowed_hosts.len() + 4;
        let image_position = start.arguments.len() - program_length;
        let (options, program_part) = start.arguments.split_at(image_position);
        prop_assert_eq!(&start.program, program);
        prop_assert_eq!(&options[0], "run");
        prop_assert!(options.contains(&"--rm".to_owned()));
        prop_assert!(options.contains(&"--read-only".to_owned()));
        prop_assert_eq!(read_option(options, "--cap-drop"), Some("ALL"));
        prop_assert_eq!(
            read_option(options, "--security-opt"),
            Some("no-new-privileges")
        );
        prop_assert_eq!(read_option(options, "--network"), Some(&*network));
        for leaking_option in LEAKING_OPTIONS {
            prop_assert!(!options.contains(&leaking_option.to_owned()));
        }
        prop_assert!(start.environment.is_empty());
        prop_assert_eq!(&program_part[0], &container.image);
        prop_assert_eq!(&program_part[1], "-e");
        prop_assert_eq!(&program_part[3], "--");
        prop_assert_eq!(&program_part[4..], allowed_hosts);
    }

    #[test]
    fn test_describe_gate_connection_property_only_the_gate_gets_outside(
        (container, _program) in any_settings(),
        network in NETWORK_PATTERN,
    ) {
        let start = describe_gate_start(&container, &network, &[]);

        let connection = describe_gate_connection(container.engine, &network);

        let gate_name = read_option(&start.arguments, "--name");
        let connected = connection.arguments.last().map(String::as_str);
        let outside = match container.engine {
            ContainerEngine::Docker => "bridge",
            ContainerEngine::Podman => "podman",
        };
        prop_assert_eq!(connected, gate_name);
        prop_assert_eq!(&connection.arguments[2], outside);
    }

    #[test]
    fn test_describe_run_search_property_finds_the_gate_and_its_agents(
        (container, _program) in any_settings(),
        network in NETWORK_PATTERN,
        gate in any::<([u8; 4], u16)>(),
    ) {
        let start = describe_gate_start(&container, &network, &[]);
        let agent_options = list_network_options(&ContainerNetwork::Gated {
            name: network.clone(),
            gate: gate.into(),
        });

        let search = describe_run_search(container.engine, &network);

        let label = read_filtered_label(&search.arguments);
        prop_assert!(label.is_some_and(|label| label.ends_with(&network)));
        prop_assert!(search.arguments.contains(&"--all".to_owned()));
        prop_assert_eq!(read_option(&start.arguments, "--label"), label);
        prop_assert_eq!(read_option(&agent_options, "--label"), label);
    }

    #[test]
    fn test_describe_container_removal_property_names_only_what_was_found(
        (engine, program) in any_engine(),
        containers in vec("[0-9a-f]{12}", 1..4),
    ) {
        let found: Vec<&str> = containers.iter().map(String::as_str).collect();

        let removal = describe_container_removal(engine, &found);

        prop_assert_eq!(&removal.program, program);
        prop_assert_eq!(&removal.arguments[..2], ["rm", "--force"]);
        prop_assert_eq!(&removal.arguments[2..], containers);
    }

    #[test]
    fn test_describe_network_removal_property_names_only_the_network(
        (engine, program) in any_engine(),
        network in NETWORK_PATTERN,
    ) {
        let removal = describe_network_removal(engine, &network);

        prop_assert_eq!(&removal.program, program);
        prop_assert_eq!(removal.arguments, ["network", "rm", &network]);
    }

    #[test]
    fn test_describe_network_search_property_finds_networks_of_one_runner(
        (engine, _program) in any_engine(),
        network in NETWORK_PATTERN,
        runner_data in any_folder(),
        other_runner in any_folder().prop_map(|folder| folder.join("other")),
    ) {
        let creations =
            describe_network_creations(engine, &network, &runner_data);

        let search = describe_network_search(engine, &runner_data);
        let other_search = describe_network_search(engine, &other_runner);

        let label = read_filtered_label(&search.arguments);
        for creation in &creations {
            let network_label = read_option(&creation.arguments, "--label");
            prop_assert_eq!(network_label, label);
        }
        prop_assert_ne!(read_filtered_label(&other_search.arguments), label);
    }
}
