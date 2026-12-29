use std::env;
use std::path::PathBuf;

use orchestration_core::runner_agents::AgentLoginState;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_command::{CODEX_PROGRAM, GEMINI_PROGRAM};
use orchestration_hub::subscription_folders::GEMINI_FOLDER_VARIABLE;

use super::agent_keys::list_key_variables;
use super::agent_programs::{AgentEnvironment, has_program_succeeded};
use super::login_status::read_claude_login;
use crate::runner_bridge::is_program_on_path;

const CODEX_STATUS_ARGUMENTS: [&str; 2] = ["login", "status"];
const GEMINI_FOLDER_NAME: &str = ".gemini";
const GEMINI_LOGIN_FILE_NAME: &str = "oauth_creds.json";

#[must_use]
pub fn read_login_state(
    agent: AgentKind,
    environment: &AgentEnvironment,
) -> AgentLoginState {
    match agent {
        AgentKind::ClaudeCode => {
            read_claude_login(environment).unwrap_or(AgentLoginState::Unknown)
        }
        AgentKind::Codex => read_codex_login(environment),
        AgentKind::GeminiCli => read_gemini_login(environment),
    }
}

fn read_codex_login(environment: &AgentEnvironment) -> AgentLoginState {
    if !is_program_on_path(CODEX_PROGRAM) {
        return AgentLoginState::NotInstalled;
    }
    if has_key(AgentKind::Codex, environment) {
        return AgentLoginState::LoggedIn;
    }
    let answer = has_program_succeeded(
        CODEX_PROGRAM,
        &CODEX_STATUS_ARGUMENTS,
        environment,
    );
    answer.map_or(AgentLoginState::Unknown, describe_answer)
}

fn read_gemini_login(environment: &AgentEnvironment) -> AgentLoginState {
    if !is_program_on_path(GEMINI_PROGRAM) {
        return AgentLoginState::NotInstalled;
    }
    let has_key = has_key(AgentKind::GeminiCli, environment);
    describe_answer(has_key || has_gemini_login_file(environment))
}

#[must_use]
pub(super) fn has_gemini_login_file(environment: &AgentEnvironment) -> bool {
    locate_gemini_login(environment)
        .is_some_and(|login_file| login_file.is_file())
}

fn locate_gemini_login(environment: &AgentEnvironment) -> Option<PathBuf> {
    let gemini_home = match environment.get(GEMINI_FOLDER_VARIABLE) {
        Some(subscription_folder) => PathBuf::from(subscription_folder),
        None => env::home_dir()?,
    };
    let gemini_folder = gemini_home.join(GEMINI_FOLDER_NAME);
    Some(gemini_folder.join(GEMINI_LOGIN_FILE_NAME))
}

fn has_key(agent: AgentKind, environment: &AgentEnvironment) -> bool {
    list_key_variables(agent).iter().any(|variable| {
        match environment.get(*variable) {
            Some(own_key) => !own_key.is_empty(),
            None => env::var_os(variable).is_some(),
        }
    })
}

const fn describe_answer(is_logged_in: bool) -> AgentLoginState {
    if is_logged_in {
        return AgentLoginState::LoggedIn;
    }
    AgentLoginState::NotLoggedIn
}
