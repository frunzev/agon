use serde::{Deserialize, Serialize};
use thiserror::Error;

use super::agent_catalog::AGENT_CATALOG;
use super::agent_kind::AgentKind;
use super::agent_kind_label::{describe_agent_kind, label_agent_kind};

const LOWEST_EXTRA_NUMBER: u32 = 2;
const LABEL_SEPARATOR: &str = "-";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("one more subscription starts at {LOWEST_EXTRA_NUMBER}, not {0}")]
pub struct NotAnExtraNumber(u32);

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(try_from = "u32", into = "u32")]
pub struct ExtraSubscriptionNumber(u32);

impl TryFrom<u32> for ExtraSubscriptionNumber {
    type Error = NotAnExtraNumber;

    fn try_from(number: u32) -> Result<Self, Self::Error> {
        if number < LOWEST_EXTRA_NUMBER {
            return Err(NotAnExtraNumber(number));
        }
        Ok(Self(number))
    }
}

impl From<ExtraSubscriptionNumber> for u32 {
    fn from(number: ExtraSubscriptionNumber) -> Self {
        number.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExtraSubscription {
    pub agent: AgentKind,
    pub number: ExtraSubscriptionNumber,
}

impl ExtraSubscription {
    #[must_use]
    pub fn label(self) -> String {
        let agent_label = label_agent_kind(self.agent);
        format!("{agent_label}{LABEL_SEPARATOR}{}", self.number.0)
    }

    #[must_use]
    pub fn from_label(label: &str) -> Option<Self> {
        AGENT_CATALOG
            .iter()
            .find_map(|offer| read_label_of_agent(offer.agent, label))
    }
}

#[must_use]
pub fn describe_subscription(
    agent: AgentKind,
    number: Option<ExtraSubscriptionNumber>,
) -> String {
    let agent_name = describe_agent_kind(agent);
    match number {
        Some(number) => format!("{agent_name} {}", number.0),
        None => agent_name.to_owned(),
    }
}

fn read_label_of_agent(
    agent: AgentKind,
    label: &str,
) -> Option<ExtraSubscription> {
    let after_agent = label.strip_prefix(label_agent_kind(agent))?;
    let digits = after_agent.strip_prefix(LABEL_SEPARATOR)?;
    let number: u32 = digits.parse().ok()?;
    let subscription = ExtraSubscription {
        agent,
        number: ExtraSubscriptionNumber::try_from(number).ok()?,
    };
    (subscription.label() == label).then_some(subscription)
}
