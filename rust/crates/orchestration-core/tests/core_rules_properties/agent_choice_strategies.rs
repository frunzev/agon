use chrono::DateTime;
use orchestration_core::agent_catalog::{AGENT_CATALOG, AgentOffer};
use orchestration_core::agent_choice::{AgentChoice, AgentEffort};
use orchestration_core::agent_subscription::ExtraSubscriptionNumber;
use orchestration_core::run::{ChatAuthor, ChatMessage};
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

const MESSAGE_TEXT: &str = "go on";
pub(crate) const EVERY_EFFORT: [AgentEffort; 5] = [
    AgentEffort::Low,
    AgentEffort::Medium,
    AgentEffort::High,
    AgentEffort::ExtraHigh,
    AgentEffort::Max,
];

pub(crate) fn any_subscription_number()
-> impl Strategy<Value = ExtraSubscriptionNumber> {
    (2_u32..).prop_filter_map("two and up", |number| {
        ExtraSubscriptionNumber::try_from(number).ok()
    })
}

pub(crate) fn agent_offer() -> impl Strategy<Value = AgentOffer> {
    select(AGENT_CATALOG.to_vec())
}

pub(crate) fn message_choosing(
    author: ChatAuthor,
    choice: Option<AgentChoice>,
) -> ChatMessage {
    ChatMessage {
        at: DateTime::UNIX_EPOCH,
        author,
        text: MESSAGE_TEXT.to_owned(),
        is_error: false,
        waiting_to_send: false,
        choice,
        read_at: None,
    }
}

pub(crate) fn offered_choice() -> impl Strategy<Value = AgentChoice> {
    agent_offer().prop_flat_map(|offer| {
        let mut models = Vec::new();
        for model in offer.models {
            models.push(model.identifier.to_owned());
        }
        let mut efforts = vec![None];
        for effort in offer.efforts {
            efforts.push(Some(effort.value));
        }
        (option::of(select(models)), select(efforts)).prop_map(
            move |(model, effort)| AgentChoice {
                agent: offer.agent,
                subscription: None,
                model,
                effort,
            },
        )
    })
}
