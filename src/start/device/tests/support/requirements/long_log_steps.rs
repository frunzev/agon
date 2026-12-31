use agon_modules::tasks::{LONGEST_LOG, LogLine};
use agon_shared::content::measure_saved;
use chrono::DateTime;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, ask_agent_to_log,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::runners_world::RunnersWorld;
use crate::support::requirements::stored_runs::read_stored_run;
use crate::support::waiting::wait_for;

const FIRST_LINE: &str = "started";

fn wait_for_first_line(world: &mut RunnersWorld) -> Result<LogLine, String> {
    let (run_id, step) = world.find_step_at_work()?;
    let fleet = world.fleet()?;
    ask_agent_to_log(fleet, &step.agent_key, FIRST_LINE)?;
    wait_for(CLAIM_LIMIT, "the first line of the log", || {
        let record = read_stored_run(&fleet.server, &run_id)?;
        Ok(record.run.log.last().cloned())
    })
}

fn fill_log(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_observing();
    let run_id = world.run_id(&captured(captures, 0)?)?;
    let line = wait_for_first_line(world)?;
    let first_line = LogLine {
        at: DateTime::UNIX_EPOCH,
        ..line.clone()
    };
    let line_count = LONGEST_LOG / measure_saved(&line);
    let mut log = vec![first_line];
    log.resize(line_count, line);
    world.fleet()?.server.rewrite_state(|state| {
        for record in state.runs.values_mut() {
            if record.run.id.0.to_string() == run_id {
                record.run.log.clone_from(&log);
            }
        }
    })
}

fn check_oldest_line_gone(
    world: &mut RunnersWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let run_id = world.run_id(&captured(captures, 0)?)?;
    let record = read_stored_run(&world.fleet()?.server, &run_id)?;
    let log = record.run.log;
    if log.iter().any(|line| line.at == DateTime::UNIX_EPOCH) {
        return Err("the oldest line is still there".to_owned());
    }
    let kept_bytes: usize = log.iter().map(measure_saved).sum();
    if kept_bytes > LONGEST_LOG {
        return Err(format!("the log still holds {kept_bytes} bytes"));
    }
    Ok(())
}

pub const LONG_LOG_STEPS: &[StepDefinition<RunnersWorld>] = &[
    StepDefinition {
        pattern: "the log of {string} is as long as a log may get",
        handler: fill_log,
    },
    StepDefinition {
        pattern: "the oldest line of the log of {string} is gone",
        handler: check_oldest_line_gone,
    },
];
