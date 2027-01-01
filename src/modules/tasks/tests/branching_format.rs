use agon_modules::tasks::{
    AnswerPersonStepRequest, ClaimRequest, RunAssignment, StepInWork,
};
use agon_shared::ids::RunId;
use agon_shared::wire::ApiErrorBody;
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

const STARTED_AT: &str = "1970-01-01T00:00:00Z";

fn describe_assignment(run_id: RunId, step_name: &str) -> Value {
    let other_id = Uuid::nil();
    json!({
        "step_name": step_name,
        "run": {
            "id": run_id,
            "task_id": other_id,
            "number": 1,
            "status": "running",
            "steps": [],
            "log": [],
            "chat": [],
            "link": "local_network",
            "started_by": "laptop",
            "started_at": STARTED_AT,
        },
        "task": {
            "id": other_id,
            "title": "Tidy up",
            "details": "",
            "workspace_id": other_id,
            "doer": { "kind": "one_agent", "agent": "claude_code" },
            "runs_on": { "kind": "any_free_runner" },
            "skills": [],
            "uses_automatic_skills": false,
            "status": "running",
            "created_at": STARTED_AT,
        },
        "workspace_id": other_id,
        "skills": [],
        "rules": [],
    })
}

proptest! {
    #[test]
    fn test_step_in_work_property_names_the_run_and_its_step(
        run_number in any::<u128>(),
        step_name in "\\PC{0,30}",
    ) {
        let run_id = RunId(Uuid::from_u128(run_number));
        let described = describe_assignment(run_id, &step_name);
        let assignment: RunAssignment = serde_json::from_value(described)?;

        let step_in_work = assignment.step_in_work();

        prop_assert_eq!(step_in_work, StepInWork { run_id, step_name });
    }

    #[test]
    fn test_answer_person_step_request_property_survives_json(
        answer in "\\PC{0,80}",
        choice in proptest::option::of("[a-z][a-z0-9 -]{0,20}"),
        for_step in proptest::option::of("[a-z][a-z0-9 -]{0,20}"),
    ) {
        let request = AnswerPersonStepRequest {
            answer,
            choice,
            for_step,
            proof: None,
        };

        let encoded = serde_json::to_string(&request)?;
        let decoded: AnswerPersonStepRequest = serde_json::from_str(&encoded)?;

        prop_assert_eq!(decoded, request);
    }

    #[test]
    fn test_claim_request_property_names_the_same_steps_after_json(
        named_steps in proptest::collection::vec(
            (any::<u128>(), "\\PC{0,30}"),
            0..4,
        ),
    ) {
        let mut steps_in_work = Vec::new();
        for (run_number, step_name) in named_steps {
            let run_id = RunId(Uuid::from_u128(run_number));
            steps_in_work.push(StepInWork { run_id, step_name });
        }
        let request = ClaimRequest { steps_in_work };

        let encoded = serde_json::to_string(&request)?;
        let decoded: ClaimRequest = serde_json::from_str(&encoded)?;

        prop_assert_eq!(decoded, request);
    }

    #[test]
    fn test_api_error_body_property_lists_choices_only_when_present(
        message in "\\PC{0,40}",
        choices in proptest::collection::vec("[a-z]{1,8}", 0..4),
    ) {
        let body = ApiErrorBody { message, choices: choices.clone() };

        let encoded = serde_json::to_value(&body)?;

        prop_assert_eq!(encoded.get("choices").is_some(), !choices.is_empty());
        let decoded: ApiErrorBody = serde_json::from_value(encoded)?;
        prop_assert_eq!(decoded, body);
    }
}
