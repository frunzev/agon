use std::fs::File;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use orchestration_core::attached_files::MAXIMUM_ATTACHED_FILE_BYTES;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::command_builders::PreparedWorkspace;
use crate::support::folder_checks::prepared_or_panic;
use crate::support::property_failure::fail;

const FILE_NAME: &str = "notes.txt";
const PNG_START: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR";
const LARGEST_SHOWN_PIXELS: u64 = 50_000_000;

fn compose_picture(width: u32, height: u32, rest: &[u8]) -> Vec<u8> {
    let sides = [width.to_be_bytes(), height.to_be_bytes()].concat();
    [PNG_START, sides.as_slice(), rest].concat()
}

fn attach_and_read(
    prepared: &PreparedWorkspace,
    contents: &[u8],
) -> Result<Value, TestCaseError> {
    let folder = tempfile::tempdir().map_err(fail)?;
    let path = folder.path().join(FILE_NAME);
    std::fs::write(&path, contents).map_err(fail)?;
    let file = attach(prepared, &path.display().to_string()).map_err(fail)?;
    let reading = json!({
        "command": "read_attached_picture",
        "workspace_id": prepared.workspace_id,
        "file_id": file["id"],
    });
    prepared.device.run(&reading).map_err(fail)
}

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
    fn test_read_picture_property_only_a_sent_picture_is_handed_over(
        width in 1_u32..5000,
        height in 1_u32..5000,
        rest in vec(any::<u8>(), 5..300),
        words in "[a-z ]{0,60}",
    ) {
        let prepared = prepared_or_panic();
        let picture = compose_picture(width, height, &rest);
        let large_height =
            u32::try_from(LARGEST_SHOWN_PIXELS / u64::from(width) + 1)?;
        let large = compose_picture(width, large_height, &rest);

        let shown = attach_and_read(&prepared, &picture)?;
        let refused = attach_and_read(&prepared, &large)?;
        let unreadable = attach_and_read(&prepared, words.as_bytes())?;
        let missing = prepared.device.run(&json!({
            "command": "read_attached_picture",
            "workspace_id": prepared.workspace_id,
            "file_id": Uuid::from_u128(u128::from(width)),
        }));

        let expected = json!({
            "kind": "image",
            "width": width,
            "height": height,
            "base64_content": STANDARD.encode(&picture),
        });
        prop_assert_eq!(shown, expected);
        prop_assert_eq!(refused, json!({"kind": "too_large"}));
        prop_assert_eq!(unreadable, json!({"kind": "binary"}));
        prop_assert!(missing.is_err());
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
