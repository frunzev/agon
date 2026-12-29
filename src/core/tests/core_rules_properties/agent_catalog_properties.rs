use orchestration_core::agent_catalog::{
    AGENT_CATALOG, AgentChoiceProblem, check_agent_choice, find_agent_offer,
};
use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::workflow::AgentKind;
use proptest::prelude::*;
use proptest::sample::select;
use serde_json::json;

use crate::core_rules_properties::agent_choice_strategies::{
    EVERY_EFFORT, agent_offer, offered_choice,
};
use crate::entity_strategies::agent_kind;

proptest! {
    #[test]
    fn test_find_agent_offer_property_finds_the_offer_of_that_agent(
        agent in agent_kind(),
    ) {
        let offer = find_agent_offer(agent);

        prop_assert_eq!(offer.agent, agent);
        prop_assert!(AGENT_CATALOG.contains(offer));
    }

    #[test]
    fn test_find_agent_offer_property_offers_its_default_model_once(
        offer in agent_offer(),
    ) {
        let mut default_count = 0;
        for model in offer.models {
            if model.identifier == offer.default_model {
                default_count += 1;
            }
        }

        prop_assert_eq!(default_count, 1);
    }

    #[test]
    fn test_check_agent_choice_property_accepts_all_the_catalog_offers(
        choice in offered_choice(),
    ) {
        prop_assert_eq!(check_agent_choice(&choice), Ok(()));
    }

    #[test]
    fn test_check_agent_choice_property_refuses_models_of_other_agents(
        offer in agent_offer(),
        agent in agent_kind(),
        position in any::<prop::sample::Index>(),
    ) {
        prop_assume!(offer.agent != agent);
        let model = position.get(offer.models).identifier.to_owned();
        let choice = AgentChoice {
            model: Some(model.clone()),
            ..AgentChoice::plain(agent)
        };

        let agent_name = find_agent_offer(agent).name;
        let problem = AgentChoiceProblem::UnknownModel { agent_name, model };
        prop_assert_eq!(check_agent_choice(&choice), Err(problem));
    }

    #[test]
    fn test_check_agent_choice_property_accepts_a_model_only_by_its_name(
        agent in agent_kind(),
        model in "-{0,2}[a-z0-9 .-]{0,16}",
    ) {
        let models = find_agent_offer(agent).models;
        let is_offered = models.iter().any(|known| known.identifier == model);
        let choice = AgentChoice {
            model: Some(model),
            ..AgentChoice::plain(agent)
        };

        prop_assert_eq!(check_agent_choice(&choice).is_ok(), is_offered);
    }

    #[test]
    fn test_check_agent_choice_property_gemini_knows_no_effort(
        agent in agent_kind(),
        effort in select(&EVERY_EFFORT[..]),
    ) {
        let choice = AgentChoice {
            effort: Some(effort),
            ..AgentChoice::plain(agent)
        };

        let is_accepted = check_agent_choice(&choice).is_ok();

        prop_assert_eq!(is_accepted, agent != AgentKind::GeminiCli);
    }

    #[test]
    fn test_agent_offer_serialize_property_writes_what_the_app_reads(
        offer in agent_offer(),
    ) {
        let written = serde_json::to_value(offer)?;

        prop_assert_eq!(&written["agent"], &json!(offer.agent));
        prop_assert_eq!(&written["default_model"], offer.default_model);
        for (position, model) in offer.models.iter().enumerate() {
            let expected = json!({
                "identifier": model.identifier,
                "name": model.name,
                "detail": model.detail,
            });
            prop_assert_eq!(&written["models"][position], &expected);
        }
        for (position, effort) in offer.efforts.iter().enumerate() {
            let expected = json!({
                "value": effort.value.name_for_programs(),
                "name": effort.name,
                "detail": effort.detail,
            });
            prop_assert_eq!(&written["efforts"][position], &expected);
        }
    }
}
