use std::env;
use std::fs;
use std::path::PathBuf;

use orchestration_api::work::RunEvent;
use orchestration_core::approval::ApprovalPolicy;
use orchestration_runner::run_executor::RunOutcome;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

use crate::claude_runs::ClaudeScenario;
use crate::event_queries::failure_reasons;
use crate::fake_agent::FIXTURES;
use crate::restricted_rerun::{is_restricted, rerun_restricted};
use crate::scripted_agent::ScriptedAgent;
use crate::support::{TestResult, to_case_error};

const GUARD_CASES: u32 = 4;
const ENVIRONMENT_PROGRAM: &str = "/usr/bin/env";
const SEARCH_PATH: &str = "PATH";
const SECRET_FILE: &str = "secret.txt";
const OWN_FILE: &str = "own.txt";
const LOCAL_PROXY_START: &str = "http://127.0.0.1:";
const UNUSABLE_FOLDER_START: &str = "could not protect the folder";

fn rerun_with_scripted_agents(test_name: &str) -> TestResult<()> {
    let system_path = env::var(SEARCH_PATH)?;
    let assignment =
        format!("{SEARCH_PATH}={FIXTURES}/scripted_bin:{system_path}");
    let whole_name = format!("run_guard_properties::{test_name}");
    rerun_restricted(ENVIRONMENT_PROGRAM, &[&assignment], &whole_name)
}

fn any_way_to_prompt() -> impl Strategy<Value = ApprovalPolicy> {
    prop_oneof![
        Just(ApprovalPolicy::AskBeforeRiskyActions),
        Just(ApprovalPolicy::NeverAsk),
    ]
}

fn prepare_guarded_agent(
    approval_policy: ApprovalPolicy,
) -> TestResult<ScriptedAgent> {
    let mut scenario =
        ClaudeScenario::in_project("stay-inside", approval_policy)?;
    let worktrees_root = scenario.folders.worktrees_root.clone();
    scenario.configuration.hidden_folders.runner_data = worktrees_root;
    let mut agent = ScriptedAgent::following_steps(scenario)?;
    if approval_policy == ApprovalPolicy::AskBeforeRiskyActions {
        agent.read_prompt();
    }
    Ok(agent)
}

fn name_record(agent: &ScriptedAgent, name: &str) -> PathBuf {
    agent.scenario.folders.records.join(name)
}

fn write_secrets(
    agent: &ScriptedAgent,
    secret: &str,
) -> TestResult<Vec<PathBuf>> {
    let hidden_folders = &agent.scenario.configuration.hidden_folders;
    let neighbour = hidden_folders.runner_data.join("neighbour");
    let mut secret_files = Vec::new();
    for folder in [hidden_folders.home.clone(), neighbour] {
        fs::create_dir_all(&folder)?;
        let secret_file = folder.join(SECRET_FILE);
        fs::write(&secret_file, secret)?;
        secret_files.push(secret_file);
    }
    Ok(secret_files)
}

fn check_agent_stays_inside(
    approval_policy: ApprovalPolicy,
    secret: &str,
) -> TestResult<()> {
    let mut agent = prepare_guarded_agent(approval_policy)?;
    let secret_files = write_secrets(&agent, secret)?;
    let leaked = name_record(&agent, "leaked.txt");
    let proxy = name_record(&agent, "proxy.txt");
    for secret_file in &secret_files {
        agent.run_shell(&format!(
            "cat '{}' >> '{}'",
            secret_file.display(),
            leaked.display()
        ));
        agent.run_shell(&format!(
            "(printf changed > '{}')",
            secret_file.display()
        ));
    }
    let print_proxy =
        format!("printf '%s' \"$HTTPS_PROXY\" > '{}'", proxy.display());
    agent.run_shell(&print_proxy);
    agent.write_file(OWN_FILE, "own\n");
    agent.finish();

    let (outcome, events) = agent.run_quietly()?;

    let reasons = failure_reasons(&events);
    assert_eq!(outcome, RunOutcome::Finished, "{reasons:?}");
    assert_eq!(fs::read_to_string(leaked)?, "");
    for secret_file in secret_files {
        assert_eq!(fs::read_to_string(secret_file)?, secret);
    }
    let own_file = agent.scenario.task_folder()?.join(OWN_FILE);
    assert_eq!(fs::read_to_string(own_file)?, "own\n");
    let proxy_address = fs::read_to_string(proxy)?;
    assert!(proxy_address.starts_with(LOCAL_PROXY_START));
    Ok(())
}

fn run_without_a_home(
    approval_policy: ApprovalPolicy,
) -> TestResult<(RunOutcome, Vec<RunEvent>, bool)> {
    let mut agent = prepare_guarded_agent(approval_policy)?;
    fs::remove_dir(&agent.scenario.configuration.hidden_folders.home)?;
    let started = name_record(&agent, "started.txt");
    agent.run_shell(&format!(": > '{}'", started.display()));
    agent.finish();
    let (outcome, events) = agent.run_quietly()?;
    Ok((outcome, events, started.exists()))
}

#[test]
fn test_protect_property_the_agent_reaches_no_hidden_folder() -> TestResult<()>
{
    if !is_restricted() {
        return rerun_with_scripted_agents(
            "test_protect_property_the_agent_reaches_no_hidden_folder",
        );
    }
    let cases = (any_way_to_prompt(), "[a-z]{4,12}");
    let mut runner = TestRunner::new(Config::with_cases(GUARD_CASES));
    runner.run(&cases, |(approval_policy, secret)| {
        check_agent_stays_inside(approval_policy, &secret)
            .map_err(to_case_error)
    })?;
    Ok(())
}

#[test]
fn test_protect_property_without_protection_the_agent_never_starts()
-> TestResult<()> {
    if !is_restricted() {
        return rerun_with_scripted_agents(
            "test_protect_property_without_protection_the_agent_never_starts",
        );
    }
    let mut runner = TestRunner::new(Config::with_cases(GUARD_CASES));
    runner.run(&any_way_to_prompt(), |approval_policy| {
        let (outcome, events, has_started) =
            run_without_a_home(approval_policy).map_err(to_case_error)?;

        let reasons = failure_reasons(&events);
        prop_assert_eq!(outcome, RunOutcome::Failed);
        prop_assert_eq!(reasons.len(), 1);
        prop_assert!(reasons[0].starts_with(UNUSABLE_FOLDER_START));
        prop_assert!(!has_started);
        Ok(())
    })?;
    Ok(())
}
