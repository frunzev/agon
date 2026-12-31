use std::collections::BTreeMap;

use agon_shared::encryption::{
    DeviceIdentity, SecurityError, WorkspaceKey, WorkspaceKeyChain,
    is_sealed_name, open_sealed, seal_for, split_at_sealed_name,
    split_hidden_part,
};
use agon_shared::ids::WorkspaceId;
use agon_shared::scope::{WorkspaceScope, workspace_scope_includes};
use zeroize::Zeroizing;

use super::problem::{DeviceProblem, UnreadableSealedText};
use crate::workspaces::shared::SealedWorkspaceKey;

const UNREADABLE_PART: &str = "(unreadable)";

#[derive(Debug, Default)]
pub struct WorkspaceKeyring {
    chains: BTreeMap<WorkspaceId, WorkspaceKeyChain>,
}

impl WorkspaceKeyring {
    #[must_use]
    pub fn from_keys(keys: BTreeMap<WorkspaceId, WorkspaceKey>) -> Self {
        let mut chains = BTreeMap::new();
        for (workspace_id, key) in keys {
            chains.insert(workspace_id, WorkspaceKeyChain::from(key));
        }
        Self { chains }
    }

    pub fn open_sealed_keys(
        identity: &DeviceIdentity,
        sealed_keys: &[SealedWorkspaceKey],
    ) -> Result<Self, DeviceProblem> {
        let mut chains = BTreeMap::new();
        for sealed_key in sealed_keys {
            let chain = open_key_chain(identity, sealed_key)?;
            chains.insert(sealed_key.workspace_id, chain);
        }
        Ok(Self { chains })
    }

    pub fn workspace_ids(&self) -> impl Iterator<Item = WorkspaceId> {
        self.chains.keys().copied()
    }

    pub fn chain_for(
        &self,
        workspace_id: WorkspaceId,
    ) -> Result<&WorkspaceKeyChain, DeviceProblem> {
        self.chains
            .get(&workspace_id)
            .ok_or(DeviceProblem::MissingWorkspaceKey(workspace_id))
    }

    pub fn narrowed_to(
        &self,
        workspace_id: WorkspaceId,
    ) -> Result<Self, DeviceProblem> {
        let chain_bytes = self.chain_for(workspace_id)?.to_bytes();
        let chain = WorkspaceKeyChain::from_bytes(&chain_bytes)?;
        let chains = BTreeMap::from([(workspace_id, chain)]);
        Ok(Self { chains })
    }

    pub fn key_for(
        &self,
        workspace_id: WorkspaceId,
    ) -> Result<&WorkspaceKey, DeviceProblem> {
        self.chain_for(workspace_id).map(WorkspaceKeyChain::current)
    }

    #[must_use]
    pub fn list_keys(&self) -> Vec<&WorkspaceKey> {
        self.chains
            .values()
            .map(WorkspaceKeyChain::current)
            .collect()
    }

    pub fn first_key_for(
        &self,
        workspace_id: WorkspaceId,
    ) -> Result<&WorkspaceKey, DeviceProblem> {
        self.chain_for(workspace_id).map(WorkspaceKeyChain::first)
    }

    pub fn chains_for_scope(
        &self,
        workspace_id: WorkspaceId,
        workspaces: &WorkspaceScope,
    ) -> Result<Vec<&WorkspaceKeyChain>, DeviceProblem> {
        self.chain_for(workspace_id)?;
        let mut scope_chains = Vec::new();
        for (chain_workspace_id, chain) in &self.chains {
            let is_covered = *chain_workspace_id == workspace_id
                || workspace_scope_includes(workspaces, *chain_workspace_id);
            if is_covered {
                scope_chains.push(chain);
            }
        }
        Ok(scope_chains)
    }

    pub fn keys_for_scope(
        &self,
        workspace_id: WorkspaceId,
        workspaces: &WorkspaceScope,
    ) -> Result<Vec<&WorkspaceKey>, DeviceProblem> {
        let chains = self.chains_for_scope(workspace_id, workspaces)?;
        Ok(list_current_keys(&chains))
    }

    pub fn open_text(
        &self,
        sealed_text: &str,
    ) -> Result<String, UnreadableSealedText> {
        for chain in self.chains.values() {
            if let Ok(plain_text) = chain.open_text(sealed_text) {
                return Ok(plain_text);
            }
        }
        Err(UnreadableSealedText)
    }

    pub fn open_name(
        &self,
        name: &str,
    ) -> Result<String, UnreadableSealedText> {
        if is_sealed_name(name) {
            return self.open_sealed_name(name);
        }
        Ok(name.to_owned())
    }

    fn open_sealed_name(
        &self,
        sealed_name: &str,
    ) -> Result<String, UnreadableSealedText> {
        let mut chains = self.chains.values();
        chains
            .find_map(|chain| chain.open_name(sealed_name).ok())
            .ok_or(UnreadableSealedText)
    }

    pub fn open_address(
        &self,
        address: &str,
    ) -> Result<String, UnreadableSealedText> {
        let (folder_owner, hidden_part) = split_hidden_part(address);
        let opened_part = self.open_name(hidden_part)?;
        Ok(format!("{folder_owner}{opened_part}"))
    }

    #[must_use]
    pub fn open_names_within(&self, text: &str) -> String {
        let mut opened = String::new();
        let mut rest = text;
        while let Some((before, sealed_name, after)) =
            split_at_sealed_name(rest)
        {
            opened.push_str(before);
            opened.push_str(
                &self
                    .open_sealed_name(sealed_name)
                    .unwrap_or_else(|_| UNREADABLE_PART.to_owned()),
            );
            rest = after;
        }
        opened + rest
    }
}

#[must_use]
pub fn list_current_keys<'chain>(
    chains: &[&'chain WorkspaceKeyChain],
) -> Vec<&'chain WorkspaceKey> {
    chains.iter().map(|chain| chain.current()).collect()
}

pub fn seal_workspace_key(
    recipient_sealing_key: &[u8],
    chain: &WorkspaceKeyChain,
) -> Result<Vec<u8>, DeviceProblem> {
    Ok(seal_for(recipient_sealing_key, &chain.to_bytes())?)
}

pub fn open_key_chain(
    identity: &DeviceIdentity,
    sealed_key: &SealedWorkspaceKey,
) -> Result<WorkspaceKeyChain, DeviceProblem> {
    let opened = open_sealed(identity, &sealed_key.sealed_key)?;
    let chain = WorkspaceKeyChain::from_bytes(&Zeroizing::new(opened))?;
    if chain.generation() != sealed_key.generation {
        return Err(SecurityError::InvalidKey.into());
    }
    Ok(chain)
}
