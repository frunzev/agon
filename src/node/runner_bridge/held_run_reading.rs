use hyper::StatusCode;
use orchestration_api::work::StepInWork;
use orchestration_core::run::{ChatAuthor, Run};
use orchestration_core::run_lifecycle::is_step_taken_back;
use orchestration_runner::runner_server::HeldStepMessages;

use crate::content_sealing::open_chat_message;
use crate::node::DeviceSession;
use crate::node_error::NodeError;

pub(super) async fn read_held_run(
    session: &DeviceSession,
    step: &StepInWork,
) -> Result<Option<Run>, NodeError> {
    let run = match session.client().read_run(step.run_id).await {
        Err(problem) if problem.is_rejected_with(StatusCode::FORBIDDEN) => {
            return Ok(None);
        }
        answered => answered?,
    };
    let runner_id = session.identity.device_id();
    let is_taken_back = is_step_taken_back(&run, &step.step_name, &runner_id);
    Ok((!is_taken_back).then_some(run))
}

pub(super) async fn read_held_messages(
    session: &DeviceSession,
    step: &StepInWork,
) -> Result<HeldStepMessages, NodeError> {
    let Some(run) = read_held_run(session, step).await? else {
        return Ok(None);
    };

    let mut user_messages = Vec::new();
    for message in &run.chat {
        if message.author == ChatAuthor::You {
            let opened = open_chat_message(&session.keyring, message)?;
            user_messages.push(opened);
        }
    }
    Ok(Some(user_messages))
}
