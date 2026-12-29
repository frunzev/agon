use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use agon_shared::policies::ProtectedFiles;
use orchestration_core::protected_files::validate_protected_pattern;
use orchestration_core::protected_paths::is_protected_path;
use orchestration_hub::local_process_guard::{
    LocalProcessGuard, guard_with_seatbelt, seatbelt_hides_all,
};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use super::guarded_command::GuardedCommand;
use super::guarded_folders::{
    GuardedFolders, command_of, prepare_folders, to_case_error,
};

const PATH_CASES: u32 = 24;
const HIDING_START: &str = "(deny file-read-data file-write* (regex #\"";
const KEEPING_START: &str = "(deny file-write-unlink (regex #\"";
const RULE_ENDING: &str = "\"))";
const NO_HOME: &str = "/no-home";
const PATTERN_NAME: &str = "[a-zA-Z0-9.{][a-zA-Z0-9._+{}|$^\\[\\] -]{0,4}\
                            [a-zA-Z0-9*?]";

struct GuardedTask {
    folders: GuardedFolders,
    hiding: Vec<String>,
    keeping: Vec<String>,
}

fn guard_task(patterns: &[String]) -> Result<GuardedTask, TestCaseError> {
    let folders = prepare_folders("home", 0).map_err(to_case_error)?;
    let guard = LocalProcessGuard {
        protected_files: ProtectedFiles {
            patterns: patterns.to_vec(),
        },
        ..folders.guard.clone()
    };
    let program = folders.program.display().to_string();
    let command = command_of(&program, &[]);
    let guarded = guard_with_seatbelt(&command, &folders.mounts, &guard)
        .map_err(to_case_error)?;
    let parsed = GuardedCommand::parse(&guarded)
        .ok_or_else(|| to_case_error("the profile is unreadable"))?;
    Ok(GuardedTask {
        hiding: read_expressions(&parsed.rules, HIDING_START),
        keeping: read_expressions(&parsed.rules, KEEPING_START),
        folders,
    })
}

fn read_expressions(rules: &[String], start: &str) -> Vec<String> {
    rules
        .iter()
        .filter_map(|rule| rule.strip_prefix(start))
        .filter_map(|rest| rest.strip_suffix(RULE_ENDING))
        .map(str::to_owned)
        .collect()
}

fn matches_any(
    expressions: &[String],
    path: &Path,
) -> Result<bool, TestCaseError> {
    if expressions.is_empty() {
        return Ok(false);
    }
    let mut search = Command::new("grep");
    search.args(["-q", "-E"]).env("LC_ALL", "C");
    for expression in expressions {
        search.args(["-e", expression]);
    }
    let mut running = search
        .stdin(Stdio::piped())
        .spawn()
        .map_err(to_case_error)?;
    let mut input = running
        .stdin
        .take()
        .ok_or_else(|| to_case_error("grep takes no input"))?;
    writeln!(input, "{}", path.display()).map_err(to_case_error)?;
    drop(input);
    let found = running.wait().map_err(to_case_error)?;
    Ok(found.success())
}

fn any_pattern() -> impl Strategy<Value = String> {
    vec(
        prop_oneof![4 => PATTERN_NAME, 1 => Just("**".to_owned())],
        1..4,
    )
    .prop_map(|names| names.join("/"))
    .prop_filter("the pattern is valid", |pattern| {
        validate_protected_pattern(pattern).is_ok()
    })
}

fn any_home_or_other_pattern() -> impl Strategy<Value = String> {
    (any_pattern(), any::<bool>()).prop_map(|(pattern, is_under_home)| {
        if is_under_home {
            format!("~/{pattern}")
        } else {
            pattern
        }
    })
}

fn spell_name(pattern: &str, filling: &str) -> String {
    let filled = pattern
        .replace("**", &format!("{filling}/{filling}"))
        .replace('*', filling);
    let one_letter = filling.get(..1).unwrap_or("x");
    filled.replace('?', one_letter)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PATH_CASES))]

    #[test]
    fn test_describe_protected_paths_property_hides_what_is_protected(
        patterns in vec(any_pattern(), 1..4),
        filling in "[a-zA-Z0-9]{1,4}",
        before in vec("[a-z]{1,4}", 0..3),
        after in vec("[a-z]{1,4}", 0..2),
        prefix in "[a-z]{0,1}",
        is_loud in any::<bool>(),
    ) {
        let task = guard_task(&patterns)?;
        let spelled = spell_name(&patterns[0], &filling);
        let spelled = if is_loud { spelled.to_uppercase() } else { spelled };
        let mut names = before;
        names.push(format!("{prefix}{spelled}"));
        names.extend(after);
        let inside = names.join("/");
        let file = task.folders.mounts.task_folder.join(&inside);

        let is_hidden = matches_any(&task.hiding, &file)?;

        let protected = ProtectedFiles { patterns };
        let is_protected =
            is_protected_path(&protected, &format!("/{inside}"), NO_HOME);
        prop_assert_eq!(is_hidden, is_protected, "{}", inside);
    }

    #[test]
    fn test_seatbelt_hides_all_property_no_home_pattern_reaches_past_it(
        patterns in vec(any_home_or_other_pattern(), 1..4),
        filling in "[a-zA-Z0-9]{1,4}",
        before in vec("[a-z]{1,4}", 0..3),
    ) {
        let task = guard_task(&patterns)?;
        let protected = ProtectedFiles { patterns };
        let task_folder = &task.folders.mounts.task_folder;
        let home = task_folder.parent().unwrap_or(task_folder);

        for pattern in &protected.patterns {
            let mut names = before.clone();
            names.push(spell_name(pattern.trim_start_matches("~/"), &filling));
            let file = task_folder.join(names.join("/"));
            let is_protected = is_protected_path(
                &protected,
                &file.display().to_string(),
                &home.display().to_string(),
            );
            if is_protected && seatbelt_hides_all(&protected) {
                prop_assert!(matches_any(&task.hiding, &file)?, "{file:?}");
            }
        }
    }

    #[test]
    fn test_seatbelt_hides_all_property_only_open_home_patterns_escape(
        fixed in vec("(~/)?[.][a-z]{1,6}(/[a-z]{1,6})?", 0..4),
        opened in "~/([a-z]{1,4}/)?([*]{1,2}/[a-z]{1,4}|[a-z]{1,4}[?])",
        position in any::<prop::sample::Index>(),
    ) {
        let mut patterns = fixed.clone();
        patterns.insert(position.index(fixed.len() + 1), opened);

        let fixed = ProtectedFiles { patterns: fixed };
        prop_assert!(seatbelt_hides_all(&fixed));
        let opened = ProtectedFiles { patterns };
        prop_assert!(!seatbelt_hides_all(&opened));
    }

    #[test]
    fn test_describe_protected_paths_property_one_letter_can_be_any_letter(
        letter in "[a-zé中😀\\[]",
        ending in "[.][a-z]{1,4}",
    ) {
        let task = guard_task(&[format!("?{ending}")])?;
        let folder = &task.folders.mounts.task_folder;

        let named = folder.join(format!("{letter}{ending}"));
        let shorter = folder.join(&ending);

        prop_assert!(matches_any(&task.hiding, &named)?);
        prop_assert!(!matches_any(&task.hiding, &shorter)?);
    }

    #[test]
    fn test_describe_protected_paths_property_a_root_pattern_hides_its_path(
        names in vec("[a-z]{1,6}", 1..4),
        inside in "[a-z]{1,6}",
    ) {
        let place = format!("/{}", names.join("/"));
        let task = guard_task(std::slice::from_ref(&place))?;

        let path = Path::new(&place);
        prop_assert!(matches_any(&task.hiding, path)?);
        prop_assert!(matches_any(&task.hiding, &path.join(&inside))?);
        let beside = format!("{place}-{inside}");
        prop_assert!(!matches_any(&task.hiding, Path::new(&beside))?);
        let deeper = task.folders.mounts.task_folder.join(&place[1..]);
        prop_assert!(!matches_any(&task.hiding, &deeper)?);
    }

    #[test]
    fn test_describe_protected_paths_property_folders_above_never_match(
        position in any::<prop::sample::Index>(),
        file_name in "[a-z]{1,8}-plain",
    ) {
        let folders = prepare_folders("home", 0).map_err(to_case_error)?;
        let above = folders.mounts.task_folder.display().to_string();
        let names: Vec<&str> = above.split('/').skip(1).collect();
        let pattern = position.get(&names).replace('.', "?");
        let task = guard_task(&["task".to_owned(), pattern])?;

        let file = task.folders.mounts.task_folder.join(&file_name);

        prop_assert!(!matches_any(&task.hiding, &file)?);
    }

    #[test]
    fn test_list_leading_folders_property_no_folder_on_the_way_can_be_moved(
        names in vec("[a-z]{2,6}", 2..5),
        before in select(vec!["", "deep/", "deep/er/"]),
        other in "[A-Z]",
    ) {
        let task = guard_task(&[names.join("/")])?;
        let folder = task.folders.mounts.task_folder.join(before);

        for count in 1..names.len() {
            let leading = folder.join(names[..count].join("/"));
            prop_assert!(matches_any(&task.keeping, &leading)?);
            let inside = leading.join(format!("{other}-inside"));
            prop_assert!(!matches_any(&task.keeping, &inside)?);
        }
    }

    #[test]
    fn test_describe_protected_paths_property_home_patterns_add_no_rule(
        names in vec("[a-z.]{2,6}", 1..4),
    ) {
        let task = guard_task(&[format!("~/{}", names.join("/"))])?;

        prop_assert!(task.hiding.is_empty());
        prop_assert!(task.keeping.is_empty());
    }
}
