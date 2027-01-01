use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

use super::return_desk::{
    HIDDEN_NAME, OPEN_FILE, OPEN_TEXT, ReturnDesk, StepEnd,
};
use crate::run_task::device::runner::changes::file_change_support::{
    announce_writes, report_done,
};
use crate::support::runner::git_support::run_git;
use crate::support::runner::support::{TestResult, to_case_error};

const KEEPING_CASES: u32 = 8;
const DEEP_HIDDEN_FILE: &str = "config/inner/.env";
const COMMITTED_SECRET: &str = "MADE_UP=committed";
const PRIVATE_MODE: u32 = 0o600;
const AGENT_STEPS: [&str; 4] = [
    "true",
    "rm -rf config; echo gone > config",
    "rm -rf config; ln -s app.txt config",
    "rm -rf config/inner; mkdir -p config; echo gone > config/inner",
];
const PERSONAL_PLACES: [&str; 3] =
    ["settings.local", "data/more.local", "vendor/lib/own.txt"];

fn change_beside_hidden_file(
    is_tracked: bool,
    edit: Option<&str>,
    agent_step: &str,
) -> TestResult<(ReturnDesk, StepEnd)> {
    let mut files = vec![
        (OPEN_FILE, OPEN_TEXT),
        ("config/open.txt", OPEN_TEXT),
        (".gitignore", "ignored\n"),
    ];
    if is_tracked {
        files.push((DEEP_HIDDEN_FILE, COMMITTED_SECRET));
    }
    let mut desk = ReturnDesk::new(&files)?;
    desk.run_step("true")?;
    let hidden_file = desk.worktree.join(DEEP_HIDDEN_FILE);
    if let Some(text) = edit {
        desk.write(DEEP_HIDDEN_FILE, text)?;
        let private = Permissions::from_mode(PRIVATE_MODE);
        fs::set_permissions(&hidden_file, private)?;
    } else if is_tracked {
        fs::remove_file(&hidden_file)?;
    }
    let script = format!("echo changed > {OPEN_FILE}\n{agent_step}");
    let end = desk.run_step(&script)?;
    Ok((desk, end))
}

fn overwrite_personal_file(
    place: &str,
    text: &str,
    replaces_folder: bool,
) -> TestResult<(ReturnDesk, StepEnd)> {
    let files = [(OPEN_FILE, OPEN_TEXT), (".gitignore", "*.local\n")];
    let mut desk = ReturnDesk::new(&files)?;
    desk.run_step("true")?;
    desk.write(place, text)?;
    let own_repository = desk.worktree.join("vendor/lib");
    if own_repository.exists() {
        run_git(&own_repository, &["init", "--quiet"])?;
    }
    let (folder, _name) = place.rsplit_once('/').unwrap_or_default();
    let writing = if replaces_folder && !folder.is_empty() {
        let (top_folder, _rest) = place.split_once('/').unwrap_or_default();
        format!("echo agent > {top_folder}")
    } else {
        format!(
            "mkdir -p ./{folder}\necho agent > {place}\n\
             git add --force {place}"
        )
    };
    let end = desk.run_step(&format!(
        "cat {place}\necho changed > {OPEN_FILE}\n{writing}"
    ))?;
    Ok((desk, end))
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 2,
        ..ProptestConfig::with_cases(KEEPING_CASES)
    })]

    #[test]
    fn test_sandbox_return_property_a_hidden_file_stays_as_it_was_left(
        is_tracked in any::<bool>(),
        edit in option::weighted(0.8, "MADE_UP=[a-z]{1,9}"),
        agent_step in select(&AGENT_STEPS[..]),
    ) {
        let (desk, end) = change_beside_hidden_file(
            is_tracked, edit.as_deref(), agent_step,
        ).map_err(to_case_error)?;

        prop_assert_eq!(
            desk.read(DEEP_HIDDEN_FILE), edit.clone(), "{}", end.describe()
        );
        if edit.is_some() {
            let hidden_file = desk.worktree.join(DEEP_HIDDEN_FILE);
            let facts = hidden_file.metadata().map_err(to_case_error)?;
            prop_assert_eq!(facts.permissions().mode() & 0o777, PRIVATE_MODE);
        }
        let changed = Some("changed\n".to_owned());
        prop_assert_eq!(desk.read(OPEN_FILE), changed);
    }

    #[test]
    fn test_sandbox_return_property_what_was_never_sent_stays(
        place in select(&PERSONAL_PLACES[..]),
        text in "[a-z]{6,12}",
        replaces_folder in any::<bool>(),
    ) {
        let (desk, end) =
            overwrite_personal_file(place, &text, replaces_folder)
                .map_err(to_case_error)?;

        prop_assert_eq!(
            desk.read(place), Some(text.clone()), "{}", end.describe()
        );
        prop_assert!(!end.output.contains(&text), "{}", end.describe());
        let (top, _rest) = place.split_once('/').unwrap_or((place, ""));
        prop_assert!(end.names_left_out(top), "{}", end.describe());
        let changed = Some("changed\n".to_owned());
        prop_assert_eq!(desk.read(OPEN_FILE), changed);
    }

    #[test]
    fn test_sandbox_return_property_the_last_version_of_a_new_file_arrives(
        name in prop_oneof![
            Just("plain.txt".to_owned()),
            Just(format!("{HIDDEN_NAME}.example")),
        ],
        versions in prop::collection::vec("[a-z]{3,9}", 2..4),
        person_edits in any::<bool>(),
    ) {
        let mut desk = ReturnDesk::new(&[(OPEN_FILE, OPEN_TEXT)])
            .map_err(to_case_error)?;
        let end = write_versions(&mut desk, &name, &versions)
            .map_err(to_case_error)?;
        let last = versions.last().cloned().unwrap_or_default();

        prop_assert_eq!(
            desk.read(&name), Some(last), "{}", end.describe()
        );
        if person_edits && name.starts_with(HIDDEN_NAME) {
            desk.write(&name, "of the person").map_err(to_case_error)?;
            write_versions(&mut desk, &name, &versions)
                .map_err(to_case_error)?;
            let kept = Some("of the person".to_owned());
            prop_assert_eq!(desk.read(&name), kept);
        }
    }
}

fn write_versions(
    desk: &mut ReturnDesk,
    name: &str,
    versions: &[String],
) -> TestResult<StepEnd> {
    desk.begin();
    for (number, version) in versions.iter().enumerate() {
        let call_id = format!("call-{number}");
        let named_path = format!("app/{name}");
        announce_writes(&mut desk.agent, &call_id, &[named_path]);
        desk.work(&format!("printf '%s' '{version}' > '{name}'"));
        report_done(&mut desk.agent, &call_id);
    }
    desk.end()
}
