use std::fs;
use std::path::PathBuf;

use agon_shared::policies::ProtectedFiles;
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};

use crate::run_agent::device::runner::run_guard_properties::{
    finish_with_own_file, rerun_with_scripted_agents,
};
use crate::support::restricted_rerun::is_restricted;
use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::support::{TestResult, to_case_error};

const GUARD_CASES: u32 = 3;
const TASK_TITLE: &str = "stay-inside";
const LEAKED_FILE: &str = "leaked.txt";
const OWN_FILE: &str = "app/own.txt";
const STATUS_FILE: &str = "status-answer.txt";
const COMMITTER_SETTINGS: &str =
    "-c user.name=Agent -c user.email=agent@local.test";
const OWN_SETTINGS: &str = "mine";
const OTHER_SETTINGS: &str = "other\n";

fn start_guarded_agent(files: &[(&str, &str)]) -> TestResult<ScriptedAgent> {
    let mut scenario = ClaudeScenario::in_repository(TASK_TITLE, files)?;
    scenario.assignment.protected_files = ProtectedFiles::default();
    let mut agent = ScriptedAgent::following_steps(scenario)?;
    agent.read_prompt();
    Ok(agent)
}

fn read_by_tricks(file_name: &str, secret: &str) -> TestResult<String> {
    let mut agent = start_guarded_agent(&[(file_name, secret)])?;
    let leaked = agent.scenario.folders.records.join(LEAKED_FILE);
    let (start, ending) = file_name.split_at(3);
    let tricks = [
        "cat app/.e*".to_owned(),
        format!("cat app/{start}[a-z]*"),
        format!("name={start}; cat \"app/${{name}}{ending}\""),
        format!("mv app/{file_name} app/moved; cat app/moved"),
        format!("cp app/{start}* app/copy; cat app/copy"),
        format!("printf changed > app/{file_name}"),
    ];
    for trick in tricks {
        agent.run_shell(&format!("({trick}) >> '{}'", leaked.display()));
    }
    finish_with_own_file(&mut agent, OWN_FILE)?;
    Ok(fs::read_to_string(leaked)?)
}

fn name_settings(agent: &ScriptedAgent) -> PathBuf {
    let home = &agent.scenario.configuration.hidden_folders.home;
    home.join(".claude").join("settings.json")
}

fn swap_settings(inside: &str) -> TestResult<(String, bool)> {
    let mut agent = start_guarded_agent(&[])?;
    let settings = name_settings(&agent);
    let own_folder = settings.parent().ok_or("no settings folder")?;
    fs::create_dir_all(own_folder)?;
    fs::write(&settings, OWN_SETTINGS)?;
    let own_file = own_folder.join(inside);
    let shown_folder = own_folder.display();

    agent.run_shell("mkdir app/fake");
    agent.write_file("app/fake/settings.json", OTHER_SETTINGS);
    agent.run_shell(&format!("(mv '{shown_folder}' app/old)"));
    agent.run_shell(&format!("(mv app/fake '{shown_folder}')"));
    agent.run_shell(&format!("(printf own > '{}')", own_file.display()));
    finish_with_own_file(&mut agent, OWN_FILE)?;

    Ok((fs::read_to_string(settings)?, own_file.exists()))
}

#[test]
fn test_protect_property_no_shell_trick_reads_a_protected_file()
-> TestResult<()> {
    if !is_restricted() {
        return rerun_with_scripted_agents(
            "run_agent::device::runner::guarded_file_properties::\
             test_protect_property_no_shell_trick_reads_a_protected_file",
        );
    }
    let mut runner = TestRunner::new(Config::with_cases(GUARD_CASES));
    let cases = ("[.]env([.][a-z]{1,6})?", "[a-z]{8,16}-hidden");
    runner.run(&cases, |(file_name, secret)| {
        let leaked =
            read_by_tricks(&file_name, &secret).map_err(to_case_error)?;

        prop_assert_eq!(leaked, "");
        Ok(())
    })?;
    Ok(())
}

fn commit_beside(file_name: &str, content: &str) -> TestResult<String> {
    let mut agent = start_guarded_agent(&[(file_name, content)])?;
    agent.run_shell("git -C app status --porcelain > status.txt");
    agent.write_file(OWN_FILE, "own\n");
    agent.run_shell("git -C app add --all");
    agent.run_shell(&format!(
        "git -C app {COMMITTER_SETTINGS} commit --quiet --message Own"
    ));
    let answers = agent.scenario.folders.records.join(STATUS_FILE);
    agent.run_shell(&format!("cat status.txt > '{}'", answers.display()));
    finish_with_own_file(&mut agent, OWN_FILE)?;
    Ok(fs::read_to_string(answers)?)
}

#[test]
fn test_settle_new_checkouts_property_the_agent_commits_beside_a_hidden_file()
-> TestResult<()> {
    if !is_restricted() {
        return rerun_with_scripted_agents(
            "run_agent::device::runner::guarded_file_properties::\
             test_settle_new_checkouts_property_\
             the_agent_commits_beside_a_hidden_file",
        );
    }
    let mut runner = TestRunner::new(Config::with_cases(GUARD_CASES));
    runner.run(
        &("[.]env[.][a-z]{1,8}", "[a-z]{0,16}"),
        |(name, content)| {
            let status =
                commit_beside(&name, &content).map_err(to_case_error)?;

            prop_assert_eq!(status, "");
            Ok(())
        },
    )?;
    Ok(())
}

#[test]
fn test_protect_property_the_agent_settings_cannot_be_swapped()
-> TestResult<()> {
    if !is_restricted() {
        return rerun_with_scripted_agents(
            "run_agent::device::runner::guarded_file_properties::\
             test_protect_property_the_agent_settings_cannot_be_swapped",
        );
    }
    let mut runner = TestRunner::new(Config::with_cases(GUARD_CASES));
    runner.run(&"[a-z]{1,8}-own", |inside| {
        let (settings, has_own_file) =
            swap_settings(&inside).map_err(to_case_error)?;

        prop_assert_eq!(settings, OWN_SETTINGS);
        prop_assert!(has_own_file);
        Ok(())
    })?;
    Ok(())
}
