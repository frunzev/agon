use std::slice;

use agon_modules::agents::{FileDiff, FileDiffKind};
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;

use crate::run_task::device::runner::changes::file_change_support::{
    DiffsOfCalls, announce_writes, finish_and_read_diffs, report_done,
    start_editing_agent,
};
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::support::{TestResult, to_case_error};

const CHANGE_CASES: u32 = 8;
const HUNK_START: &str = "@@";
const CONTAINER_FOLDER: &str = "/home/agent/workspace";

type FileVersion = Option<Vec<String>>;

fn any_version() -> impl Strategy<Value = FileVersion> {
    option::weighted(0.75, vec("[ab]", 0..3))
}

fn any_way_to_name() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(String::new()),
        Just("app/".to_owned()),
        Just("./app/".to_owned()),
        Just(format!("{CONTAINER_FOLDER}/app/")),
    ]
}

fn write_text(lines: &[String]) -> String {
    let mut text = String::new();
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    text
}

fn store_version(
    agent: &mut ScriptedAgent,
    path: &str,
    version: &FileVersion,
) {
    match version {
        Some(lines) => agent.write_file(path, &write_text(lines)),
        None => agent.run_shell(&format!("rm -f '{path}'")),
    }
}

fn expected_kind(
    old: &FileVersion,
    new: &FileVersion,
) -> Option<FileDiffKind> {
    if old == new {
        return None;
    }
    match (old, new) {
        (None, _) => Some(FileDiffKind::Created),
        (_, None) => Some(FileDiffKind::Deleted),
        _ => Some(FileDiffKind::Updated),
    }
}

fn read_patch_sides(patch: &str) -> (Vec<String>, Vec<String>) {
    let mut old_lines = Vec::new();
    let mut new_lines = Vec::new();
    for line in patch.lines() {
        if line.starts_with(HUNK_START) {
            continue;
        }
        if let Some(removed) = line.strip_prefix('-') {
            old_lines.push(removed.to_owned());
        } else if let Some(added) = line.strip_prefix('+') {
            new_lines.push(added.to_owned());
        } else if let Some(kept) = line.strip_prefix(' ') {
            old_lines.push(kept.to_owned());
            new_lines.push(kept.to_owned());
        }
    }
    (old_lines, new_lines)
}

fn change_one_file(
    file_name: &str,
    named_as: &str,
    committed: &FileVersion,
    versions: &[FileVersion],
) -> TestResult<DiffsOfCalls> {
    let committed_text = committed.as_ref().map(|lines| write_text(lines));
    let mut files = Vec::new();
    if let Some(text) = &committed_text {
        files.push((file_name, text.as_str()));
    }
    let mut agent = start_editing_agent(&files)?;
    let stored_path = format!("app/{file_name}");
    let named_path = format!("{named_as}{file_name}");
    for (call_number, version) in versions.iter().enumerate() {
        let call_id = format!("call-{call_number}");
        announce_writes(&mut agent, &call_id, slice::from_ref(&named_path));
        store_version(&mut agent, &stored_path, version);
        report_done(&mut agent, &call_id);
    }
    finish_and_read_diffs(&mut agent)
}

fn check_diff(
    diffs: &[FileDiff],
    shown_path: &str,
    old: &FileVersion,
    new: &FileVersion,
) -> Result<(), TestCaseError> {
    let Some(kind) = expected_kind(old, new) else {
        prop_assert!(diffs.is_empty());
        return Ok(());
    };
    prop_assert_eq!(diffs.len(), 1);
    prop_assert_eq!(&diffs[0].path, shown_path);
    prop_assert_eq!(diffs[0].kind, kind);
    let (old_lines, new_lines) = read_patch_sides(&diffs[0].patch);
    prop_assert_eq!(old_lines, old.clone().unwrap_or_default());
    prop_assert_eq!(new_lines, new.clone().unwrap_or_default());
    Ok(())
}

fn change_many_files(names: &[String]) -> TestResult<DiffsOfCalls> {
    let mut agent = start_editing_agent(&[])?;
    let mut named_paths = Vec::new();
    for name in names {
        named_paths.push(format!("app/{name}"));
        named_paths.push(name.clone());
    }
    let repeated_paths = [named_paths.clone(), named_paths].concat();
    announce_writes(&mut agent, "known", &repeated_paths);
    for name in names {
        agent.write_file(&format!("app/{name}"), "new\n");
    }
    report_done(&mut agent, "unknown");
    report_done(&mut agent, "known");
    finish_and_read_diffs(&mut agent)
}

fn change_unreadable_path(
    preparation: &str,
    path: &str,
) -> TestResult<DiffsOfCalls> {
    let mut agent = start_editing_agent(&[])?;
    announce_writes(&mut agent, "call", &[path.to_owned()]);
    agent.run_shell(preparation);
    report_done(&mut agent, "call");
    finish_and_read_diffs(&mut agent)
}

fn any_unreadable_path() -> impl Strategy<Value = (String, String)> {
    "[a-z]{1,8}-own".prop_flat_map(|name| {
        let outside_file = format!("../{name}");
        let linked = format!(
            "touch '{outside_file}'; ln -s '../../{name}' 'app/{name}'"
        );
        let broken = format!("ln -s 'missing-{name}' 'app/{name}'");
        prop_oneof![
            Just((format!("mkdir 'app/{name}'"), format!("app/{name}"))),
            Just((linked, format!("app/{name}"))),
            Just((broken, format!("app/{name}"))),
            Just((format!("touch '{outside_file}'"), outside_file)),
            Just(("true".to_owned(), "app/.git".to_owned())),
            Just(("true".to_owned(), format!(".git/{name}"))),
            Just(("true".to_owned(), format!("app/missing-{name}"))),
        ]
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHANGE_CASES))]

    #[test]
    fn test_describe_change_property_each_diff_turns_the_old_into_the_new(
        file_name in "[a-z]{1,8}\\.txt",
        named_as in any_way_to_name(),
        committed in any_version(),
        versions in vec(any_version(), 1..5),
    ) {
        let diffs_of_calls =
            change_one_file(&file_name, &named_as, &committed, &versions)
                .map_err(to_case_error)?;

        let shown_path = format!("app/{file_name}");
        let mut old = &committed;
        prop_assert_eq!(diffs_of_calls.len(), versions.len());
        for (call_number, new) in versions.iter().enumerate() {
            let diffs = &diffs_of_calls[&format!("call-{call_number}")];
            check_diff(diffs, &shown_path, old, new)?;
            old = new;
        }
    }

    #[test]
    fn test_attach_file_diffs_property_a_file_appears_once_in_named_order(
        numbered_names in vec("[a-z]{1,6}", 1..4),
    ) {
        let mut names = Vec::new();
        for (number, name) in numbered_names.iter().enumerate() {
            names.push(format!("{name}-{number}.txt"));
        }

        let diffs_of_calls =
            change_many_files(&names).map_err(to_case_error)?;

        let mut expected_paths = Vec::new();
        for name in &names {
            expected_paths.push(format!("app/{name}"));
        }
        let mut shown_paths = Vec::new();
        for diff in &diffs_of_calls["known"] {
            prop_assert_eq!(diff.kind, FileDiffKind::Created);
            shown_paths.push(diff.path.clone());
        }
        prop_assert_eq!(shown_paths, expected_paths);
        prop_assert!(diffs_of_calls["unknown"].is_empty());
    }

    #[test]
    fn test_describe_change_property_files_outside_the_project_show_nothing(
        (preparation, path) in any_unreadable_path(),
    ) {
        let diffs_of_calls = change_unreadable_path(&preparation, &path)
            .map_err(to_case_error)?;

        prop_assert_eq!(diffs_of_calls.get("call"), Some(&Vec::new()));
    }
}
