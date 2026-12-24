use orchestration_core::agent_catalog::{AGENT_CATALOG, AgentOffer};
use orchestration_core::agent_choice::{AgentChoice, AgentEffort};
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;

pub(crate) const EVERY_EFFORT: [AgentEffort; 5] = [
    AgentEffort::Low,
    AgentEffort::Medium,
    AgentEffort::High,
    AgentEffort::ExtraHigh,
    AgentEffort::Max,
];

pub(crate) fn agent_offer() -> impl Strategy<Value = AgentOffer> {
    select(AGENT_CATALOG.to_vec())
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
                model,
                effort,
            },
        )
    })
}
