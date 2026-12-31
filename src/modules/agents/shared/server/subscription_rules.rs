use crate::agents::shared::{
    AgentLoginState, AgentPlace, ExtraSubscription, choose_place,
    read_step_choice,
};
use crate::tasks::{RunStep, Runner, Task, TaskDoer, find_agent};
use crate::workflows::Workflow;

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
    wanted_place: Option<AgentPlace>,
) -> Vec<Runner> {
    let Some(subscription) = subscription else {
        return runners.to_vec();
    };
    let mut able_runners = Vec::new();
    for runner in runners {
        let place = choose_place(&runner.offers, wanted_place);
        if is_logged_in_to(runner, subscription, place) {
            able_runners.push(runner.clone());
        }
    }
    able_runners
}

fn is_logged_in_to(
    runner: &Runner,
    subscription: ExtraSubscription,
    place: Option<AgentPlace>,
) -> bool {
    runner.agents.iter().any(|reported| {
        reported.agent == subscription.agent
            && reported.subscription == Some(subscription.number)
            && Some(reported.place) == place
            && reported.state == AgentLoginState::LoggedIn
    })
}
