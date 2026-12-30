use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use agon_modules::tasks::{RunOutcome, remove_left_containers};
use proptest::prelude::*;
use tempfile::TempDir;

use crate::run_agent::device::runner::gated_agents::{
    GatedAgent, NOTHING_LEFT, quiet_server,
};
use crate::run_agent::device::runner::other_runner::{
    OtherRunner, is_other_runner, run_waiting_agent,
};
use crate::support::runner::runner_endings::{
    WORK_ON, end_runner_after_runs, end_runner_at_work,
};
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::server_rules::CancellationRule;
use crate::support::runner::support::{TestResult, to_case_error};

const ENDINGS: [RunOutcome; 3] = [
    RunOutcome::Finished,
    RunOutcome::Failed,
    RunOutcome::Cancelled,
];
const STOPPING_WORD: &str = "stop-this-run";
const FOREIGN_NETWORK: &str = "agents-orchestration-foreign";
const LAST_LEFTOVER: &str = "agents-orchestration-last";
const ITEMS_OF_A_RUN: usize = 3;
const REMOVAL_CASES: u32 = 2;
const MOST_LEFTOVERS: usize = 3;
const MOST_RUNS: usize = 3;
const REMOVAL_LIMIT: Duration = Duration::from_secs(30);
const HANGING_ENGINE: &str = "#!/bin/sh\nexec sleep 30\n";
const HANGING_LIMIT: Duration = Duration::from_secs(10);

fn end_agent(agent: &mut ScriptedAgent, ending: RunOutcome) {
    match ending {
        RunOutcome::Finished => agent.finish(),
        RunOutcome::Failed => agent.run_shell("exit 3"),
        RunOutcome::Cancelled => {
            agent.say(STOPPING_WORD);
            agent.run_shell("sleep 60");
        }
    }
}

fn describe_waiting_engine(network_count: usize, removals: &Path) -> String {
    format!(
        "#!/bin/sh
case \"$1 $2\" in
  'network ls') seq {network_count} ;;
  'network rm')
    : > '{removals}'/\"$3\"
    while [ \"$(ls '{removals}' | wc -l)\" -lt {network_count} ]; do
      sleep 0.02
    done
    ;;
esac
",
        removals = removals.display()
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REMOVAL_CASES))]

    #[test]
    fn test_wait_until_done_property_no_container_outlives_the_runner(
        settling_milliseconds in 0_u64..300,
    ) {
        let mut gated = GatedAgent::prepare().map_err(to_case_error)?;
        gated.agent.run_shell(WORK_ON);
        gated.agent.record_steps().map_err(to_case_error)?;

        let is_at_work = || {
            let names = gated.list_names().unwrap_or_default();
            names.len() == ITEMS_OF_A_RUN
        };
        let settling_time = Duration::from_millis(settling_milliseconds);
        end_runner_at_work(&gated.agent.scenario, is_at_work, settling_time)
            .map_err(to_case_error)?;

        let left_names = gated.list_names().map_err(to_case_error)?;
        prop_assert_eq!(left_names, NOTHING_LEFT);
    }

    #[test]
    fn test_begin_property_the_networks_of_many_runs_all_go(
        run_count in 2..=MOST_RUNS,
    ) {
        let mut gated = GatedAgent::prepare().map_err(to_case_error)?;
        gated.agent.finish();
        gated.agent.record_steps().map_err(to_case_error)?;

        end_runner_after_runs(&gated.agent.scenario, run_count)
            .map_err(to_case_error)?;

        let left_names = gated.list_names().map_err(to_case_error)?;
        prop_assert_eq!(left_names, NOTHING_LEFT);
    }

    #[test]
    fn test_remove_left_containers_property_no_network_of_the_runner_stays(
        leftover_count in 1..=MOST_LEFTOVERS,
    ) {
        let gated = GatedAgent::prepare().map_err(to_case_error)?;
        for i in 0..leftover_count {
            let network = format!("{LAST_LEFTOVER}-{i}");
            gated
                .create_network(&network, gated.runner_data())
                .map_err(to_case_error)?;
        }

        let configuration = gated.agent.scenario.configuration.clone();
        remove_left_containers(configuration, REMOVAL_LIMIT);

        let left_names = gated.list_names().map_err(to_case_error)?;
        prop_assert_eq!(left_names, NOTHING_LEFT);
    }

    #[test]
    fn test_remove_left_containers_property_networks_go_side_by_side(
        network_count in 2..=MOST_LEFTOVERS,
    ) {
        let gated = GatedAgent::prepare().map_err(to_case_error)?;
        let removals = TempDir::new().map_err(to_case_error)?;
        let engine = describe_waiting_engine(network_count, removals.path());
        gated.replace_engine(&engine).map_err(to_case_error)?;
        let configuration = gated.agent.scenario.configuration.clone();

        remove_left_containers(configuration, HANGING_LIMIT);

        let begun_removals =
            fs::read_dir(removals.path()).map_err(to_case_error)?;
        prop_assert_eq!(begun_removals.count(), network_count);
    }

    #[test]
    fn test_remove_left_containers_property_a_hanging_engine_is_left_in_time(
        limit_milliseconds in 10_u64..300,
    ) {
        let gated = GatedAgent::prepare().map_err(to_case_error)?;
        gated.replace_engine(HANGING_ENGINE).map_err(to_case_error)?;
        let configuration = gated.agent.scenario.configuration.clone();

        let removal_started = Instant::now();
        let limit = Duration::from_millis(limit_milliseconds);
        remove_left_containers(configuration, limit);

        prop_assert!(removal_started.elapsed() < HANGING_LIMIT);
    }
}

#[test]
fn test_drop_property_nothing_is_left_after_any_ending() -> TestResult<()> {
    for ending in ENDINGS {
        let mut gated = GatedAgent::prepare()?;
        end_agent(&mut gated.agent, ending);
        let stopping_word = STOPPING_WORD.to_owned();
        let rule = CancellationRule::WhenLogContains(stopping_word);

        let (outcome, _events) =
            gated.run_until_removed(quiet_server().cancelling(rule))?;

        assert_eq!(outcome, ending);
        assert_eq!(gated.list_names()?, NOTHING_LEFT, "{ending:?}");
        let mut runner_files = fs::read_dir(gated.runner_data())?;
        assert!(runner_files.next().is_none(), "{ending:?}");
    }
    Ok(())
}

#[test]
fn test_remove_leftover_networks_property_only_those_of_ended_runners_go()
-> TestResult<()> {
    if is_other_runner() {
        return run_waiting_agent();
    }

    let gated = GatedAgent::prepare()?;
    let runner_data = gated.runner_data();
    let other_runner = OtherRunner::start_beside(&gated)?;
    other_runner.wait_for_gate()?;
    let running = gated.list_names()?;
    assert_eq!(running.len(), ITEMS_OF_A_RUN);

    gated.create_network(LAST_LEFTOVER, runner_data)?;
    gated.start_runner_until_left(ITEMS_OF_A_RUN)?;
    assert_eq!(gated.list_names()?, running);

    drop(other_runner);
    gated.create_network(FOREIGN_NETWORK, &runner_data.join("other"))?;
    gated.start_runner_until_left(1)?;
    assert_eq!(gated.list_names()?, [FOREIGN_NETWORK]);
    Ok(())
}
