use agon_shared::ids::WorkspaceId;
use hyper::StatusCode;

use super::confirmed_messages::leave_out_unconfirmed;
use crate::devices::{DeviceSession, NodeError};
use crate::tasks::features::run_task::HeldStepMessages;
use crate::tasks::shared::{
    ChatAuthor, Run, StepInWork, is_message_for, is_step_taken_back, open_run,
};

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
    workspace_id: WorkspaceId,
) -> Result<HeldStepMessages, NodeError> {
    let Some(run) = read_held_run(session, step).await? else {
        return Ok(None);
    };

    let mut chat = open_run(&session.keyring, &run)?.chat;
    if chat.iter().all(|message| message.author != ChatAuthor::You) {
        return Ok(Some(Vec::new()));
    }
    let devices = session.list_devices().await?;
    leave_out_unconfirmed(&mut chat, &run, &devices, workspace_id);
    chat.retain(|message| {
        message.author == ChatAuthor::You
            && is_message_for(message, &step.step_name, &run.steps)
    });
    Ok(Some(chat))
}
