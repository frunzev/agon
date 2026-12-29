use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::agent_place::AgentPlace;
use orchestration_core::agent_subscription::{
    ExtraSubscriptionNumber, describe_subscription,
};
use orchestration_core::device::SandboxKind;
use orchestration_core::run::StepStatus;
use orchestration_core::task::{Task, TaskDoer};
use orchestration_runner::run_executor::RunOutcome;
use proptest::prelude::*;

use crate::assignments::{
    any_agent_kind, assignment_for, claude_task, task_for,
};
use crate::event_queries::{failure_reasons, step_statuses};
use crate::executor_support::RUN_NUMBER;
use crate::fake_agent::{
    has_agent_records, local_configuration, prepare_agent_folders,
};
use crate::quiet_server_execution::{QuietRun, execute_on_quiet_server};
use crate::support::to_case_error;

const PLACE_REASON: &str =
    "this runner does not offer where the task's agents run";
const LOGIN_REASON: &str = "is not logged in on this runner";
const TASK_TITLE: &str = "Fix login";

fn expect_refused_start(
    offered_kind: SandboxKind,
    task: Task,
    reason: &str,
) -> Result<(), TestCaseError> {
    let folders = prepare_agent_folders().map_err(to_case_error)?;
    let mut configuration =
        local_configuration(&folders, 1).map_err(to_case_error)?;
    configuration.sandboxes[0].kind = offered_kind;
    let assignment = assignment_for(task, None, Vec::new(), RUN_NUMBER)
        .map_err(to_case_error)?;
    let run_id = assignment.run.id;
    let step_name = assignment.step_name.clone();
    let QuietRun { server, outcome } =
        execute_on_quiet_server(&configuration, assignment)
            .map_err(to_case_error)?;

    let events = server.events_of(run_id);
    let failed_step = (step_name, StepStatus::Failed);
    prop_assert_eq!(outcome, RunOutcome::Failed);
    prop_assert_eq!(step_statuses(&events), vec![failed_step]);
    prop_assert_eq!(failure_reasons(&events), [reason]);
    let has_records = has_agent_records(&folders).map_err(to_case_error)?;
    prop_assert!(!has_records);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4))]

    #[test]
    fn test_execute_property_a_place_the_runner_lacks_never_starts_the_agent(
        title in "[A-Za-z ]{1,20}",
    ) {
        let task = Task {
            agent_place: Some(AgentPlace::Container),
            ..claude_task(RUN_NUMBER, &title)
        };
        let kind = SandboxKind::LocalProcess;
        expect_refused_start(kind, task, PLACE_REASON)?;
    }

    #[test]
    fn test_execute_property_a_kind_that_is_no_place_never_starts_the_agent(
        title in "[A-Za-z ]{1,20}",
    ) {
        let task = Task {
            agent_place: None,
            ..claude_task(RUN_NUMBER, &title)
        };
        let kind = SandboxKind::MicroVirtualMachine;
        expect_refused_start(kind, task, PLACE_REASON)?;
    }

    #[test]
    fn test_execute_property_a_missing_login_never_starts_the_agent(
        agent in any_agent_kind(),
        number in 2_u32..99,
    ) {
        let number =
            ExtraSubscriptionNumber::try_from(number).map_err(to_case_error)?;
        let choice = AgentChoice {
            subscription: Some(number),
            ..AgentChoice::plain(agent)
        };
        let login = describe_subscription(agent, choice.subscription);
        let doer = TaskDoer::OneAgent(choice);
        let task = task_for(RUN_NUMBER, TASK_TITLE, doer);
        let kind = SandboxKind::LocalProcess;
        let reason = format!("{login} {LOGIN_REASON}");

        expect_refused_start(kind, task, &reason)?;
    }
}
