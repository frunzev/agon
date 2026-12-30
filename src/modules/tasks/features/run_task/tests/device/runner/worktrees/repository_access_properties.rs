use std::path::Path;
use std::sync::Arc;

use agon_modules::projects::AgentAccess;
use agon_modules::tasks::RunOutcome;
use proptest::prelude::*;

use crate::run_task::device::runner::worktrees::access_checking_server::AccessCheckingServer;
use crate::support::runner::event_queries::failure_reasons;
use crate::support::runner::git_support::{
    list_pushed_branches, origins_folder,
};
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::server_refusals::refuse;
use crate::support::runner::support::{TestResult, to_case_error};

const ACCESS_CASES: u32 = 3;
const REPOSITORIES: [&str; 2] = ["app", "site"];
const STARTED_FILE: &str = "started.txt";

struct PushingRun {
    outcome: RunOutcome,
    server: Arc<AccessCheckingServer>,
    agent: ScriptedAgent,
}

fn push_from_repositories(
    repositories: &[&str],
    run_token: Option<String>,
    server: AccessCheckingServer,
) -> TestResult<PushingRun> {
    let access = AgentAccess::PushAfterApproval;
    let mut agent = ScriptedAgent::in_repositories(repositories, &[], access)?;
    agent.scenario.assignment.run_token = run_token;
    agent.run_shell(&format!(": > \"$AGENT_RECORDS/{STARTED_FILE}\""));
    agent.read_prompt();
    for repository in repositories {
        agent.write_file(&format!("{repository}/NOTES.md"), "new\n");
    }
    agent.finish();
    let server = Arc::new(server);
    let outcome = agent.run_on(&server)?;
    Ok(PushingRun {
        outcome,
        server,
        agent,
    })
}

fn name_address(repository: &str) -> String {
    format!("local.test/acme/{repository}")
}

fn count_pushed_branches(
    root: &Path,
    repositories: &[&str],
) -> TestResult<usize> {
    let mut pushed_count = 0;
    for repository in repositories {
        let address = name_address(repository);
        let origin = origins_folder(root).join(format!("{address}.git"));
        pushed_count += list_pushed_branches(&origin)?.len();
    }
    Ok(pushed_count)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ACCESS_CASES))]

    #[test]
    fn test_require_property_a_run_without_a_token_is_never_checked(
        repository_count in 1..=REPOSITORIES.len(),
    ) {
        let repositories = &REPOSITORIES[..repository_count];
        let server = AccessCheckingServer::allowing_checks(0);

        let run = push_from_repositories(repositories, None, server)
            .map_err(to_case_error)?;

        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        prop_assert!(run.server.access_requests().is_empty());
    }

    #[test]
    fn test_require_property_a_refusal_stops_the_run_at_once(
        repository_count in 1..=REPOSITORIES.len(),
        refused_check in any::<prop::sample::Index>(),
        run_token in "[a-z0-9]{8,24}",
    ) {
        let repositories = &REPOSITORIES[..repository_count];
        let allowed_checks = refused_check.index(repository_count * 2);
        let server = AccessCheckingServer::allowing_checks(allowed_checks);

        let run =
            push_from_repositories(repositories, Some(run_token), server)
                .map_err(to_case_error)?;

        let scenario = &run.agent.scenario;
        let events = run.server.events_of(scenario.assignment.run.id);
        let records = &scenario.folders.records;
        let has_started = records.join(STARTED_FILE).exists();
        let root = scenario.folders.temporary.path();
        let pushed_count = count_pushed_branches(root, repositories)
            .map_err(to_case_error)?;
        let expected_pushes = allowed_checks.saturating_sub(repository_count);
        let request_count = run.server.access_requests().len();
        prop_assert_eq!(run.outcome, RunOutcome::Failed);
        prop_assert_eq!(request_count, allowed_checks + 1);
        prop_assert_eq!(failure_reasons(&events), vec![refuse().to_string()]);
        prop_assert_eq!(has_started, allowed_checks >= repository_count);
        prop_assert_eq!(pushed_count, expected_pushes);
    }
}
