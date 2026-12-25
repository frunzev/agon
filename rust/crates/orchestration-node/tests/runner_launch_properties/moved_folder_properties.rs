use std::fs;

use serde_json::json;

use crate::support::folder_laptop::{
    FOLDER_README_TEXT, start_laptop_with_folder,
};
use crate::support::test_device::{describe, read_text};

const READ_ONLY_ACCESS: &str = "read_only";
const README_PATH: &str = "README.md";
const DEFAULT_BRANCH: &str = "main";
const MOVED_FOLDER_NAME: &str = "moved";
const MISSING_FOLDER_START: &str = "could not use the data directory";
const QUESTIONS: [(&str, &str, &str); 3] = [
    ("read_repository_file", "path", README_PATH),
    ("read_repository_file", "path", "missing.txt"),
    ("list_repository_files", "folder", ""),
];

#[test]
fn test_read_repository_copy_property_a_moved_folder_is_said()
-> Result<(), String> {
    let nodes = start_laptop_with_folder()?;
    let project = nodes.create_folder_project(READ_ONLY_ACCESS)?;
    let status = nodes.laptop.run(&json!({ "command": "status" }))?;
    let ask = |(command, field, place): (&str, &str, &str)| {
        let mut question = json!({
            "command": command,
            "project_id": project["id"],
            "repository_address": project["repositories"][0]["address"],
            "runner_id": status["device_id"],
            "branch": DEFAULT_BRANCH,
        });
        question[field] = json!(place);
        nodes.laptop.run(&question)
    };
    let moved_folder = nodes.folder_parent.path().join(MOVED_FOLDER_NAME);

    fs::rename(nodes.folder(), &moved_folder).map_err(describe)?;
    let refusals = QUESTIONS.map(ask);
    fs::rename(&moved_folder, nodes.folder()).map_err(describe)?;
    let readme = ask(QUESTIONS[0])?;

    for refusal in refusals {
        let problem = refusal.err().unwrap_or_default();
        assert!(problem.starts_with(MISSING_FOLDER_START), "{problem}");
    }
    let shown_text = read_text(&readme, "/preview/text");
    assert_eq!(shown_text, Ok(FOLDER_README_TEXT.to_owned()));
    Ok(())
}
