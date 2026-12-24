use orchestration_core::agent_kind_label::describe_agent_kind;
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::process_supervisor::ProcessExit;

use crate::agent_credentials::{AgentCredential, AgentCredentialKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoginOutcome {
    LoggedIn,
    Connected(AgentCredential),
    Failed(String),
}

#[must_use]
pub fn decide_login_outcome(
    agent: AgentKind,
    place: AgentPlace,
    exit: &ProcessExit,
    seen_token: Option<&str>,
) -> LoginOutcome {
    match (place, seen_token) {
        (AgentPlace::Container, Some(token)) => connect_with(token),
        (AgentPlace::LocalProcess, _)
            if agent != AgentKind::GeminiCli
                && *exit == ProcessExit::Succeeded =>
        {
            LoginOutcome::LoggedIn
        }
        (AgentPlace::Container, None) | (AgentPlace::LocalProcess, _) => {
            LoginOutcome::Failed(describe_loginless_exit(agent, exit))
        }
    }
}

fn connect_with(token: &str) -> LoginOutcome {
    match AgentCredential::new(AgentCredentialKind::LongLivedToken, token) {
        Ok(credential) => LoginOutcome::Connected(credential),
        Err(problem) => LoginOutcome::Failed(problem.to_string()),
    }
}

fn describe_loginless_exit(agent: AgentKind, exit: &ProcessExit) -> String {
    let agent_name = describe_agent_kind(agent);
    match exit {
        ProcessExit::Succeeded => {
            format!("{agent_name} finished without a login")
        }
        ProcessExit::FailedWithCode(code) => {
            format!("{agent_name} stopped with code {code}")
        }
        ProcessExit::KilledBySignal(signal) => {
            format!("{agent_name} was ended by a signal: {signal}")
        }
    }
}
