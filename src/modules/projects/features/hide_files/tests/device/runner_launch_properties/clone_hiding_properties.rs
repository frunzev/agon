use std::fs;
use std::path::Path;

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::browse_files::device::library_and_project_command_properties::repository_source_desk::{
    SourceDesk, open_source_desk,
};
use crate::support::branch_listing::entry_names;
use crate::support::error_description::describe;
use crate::support::git_origin::{LOCAL_REPOSITORY_ADDRESS, run_git};
use crate::support::property_failure::fail;

const HIDING_CASES: u32 = 1;
const NAME_PATTERN: &str = "[a-z]{2,8}";
const INNER_FOLDER: &str = "inner";
const FOLDER_NAMES: [&str; 3] = [INNER_FOLDER, "app", "workspace"];
const MAIN_BRANCH: &str = "main";
const PUBLISHED_MAIN: &str = "refs/remotes/origin/main";
const HIDDEN_FILE_END: &str = "is a hidden file, so it is not shown";
const NO_COPY: &str = "this runner has no copy of the repository";

fn commit_to_clone(
    clone: &Path,
    names: &[&str],
    task_branch: &str,
) -> Result<(), String> {
    fs::create_dir_all(clone.join(INNER_FOLDER)).map_err(describe)?;
    for name in names {
        fs::write(clone.join(name), name).map_err(describe)?;
        let inner_file = clone.join(INNER_FOLDER).join(name);
        fs::write(inner_file, name).map_err(describe)?;
    }
    run_git(clone, &["add", "--all"])?;
    run_git(clone, &["commit", "--quiet", "--message", "Change"])?;
    run_git(clone, &["update-ref", PUBLISHED_MAIN, "HEAD"])?;
    run_git(clone, &["branch", task_branch])?;
    Ok(())
}

fn hide_files(desk: &SourceDesk, pattern: &str) -> Result<(), String> {
    desk.prepared.device.run(&json!({
        "command": "set_protected_files",
        "workspace_id": desk.prepared.workspace_id,
        "patterns": [pattern],
    }))?;
    Ok(())
}

fn ask(
    desk: &SourceDesk,
    command: &str,
    branch: &str,
    place: (&str, &str),
) -> Result<Value, String> {
    let (place_field, place_value) = place;
    let mut question = json!({
        "command": command,
        "project_id": desk.project_id,
        "repository_address": LOCAL_REPOSITORY_ADDRESS,
        "runner_id": desk.read_device_id()?,
        "branch": branch,
    });
    question[place_field] = json!(place_value);
    Ok(desk.prepared.device.send(&question))
}

fn read_file(
    desk: &SourceDesk,
    branch: &str,
    path: &str,
) -> Result<Value, String> {
    ask(desk, "read_repository_file", branch, ("path", path))
}

fn list_names(
    desk: &SourceDesk,
    branch: &str,
    folder: &str,
) -> Result<Vec<String>, String> {
    let listing =
        ask(desk, "list_repository_files", branch, ("folder", folder))?;
    Ok(entry_names(&listing))
}

fn is_error_with(answer: &Value, reason_end: &str) -> bool {
    let reason = answer["error"].as_str().unwrap_or_default();
    reason.ends_with(reason_end)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HIDING_CASES))]

    #[test]
    fn test_read_repository_copy_property_a_clone_hides_the_hidden_files(
        (hidden, shown) in (NAME_PATTERN, NAME_PATTERN)
            .prop_filter("distinct", |(hidden, shown)| {
                let names = [hidden.as_str(), shown.as_str()];
                hidden != shown && !FOLDER_NAMES.iter().any(|folder| {
                    names.contains(folder)
                })
            }),
    ) {
        let desk = open_source_desk().map_err(fail)?;
        hide_files(&desk, &hidden).map_err(fail)?;
        let without_clone =
            read_file(&desk, MAIN_BRANCH, &hidden).map_err(fail)?;
        prop_assert!(is_error_with(&without_clone, NO_COPY));
        let clone =
            desk.cache_a_copy(LOCAL_REPOSITORY_ADDRESS).map_err(fail)?;
        let task_branch = format!("task/{shown}");
        commit_to_clone(&clone, &[&hidden, &shown], &task_branch)
            .map_err(fail)?;

        for branch in [MAIN_BRANCH, &task_branch] {
            for folder in ["", INNER_FOLDER] {
                let names = list_names(&desk, branch, folder).map_err(fail)?;
                let hidden_path = format!("{folder}/{hidden}");
                let hidden_path = hidden_path.trim_start_matches('/');
                let read =
                    read_file(&desk, branch, hidden_path).map_err(fail)?;

                prop_assert!(names.contains(&shown), "{:?}", names);
                prop_assert!(!names.contains(&hidden), "{:?}", names);
                prop_assert!(is_error_with(&read, HIDDEN_FILE_END), "{read}");
            }
            let read = read_file(&desk, branch, &shown).map_err(fail)?;
            prop_assert_eq!(&read["ok"]["preview"]["text"], &json!(shown));
        }
    }
}
