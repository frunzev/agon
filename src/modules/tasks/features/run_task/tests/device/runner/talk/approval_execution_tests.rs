use std::path::PathBuf;
use std::sync::Arc;

use agon_modules::projects::AgentAccess;
use agon_modules::tasks::{
    ApprovalAction, ApprovalDecision, CreateApprovalRequest, RunAssignment,
    RunEvent, RunOutcome, StepStatus, Task,
};
use agon_shared::policies::ApprovalPolicy;
use proptest::prelude::*;
use proptest::sample::select;

use crate::support::runner::approval_strategies::{any_decision, any_policy};
use crate::support::runner::assignments::{assignment_for, claude_task};
use crate::support::runner::event_queries::{
    branches, chat_texts, has_status, step_statuses,
};
use crate::support::runner::executor_support::{
    RUN_NUMBER, STEP_NAME, execute_in_folders, finish_in_folders,
    server_answering, server_cancelling_at_approval, step_status_pairs,
};
use crate::support::runner::fake_agent::{
    AgentFolders, prepare_agent_folders,
};
use crate::support::runner::fake_server::FakeServer;
use crate::support::runner::git_support::{
    branch_subjects, create_bare_origin, list_pushed_branches,
    list_pushed_commits, repository_at,
};
use crate::support::runner::server_rules::ApprovalAnswer;
use crate::support::runner::support::{TestResult, to_case_error};

const COMMITTING_TITLE: &str = "add-feature\nplease-commit";
const IDLE_TITLE: &str = "look-around";
const AGENT_COMMIT: &str = "Change by add-feature";
const ASKING_WORK: [&str; 2] = ["please-ask", "please-commit"];
const DENIED_WORD: &str = "denied";

struct PushedPlace {
    branch: String,
    repository_address: String,
}

struct PushScenario {
    folders: AgentFolders,
    origin: PathBuf,
    assignment: RunAssignment,
}

fn prepare_push_scenario(
    title: &str,
    approval_policy: ApprovalPolicy,
    agent_access: AgentAccess,
) -> TestResult<PushScenario> {
    let folders = prepare_agent_folders()?;
    let origin = create_bare_origin(folders.temporary.path(), "app", &[])?;
    let repository = repository_at(&origin, agent_access);
    let task = Task {
        approval_policy: Some(approval_policy),
        ..claude_task(RUN_NUMBER, title)
    };
    let assignment = assignment_for(task, None, vec![repository], RUN_NUMBER)?;
    Ok(PushScenario {
        folders,
        origin,
        assignment,
    })
}

fn prepare_asking_push_scenario() -> TestResult<PushScenario> {
    let policy = ApprovalPolicy::AskBeforeRiskyActions;
    let access = AgentAccess::PushAfterApproval;
    prepare_push_scenario(COMMITTING_TITLE, policy, access)
}

async fn execute_push(
    scenario: &PushScenario,
    server: &Arc<FakeServer>,
) -> TestResult<(RunOutcome, Vec<RunEvent>)> {
    let assignment = &scenario.assignment;
    let outcome =
        execute_in_folders(&scenario.folders, assignment, server).await?;
    Ok((outcome, server.events_of(assignment.run.id)))
}

fn read_pushed_place(
    scenario: &PushScenario,
    events: &[RunEvent],
) -> TestResult<PushedPlace> {
    let branch = branches(events).pop().ok_or("no worktree branch")?;
    let project = scenario.assignment.project.as_ref().ok_or("no project")?;
    let repository_address = project.repositories[0].address.clone();
    Ok(PushedPlace {
        branch,
        repository_address,
    })
}

#[tokio::test(flavor = "multi_thread")]
async fn pushes_approved_commits_to_the_origin() -> TestResult<()> {
    let scenario = prepare_asking_push_scenario()?;
    let run_id = scenario.assignment.run.id;
    let server = server_answering(ApprovalDecision::Approved);

    let (outcome, events) = execute_push(&scenario, &server).await?;

    let push_place = read_pushed_place(&scenario, &events)?;
    let branch = push_place.branch;
    let expected_request = CreateApprovalRequest {
        id: None,
        run_id: Some(run_id),
        action: ApprovalAction::PushCommits {
            repository: push_place.repository_address,
            branch: branch.clone(),
            commits: list_pushed_commits(&scenario.origin, &branch)?,
        },
    };
    let expected_statuses = step_status_pairs(&[
        StepStatus::Running,
        StepStatus::WaitingForApproval,
        StepStatus::Done,
    ]);
    assert_eq!(outcome, RunOutcome::Finished);
    assert_eq!(server.approval_requests(), vec![expected_request]);
    assert!(
        branch_subjects(&scenario.origin, &branch)?
            .contains(&AGENT_COMMIT.to_string())
    );
    assert_eq!(step_statuses(&events), expected_statuses);
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn keeps_denied_commits_local_and_says_so() -> TestResult<()> {
    let scenario = prepare_asking_push_scenario()?;
    let server = server_answering(ApprovalDecision::Denied);

    let (outcome, events) = execute_push(&scenario, &server).await?;

    let push_place = read_pushed_place(&scenario, &events)?;
    let expected_note = format!(
        "You denied the push to {} in {}, so nothing was pushed.",
        push_place.branch, push_place.repository_address
    );
    assert_eq!(outcome, RunOutcome::Finished);
    let pushed_branches = list_pushed_branches(&scenario.origin)?;
    assert_eq!(pushed_branches, Vec::<String>::new());
    assert!(chat_texts(&events).contains(&expected_note));
    assert!(has_status(&events, StepStatus::Done));
    assert!(!events.contains(&RunEvent::Finished));
    Ok(())
}

#[tokio::test(flavor = "multi_thread")]
async fn pushes_nothing_when_cancelled_during_the_approval() -> TestResult<()>
{
    let scenario = prepare_asking_push_scenario()?;
    let server = server_cancelling_at_approval();

    let (outcome, events) = execute_push(&scenario, &server).await?;

    let waiting = (STEP_NAME.to_string(), StepStatus::WaitingForApproval);
    assert_eq!(outcome, RunOutcome::Cancelled);
    let pushed_branches = list_pushed_branches(&scenario.origin)?;
    assert_eq!(pushed_branches, Vec::<String>::new());
    assert_eq!(step_statuses(&events).last(), Some(&waiting));
    assert!(!events.contains(&RunEvent::Finished));
    Ok(())
}

fn any_access() -> impl Strategy<Value = AgentAccess> {
    prop_oneof![
        Just(AgentAccess::PushAfterApproval),
        Just(AgentAccess::ReadOnly),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_execute_property_pushes_exactly_when_policy_and_decision_allow(
        approval_policy in any_policy(),
        decision in any_decision(),
        agent_access in any_access(),
        makes_commit in any::<bool>(),
    ) {
        let title = if makes_commit { COMMITTING_TITLE } else { IDLE_TITLE };
        let scenario =
            prepare_push_scenario(title, approval_policy, agent_access)
                .map_err(to_case_error)?;
        let server = server_answering(decision);

        let outcome = finish_in_folders(
            &scenario.folders,
            &scenario.assignment,
            &server,
        )?;

        let may_push =
            makes_commit && agent_access == AgentAccess::PushAfterApproval;
        let must_ask = may_push
            && approval_policy == ApprovalPolicy::AskBeforeRiskyActions;
        let is_pushed = may_push
            && (!must_ask || decision == ApprovalDecision::Approved);
        prop_assert_eq!(outcome, RunOutcome::Finished);
        let approval_request_count = server.approval_requests().len();
        prop_assert_eq!(approval_request_count, usize::from(must_ask));
        let pushed_branches =
            list_pushed_branches(&scenario.origin).map_err(to_case_error)?;
        prop_assert_eq!(pushed_branches.len(), usize::from(is_pushed));
    }

    #[test]
    fn test_ask_for_approval_property_a_withdrawn_request_ends_the_step(
        agent_name in "[a-z]{3,9}",
        work in select(&ASKING_WORK[..]),
    ) {
        let title = format!("{agent_name}\n{work}");
        let policy = ApprovalPolicy::AskBeforeRiskyActions;
        let access = AgentAccess::PushAfterApproval;
        let scenario = prepare_push_scenario(&title, policy, access)
            .map_err(to_case_error)?;
        let server = FakeServer::with_queue(Vec::new())
            .answering_approvals(ApprovalAnswer::Withdraw);
        let server = Arc::new(server);

        let outcome = finish_in_folders(
            &scenario.folders,
            &scenario.assignment,
            &server,
        )?;

        let events = server.events_of(scenario.assignment.run.id);
        let statuses = step_statuses(&events);
        let waiting = (STEP_NAME.to_string(), StepStatus::WaitingForApproval);
        prop_assert_eq!(outcome, RunOutcome::Cancelled);
        prop_assert_eq!(server.approval_requests().len(), 1);
        prop_assert_eq!(statuses.last(), Some(&waiting));
        for text in chat_texts(&events) {
            prop_assert!(!text.contains(DENIED_WORD), "{}", text);
        }
        let pushed_branches =
            list_pushed_branches(&scenario.origin).map_err(to_case_error)?;
        prop_assert!(pushed_branches.is_empty(), "{:?}", pushed_branches);
    }
}
