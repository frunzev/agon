use orchestration_hub::claude_control::ToolPermissionRequest;
use orchestration_hub::claude_questions::{
    ClaudeQuestion, read_claude_questions, write_question_answers,
};
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use serde_json::{Value, json};

const QUESTION_TOOL: &str = "AskUserQuestion";

fn any_questions() -> impl Strategy<Value = Vec<ClaudeQuestion>> {
    let question = (any::<String>(), vec(any::<String>(), 0..4))
        .prop_map(|(text, choices)| ClaudeQuestion { text, choices });
    vec(question, 0..4)
}

fn write_input(questions: &[ClaudeQuestion]) -> Value {
    let mut given_questions = Vec::new();
    for question in questions {
        let mut options = Vec::new();
        for choice in &question.choices {
            options.push(json!({"label": choice, "description": "more"}));
        }
        let given_question = if options.is_empty() {
            json!({"question": question.text})
        } else {
            json!({"question": question.text, "options": options})
        };
        given_questions.push(given_question);
    }
    json!({"questions": given_questions})
}

fn request_for(tool_name: &str, input: Value) -> ToolPermissionRequest {
    ToolPermissionRequest {
        request_id: "request".to_owned(),
        tool_name: tool_name.to_owned(),
        input,
    }
}

fn any_malformed_input() -> impl Strategy<Value = Value> {
    prop_oneof![
        Just(Value::Null),
        Just(json!({})),
        any::<String>().prop_map(|text| json!({"questions": text})),
        any::<String>().prop_map(|text| json!({"questions": [text]})),
        any::<i64>().prop_map(|number| {
            json!({"questions": [{"question": number}]})
        }),
        any::<String>().prop_map(|text| {
            json!({"questions": [{"question": text, "options": [{}]}]})
        }),
    ]
}

proptest! {
    #[test]
    fn test_read_claude_questions_property_every_question_comes_back(
        questions in any_questions(),
    ) {
        let request = request_for(QUESTION_TOOL, write_input(&questions));

        prop_assert_eq!(read_claude_questions(&request), questions);
    }

    #[test]
    fn test_read_claude_questions_property_other_tools_ask_nothing(
        questions in any_questions(),
        tool_name in "[A-Za-z_]{1,20}",
    ) {
        prop_assume!(tool_name != QUESTION_TOOL);
        let request = request_for(&tool_name, write_input(&questions));

        prop_assert_eq!(read_claude_questions(&request), Vec::new());
    }

    #[test]
    fn test_read_claude_questions_property_malformed_input_asks_nothing(
        input in any_malformed_input(),
    ) {
        let request = request_for(QUESTION_TOOL, input);

        prop_assert_eq!(read_claude_questions(&request), Vec::new());
    }

    #[test]
    fn test_write_question_answers_property_allows_the_answered_questions(
        questions in any_questions(),
        answers in btree_map(any::<String>(), any::<String>(), 0..4),
        request_id in "[A-Za-z0-9-]{1,36}",
    ) {
        let input = write_input(&questions);
        let request = ToolPermissionRequest {
            request_id: request_id.clone(),
            ..request_for(QUESTION_TOOL, input.clone())
        };

        let answer_line = write_question_answers(&request, &answers);

        prop_assert!(!answer_line.contains('\n'));
        let answer: Value = serde_json::from_str(&answer_line)
            .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
        let response = &answer["response"];
        prop_assert_eq!(&response["request_id"], &json!(request_id));
        let permission = &response["response"];
        prop_assert_eq!(&permission["behavior"], &json!("allow"));
        let updated_input = &permission["updatedInput"];
        prop_assert_eq!(&updated_input["questions"], &input["questions"]);
        prop_assert_eq!(&updated_input["answers"], &json!(answers));
    }
}
