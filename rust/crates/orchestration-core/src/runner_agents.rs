use serde::{Deserialize, Serialize};

use crate::agent_place::AgentPlace;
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
    pub place: AgentPlace,
    pub state: AgentLoginState,
}
