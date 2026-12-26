use std::panic::resume_unwind;
use std::thread;

use thiserror::Error;

use crate::feature_model::{DataTable, Feature, Scenario};
use crate::step_pattern::{StepCaptures, match_step_pattern};
use crate::tag_selection::select_tagged_scenarios;

pub type StepHandler<World> =
    fn(&mut World, &StepCaptures, &DataTable) -> Result<(), String>;

#[derive(Debug)]
pub struct StepDefinition<World> {
    pub pattern: &'static str,
    pub handler: StepHandler<World>,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum StepFailure {
    #[error("unbound step: {text}")]
    UnboundStep { text: String },
    #[error("ambiguous step: {text}")]
    AmbiguousStep { text: String },
    #[error("failed step: {text}: {message}")]
    FailedStep { text: String, message: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FailedScenario {
    pub name: String,
    pub failure: StepFailure,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum TaggedRunFailure {
    #[error("no scenario of {feature} carries the tag {tag}")]
    NoTaggedScenario { feature: String, tag: String },
    #[error("failing scenarios: {0:#?}")]
    FailingScenarios(Vec<FailedScenario>),
}

pub fn run_scenario<World>(
    scenario: &Scenario,
    steps: &[StepDefinition<World>],
    world: &mut World,
) -> Result<(), StepFailure> {
    for step in &scenario.steps {
        let (definition, captures) = find_step_definition(&step.text, steps)?;
        let handling = (definition.handler)(world, &captures, &step.table);
        handling.map_err(|message| StepFailure::FailedStep {
            text: step.text.clone(),
            message,
        })?;
    }
    Ok(())
}

pub fn run_tagged_scenarios<World>(
    feature: &Feature,
    tag: &str,
    steps: &[StepDefinition<World>],
    create_world: fn() -> World,
) -> Result<(), TaggedRunFailure> {
    let tagged_scenarios = select_tagged_scenarios(feature, tag);
    if tagged_scenarios.is_empty() {
        return Err(TaggedRunFailure::NoTaggedScenario {
            feature: feature.name.clone(),
            tag: tag.to_owned(),
        });
    }

    let failed_scenarios =
        run_side_by_side(&tagged_scenarios, steps, create_world);
    if failed_scenarios.is_empty() {
        return Ok(());
    }
    Err(TaggedRunFailure::FailingScenarios(failed_scenarios))
}

fn run_side_by_side<World>(
    scenarios: &[&Scenario],
    steps: &[StepDefinition<World>],
    create_world: fn() -> World,
) -> Vec<FailedScenario> {
    thread::scope(|scope| {
        let mut running_scenarios = Vec::new();
        for scenario in scenarios {
            let running = scope.spawn(move || {
                run_scenario(scenario, steps, &mut create_world())
            });
            running_scenarios.push((scenario, running));
        }

        let mut failed_scenarios = Vec::new();
        for (scenario, running) in running_scenarios {
            let outcome =
                running.join().unwrap_or_else(|panic| resume_unwind(panic));
            if let Err(failure) = outcome {
                failed_scenarios.push(FailedScenario {
                    name: scenario.name.clone(),
                    failure,
                });
            }
        }
        failed_scenarios
    })
}

fn find_step_definition<'library, World>(
    step_text: &str,
    steps: &'library [StepDefinition<World>],
) -> Result<(&'library StepDefinition<World>, StepCaptures), StepFailure> {
    let mut matching_definitions = Vec::new();
    for definition in steps {
        if let Some(captures) =
            match_step_pattern(definition.pattern, step_text)
        {
            matching_definitions.push((definition, captures));
        }
    }

    if matching_definitions.len() > 1 {
        return Err(StepFailure::AmbiguousStep {
            text: step_text.to_owned(),
        });
    }
    matching_definitions
        .pop()
        .ok_or_else(|| StepFailure::UnboundStep {
            text: step_text.to_owned(),
        })
}
