use std::collections::BTreeSet;

use agon_shared::ids::{RunId, WorkspaceId};

use crate::devices::{Device, find_client_proof};
use crate::tasks::shared::{ChatAuthor, ChatMessage, Run, SentMessage};

const LEFT_OUT_MESSAGE: &str = "(A message was left out here, because none of \
                                the person's devices confirmed it.)";

pub fn leave_out_unconfirmed(
    opened_chat: &mut [ChatMessage],
    sealed_run: &Run,
    devices: &[Device],
    workspace_id: WorkspaceId,
) {
    let mut seen_signatures = BTreeSet::new();
    for (opened, sealed) in opened_chat.iter_mut().zip(&sealed_run.chat) {
        if sealed.author != ChatAuthor::You {
            continue;
        }
        let signature = sealed.proof.as_ref().map(|proof| &proof.signature);
        let is_first = signature
            .is_some_and(|signature| seen_signatures.insert(signature));
        let run_id = sealed_run.id;
        if !is_first || !is_sent(run_id, sealed, devices, workspace_id) {
            LEFT_OUT_MESSAGE.clone_into(&mut opened.text);
            opened.choice = None;
        }
    }
}

fn is_sent(
    run_id: RunId,
    message: &ChatMessage,
    devices: &[Device],
    workspace_id: WorkspaceId,
) -> bool {
    let sent = SentMessage { run_id, message };
    find_client_proof(&sent, devices, workspace_id) == Some(message.at)
}
