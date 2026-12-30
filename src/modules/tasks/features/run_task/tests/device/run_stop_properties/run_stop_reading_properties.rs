use agon_modules::tasks::{
    HeldStepMessages, RunEvent, RunFailure, RunnerServer, StepStatus,
};
use proptest::prelude::*;
use serde_json::json;

use crate::support::command_builders::prepare_workspace;
use crate::support::error_description::describe;
use crate::support::node_runtime_properties::separate_runner::pair_separate_runner;
use crate::support::property_failure::fail;
use crate::support::runner_access::{
    ClaimedRun, claim_started_task, claim_task_with, post_events,
    started_task_command,
};
use crate::support::test_device::StoppedDevice;

const TASK_DETAILS: &str = "task details only devices can read";
const READING_CASES: u32 = 2;
const OPEN_STEP_STATUSES: [StepStatus; 3] = [
    StepStatus::Running,
    StepStatus::WaitingForApproval,
    StepStatus::Waiting,
];

fn claim_a_run() -> Result<ClaimedRun, String> {
    let prepared = prepare_workspace()?;
    let task_command = started_task_command(&prepared, TASK_DETAILS);
    claim_started_task(prepared, &task_command)
}

fn claim_on_a_separate_runner() -> Result<(ClaimedRun, StoppedDevice), String>
{
    let prepared = prepare_workspace()?;
    let separate_runner = pair_separate_runner(&prepared)?;
    let task_command = started_task_command(&prepared, TASK_DETAILS);
    let claimed =
        claim_task_with(separate_runner.server, prepared, &task_command)?;
    Ok((claimed, separate_runner.device))
}

fn read_whether_taken_back(claimed: &ClaimedRun) -> Result<bool, String> {
    let step = claimed.assignment.step_in_work();
    let reading = claimed.runner.is_step_taken_back(&step);
    claimed.runtime.block_on(reading).map_err(describe)
}

fn read_messages(claimed: &ClaimedRun) -> Result<HeldStepMessages, String> {
    let step = claimed.assignment.step_in_work();
    let reading = claimed.runner.read_user_messages(&step);
    claimed.runtime.block_on(reading).map_err(describe)
}

fn change_run(claimed: &ClaimedRun, command: &str) -> Result<(), String> {
    let run_id = claimed.assignment.run.id;
    let change = json!({ "command": command, "run_id": run_id });
    claimed.prepared.device.run(&change)?;
    Ok(())
}

fn stop_and_retry(claimed: &ClaimedRun) -> Result<(), String> {
    change_run(claimed, "cancel_run")?;
    change_run(claimed, "retry_run")
}

fn stop_and_write(claimed: &ClaimedRun, text: &str) -> Result<(), String> {
    change_run(claimed, "cancel_run")?;
    claimed.prepared.device.run(&json!({
        "command": "send_chat_message",
        "workspace_id": claimed.prepared.workspace_id,
        "run_id": claimed.assignment.run.id,
        "text": text,
    }))?;
    Ok(())
}

fn status_event(claimed: &ClaimedRun, status: StepStatus) -> RunEvent {
    RunEvent::StepStatusChanged {
        step_name: claimed.assignment.step_name.clone(),
        status,
    }
}

fn failure_event(claimed: &ClaimedRun, reason: &str) -> RunEvent {
    RunEvent::Failed {
        failure: RunFailure {
            step_name: claimed.assignment.step_name.clone(),
            runner: None,
            reason: reason.to_owned(),
            retry_runs_on_same_runner: false,
        },
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(READING_CASES))]

    #[test]
    fn test_is_step_taken_back_property_a_failed_run_takes_it_back(
        reason in "[a-z ]{1,24}",
    ) {
        let claimed = claim_a_run().map_err(fail)?;
        let before = read_whether_taken_back(&claimed).map_err(fail)?;

        let failure = vec![
            status_event(&claimed, StepStatus::Failed),
            failure_event(&claimed, &reason),
        ];
        post_events(&claimed, failure).map_err(fail)?;

        let after = read_whether_taken_back(&claimed).map_err(fail)?;
        prop_assert!(!before);
        prop_assert!(after);
    }

    #[test]
    fn test_is_step_taken_back_property_an_open_step_stays(
        status in prop::sample::select(&OPEN_STEP_STATUSES[..]),
    ) {
        let claimed = claim_a_run().map_err(fail)?;

        let progress = vec![status_event(&claimed, status)];
        post_events(&claimed, progress).map_err(fail)?;

        let is_taken_back =
            read_whether_taken_back(&claimed).map_err(fail)?;
        prop_assert!(!is_taken_back);
    }

    #[test]
    fn test_is_step_taken_back_property_a_done_step_stays(
        is_started_first in any::<bool>(),
    ) {
        let claimed = claim_a_run().map_err(fail)?;
        let mut events = Vec::new();
        if is_started_first {
            events.push(status_event(&claimed, StepStatus::Running));
        }
        events.push(status_event(&claimed, StepStatus::Done));

        post_events(&claimed, events).map_err(fail)?;

        let is_taken_back =
            read_whether_taken_back(&claimed).map_err(fail)?;
        prop_assert!(!is_taken_back);
    }

    #[test]
    fn test_read_held_run_property_a_retried_step_leaves_the_stopped_agent(
        is_separate_runner in any::<bool>(),
    ) {
        let (claimed, _device) = if is_separate_runner {
            let (claimed, device) =
                claim_on_a_separate_runner().map_err(fail)?;
            (claimed, Some(device))
        } else {
            (claim_a_run().map_err(fail)?, None)
        };

        stop_and_retry(&claimed).map_err(fail)?;

        prop_assert!(read_whether_taken_back(&claimed).map_err(fail)?);
        prop_assert_eq!(read_messages(&claimed).map_err(fail)?, None);
    }

    #[test]
    fn test_read_held_messages_property_a_stopped_agent_hears_no_more(
        text in "[a-z ]{0,12}[a-z]",
    ) {
        let (claimed, _device) =
            claim_on_a_separate_runner().map_err(fail)?;
        let started = vec![status_event(&claimed, StepStatus::Running)];
        post_events(&claimed, started).map_err(fail)?;

        stop_and_write(&claimed, &text).map_err(fail)?;

        prop_assert!(read_whether_taken_back(&claimed).map_err(fail)?);
        prop_assert_eq!(read_messages(&claimed).map_err(fail)?, None);
    }
}
