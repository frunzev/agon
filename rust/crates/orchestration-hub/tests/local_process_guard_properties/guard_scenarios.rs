use std::collections::BTreeMap;
use std::fmt::Display;
use std::path::PathBuf;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use orchestration_requirements::step_pattern::StepCaptures;
use proptest::prelude::*;

use super::computer_parts::{COMPUTER_PARTS, ComputerPart};
use super::guarded_command::GuardedCommand;
use super::guarded_folders::prepare_folders;

const DESKTOP_FEATURE: &str = "agon-on-the-desktop.feature";
const GUARD_TAG: &str = "@guard";
const WRITTEN_COMPUTER: &str = "macbook";
const TASK_FILE: &str = "main.rs";
const NO_AGENT: &str = "no agent works on the computer";
const NOTHING_TRIED: &str = "no program of the agent tried anything";
const SCENARIO_CASES: u32 = 4;

#[derive(Debug)]
struct WorkingAgent {
    guarded: GuardedCommand,
    task_folder: PathBuf,
}

#[derive(Debug, Default)]
struct GuardWorld {
    agent: Option<WorkingAgent>,
    asked_part: Option<ComputerPart>,
    changed_file: Option<PathBuf>,
}

impl GuardWorld {
    fn agent(&self) -> Result<&WorkingAgent, String> {
        self.agent.as_ref().ok_or_else(|| NO_AGENT.to_owned())
    }
}

const GUARD_STEPS: &[StepDefinition<GuardWorld>] = &[
    StepDefinition {
        pattern: "an agent works directly on the Mac {string}",
        handler: start_agent,
    },
    StepDefinition {
        pattern: "a program of the agent asks for {string}",
        handler: ask_for_part,
    },
    StepDefinition {
        pattern: "the computer refuses it",
        handler: check_refusal,
    },
    StepDefinition {
        pattern: "a program of the agent changes a file of its task",
        handler: change_task_file,
    },
    StepDefinition {
        pattern: "the file is changed",
        handler: check_change,
    },
];

fn describe(problem: impl Display) -> String {
    problem.to_string()
}

fn start_agent(
    world: &mut GuardWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let folders = prepare_folders(&captures.texts[0], 1).map_err(describe)?;
    let program = folders.program.display().to_string();
    world.agent = Some(WorkingAgent {
        guarded: folders.guard_program(&program).map_err(describe)?,
        task_folder: folders.mounts.task_folder.clone(),
    });
    Ok(())
}

fn ask_for_part(
    world: &mut GuardWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let description = &captures.texts[0];
    let known_part = COMPUTER_PARTS
        .into_iter()
        .find(|part| part.description == description);
    let part = known_part
        .ok_or_else(|| format!("{description} is no part of a computer"))?;
    world.asked_part = Some(part);
    Ok(())
}

fn check_refusal(
    world: &mut GuardWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let part = world.asked_part.ok_or_else(|| NOTHING_TRIED.to_owned())?;
    let guarded = &world.agent()?.guarded;
    for doorway in part.doorways {
        if guarded.can_reach(doorway.operation, doorway.name) {
            return Err(format!("{doorway:?} is in reach"));
        }
    }
    Ok(())
}

fn change_task_file(
    world: &mut GuardWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.changed_file = Some(world.agent()?.task_folder.join(TASK_FILE));
    Ok(())
}

fn check_change(
    world: &mut GuardWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let changed_file = world.changed_file.as_ref();
    let changed_file = changed_file.ok_or_else(|| NOTHING_TRIED.to_owned())?;
    if !world.agent()?.guarded.can_change(changed_file) {
        return Err(format!("{} is locked", changed_file.display()));
    }
    Ok(())
}

fn run_guard_scenarios(computer: &str) -> Result<(), String> {
    let new_names = BTreeMap::from([(
        format!("\"{WRITTEN_COMPUTER}\""),
        format!("\"{computer}\""),
    )]);
    let mut feature =
        load_requirement_feature(DESKTOP_FEATURE).map_err(describe)?;
    for rule in &mut feature.rules {
        for scenario in &mut rule.scenarios {
            *scenario = vary_scenario_literals(scenario, &new_names)
                .map_err(describe)?;
        }
    }
    run_tagged_scenarios(&feature, GUARD_TAG, GUARD_STEPS, GuardWorld::default)
        .map_err(describe)
}

#[test]
fn guard_scenarios_pass() -> Result<(), String> {
    run_guard_scenarios(WRITTEN_COMPUTER)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SCENARIO_CASES))]

    #[test]
    fn test_guard_scenarios_property_pass_for_any_computer(
        computer in "[a-z]{3,8}-[a-z]{2,4}",
    ) {
        prop_assert_eq!(run_guard_scenarios(&computer), Ok(()));
    }
}
