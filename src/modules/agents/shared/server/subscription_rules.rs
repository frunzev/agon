use agon_shared::answering::ServerError;

use crate::agents::shared::{
    AgentChoice, AgentLoginState, AgentPlace, ExtraSubscription,
    describe_subscription, read_step_choice,
};
use crate::tasks::{RunStep, Runner, Task, TaskDoer, find_agent};
use crate::workflows::Workflow;

pub fn check_subscription_place(
    task: &Task,
    choice: &AgentChoice,
) -> Result<(), ServerError> {
    let is_in_container = task.agent_place == Some(AgentPlace::Container);
    if is_in_container && choice.subscription.is_some() {
        let name = describe_subscription(choice.agent, choice.subscription);
        return Err(ServerError::Invalid(format!(
            "{name} runs only as a local process"
        )));
    }
    Ok(())
}

#[must_use]
pub fn find_step_subscription(
    task: &Task,
    workflow: Option<&Workflow>,
    step: &RunStep,
) -> Option<ExtraSubscription> {
    match &task.doer {
        TaskDoer::OneAgent(choice) => choice.extra_subscription(),
        TaskDoer::Workflow { .. } => {
            let step_agent = find_agent(workflow?, step)?;
            read_step_choice(step_agent)?.extra_subscription()
        }
    }
}

#[must_use]
pub fn keep_runners_with_subscription(
    runners: &[Runner],
    subscription: Option<ExtraSubscription>,
) -> Vec<Runner> {
    let Some(subscription) = subscription else {
        return runners.to_vec();
    };
    let mut able_runners = Vec::new();
    for runner in runners {
        if is_logged_in_to(runner, subscription) {
            able_runners.push(runner.clone());
        }
    }
    able_runners
}

fn is_logged_in_to(runner: &Runner, subscription: ExtraSubscription) -> bool {
    runner.agents.iter().any(|reported| {
        reported.agent == subscription.agent
            && reported.subscription == Some(subscription.number)
            && reported.place == AgentPlace::LocalProcess
            && reported.state == AgentLoginState::LoggedIn
    })
}
