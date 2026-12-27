use std::fs;
use std::net::{Ipv4Addr, TcpListener};
use std::time::{Duration, Instant};

use orchestration_node::node_configuration::NodeConfiguration;
use orchestration_node::node_runtime::NodeRuntime;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::node_leftover_properties::hosting_problem_steps::read_status_on;
use crate::node_runtime_properties::configuration_samples::INVALID_CONFIGURATION_START;
use crate::server_hosting_backup_properties::hosting_folder::HostingFolder;
use crate::server_hosting_backup_properties::runtime_steps::host_on;
use crate::support::bare_node::configure_bare_node;
use crate::support::test_device::fail;
use crate::support::waiting::wait_for;

const LIFECYCLE_CASES: u32 = 2;
const MOST_RESTARTS: usize = 4;
const PORT_LIMIT: Duration = Duration::from_secs(30);
const DROP_LIMIT: Duration = Duration::from_secs(6);
const STRAY_NAME_PATTERN: &str = "[a-z]{1,10}_[a-z]{1,10}";
const PORT_FILE_NAME: &str = "link-port.json";

fn configure_folder(data_directory: &TempDir, port: u16) -> NodeConfiguration {
    NodeConfiguration {
        app_server_port: port,
        ..configure_bare_node(data_directory.path())
    }
}

fn list_folder_names(data_directory: &TempDir) -> Result<Vec<String>, String> {
    let mut names = Vec::new();
    let entries = fs::read_dir(data_directory.path())
        .map_err(|problem| problem.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|problem| problem.to_string())?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Ok(names)
}

fn is_port_free(port: u16) -> bool {
    TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok()
}

fn becomes_free(port: u16) -> bool {
    wait_for(PORT_LIMIT, "a free port", || {
        Ok(is_port_free(port).then_some(()))
    })
    .is_ok()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LIFECYCLE_CASES))]

    #[test]
    fn test_start_property_a_stray_field_starts_nothing(
        stray_name in STRAY_NAME_PATTERN,
        stray_value in any::<u16>(),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let mut configuration = json!({
            "data_directory": data_directory.path(),
            "machine_identity": { "named": data_directory.path() },
            "identity_store": "file",
            "link_network": "this_computer",
        });
        configuration[&stray_name] = json!(stray_value);

        let started = NodeConfiguration::from_json(&configuration.to_string())
            .and_then(|choices| {
                NodeRuntime::start_on_hardware(&choices, None)
            });

        let problem = started.err().map(|problem| problem.to_string());
        let problem = problem.unwrap_or_default();
        prop_assert!(
            problem.starts_with(INVALID_CONFIGURATION_START),
            "{}",
            problem
        );
        prop_assert!(problem.contains(&stray_name), "{}", problem);
        prop_assert_eq!(list_folder_names(&data_directory), Ok(Vec::new()));
    }

    #[test]
    fn test_start_property_restarts_keep_the_device_and_free_the_port(
        restart_count in 1..=MOST_RESTARTS,
    ) {
        let folder = HostingFolder::create()?;
        let first_status = folder.host_and_stop()?;
        let port = folder.port;

        for _ in 0..restart_count {
            prop_assert!(becomes_free(port), "port {} is still taken", port);
            let status = folder.restart_and_read_status()?;
            prop_assert_eq!(&status["device_id"], &first_status["device_id"]);
            prop_assert_eq!(&status["hosting_problem"], &Value::Null);
            prop_assert!(status["hosted_server_address"].is_string());
        }
        prop_assert!(becomes_free(port), "port {} is still taken", port);
    }

    #[test]
    fn test_start_configured_property_agrees_with_starting_from_json(
        is_configured_first in any::<bool>(),
    ) {
        let folder = HostingFolder::create()?;
        let configuration =
            configure_folder(&folder.data_directory, folder.port);

        let first = if is_configured_first {
            NodeRuntime::start_on_hardware(&configuration, None).map_err(fail)?
        } else {
            folder.start()?
        };
        let first_status = read_status_on(&first).map_err(fail)?;
        drop(first);
        let second = if is_configured_first {
            folder.start()?
        } else {
            NodeRuntime::start_on_hardware(&configuration, None).map_err(fail)?
        };
        let second_status = read_status_on(&second).map_err(fail)?;

        prop_assert_eq!(&first_status["device_id"], &Value::Null);
        prop_assert_eq!(&first_status["account"], &Value::Null);
        prop_assert!(first_status["peer"].is_object(), "{}", first_status);
        prop_assert_eq!(&second_status["device_id"], &Value::Null);
        prop_assert!(second_status["peer"].is_object(), "{}", second_status);
    }

    #[test]
    fn test_start_configured_property_refuses_a_file_as_the_data_folder(
        file_text in "\\PC{0,20}",
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let file_path = data_directory.path().join("not-a-folder");
        fs::write(&file_path, &file_text).map_err(fail)?;
        let mut configuration = configure_folder(&data_directory, 0);
        configuration.data_directory = file_path.clone();

        let started = NodeRuntime::start_on_hardware(&configuration, None);

        prop_assert!(started.is_err());
        let kept_text = fs::read_to_string(&file_path).map_err(fail)?;
        prop_assert_eq!(kept_text, file_text);
    }

    #[test]
    fn test_start_configured_property_refuses_a_port_it_cannot_keep(
        folder_name in "[a-z]{1,10}",
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let port_path = data_directory.path().join(PORT_FILE_NAME);
        fs::create_dir_all(port_path.join(folder_name)).map_err(fail)?;
        let configuration = configure_folder(&data_directory, 0);

        let refused = NodeRuntime::start_on_hardware(&configuration, None);
        fs::remove_dir_all(&port_path).map_err(fail)?;
        let started = NodeRuntime::start_on_hardware(&configuration, None);

        prop_assert!(refused.is_err(), "{:?}", refused);
        prop_assert!(started.is_ok(), "{:?}", started);
    }

    #[test]
    fn test_start_configured_property_starts_again_after_each_stop(
        restart_count in 1..=MOST_RESTARTS,
    ) {
        let folder = HostingFolder::create()?;
        let configuration =
            configure_folder(&folder.data_directory, folder.port);

        let mut device_ids = Vec::new();
        for _ in 0..restart_count {
            let runtime = NodeRuntime::start_on_hardware(&configuration, None)
                .map_err(fail)?;
            let status = read_status_on(&runtime).map_err(fail)?;
            device_ids.push(status["device_id"].clone());
        }

        for device_id in &device_ids {
            prop_assert_eq!(device_id, &Value::Null);
        }
        let names = list_folder_names(&folder.data_directory).map_err(fail)?;
        prop_assert!(!names.is_empty());
    }

    #[test]
    fn test_node_runtime_drop_property_frees_the_hosted_port(
        is_hosting in any::<bool>(),
    ) {
        let folder = HostingFolder::create()?;
        let port = folder.port;
        let runtime = folder.start()?;
        if is_hosting {
            host_on(&runtime).map_err(fail)?;
            prop_assert!(!is_port_free(port));
        }

        drop(runtime);

        prop_assert!(becomes_free(port), "port {} is still taken", port);
    }

    #[test]
    fn test_node_runtime_drop_property_finishes_within_the_close_limit(
        is_hosting in any::<bool>(),
    ) {
        let folder = HostingFolder::create()?;
        let runtime = folder.start()?;
        if is_hosting {
            host_on(&runtime).map_err(fail)?;
        }

        let stopping_started = Instant::now();
        drop(runtime);
        let stopping_time = stopping_started.elapsed();

        prop_assert!(stopping_time < DROP_LIMIT, "{:?}", stopping_time);
    }
}
