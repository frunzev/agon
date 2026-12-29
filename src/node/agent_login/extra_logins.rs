use orchestration_core::agent_place::AgentPlace;
use orchestration_core::runner_agents::RunnerAgent;

use super::local_logins::ask_in_time;
use super::subscription_folders::SubscriptionFolders;
use crate::node_error::NodeError;

pub(super) async fn check_extra_logins(
    folders: &SubscriptionFolders,
) -> Result<Vec<RunnerAgent>, NodeError> {
    let mut asked = Vec::new();
    for subscription in folders.list()? {
        let environment = folders.build_environment(subscription);
        let asking = ask_in_time(subscription.agent, environment);
        asked.push((subscription, tokio::spawn(asking)));
    }

    let mut extra_logins = Vec::new();
    for (subscription, asking) in asked {
        extra_logins.push(RunnerAgent {
            agent: subscription.agent,
            subscription: Some(subscription.number),
            place: AgentPlace::LocalProcess,
            state: asking.await?,
        });
    }
    Ok(extra_logins)
}
