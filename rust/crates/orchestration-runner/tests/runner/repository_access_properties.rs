use std::path::Path;
use std::sync::Arc;

use orchestration_api::work::RepositoryAccessRequest;
use orchestration_core::workspace::AgentAccess;
use orchestration_runner::run_executor::RunOutcome;
use proptest::prelude::*;

use crate::event_queries::failure_reasons;
use crate::executor_support::STEP_NAME;
use crate::git_support::{origins_folder, run_git};
use crate::person_server::PersonServer;
use crate::scripted_agent::ScriptedAgent;
use crate::server_refusals::refuse;
use crate::support::{TestResult, to_case_error};

const ACCESS_CASES: u32 = 6;
const REPOSITORIES: [&str; 2] = ["app", "site"];
const STARTED_FILE: &str = "started.txt";

struct PushingRun {
    outcome: RunOutcome,
    server: Arc<PersonServer>,
    agent: ScriptedAgent,
}

fn push_from_repositories(
    repositories: &[&str],
    run_token: Option<String>,
    server: PersonServer,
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
        let listing = ["branch", "--list", "--format=%(refname:short)"];
        let branches = run_git(&origin, &listing)?;
        pushed_count +=
            branches.lines().filter(|name| *name != "main").count();
    }
    Ok(pushed_count)
}

fn expected_requests(
    repositories: &[&str],
    run_token: &str,
) -> Vec<RepositoryAccessRequest> {
    let mut requests = Vec::new();
    for repository in repositories {
        requests.push(RepositoryAccessRequest {
            step_name: STEP_NAME.to_owned(),
            run_token: run_token.to_owned(),
            repository_address: name_address(repository),
        });
    }
    requests
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ACCESS_CASES))]

    #[test]
    fn test_require_property_a_token_is_shown_before_cloning_and_pushing(
        repository_count in 1..=REPOSITORIES.len(),
        run_token in proptest::option::of("[a-z0-9]{8,24}"),
    ) {
        let repositories = &REPOSITORIES[..repository_count];
        let server = PersonServer::answering(Vec::new());

        let run =
            push_from_repositories(repositories, run_token.clone(), server)
                .map_err(to_case_error)?;

        let mut expected = Vec::new();
        if let Some(run_token) = &run_token {
            let requests = expected_requests(repositories, run_token);
            expected = [requests.clone(), requests].concat();
        }
        let root = run.agent.scenario.folders.temporary.path();
        let pushed_count = count_pushed_branches(root, repositories)
            .map_err(to_case_error)?;
        prop_assert_eq!(run.outcome, RunOutcome::Finished);
        prop_assert_eq!(run.server.access_requests(), expected);
        prop_assert_eq!(pushed_count, repository_count);
    }

    #[test]
    fn test_require_property_a_refusal_stops_the_run_at_once(
        repository_count in 1..=REPOSITORIES.len(),
        refused_check in any::<prop::sample::Index>(),
        run_token in "[a-z0-9]{8,24}",
    ) {
        let repositories = &REPOSITORIES[..repository_count];
        let allowed_checks = refused_check.index(repository_count * 2);
        let server = PersonServer::allowing_access_checks(allowed_checks);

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
