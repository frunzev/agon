use serde::{Deserialize, Serialize};

use super::agent_kind::AgentKind;
use super::agent_subscription::{ExtraSubscription, ExtraSubscriptionNumber};
use crate::workflows::WorkflowAgent;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AgentEffort {
    Low,
    Medium,
    High,
    #[serde(rename = "xhigh")]
    ExtraHigh,
    Max,
}

impl AgentEffort {
    #[must_use]
    pub const fn name_for_programs(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::ExtraHigh => "xhigh",
            Self::Max => "max",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentChoice {
    pub agent: AgentKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<ExtraSubscriptionNumber>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effort: Option<AgentEffort>,
}

impl AgentChoice {
    #[must_use]
    pub const fn plain(agent: AgentKind) -> Self {
        Self {
            agent,
            subscription: None,
            model: None,
            effort: None,
        }
    }

    #[must_use]
    pub fn extra_subscription(&self) -> Option<ExtraSubscription> {
        let number = self.subscription?;
        Some(ExtraSubscription {
            agent: self.agent,
            number,
        })
    }

    #[must_use]
    pub fn has_same_subscription(&self, other: &Self) -> bool {
        self.agent == other.agent && self.subscription == other.subscription
    }
}

#[must_use]
pub fn read_step_choice(step: &WorkflowAgent) -> Option<AgentChoice> {
    Some(AgentChoice {
        agent: step.kind?,
        subscription: step.subscription,
        model: step.model.clone(),
        effort: step.effort,
    })
}
