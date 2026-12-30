use proptest::prelude::*;

use crate::support::requirements::container_network_steps::install_simulated_engine;
use crate::support::requirements::live_log::wait_for_live_line;
use crate::support::requirements::place_change_steps::offer_places;
use crate::support::requirements::runner_restart_steps::wait_for_more_agent_starts;
use crate::support::requirements::terminal_world::TerminalWorld;
use crate::support::requirements::watched_runs::{
    plan_watched_step, start_run_on,
};

const FOLLOWING_CASES: u32 = 1;
const MOST_PLACE_CHANGES: usize = 2;
const PLACE_CHOICES: [&[&str]; MOST_PLACE_CHANGES] =
    [&["local_process", "container"], &["local_process"]];
const RUNNER_NAME: &str = "office-pc";
const TASK_TITLE: &str = "Fix login";
const FIRST_LINE: &str = "line before the change";

fn watch_while_places_change(change_count: usize) -> Result<(), String> {
    let mut world = TerminalWorld::default();
    let fleet = world.fleet()?;
    let step = plan_watched_step();
    let watched = start_run_on(fleet, RUNNER_NAME, TASK_TITLE, step)?;
    let run_id = &watched.run_id;
    let agent_key = &watched.step.agent_key;
    let mut start_count = wait_for_more_agent_starts(fleet, agent_key, 0)?;
    wait_for_live_line(fleet, run_id, agent_key, FIRST_LINE)?;

    let engine = install_simulated_engine(fleet, RUNNER_NAME)?;
    world.container_engine = Some(engine);
    world.choose_terminal_access(RUNNER_NAME, true)?;
    world.open_terminal(RUNNER_NAME)?;

    for places in &PLACE_CHOICES[..change_count] {
        let fleet = world.fleet()?;
        offer_places(fleet, RUNNER_NAME, places)?;
        start_count =
            wait_for_more_agent_starts(fleet, agent_key, start_count)?;

        let line = format!("line-{start_count}");
        wait_for_live_line(fleet, run_id, agent_key, &line)?;
        world.type_line(RUNNER_NAME, &format!("echo {line}"))?;
        world.wait_for_line(RUNNER_NAME, &line)?;
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(FOLLOWING_CASES))]

    #[test]
    fn test_dismiss_live_watchers_property_a_watcher_follows_the_new_runner(
        change_count in 1..=MOST_PLACE_CHANGES,
    ) {
        let outcome = watch_while_places_change(change_count);
        prop_assert_eq!(outcome, Ok(()));
    }
}
