use super::agent_programs::AgentEnvironment;
use super::subscription_folders::SubscriptionFolders;
use crate::agents::shared::{
    AgentKind, AgentPlace, ExtraSubscription, ExtraSubscriptionNumber,
    LoginOwner,
};
use crate::devices::NodeError;

#[derive(Clone, Debug)]
pub struct LoginTarget {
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
        } else if self.uses_this_computer() {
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

    pub(super) const fn owner(&self) -> LoginOwner {
        LoginOwner {
            agent: self.agent,
            subscription: self.subscription,
        }
    }

    fn uses_this_computer(&self) -> bool {
        self.place == AgentPlace::LocalProcess
    }

    fn extra_subscription(&self) -> Option<ExtraSubscription> {
        let agent = self.agent;
        self.subscription
            .filter(|_number| self.uses_this_computer())
            .map(|number| ExtraSubscription { agent, number })
    }
}
