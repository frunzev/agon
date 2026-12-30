use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Value, json};

use super::claude_control::{ToolPermissionRequest, write_allowed_input};

const QUESTION_TOOL_NAME: &str = "AskUserQuestion";
const QUESTIONS_FIELD: &str = "questions";

pub type AnswersByQuestion = BTreeMap<String, String>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClaudeQuestion {
    pub text: String,
    pub choices: Vec<String>,
}

#[derive(Deserialize)]
struct QuestionInput {
    questions: Vec<GivenQuestion>,
}

#[derive(Deserialize)]
struct GivenQuestion {
    question: String,
    #[serde(default)]
    options: Vec<GivenOption>,
}

#[derive(Deserialize)]
struct GivenOption {
    label: String,
}

#[must_use]
pub fn read_claude_questions(
    request: &ToolPermissionRequest,
) -> Vec<ClaudeQuestion> {
    if request.tool_name != QUESTION_TOOL_NAME {
        return Vec::new();
    }
    let Ok(input) = QuestionInput::deserialize(&request.input) else {
        return Vec::new();
    };

    let mut questions = Vec::new();
    for given_question in input.questions {
        let mut choices = Vec::new();
        for option in given_question.options {
            choices.push(option.label);
        }
        questions.push(ClaudeQuestion {
            text: given_question.question,
            choices,
        });
    }
    questions
}

#[must_use]
pub fn write_question_answers(
    request: &ToolPermissionRequest,
    answers: &AnswersByQuestion,
) -> String {
    let questions = request.input.get(QUESTIONS_FIELD);
    let answered_input: Value = json!({
        "questions": questions,
        "answers": answers,
    });
    write_allowed_input(&request.request_id, &answered_input)
}
