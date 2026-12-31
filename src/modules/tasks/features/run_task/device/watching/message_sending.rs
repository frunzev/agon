use agon_shared::encryption::ItemProof;
use agon_shared::ids::{RunId, WorkspaceId};

use crate::agents::AgentChoice;
use crate::devices::{DeviceSession, NodeError};
use crate::tasks::shared::{
    ChatMessage, SendChatMessageRequest, SentMessage, Task, TaskDoer,
    seal_chat_message,
};

const TASK_KIND: &str = "task";

pub(super) async fn send_message(
    session: &DeviceSession,
    workspace_id: WorkspaceId,
    run_id: RunId,
    message: &ChatMessage,
) -> Result<(), NodeError> {
    let workspace_key = session.keyring.key_for(workspace_id)?;
    let sealed = seal_chat_message(workspace_key, message)?;
    let proof = session.prove(&SentMessage {
        run_id,
        message: &sealed,
    })?;
    let task_proof = match &message.choice {
        Some(choice) => {
            prove_handover(session, workspace_id, run_id, choice).await?
        }
        None => None,
    };
    let request = SendChatMessageRequest {
        message: ChatMessage {
            at: proof.signed_at,
            proof: Some(proof),
            ..sealed
        },
        task_proof,
    };
    session.client().send_chat_message(run_id, &request).await?;
    Ok(())
}

async fn prove_handover(
    session: &DeviceSession,
    workspace_id: WorkspaceId,
    run_id: RunId,
    choice: &AgentChoice,
) -> Result<Option<ItemProof>, NodeError> {
    let client = session.client();
    let task_id = client.read_run(run_id).await?.task_id;
    let tasks = client.list_tasks().await?;
    let Some(task) = tasks.into_iter().find(|task| task.id == task_id) else {
        return Ok(None);
    };
    match &task.doer {
        TaskDoer::OneAgent(current)
            if !current.has_same_subscription(choice) => {}
        _ => return Ok(None),
    }
    session
        .require_confirmed(&task, workspace_id, TASK_KIND, &task.title)
        .await?;
    let handed_over = Task {
        doer: TaskDoer::OneAgent(choice.clone()),
        ..task
    };
    Ok(Some(session.prove(&handed_over)?))
}
