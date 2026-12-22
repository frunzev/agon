use std::path::{Path, PathBuf};

use super::secret_slots::SecretSlot;

#[derive(Debug)]
pub struct SecretFilePaths {
    identity: PathBuf,
    peer_secret: PathBuf,
    agent_credential: PathBuf,
}

impl SecretFilePaths {
    pub fn beside_identity(
        identity: PathBuf,
        peer_secret_file_name: &str,
        agent_credential_file_name: &str,
    ) -> Self {
        let peer_secret = identity.with_file_name(peer_secret_file_name);
        let agent_credential =
            identity.with_file_name(agent_credential_file_name);
        Self {
            identity,
            peer_secret,
            agent_credential,
        }
    }

    pub fn path_of(&self, slot: SecretSlot) -> &Path {
        match slot {
            SecretSlot::Identity => &self.identity,
            SecretSlot::PeerSecret => &self.peer_secret,
            SecretSlot::AgentCredential => &self.agent_credential,
        }
    }
}
