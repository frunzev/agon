use agon_shared::encryption::ItemProof;
use chrono::{DateTime, Utc};

use super::run::{AgentQuestion, ChatAuthor, ChatMessage, Run, StepStatus};
use super::run_lifecycle::{RunProblem, apply_step_status};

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
    answer: &str,
    proof: Option<&ItemProof>,
    at: DateTime<Utc>,
) -> Result<Run, RunProblem> {
    let status = StepStatus::Running;
    let mut answered_run = apply_step_status(run, step_name, status, at)?;
    answered_run.chat.push(ChatMessage {
        at: proof.map_or(at, |proof| proof.signed_at),
        author: ChatAuthor::You,
        text: answer.to_owned(),
        is_error: false,
        waiting_to_send: false,
        choice: None,
        read_at: None,
        proof: proof.cloned(),
    });
    Ok(answered_run)
}

pub fn mark_messages_read(
    chat: &mut [ChatMessage],
    read_count: usize,
    at: DateTime<Utc>,
) {
    let user_messages = chat
        .iter_mut()
        .filter(|message| message.author == ChatAuthor::You);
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
