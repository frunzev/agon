use std::thread;

use agon_modules::devices::NodeError;
use proptest::prelude::*;
use tempfile::TempDir;

use crate::support::folder_contents::read_folder_contents;
use crate::support::node_access_properties::access_node::open_node;
use crate::support::node_process::{NodeProcess, ProcessSetup};
use crate::support::property_failure::fail;
use crate::support::reply_and_host_properties::host_runs::quiet_configuration;
use crate::support::server_hosting_backup_properties::hosting_folder::HostingFolder;

const CLAIM_CASES: u32 = 2;
const MOST_PROCESSES: usize = 4;
const MOST_REFUSED_STARTS: usize = 3;
const MOST_NODES: usize = 3;
const MOST_ENDED_PROCESSES: usize = 3;
const START_PANICKED: &str = "the start of the process panicked";

fn start_process(data_directory: &TempDir) -> Result<NodeProcess, String> {
    let configuration = quiet_configuration(data_directory);
    NodeProcess::start(&ProcessSetup {
        configuration: &configuration,
        environment: &[],
    })
}

fn start_at_once(
    data_directory: &TempDir,
    process_count: usize,
) -> Vec<Result<NodeProcess, String>> {
    thread::scope(|scope| {
        let mut starting = Vec::new();
        for _ in 0..process_count {
            starting.push(scope.spawn(|| start_process(data_directory)));
        }

        let mut starts = Vec::new();
        for start in starting {
            let started = start.join().map_err(|_| START_PANICKED.to_owned());
            starts.push(started.flatten());
        }
        starts
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CLAIM_CASES))]

    #[test]
    fn test_take_property_only_one_process_opens_a_data_folder(
        process_count in 2..=MOST_PROCESSES,
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let expected_refusal = NodeError::DataFolderInUse.to_string();

        let starts = start_at_once(&data_directory, process_count);

        let mut opened_count = 0;
        for start in &starts {
            match start {
                Ok(_process) => opened_count += 1,
                Err(refusal) => prop_assert_eq!(refusal, &expected_refusal),
            }
        }
        prop_assert_eq!(opened_count, 1);
    }

    #[test]
    fn test_take_property_a_refused_process_changes_nothing(
        refused_starts in 1..=MOST_REFUSED_STARTS,
    ) {
        let folder = HostingFolder::create()?;
        folder.host_and_stop()?;
        let data_directory = &folder.data_directory;
        let _first_node = open_node(data_directory).map_err(fail)?;
        let files_before = read_folder_contents(data_directory.path())?;

        for _ in 0..refused_starts {
            let refusal = start_process(data_directory).err();
            let expected_refusal = NodeError::DataFolderInUse.to_string();
            prop_assert_eq!(refusal, Some(expected_refusal));
        }

        let files_after = read_folder_contents(data_directory.path())?;
        prop_assert_eq!(files_after, files_before);
    }

    #[test]
    fn test_drop_property_the_last_node_of_a_process_frees_the_folder(
        node_count in 1..=MOST_NODES,
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let mut open_nodes = Vec::new();
        for _ in 0..node_count {
            open_nodes.push(open_node(&data_directory).map_err(fail)?);
        }

        while let Some(node) = open_nodes.pop() {
            let refusal = start_process(&data_directory).err();
            let expected_refusal = NodeError::DataFolderInUse.to_string();
            prop_assert_eq!(refusal, Some(expected_refusal));
            drop(node);
        }

        let started = start_process(&data_directory);
        prop_assert!(started.is_ok(), "{started:?}");
    }

    #[test]
    fn test_take_property_an_ended_process_leaves_the_folder_free(
        were_crashes in prop::collection::vec(
            any::<bool>(),
            1..=MOST_ENDED_PROCESSES,
        ),
    ) {
        let data_directory = TempDir::new().map_err(fail)?;

        for was_crash in were_crashes {
            let process = start_process(&data_directory).map_err(fail)?;
            if was_crash {
                process.crash().map_err(fail)?;
            } else {
                process.stop().map_err(fail)?;
            }
        }

        let started = start_process(&data_directory);
        prop_assert!(started.is_ok(), "{started:?}");
    }
}
