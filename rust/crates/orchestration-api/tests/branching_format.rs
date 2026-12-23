use orchestration_api::updates::ApiErrorBody;
use orchestration_api::work::AnswerPersonStepRequest;
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_answer_person_step_request_property_survives_json(
        answer in "\\PC{0,80}",
        choice in proptest::option::of("[a-z][a-z0-9 -]{0,20}"),
    ) {
        let request = AnswerPersonStepRequest { answer, choice };

        let encoded = serde_json::to_string(&request)?;
        let decoded: AnswerPersonStepRequest = serde_json::from_str(&encoded)?;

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
