use std::collections::BTreeMap;

use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::scenario_running::run_scenario;
use proptest::prelude::*;
use proptest::sample::select;

use crate::agent_choice_steps::{
    list_agent_choice_steps, load_agent_choice_feature,
};
use crate::agent_choice_world::AgentChoiceWorld;
use crate::fleet_text::describe;

const PROPERTY_CASES: u32 = 4;
const CLAUDE_MODELS: [&str; 4] =
    ["Fable 5.2", "Opus 5.6", "Sonnet 5.6", "Haiku 5.5"];
const CODEX_MODELS: [&str; 3] =
    ["GPT-6.3 Astra", "GPT-6.2 Sol", "GPT-6.1 Terra"];
const FOREIGN_MODELS: [&str; 6] = [
    "GPT-6.3 Astra",
    "GPT-6.2 Sol",
    "GPT-6.1 Terra",
    "Auto (Gemini 3)",
    "Gemini Pro",
    "Gemini Flash",
];
const EFFORTS: [&str; 5] = ["Low", "Medium", "High", "Extra high", "Max"];
const RUNNER_NAME_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";

fn run_varied_example(
    scenario_start: &str,
    example_agent: &str,
    replacements: &[(&str, &str)],
) -> Result<(), String> {
    let feature = load_agent_choice_feature()?;
    let mut scenarios =
        feature.rules.into_iter().flat_map(|rule| rule.scenarios);
    let scenario = scenarios
        .find(|scenario| {
            let names_agent = scenario
                .steps
                .iter()
                .any(|step| step.text.contains(example_agent));
            scenario.name.starts_with(scenario_start) && names_agent
        })
        .ok_or_else(|| format!("no scenario starts {scenario_start}"))?;

    let mut replacement_map = BTreeMap::new();
    for (literal, replacement) in replacements {
        replacement_map
            .insert((*literal).to_owned(), (*replacement).to_owned());
    }
    let varied = vary_scenario_literals(&scenario, &replacement_map)
        .map_err(describe)?;
    let mut world = AgentChoiceWorld::default();
    run_scenario(&varied, &list_agent_choice_steps(), &mut world)
        .map_err(describe)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROPERTY_CASES))]

    #[test]
    fn test_chosen_claude_task_property_runs_any_model_and_effort(
        model in select(&CLAUDE_MODELS[..]),
        effort in select(&EFFORTS[..]),
    ) {
        let outcome = run_varied_example(
            "The agent runs with the chosen model and effort",
            "Claude Code",
            &[("Opus 5.6", model), ("High", effort)],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_chosen_codex_task_property_runs_any_model_and_effort(
        model in select(&CODEX_MODELS[..]),
        effort in select(&EFFORTS[..]),
    ) {
        let outcome = run_varied_example(
            "The agent runs with the chosen model and effort",
            "Codex",
            &[("GPT-6.2 Sol", model), ("Medium", effort)],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_foreign_model_property_is_always_refused(
        model in select(&FOREIGN_MODELS[..]),
    ) {
        let outcome = run_varied_example(
            "A model of another agent is refused",
            "Claude Code",
            &[("GPT-6.2 Sol", model)],
        );
        prop_assert_eq!(outcome, Ok(()));
    }

    #[test]
    fn test_agent_report_property_names_the_agents_of_any_runner(
        agent in select(&["Claude Code", "Codex", "Gemini CLI"][..]),
        runner in RUNNER_NAME_PATTERN,
    ) {
        let outcome = run_varied_example(
            "Each runner reports the agents it can run",
            "Claude Code",
            &[("Claude Code", agent), ("office-pc", &runner)],
        );
        prop_assert_eq!(outcome, Ok(()));
    }
}
