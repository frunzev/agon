use agon_shared::content::hide_secrets;
use chrono::Utc;

use crate::agents::{AnswersByQuestion, ClaudeQuestion};
use crate::projects::BranchPusher;
use crate::tasks::features::run_task::{
    NewUserMessages, RunContext, RunError, RunnerServer, messages_read,
    place_files_of_messages, send_run_events, step_status_changed,
    wait_for_new_user_messages, wait_until_cancelled,
};
use crate::tasks::shared::{AgentQuestion, RunEvent, StepStatus};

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
        send_run_events(server, context.run_id, vec![asked]).await?;

        let answer = wait_for_answer(context, answered_messages).await;
        let Some(answer) = answer else {
            return Ok(QuestionOutcome::Cancelled);
        };
        let answer = place_files_of_messages(context, answer).await;
        answers.insert(question.text.clone(), answer.prompt);
        answered_messages = answer.answered_messages;
    }

    let going_on = vec![
        messages_read(step_name, answered_messages),
        step_status_changed(step_name, StepStatus::Running),
    ];
    send_run_events(server, context.run_id, going_on).await?;
    Ok(QuestionOutcome::Answered(PersonAnswers {
        answers,
        answered_messages,
    }))
}

async fn wait_for_answer<S: RunnerServer, P: BranchPusher>(
    context: &RunContext<S, P>,
    answered_messages: usize,
) -> Option<NewUserMessages> {
    let answering = wait_for_new_user_messages(context, answered_messages);
    let cancellation = wait_until_cancelled(
        context.server.as_ref(),
        &context.step_in_work,
        context.cancellation_check_interval,
    );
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
