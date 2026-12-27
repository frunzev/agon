use std::collections::BTreeMap;
use std::fmt::{Debug, Display};
use std::sync::{LazyLock, Mutex, PoisonError};

use orchestration_requirements::literal_variation::vary_scenario_literals;
use orchestration_requirements::requirement_files::load_requirement_feature;
use orchestration_requirements::scenario_running::{
    StepDefinition, run_tagged_scenarios,
};
use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::TestRunner;

const FEATURE_FILE_NAME: &str = "machine-communication.feature";
const WRITTEN_NAMES: [&str; 5] =
    ["laptop", "office-pc", "home-pc", "server", "stranger"];
const NAME_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";

static SHARED_RUNNER: LazyLock<Mutex<TestRunner>> =
    LazyLock::new(Mutex::default);

pub type MachineNames = [String; WRITTEN_NAMES.len()];

pub fn written_names() -> MachineNames {
    WRITTEN_NAMES.map(str::to_owned)
}

pub fn any_machine_names() -> impl Strategy<Value = MachineNames> {
    prop::collection::btree_set(NAME_PATTERN, WRITTEN_NAMES.len())
        .prop_map(Vec::from_iter)
        .prop_filter_map("a name for every machine", |names| {
            MachineNames::try_from(names).ok()
        })
}

pub fn describe(problem: impl Display) -> String {
    problem.to_string()
}

pub fn draw<Drawn: Debug>(
    strategy: impl Strategy<Value = Drawn>,
) -> Result<Drawn, String> {
    let mut runner =
        SHARED_RUNNER.lock().unwrap_or_else(PoisonError::into_inner);
    let drawn = strategy.new_tree(&mut runner);
    Ok(drawn.map_err(describe)?.current())
}

fn quote(name: &str) -> String {
    format!("\"{name}\"")
}

pub fn run_scenarios<World: Default>(
    tag: &str,
    steps: &[StepDefinition<World>],
    names: &MachineNames,
) -> Result<(), String> {
    let mut new_names = BTreeMap::new();
    for (written_name, name) in WRITTEN_NAMES.iter().zip(names) {
        new_names.insert(quote(written_name), quote(name));
    }

    let mut feature =
        load_requirement_feature(FEATURE_FILE_NAME).map_err(describe)?;
    for rule in &mut feature.rules {
        for scenario in &mut rule.scenarios {
            *scenario = vary_scenario_literals(scenario, &new_names)
                .map_err(describe)?;
        }
    }
    run_tagged_scenarios(&feature, tag, steps, World::default)
        .map_err(describe)
}
