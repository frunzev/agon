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
    at: DateTime<Utc>,
) -> Result<Run, RunProblem> {
    let status = StepStatus::Running;
    let mut answered_run = apply_step_status(run, step_name, status, at)?;
    answered_run.chat.push(ChatMessage {
        at,
        author: ChatAuthor::You,
        text: answer.to_owned(),
        is_error: false,
        waiting_to_send: false,
        choice: None,
        read_at: None,
    });
    Ok(answered_run)
}

#[must_use]
pub fn mark_messages_read(
    chat: &[ChatMessage],
    read_count: usize,
    at: DateTime<Utc>,
) -> Vec<ChatMessage> {
    let mut marked_chat = Vec::new();
    let mut user_messages_seen = 0;
    for message in chat {
        let is_user_message = message.author == ChatAuthor::You;
        let is_read = is_user_message && user_messages_seen < read_count;
        if is_user_message {
            user_messages_seen += 1;
        }
        let read_at = message.read_at.or(is_read.then_some(at));
        marked_chat.push(ChatMessage {
            read_at,
            ..message.clone()
        });
    }
    marked_chat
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
