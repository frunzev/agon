use agon_modules::devices::StoredState;
use agon_modules::tasks::{Run, StepStatus};
use agon_shared::ids::WorkflowAgentId;
use axum::http::StatusCode;
use proptest::prelude::*;
use uuid::Uuid;

use crate::answer_question::server::server_properties::person_step_tests::{
    list_open_steps, reach_the_question,
};
use crate::support::server_properties::branching_fixtures::{
    answer_step, find_step,
};
use crate::support::server_properties::saved_state::restart_after_change;
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const RECORD_CASES: u32 = 4;
const PERSON_STEP: &str = "approve";
const ANSWER_PATTERN: &str = "[a-z]{1,12}";

fn name_asking_agent(
    state: &mut StoredState,
    agent_id: Option<WorkflowAgentId>,
) {
    for record in state.runs.values_mut() {
        for step in &mut record.run.steps {
            if step.status == StepStatus::WaitingForPerson {
                step.agent_id = agent_id;
            }
        }
    }
}

fn count_open_steps_after(change: impl FnOnce(&mut StoredState)) -> usize {
    let test = TestServer::start();
    let started = block_on(reach_the_question(&test));
    let restarted = restart_after_change(&test, change);
    block_on(list_open_steps(&restarted, &started)).len()
}

fn answer_after_change(
    answer: &str,
    change: impl FnOnce(&mut StoredState),
) -> TestResponse {
    let test = TestServer::start();
    let started = block_on(reach_the_question(&test));
    let restarted = restart_after_change(&test, change);
    block_on(answer_step(
        &restarted,
        &started.account.owner,
        &started.run,
        PERSON_STEP,
        answer,
    ))
}

fn check_any_answer_is_taken(
    response: &TestResponse,
    answer: String,
) -> Result<(), TestCaseError> {
    prop_assert_eq!(response.status, StatusCode::OK);
    let answered: Run = response.json();
    let step = find_step(&answered, PERSON_STEP);
    prop_assert_eq!(step.status, StepStatus::Done);
    prop_assert_eq!(&step.result, &Some(answer));
    prop_assert_eq!(&step.outcome, &None);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RECORD_CASES))]

    #[test]
    fn test_list_person_steps_property_a_question_nobody_wrote_is_hidden(
        unknown_agent_bits in any::<u128>(),
    ) {
        let unknown_agent =
            WorkflowAgentId(Uuid::from_u128(unknown_agent_bits));

        let unchanged = count_open_steps_after(|_state| ());
        let without_agent =
            count_open_steps_after(|state| name_asking_agent(state, None));
        let with_unknown_agent = count_open_steps_after(|state| {
            name_asking_agent(state, Some(unknown_agent));
        });
        let without_task =
            count_open_steps_after(|state| state.tasks.clear());
        let without_project =
            count_open_steps_after(|state| state.projects.clear());

        prop_assert_eq!(unchanged, 1);
        prop_assert_eq!(without_agent, 0);
        prop_assert_eq!(with_unknown_agent, 0);
        prop_assert_eq!(without_task, 0);
        prop_assert_eq!(without_project, 0);
    }

    #[test]
    fn test_choose_outcome_property_a_question_without_choices_takes_any(
        answer in ANSWER_PATTERN,
    ) {
        let response = answer_after_change(&answer, |state| {
            for record in state.runs.values_mut() {
                if let Some(workflow) = &mut record.started_workflow {
                    workflow.connections.clear();
                }
            }
        });

        check_any_answer_is_taken(&response, answer)?;
    }

    #[test]
    fn test_answer_person_step_property_a_lost_workflow_refuses_answers(
        answer in ANSWER_PATTERN,
    ) {
        let response = answer_after_change(&answer, |state| {
            state.workflows.clear();
            for record in state.runs.values_mut() {
                record.started_workflow = None;
            }
        });

        prop_assert_eq!(response.status, StatusCode::CONFLICT);
    }

    #[test]
    fn test_answer_person_step_property_an_agentless_step_takes_any_answer(
        answer in ANSWER_PATTERN,
    ) {
        let response = answer_after_change(&answer, |state| {
            name_asking_agent(state, None);
        });

        check_any_answer_is_taken(&response, answer)?;
    }
}
