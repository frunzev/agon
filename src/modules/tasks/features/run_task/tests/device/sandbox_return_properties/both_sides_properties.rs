use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use proptest::prelude::*;
use proptest::sample::select;

use super::return_desk::{OPEN_FILE, OPEN_TEXT, ReturnDesk, write_into};
use crate::support::runner::support::{TestResult, to_case_error};

const SHARING_CASES: u32 = 6;
const SHARED_FILES: [&str; 3] = ["one.txt", "t wo.txt", "deep/ü er/[x]*.txt"];
const PAUSE: Duration = Duration::from_millis(20);
const WAITING_STEP: &str = ": > \"$AGENT_RECORDS/ready\"\n\
     while [ ! -e \"$AGENT_RECORDS/go\" ]; do sleep 0.05; done";
const PERSON_LINE: &str = "line 2";
const AGENT_LINE: &str = "line 17";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Change {
    Nothing,
    Line,
    Removal,
}

fn any_change() -> impl Strategy<Value = Change> {
    select(vec![Change::Nothing, Change::Line, Change::Removal])
}

fn write_lines() -> String {
    let lines: Vec<String> =
        (0..20).map(|number| format!("line {number}\n")).collect();
    lines.concat()
}

fn change_line(text: &str, line: &str) -> String {
    text.replace(&format!("{line}\n"), &format!("{line} changed\n"))
}

fn expect_text(person: Change, agent: Change) -> Option<String> {
    let text = write_lines();
    let person_text = change_line(&text, PERSON_LINE);
    match (person, agent) {
        (Change::Removal, Change::Removal | Change::Nothing)
        | (Change::Nothing, Change::Removal) => None,
        (Change::Line, Change::Nothing | Change::Removal) => Some(person_text),
        (Change::Line, Change::Line) => {
            Some(change_line(&person_text, AGENT_LINE))
        }
        (Change::Nothing | Change::Removal, Change::Line) => {
            Some(change_line(&text, AGENT_LINE))
        }
        (Change::Nothing, Change::Nothing) => Some(text),
    }
}

fn change_as_person(
    worktree: &Path,
    changes: &[(Change, Change)],
) -> TestResult<()> {
    let text = change_line(&write_lines(), PERSON_LINE);
    for (name, (person, _agent)) in SHARED_FILES.iter().zip(changes) {
        match person {
            Change::Nothing => {}
            Change::Line => write_into(worktree, name, &text)?,
            Change::Removal => fs::remove_file(worktree.join(name))?,
        }
    }
    Ok(())
}

fn write_agent_work(changes: &[(Change, Change)], commits: bool) -> String {
    let mut steps = vec![format!("echo changed > {OPEN_FILE}")];
    for (name, (_person, agent)) in SHARED_FILES.iter().zip(changes) {
        match agent {
            Change::Nothing => {}
            Change::Line => steps.push(format!(
                "sed -i 's/^{AGENT_LINE}$/{AGENT_LINE} changed/' './{name}'"
            )),
            Change::Removal => steps.push(format!("rm './{name}'")),
        }
    }
    if commits {
        steps.push("git add --all".to_owned());
        steps.push("git commit --quiet --message work".to_owned());
    }
    steps.join("\n")
}

fn work_side_by_side(
    changes: &[(Change, Change)],
    commits: bool,
) -> TestResult<(ReturnDesk, String)> {
    let text = write_lines();
    let mut files = vec![(OPEN_FILE, OPEN_TEXT)];
    files.extend(SHARED_FILES.map(|name| (name, text.as_str())));
    let mut desk = ReturnDesk::new(&files)?;
    desk.begin();
    desk.agent.run_shell(WAITING_STEP);
    desk.work(&write_agent_work(changes, commits));
    let records: PathBuf = desk.agent.scenario.folders.records.clone();
    let worktree = desk.worktree.clone();
    let is_over = AtomicBool::new(false);
    let end = thread::scope(|scope| {
        scope.spawn(|| {
            while !records.join("ready").exists() {
                if is_over.load(Ordering::Relaxed) {
                    return;
                }
                thread::sleep(PAUSE);
            }
            if change_as_person(&worktree, changes).is_ok() {
                let _the_agent_goes_on = fs::write(records.join("go"), "");
            }
        });
        let end = desk.end();
        is_over.store(true, Ordering::Relaxed);
        end
    })?;
    let description = end.describe();
    Ok((desk, description))
}

proptest! {
    #![proptest_config(ProptestConfig {
        max_shrink_iters: 2,
        ..ProptestConfig::with_cases(SHARING_CASES)
    })]

    #[test]
    fn test_sandbox_return_property_nobody_loses_a_change(
        changes in prop::collection::vec(
            (any_change(), any_change()), SHARED_FILES.len(),
        ),
        commits in any::<bool>(),
    ) {
        let (desk, description) =
            work_side_by_side(&changes, commits).map_err(to_case_error)?;

        for (name, (person, agent)) in SHARED_FILES.iter().zip(&changes) {
            let expected = expect_text(*person, *agent);
            prop_assert_eq!(
                desk.read(name), expected, "{} {}", name, description
            );
        }
        let changed = Some("changed\n".to_owned());
        prop_assert_eq!(desk.read(OPEN_FILE), changed, "{}", description);
    }
}
