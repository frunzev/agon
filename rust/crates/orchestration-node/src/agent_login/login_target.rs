use orchestration_core::agent_place::AgentPlace;
use orchestration_core::agent_subscription::{
    ExtraSubscription, ExtraSubscriptionNumber,
};
use orchestration_core::workflow::AgentKind;

use super::agent_programs::AgentEnvironment;
use super::subscription_folders::SubscriptionFolders;
use crate::node_error::NodeError;

#[derive(Clone, Debug)]
pub(crate) struct LoginTarget {
    pub(crate) agent: AgentKind,
    pub(crate) subscription: Option<ExtraSubscriptionNumber>,
    pub(crate) place: AgentPlace,
    pub(crate) environment: AgentEnvironment,
    pub(crate) folders: SubscriptionFolders,
}

impl LoginTarget {
    pub(super) fn create_folder(&self) -> Result<(), NodeError> {
        if let Some(subscription) = self.extra_subscription() {
            self.folders.create(subscription)?;
        }
        Ok(())
    }

    pub(super) fn keep_folder(&self) -> Result<(), NodeError> {
        if let Some(subscription) = self.extra_subscription() {
            self.folders.keep_finished_login(subscription)?;
        } else {
            self.folders.use_again(self.agent)?;
        }
        Ok(())
    }

    pub(super) fn discard_folder(&self) -> Result<(), NodeError> {
        if let Some(subscription) = self.extra_subscription() {
            self.folders.discard_unfinished_login(subscription)?;
        }
        Ok(())
    }

    fn extra_subscription(&self) -> Option<ExtraSubscription> {
        let agent = self.agent;
        self.subscription
            .map(|number| ExtraSubscription { agent, number })
    }
}
