use orchestration_requirements::feature_model::{
    DataTable, Feature, Rule, Scenario, Step, StepKind,
};
use orchestration_requirements::scenario_running::{
    FailedScenario, StepFailure, TaggedRunFailure, run_scenario,
    run_tagged_scenarios,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::feature_strategies::data_table;
use crate::recording_steps::{RecordingWorld, STEPS};

const RUN_TAG: &str = "@run";
const OTHER_TAG: &str = "@other";
const LARGEST_STEP_COUNT: usize = 6;
const LARGEST_SCENARIO_COUNT: usize = 5;

fn step_with_table(text: &str, table: DataTable) -> Step {
    Step {
        kind: StepKind::Given,
        text: text.to_owned(),
        table,
    }
}

fn scenario_of(name: &str, tags: &[&str], texts: &[String]) -> Scenario {
    let mut steps = Vec::new();
    for text in texts {
        steps.push(step_with_table(text, Vec::new()));
    }
    let mut owned_tags = Vec::new();
    for tag in tags {
        owned_tags.push((*tag).to_owned());
    }
    Scenario {
        name: name.to_owned(),
        tags: owned_tags,
        steps,
        line: 1,
    }
}

fn recording_texts(numbers: &[u64]) -> Vec<String> {
    let mut texts = Vec::new();
    for number in numbers {
        texts.push(format!("step {number} records"));
    }
    texts
}

fn feature_of(scenarios: Vec<Scenario>) -> Feature {
    Feature {
        name: "F".to_owned(),
        rules: vec![Rule {
            name: "R".to_owned(),
            scenarios,
        }],
    }
}

#[test]
fn a_feature_without_a_tagged_scenario_is_refused() {
    let texts = recording_texts(&[1]);
    let feature = feature_of(vec![scenario_of("S", &[OTHER_TAG], &texts)]);

    let outcome = run_tagged_scenarios(
        &feature,
        RUN_TAG,
        STEPS,
        RecordingWorld::default,
    );

    let expected = TaggedRunFailure::NoTaggedScenario {
        feature: "F".to_owned(),
        tag: RUN_TAG.to_owned(),
    };
    assert_eq!(outcome, Err(expected));
}

#[test]
fn a_text_capture_reaches_the_handler() -> Result<(), StepFailure> {
    let texts = vec!["the text \"office-pc\" is recorded".to_owned()];
    let scenario = scenario_of("S", &[], &texts);
    let mut world = RecordingWorld::default();

    run_scenario(&scenario, STEPS, &mut world)?;

    assert_eq!(world.records, vec!["office-pc"]);
    Ok(())
}

proptest! {
    #[test]
    fn test_run_scenario_property_runs_every_step_in_order(
        numbers in vec(any::<u64>(), 1..=LARGEST_STEP_COUNT),
    ) {
        let scenario = scenario_of("S", &[], &recording_texts(&numbers));
        let mut world = RecordingWorld::default();

        let outcome = run_scenario(&scenario, STEPS, &mut world);

        prop_assert_eq!(outcome, Ok(()));
        let expected: Vec<String> =
            numbers.iter().map(u64::to_string).collect();
        prop_assert_eq!(world.records, expected);
    }

    #[test]
    fn test_run_scenario_property_a_failing_step_stops_the_scenario(
        before in vec(any::<u64>(), 0..LARGEST_STEP_COUNT),
        refused in any::<u64>(),
        after in vec(any::<u64>(), 0..LARGEST_STEP_COUNT),
    ) {
        let failing_text = format!("step {refused} fails");
        let mut texts = recording_texts(&before);
        texts.push(failing_text.clone());
        texts.extend(recording_texts(&after));
        let scenario = scenario_of("S", &[], &texts);
        let mut world = RecordingWorld::default();

        let outcome = run_scenario(&scenario, STEPS, &mut world);

        let expected = StepFailure::FailedStep {
            text: failing_text,
            message: format!("refused {refused}"),
        };
        prop_assert_eq!(outcome, Err(expected));
        prop_assert_eq!(world.records.len(), before.len());
    }

    #[test]
    fn test_find_step_definition_property_an_unmatched_step_is_unbound(
        before in vec(any::<u64>(), 0..LARGEST_STEP_COUNT),
        words in "zz[a-z ]{0,12}",
    ) {
        let mut texts = recording_texts(&before);
        texts.push(words.clone());
        let scenario = scenario_of("S", &[], &texts);
        let mut world = RecordingWorld::default();

        let outcome = run_scenario(&scenario, STEPS, &mut world);

        let expected = StepFailure::UnboundStep { text: words };
        prop_assert_eq!(outcome, Err(expected));
        prop_assert_eq!(world.records.len(), before.len());
    }

    #[test]
    fn test_find_step_definition_property_two_matches_are_ambiguous(
        number in any::<u64>(),
    ) {
        let ambiguous_text = format!("value {number} is ambiguous");
        let texts = std::slice::from_ref(&ambiguous_text);
        let scenario = scenario_of("S", &[], texts);
        let mut world = RecordingWorld::default();

        let outcome = run_scenario(&scenario, STEPS, &mut world);

        let expected = StepFailure::AmbiguousStep { text: ambiguous_text };
        prop_assert_eq!(outcome, Err(expected));
        prop_assert!(world.records.is_empty());
    }

    #[test]
    fn test_find_step_definition_property_the_table_reaches_the_handler(
        table in data_table().prop_filter("a table", |rows| !rows.is_empty()),
    ) {
        let table_step =
            step_with_table("the table is recorded", table.clone());
        let scenario = Scenario {
            steps: vec![table_step],
            ..scenario_of("S", &[], &[])
        };
        let mut world = RecordingWorld::default();

        let outcome = run_scenario(&scenario, STEPS, &mut world);

        prop_assert_eq!(outcome, Ok(()));
        prop_assert_eq!(world.tables, vec![table]);
    }

    #[test]
    fn test_run_tagged_scenarios_property_reports_every_failing_tagged_one(
        plans in vec(
            (any::<bool>(), any::<bool>()),
            1..=LARGEST_SCENARIO_COUNT,
        ),
    ) {
        let has_tagged = plans.iter().any(|(is_tagged, _)| *is_tagged);
        prop_assume!(has_tagged);
        let mut scenarios = Vec::new();
        let mut expected_failures = Vec::new();
        for (index, (is_tagged, is_failing)) in plans.iter().enumerate() {
            let name = format!("scenario {index}");
            let last_text = if *is_failing {
                format!("step {index} fails")
            } else {
                format!("step {index} records")
            };
            let texts = vec!["the world is fresh".to_owned(), last_text];
            let tag = if *is_tagged { RUN_TAG } else { OTHER_TAG };
            scenarios.push(scenario_of(&name, &[tag], &texts));
            if *is_tagged && *is_failing {
                expected_failures.push(FailedScenario {
                    name,
                    failure: StepFailure::FailedStep {
                        text: format!("step {index} fails"),
                        message: format!("refused {index}"),
                    },
                });
            }
        }
        let feature = feature_of(scenarios);

        let outcome = run_tagged_scenarios(
            &feature,
            RUN_TAG,
            STEPS,
            RecordingWorld::default,
        );

        let expected = if expected_failures.is_empty() {
            Ok(())
        } else {
            Err(TaggedRunFailure::FailingScenarios(expected_failures))
        };
        prop_assert_eq!(outcome, expected);
    }
}
