use std::fs;
use std::path::PathBuf;

use orchestration_core::identifiers::AttachedFileId;
use orchestration_runner::runner_server::RunnerServer;
use orchestration_security::attached_file_ids::derive_attached_file_id;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::folder_checks::prepared_or_panic;
use crate::support::property_failure::fail;
use crate::support::runner_access::{
    ClaimedRun, claim_started_task, started_task_command,
};
use crate::support::test_device::describe;

const SWAP_CASES: u32 = 2;
const FILE_NAME: &str = "notes.txt";
const STORED_FILES_FOLDER: &str = "attached-files";

fn any_file() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 0..300)
}

fn start_claimed_run() -> Result<ClaimedRun, String> {
    let prepared = prepared_or_panic();
    let task = started_task_command(&prepared, "plan");
    claim_started_task(prepared, &task)
}

fn attach(
    claimed: &ClaimedRun,
    contents: &[u8],
) -> Result<AttachedFileId, String> {
    let folder = tempfile::tempdir().map_err(describe)?;
    let path = folder.path().join(FILE_NAME);
    fs::write(&path, contents).map_err(describe)?;
    let file = claimed.prepared.device.run(&json!({
        "command": "attach_file",
        "workspace_id": claimed.prepared.workspace_id,
        "path": path,
    }))?;
    serde_json::from_value(file["id"].clone()).map_err(describe)
}

fn locate_stored_file(
    claimed: &ClaimedRun,
    file_id: AttachedFileId,
) -> PathBuf {
    let prepared = &claimed.prepared;
    let stored_files = prepared.server.data_folder().join(STORED_FILES_FOLDER);
    let workspace_folder = stored_files.join(&prepared.workspace_id);
    workspace_folder.join(file_id.0.to_string())
}

fn open_on_runner(
    claimed: &ClaimedRun,
    file_id: AttachedFileId,
) -> Result<Vec<u8>, String> {
    let run_id = claimed.assignment.run.id;
    let reading = claimed.runner.read_attached_file(run_id, file_id);
    claimed.runtime.block_on(reading).map_err(describe)
}

fn open_on_client(
    claimed: &ClaimedRun,
    file_id: AttachedFileId,
) -> Result<Value, String> {
    claimed.prepared.device.run(&json!({
        "command": "read_attached_picture",
        "workspace_id": claimed.prepared.workspace_id,
        "file_id": file_id,
    }))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SWAP_CASES))]

    #[test]
    fn test_attach_file_property_the_id_names_the_stored_bytes(
        contents in any_file(),
    ) {
        let claimed = start_claimed_run().map_err(fail)?;

        let sent_id = attach(&claimed, &contents).map_err(fail)?;
        let run_id = claimed.assignment.run.id;
        let saving = claimed.runner.save_attached_file(run_id, &contents);
        let shown_id = claimed.runtime.block_on(saving).map_err(fail)?;

        prop_assert_ne!(sent_id, shown_id);
        for file_id in [sent_id, shown_id] {
            let stored = fs::read(locate_stored_file(&claimed, file_id))?;
            prop_assert_eq!(derive_attached_file_id(&stored), file_id);
            let opened = open_on_runner(&claimed, file_id).map_err(fail)?;
            prop_assert_eq!(&opened, &contents);
        }
    }

    #[test]
    fn test_read_attached_file_property_a_swapped_file_opens_for_nobody(
        contents in any_file(),
        other_contents in any_file(),
    ) {
        let claimed = start_claimed_run().map_err(fail)?;
        let file_id = attach(&claimed, &contents).map_err(fail)?;
        let other_id = attach(&claimed, &other_contents).map_err(fail)?;
        let stored_file = locate_stored_file(&claimed, file_id);
        let other_file = locate_stored_file(&claimed, other_id);

        fs::copy(other_file, stored_file)?;

        let on_runner = open_on_runner(&claimed, file_id);
        let on_client = open_on_client(&claimed, file_id);
        prop_assert!(on_runner.is_err(), "{on_runner:?}");
        prop_assert!(on_client.is_err(), "{on_client:?}");
        let unswapped = open_on_runner(&claimed, other_id).map_err(fail)?;
        prop_assert_eq!(unswapped, other_contents);
    }

    #[test]
    fn test_read_attached_file_property_files_with_older_ids_still_open(
        contents in any_file(),
    ) {
        let claimed = start_claimed_run().map_err(fail)?;
        let file_id = attach(&claimed, &contents).map_err(fail)?;
        let older_id = AttachedFileId(Uuid::new_v4());

        fs::rename(
            locate_stored_file(&claimed, file_id),
            locate_stored_file(&claimed, older_id),
        )?;

        let on_runner = open_on_runner(&claimed, older_id).map_err(fail)?;
        prop_assert_eq!(on_runner, contents);
        let on_client = open_on_client(&claimed, older_id);
        prop_assert!(on_client.is_ok(), "{on_client:?}");
    }
}
