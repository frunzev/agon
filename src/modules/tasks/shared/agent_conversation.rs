use chrono::{DateTime, Utc};

use super::run::{
    AgentQuestion, ChatAuthor, ChatMessage, Run, RunStep, StepStatus,
};
use super::run_lifecycle::{RunProblem, apply_step_status};
use super::work_requests::AnswerPersonStepRequest;

pub fn ask_question(
    run: &Run,
    step_name: &str,
    question: &AgentQuestion,
    at: DateTime<Utc>,
) -> Result<Run, RunProblem> {
    let status = StepStatus::WaitingForPerson;
    let mut asking_run = apply_step_status(run, step_name, status, at)?;
    for step in &mut asking_run.steps {
        if step.name == step_name {
            step.question = Some(question.clone());
        }
    }
    Ok(asking_run)
}

pub fn answer_question(
    run: &Run,
    step_name: &str,
    answer: &AnswerPersonStepRequest,
    at: DateTime<Utc>,
) -> Result<Run, RunProblem> {
    let status = StepStatus::Running;
    let mut answered_run = apply_step_status(run, step_name, status, at)?;
    let proof = answer.proof.as_ref();
    answered_run.chat.push(ChatMessage {
        at: proof.map_or(at, |proof| proof.signed_at),
        author: ChatAuthor::You,
        text: answer.answer.clone(),
        is_error: false,
        waiting_to_send: false,
        choice: None,
        for_step: answer.for_step.clone(),
        read_at: None,
        proof: proof.cloned(),
    });
    Ok(answered_run)
}

#[must_use]
pub fn is_message_for(
    message: &ChatMessage,
    step_name: &str,
    steps: &[RunStep],
) -> bool {
    let Some(named_step) = message.for_step.as_deref() else {
        return true;
    };
    named_step == step_name || steps.iter().all(|step| step.name != named_step)
}

pub fn mark_messages_read(
    run: &mut Run,
    step_name: Option<&str>,
    read_count: usize,
    at: DateTime<Utc>,
) {
    let steps = &run.steps;
    let user_messages = run.chat.iter_mut().filter(|message| {
        message.author == ChatAuthor::You
            && step_name
                .is_none_or(|name| is_message_for(message, name, steps))
    });
    for message in user_messages.take(read_count) {
        message.read_at.get_or_insert(at);
    }
}

#[must_use]
pub fn list_slash_commands(
    run: &Run,
    step_name: &str,
    commands: &[String],
) -> Run {
    let mut listed_run = run.clone();
    for step in &mut listed_run.steps {
        if step.name == step_name {
            step.slash_commands = commands.to_vec();
        }
    }
    listed_run
}
