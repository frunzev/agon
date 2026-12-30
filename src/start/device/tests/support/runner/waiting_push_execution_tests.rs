use std::path::Path;
use std::sync::Arc;

use agon_modules::projects::{BranchPusher, GitBranchPusher};
use agon_modules::tasks::{
    AgentRunExecutor, RunEvent, RunExecutor, RunOutcome,
};
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::support::runner::event_queries::has_logged;
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::git_support::{
    branch_subjects, commit_empty, run_git,
};
use crate::support::runner::held_agents::{HOLD_AGENT, act_while_held};
use crate::support::runner::late_commit_execution_tests::{
    LateWorkPusher, MOST_COMMITS, ORIGIN_START_COMMIT, commit_each,
    number_subjects,
};
use crate::support::runner::push_merging_execution_tests::end_step_beside;
use crate::support::runner::server_rules::ApprovalAnswer;
use crate::support::runner::shared_tasks::{SharedTask, TaskCopy};
use crate::support::runner::support::{TestResult, to_case_error};

const PUSHED_MEANWHILE_CASES: u32 = 3;
const HERE: usize = 1;
const ELSEWHERE: usize = 2;
const IDLE_TITLE: &str = "look-around";
const CHANGED_FILE: &str = "plan.md";
const OWN_TEXT: &str = "own";
const PUSHED_TEXT: &str = "pushed";
const NEWER_SUBJECT: &str = "Newer";

fn push_one_more_commit(folder: &Path) -> TestResult<()> {
    commit_empty(folder, NEWER_SUBJECT)?;
    run_git(folder, &["push", "--quiet", "origin", "HEAD"])?;
    Ok(())
}

fn push_to_the_address(origin: &Path, copy: &TaskCopy) -> TestResult<()> {
    let address = origin.display().to_string();
    let target = format!("HEAD:refs/heads/{}", copy.branch);
    let pushing = ["push", "--quiet", &address, &target];
    run_git(&copy.worktree.folder, &pushing)?;
    Ok(())
}

fn merge_and_keep_own_text(folder: &Path) -> TestResult<()> {
    let branch = run_git(folder, &["branch", "--show-current"])?;
    run_git(folder, &["fetch", "--quiet", "origin", &branch])?;
    let merging = [
        "merge",
        "--quiet",
        "--no-edit",
        "--strategy-option=ours",
        "FETCH_HEAD",
    ];
    run_git(folder, &merging)?;
    Ok(())
}

pub fn finish_step(
    task: &SharedTask,
    server: &Arc<FakeServer>,
    pusher: impl BranchPusher,
) -> TestResult<Vec<RunEvent>> {
    let configuration = task.configure_runner(HERE)?;
    let executor =
        AgentRunExecutor::new(Arc::clone(server), pusher, &configuration)?;
    let working = executor.execute(task.assignment.clone());
    let outcome = Runtime::new()?.block_on(working);
    let events = server.events_of(task.assignment.run.id);
    if outcome != RunOutcome::Finished {
        return Err(format!("the step ended {outcome:?}: {events:?}").into());
    }
    Ok(events)
}

pub fn approve_after(
    work: fn(&Path) -> TestResult<()>,
    copy: &TaskCopy,
) -> Arc<FakeServer> {
    let folder = copy.worktree.folder.clone();
    let answer = ApprovalAnswer::ApproveAfter(work, folder);
    let server = FakeServer::with_queue(Vec::new());
    Arc::new(server.answering_approvals(answer))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PUSHED_MEANWHILE_CASES))]

    #[test]
    fn test_publish_commits_property_commits_pushed_meanwhile_go_only_once(
        shown_count in 1..=MOST_COMMITS,
        late_count in 1..=MOST_COMMITS,
    ) {
        let task =
            SharedTask::titled(IDLE_TITLE, &[]).map_err(to_case_error)?;
        let here = task.prepare_on(HERE).map_err(to_case_error)?;
        let shown_subjects = number_subjects("Shown", shown_count);
        commit_each(&here.worktree.folder, &shown_subjects)
            .map_err(to_case_error)?;
        let server = approve_after(push_one_more_commit, &here);
        let late_work = LateWorkPusher {
            late_subjects: number_subjects("Late", late_count),
        };

        let events =
            finish_step(&task, &server, late_work).map_err(to_case_error)?;

        let mut every_subject = vec![ORIGIN_START_COMMIT.to_owned()];
        every_subject.extend(shown_subjects);
        every_subject.push(NEWER_SUBJECT.to_owned());
        let pushed_subjects = branch_subjects(&task.origin, &here.branch)
            .map_err(to_case_error)?;
        let own_subjects = branch_subjects(&here.worktree.folder, &here.branch)
            .map_err(to_case_error)?;
        prop_assert_eq!(&pushed_subjects, &every_subject);
        prop_assert_eq!(own_subjects, every_subject);
        prop_assert!(!has_logged(&events, "Pushed"), "{:?}", events);
    }

    #[test]
    fn test_publish_commits_property_what_the_server_has_asks_nobody(
        commit_count in 1..=MOST_COMMITS,
    ) {
        let held_title = format!("{IDLE_TITLE}
{HOLD_AGENT}");
        let task =
            SharedTask::titled(&held_title, &[]).map_err(to_case_error)?;
        let here = task.prepare_on(HERE).map_err(to_case_error)?;
        let subjects = number_subjects("Pushed", commit_count);
        commit_each(&here.worktree.folder, &subjects)
            .map_err(to_case_error)?;
        let server = Arc::new(FakeServer::with_queue(Vec::new()));

        let pushing = act_while_held(&task.folders, async {
            push_to_the_address(&task.origin, &here)
        });
        let (outcome, events) =
            end_step_beside(&task, &server, pushing).map_err(to_case_error)?;

        prop_assert_eq!(outcome, RunOutcome::Finished);
        prop_assert_eq!(server.approval_requests().len(), 0);
        prop_assert!(!has_logged(&events, "Pushed "), "{:?}", events);
    }
}

#[test]
fn a_conflict_solved_in_the_folder_meanwhile_is_asked_about_again()
-> TestResult<()> {
    let task = SharedTask::titled(IDLE_TITLE, &[])?;
    let here = task.prepare_on(HERE)?;
    let elsewhere = task.prepare_on(ELSEWHERE)?;
    here.commit_files(&[CHANGED_FILE], OWN_TEXT)?;
    elsewhere.commit_files(&[CHANGED_FILE], PUSHED_TEXT)?;
    elsewhere.push()?;
    let server = approve_after(merge_and_keep_own_text, &here);

    let events = finish_step(&task, &server, GitBranchPusher)?;

    let has_told_why = has_logged(&events, "Merge conflict in plan.md");
    assert!(has_told_why, "{events:?}");
    assert_eq!(server.approval_requests().len(), 2);
    let pushed_file = format!("{}:{CHANGED_FILE}", here.branch);
    let pushed_text = run_git(&task.origin, &["show", &pushed_file])?;
    assert_eq!(pushed_text, OWN_TEXT);
    Ok(())
}
