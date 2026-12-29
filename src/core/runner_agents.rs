use serde::{Deserialize, Serialize};

use crate::agent_place::AgentPlace;
use crate::agent_subscription::ExtraSubscriptionNumber;
use crate::workflow::AgentKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentLoginState {
    LoggedIn,
    NotLoggedIn,
    NotInstalled,
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunnerAgent {
    pub agent: AgentKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<ExtraSubscriptionNumber>,
    pub place: AgentPlace,
    pub state: AgentLoginState,
}
