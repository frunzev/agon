use std::env;
use std::path::PathBuf;

use orchestration_core::runner_agents::AgentLoginState;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_command::{CODEX_PROGRAM, GEMINI_PROGRAM};

use super::agent_keys::list_key_variables;
use super::login_status::read_claude_login;
use crate::runner_bridge::is_program_on_path;

const CODEX_STATUS_ARGUMENTS: [&str; 2] = ["login", "status"];
const GEMINI_FOLDER_NAME: &str = ".gemini";
const GEMINI_LOGIN_FILE_NAME: &str = "oauth_creds.json";

#[must_use]
pub fn read_login_state(agent: AgentKind) -> AgentLoginState {
    match agent {
        AgentKind::ClaudeCode => {
            read_claude_login().unwrap_or(AgentLoginState::Unknown)
        }
        AgentKind::Codex => read_codex_login(),
        AgentKind::GeminiCli => read_gemini_login(),
    }
}

fn read_codex_login() -> AgentLoginState {
    if !is_program_on_path(CODEX_PROGRAM) {
        return AgentLoginState::NotInstalled;
    }
    if has_key_in_environment(AgentKind::Codex) {
        return AgentLoginState::LoggedIn;
    }
    ask_codex()
}

#[cfg(unix)]
fn ask_codex() -> AgentLoginState {
    let Some(home) = env::home_dir() else {
        return AgentLoginState::Unknown;
    };
    let arguments = CODEX_STATUS_ARGUMENTS.map(str::to_owned);
    let answer = crate::reaper_safe_program::run_program(
        CODEX_PROGRAM,
        &arguments,
        &[],
        &home,
    );
    match answer {
        Ok(outcome) => describe_answer(outcome.has_succeeded()),
        Err(_) => AgentLoginState::Unknown,
    }
}

#[cfg(not(unix))]
fn ask_codex() -> AgentLoginState {
    let answer = std::process::Command::new(CODEX_PROGRAM)
        .args(CODEX_STATUS_ARGUMENTS)
        .output();
    match answer {
        Ok(output) => describe_answer(output.status.success()),
        Err(_) => AgentLoginState::Unknown,
    }
}

fn read_gemini_login() -> AgentLoginState {
    if !is_program_on_path(GEMINI_PROGRAM) {
        return AgentLoginState::NotInstalled;
    }
    let has_key = has_key_in_environment(AgentKind::GeminiCli);
    describe_answer(has_key || has_gemini_login_file())
}

#[must_use]
pub(super) fn has_gemini_login_file() -> bool {
    locate_gemini_login().is_some_and(|login_file| login_file.is_file())
}

fn locate_gemini_login() -> Option<PathBuf> {
    let home = env::home_dir()?;
    Some(home.join(GEMINI_FOLDER_NAME).join(GEMINI_LOGIN_FILE_NAME))
}

fn has_key_in_environment(agent: AgentKind) -> bool {
    list_key_variables(agent)
        .iter()
        .any(|variable| env::var_os(variable).is_some())
}

const fn describe_answer(is_logged_in: bool) -> AgentLoginState {
    if is_logged_in {
        return AgentLoginState::LoggedIn;
    }
    AgentLoginState::NotLoggedIn
}
