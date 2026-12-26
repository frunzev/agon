use chrono::Utc;
use orchestration_api::work::RunEvent;
use orchestration_core::run::AgentQuestion;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::json;

use crate::library_and_project_command_properties::person_step_desk::{
    find_open_step, list_open_steps,
};
use crate::support::command_builders::prepare_workspace;
use crate::support::runner_access::{
    claim_started_task, post_events, started_task_command,
};
use crate::support::test_device::fail;

const QUESTION_CASES: u32 = 2;
const MOST_CHOICES: usize = 3;
const TASK_DETAILS: &str = "Ask before you choose";
const QUESTION_PATTERN: &str = "[A-Z][a-z]{1,8}( [a-z]{1,8}){0,4}\\?";
const CHOICE_PATTERN: &str = "\\PC{1,30}";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(QUESTION_CASES))]

    #[test]
    fn test_list_open_person_steps_property_agent_choices_are_opened(
        text in QUESTION_PATTERN,
        choices in vec(CHOICE_PATTERN, 0..=MOST_CHOICES),
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let task_command = started_task_command(&prepared, TASK_DETAILS);
        let claimed =
            claim_started_task(prepared, &task_command).map_err(fail)?;
        let run = &claimed.assignment.run;
        let asked = RunEvent::QuestionAsked {
            step_name: run.steps[0].name.clone(),
            question: AgentQuestion {
                text: text.clone(),
                choices: choices.clone(),
                asked_at: Utc::now(),
            },
        };
        post_events(&claimed, vec![asked]).map_err(fail)?;

        let steps = list_open_steps(&claimed.prepared).map_err(fail)?;

        let open_step = find_open_step(&steps, &run.id.0.to_string());
        let open_step = open_step.unwrap_or_default();
        prop_assert_eq!(&open_step["is_agent_question"], &json!(true));
        prop_assert_eq!(&open_step["question"], &json!(text));
        prop_assert_eq!(&open_step["choices"], &json!(choices));
        let stored = claimed.prepared.server.read_stored_state();
        let stored = stored.map_err(fail)?;
        prop_assert!(!stored.contains(&text));
    }
}
