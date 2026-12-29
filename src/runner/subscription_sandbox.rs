use std::path::Path;

use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::agent_subscription::describe_subscription;
use orchestration_core::device::SandboxKind;
use orchestration_hub::subscription_folders::{
    build_subscription_environment, is_agent_removed,
    locate_subscription_folder,
};
use thiserror::Error;

use crate::agent_sandbox::AgentSandbox;

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum SubscriptionProblem {
    #[error("{0} runs only as a local process")]
    OutsideLocalProcess(String),
    #[error("{0} is not logged in on this runner")]
    NotLoggedIn(String),
}

#[must_use]
pub fn find_wanted_place(
    task_place: Option<AgentPlace>,
    choice: &AgentChoice,
) -> Option<AgentPlace> {
    if task_place.is_none() && choice.subscription.is_some() {
        return Some(AgentPlace::LocalProcess);
    }
    task_place
}

pub fn enter_subscription(
    sandbox: AgentSandbox,
    choice: &AgentChoice,
    runner_data: &Path,
) -> Result<AgentSandbox, SubscriptionProblem> {
    let name = describe_subscription(choice.agent, choice.subscription);
    let Some(subscription) = choice.extra_subscription() else {
        if is_agent_removed(runner_data, choice.agent) {
            return Err(SubscriptionProblem::NotLoggedIn(name));
        }
        return Ok(sandbox);
    };
    if sandbox.kind != SandboxKind::LocalProcess {
        return Err(SubscriptionProblem::OutsideLocalProcess(name));
    }
    let folder = locate_subscription_folder(runner_data, subscription);
    if !folder.is_dir() {
        return Err(SubscriptionProblem::NotLoggedIn(name));
    }

    let mut environment = sandbox.environment.clone();
    environment.extend(build_subscription_environment(choice.agent, &folder));
    Ok(AgentSandbox {
        environment,
        ..sandbox
    })
}
