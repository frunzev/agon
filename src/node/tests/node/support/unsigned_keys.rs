use orchestration_api::accounts::SealedWorkspaceKey;
use orchestration_core::identifiers::WorkspaceId;

pub fn unsigned_key(
    workspace_id: WorkspaceId,
    sealed_key: Vec<u8>,
) -> SealedWorkspaceKey {
    SealedWorkspaceKey {
        workspace_id,
        generation: 0,
        sealed_key,
        sender_signing_public_key: Vec::new(),
        signature: Vec::new(),
        membership_proof: Vec::new(),
    }
}
