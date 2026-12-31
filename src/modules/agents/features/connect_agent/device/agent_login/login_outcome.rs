use agon_shared::processes::ProcessExit;

use crate::agents::features::connect_agent::{
    AgentCredential, AgentCredentialKind,
};
use crate::agents::shared::{AgentKind, AgentPlace, describe_agent_kind};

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
        (AgentPlace::Container, Some(token))
            if agent == AgentKind::ClaudeCode =>
        {
            connect_with(token)
        }
        _ if tells_login_by_exit(agent, place)
            && *exit == ProcessExit::Succeeded =>
        {
            LoginOutcome::LoggedIn
        }
        _ => LoginOutcome::Failed(describe_loginless_exit(agent, exit)),
    }
}

fn tells_login_by_exit(agent: AgentKind, place: AgentPlace) -> bool {
    match agent {
        AgentKind::Codex => true,
        AgentKind::ClaudeCode => place == AgentPlace::LocalProcess,
        AgentKind::GeminiCli => false,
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
