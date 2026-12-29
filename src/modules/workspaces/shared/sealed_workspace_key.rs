use agon_shared::ids::WorkspaceId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SealedWorkspaceKey {
    pub workspace_id: WorkspaceId,
    #[serde(default)]
    pub generation: u64,
    pub sealed_key: Vec<u8>,
    #[serde(default)]
    pub sender_signing_public_key: Vec<u8>,
    #[serde(default)]
    pub signature: Vec<u8>,
    #[serde(default)]
    pub membership_proof: Vec<u8>,
}
