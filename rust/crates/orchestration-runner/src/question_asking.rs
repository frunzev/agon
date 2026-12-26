use chrono::Utc;
use orchestration_api::work::RunEvent;
use orchestration_core::run::{AgentQuestion, StepStatus};
use orchestration_core::secret_hiding::hide_secrets;
use orchestration_hub::claude_questions::{AnswersByQuestion, ClaudeQuestion};

use crate::attached_file_placing::place_files_of_messages;
use crate::branch_pusher::BranchPusher;
use crate::cancellation_watch::wait_until_cancelled;
use crate::run_context::RunContext;
use crate::run_error::RunError;
use crate::run_events::{post_run_events, step_status_changed};
use crate::runner_server::RunnerServer;
use crate::user_message_watch::{NewUserMessages, wait_for_new_user_messages};

pub(crate) struct PersonAnswers {
    pub(crate) answers: AnswersByQuestion,
    pub(crate) answered_messages: usize,
}

pub(crate) enum QuestionOutcome {
    Answered(PersonAnswers),
    Cancelled,
}

pub(crate) async fn ask_the_person<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    step_name: &str,
    questions: &[ClaudeQuestion],
    answered_before: usize,
) -> Result<QuestionOutcome, RunError> {
    let server = context.server.as_ref();
    let mut answers = AnswersByQuestion::new();
    let mut answered_messages = answered_before;
    for question in questions {
        let asked = describe_question(step_name, question);
        post_run_events(server, context.run_id, vec![asked]).await?;

        let answer = wait_for_answer(context, answered_messages).await;
        let Some(answer) = answer else {
            return Ok(QuestionOutcome::Cancelled);
        };
        let answer = place_files_of_messages(context, answer).await;
        answers.insert(question.text.clone(), answer.prompt);
        answered_messages = answer.answered_messages;
    }

    let going_on = vec![
        RunEvent::MessagesRead {
            count: answered_messages,
        },
        step_status_changed(step_name, StepStatus::Running),
    ];
    post_run_events(server, context.run_id, going_on).await?;
    Ok(QuestionOutcome::Answered(PersonAnswers {
        answers,
        answered_messages,
    }))
}

async fn wait_for_answer<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    answered_messages: usize,
) -> Option<NewUserMessages> {
    let server = context.server.as_ref();
    let run_id = context.run_id;
    let check_interval = context.cancellation_check_interval;
    let answering = wait_for_new_user_messages(
        server,
        run_id,
        answered_messages,
        check_interval,
    );
    let cancellation = wait_until_cancelled(server, run_id, check_interval);
    tokio::select! {
        answer = answering => Some(answer),
        () = cancellation => None,
    }
}

fn describe_question(step_name: &str, question: &ClaudeQuestion) -> RunEvent {
    let mut choices = Vec::new();
    for choice in &question.choices {
        choices.push(hide_secrets(choice));
    }
    RunEvent::QuestionAsked {
        step_name: step_name.to_owned(),
        question: AgentQuestion {
            text: hide_secrets(&question.text),
            choices,
            asked_at: Utc::now(),
        },
    }
}
