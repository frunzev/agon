use std::fs;

use orchestration_runner::run_executor::RunOutcome;

use crate::gated_agents::{GatedAgent, NOTHING_LEFT, quiet_server};
use crate::other_runner::{OtherRunner, is_other_runner, run_waiting_agent};
use crate::scripted_agent::ScriptedAgent;
use crate::server_rules::CancellationRule;
use crate::support::TestResult;

const ENDINGS: [RunOutcome; 3] = [
    RunOutcome::Finished,
    RunOutcome::Failed,
    RunOutcome::Cancelled,
];
const STOPPING_WORD: &str = "stop-this-run";
const FOREIGN_NETWORK: &str = "agents-orchestration-foreign";
const LAST_LEFTOVER: &str = "agents-orchestration-last";
const ITEMS_OF_A_RUN: usize = 3;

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
