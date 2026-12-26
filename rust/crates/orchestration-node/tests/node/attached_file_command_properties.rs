use std::fs::File;

use orchestration_core::attached_files::MAXIMUM_ATTACHED_FILE_BYTES;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::command_builders::PreparedWorkspace;
use crate::support::folder_checks::prepared_or_panic;
use crate::support::property_failure::fail;

const FILE_NAME: &str = "notes.txt";

fn attach(prepared: &PreparedWorkspace, path: &str) -> Result<Value, String> {
    prepared.device.run(&json!({
        "command": "attach_file",
        "workspace_id": prepared.workspace_id,
        "path": path,
    }))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2))]

    #[test]
    fn test_attach_file_property_names_each_file_and_gives_it_an_id(
        contents in vec(any::<u8>(), 0..300),
    ) {
        let prepared = prepared_or_panic();
        let folder = tempfile::tempdir().map_err(fail)?;
        let path = folder.path().join(FILE_NAME);
        std::fs::write(&path, contents).map_err(fail)?;
        let path = path.display().to_string();

        let first = attach(&prepared, &path).map_err(fail)?;
        let second = attach(&prepared, &path).map_err(fail)?;

        let id = first["id"].as_str().unwrap_or_default();
        prop_assert!(Uuid::parse_str(id).is_ok());
        prop_assert_eq!(&first["name"], FILE_NAME);
        prop_assert_ne!(&first["id"], &second["id"]);
    }

    #[test]
    fn test_attach_file_property_refuses_large_files_and_folders(
        extra_bytes in 1_u64..1000,
    ) {
        let prepared = prepared_or_panic();
        let folder = tempfile::tempdir().map_err(fail)?;
        let path = folder.path().join(FILE_NAME);
        let file = File::create(&path).map_err(fail)?;
        file.set_len(MAXIMUM_ATTACHED_FILE_BYTES + extra_bytes)
            .map_err(fail)?;

        let large = attach(&prepared, &path.display().to_string());
        let whole_folder =
            attach(&prepared, &folder.path().display().to_string());
        let missing = attach(&prepared, "missing/notes.txt");

        let problem = large.err().unwrap_or_default();
        prop_assert!(problem.contains("10 MB"), "{problem}");
        prop_assert!(whole_folder.is_err());
        prop_assert!(missing.is_err());
    }
}
