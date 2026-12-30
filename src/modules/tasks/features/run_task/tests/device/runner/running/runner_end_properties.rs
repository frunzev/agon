use std::fs;
use std::time::Duration;

use agon_shared::policies::ApprovalPolicy;
use proptest::prelude::*;

use crate::support::process_survival::process_life::is_process_alive;
use crate::support::runner::claude_runs::ClaudeScenario;
use crate::support::runner::runner_endings::{WORK_ON, end_runner_at_work};
use crate::support::runner::scripted_agent::ScriptedAgent;
use crate::support::runner::support::{TestResult, to_case_error};

const ENDING_CASES: u32 = 2;
const WORKING_TITLE: &str = "work-until-the-end";
const PROCESS_RECORD: &str = "agent-process";
const KEEP_OUTPUT_OPEN: &str = ":";
const CLOSE_OUTPUT: &str = "exec 0<&- 1>&- 2>&-";

fn prepare_lasting_agent(output_command: &str) -> TestResult<ScriptedAgent> {
    let approval_policy = ApprovalPolicy::AskBeforeRiskyActions;
    let scenario = ClaudeScenario::in_project(WORKING_TITLE, approval_policy)?;
    let mut agent = ScriptedAgent::following_steps(scenario)?;
    agent.read_prompt();
    agent.run_shell(output_command);
    agent.run_shell(&format!("echo $$ > \"$AGENT_RECORDS/{PROCESS_RECORD}\""));
    agent.run_shell(WORK_ON);
    agent.record_steps()?;
    Ok(agent)
}

fn find_agent_left_by_runner(
    agent: &ScriptedAgent,
    settling_time: Duration,
) -> TestResult<bool> {
    let scenario = &agent.scenario;
    let record = scenario.folders.records.join(PROCESS_RECORD);
    end_runner_at_work(scenario, || record.exists(), settling_time)?;

    let process_id = fs::read_to_string(&record)?;
    Ok(is_process_alive(process_id.trim())?)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ENDING_CASES))]

    #[test]
    fn test_run_runner_property_no_agent_outlives_it(
        settling_milliseconds in 200_u64..500,
    ) {
        let settling_time = Duration::from_millis(settling_milliseconds);
        for output_command in [KEEP_OUTPUT_OPEN, CLOSE_OUTPUT] {
            let agent =
                prepare_lasting_agent(output_command).map_err(to_case_error)?;

            let is_agent_left =
                find_agent_left_by_runner(&agent, settling_time)
                    .map_err(to_case_error)?;

            prop_assert!(!is_agent_left, "after {output_command}");
        }
    }
}
