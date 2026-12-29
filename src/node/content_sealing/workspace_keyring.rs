use std::collections::BTreeMap;

use orchestration_api::accounts::SealedWorkspaceKey;
use orchestration_core::identifiers::WorkspaceId;
use orchestration_core::scope::WorkspaceScope;
use orchestration_core::scope_rules::workspace_scope_includes;
use orchestration_security::error::SecurityError;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::sealing::{
    WorkspaceKey, WorkspaceKeyChain, is_sealed_name, open_sealed, seal_for,
    split_at_sealed_name, split_hidden_part,
};
use thiserror::Error;
use zeroize::Zeroizing;

use crate::node_error::NodeError;

const UNREADABLE_PART: &str = "(unreadable)";

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
#[error("the sealed text cannot be opened with any workspace key")]
pub struct UnreadableSealedText;

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum WorkspaceKeyProblem {
    #[error("a workspace has a new key, so try again in a moment")]
    Outdated,
    #[error(
        "the device was taken out, but the workspace key could not be \
         changed yet, so it may still read new content; Agon tries again by \
         itself"
    )]
    NotReplaced,
}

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
    ) -> Result<Self, NodeError> {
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
    ) -> Result<&WorkspaceKeyChain, NodeError> {
        self.chains
            .get(&workspace_id)
            .ok_or(NodeError::MissingWorkspaceKey(workspace_id.0))
    }

    pub fn key_for(
        &self,
        workspace_id: WorkspaceId,
    ) -> Result<&WorkspaceKey, NodeError> {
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
    ) -> Result<&WorkspaceKey, NodeError> {
        self.chain_for(workspace_id).map(WorkspaceKeyChain::first)
    }

    pub fn chains_for_scope(
        &self,
        workspace_id: WorkspaceId,
        workspaces: &WorkspaceScope,
    ) -> Result<Vec<&WorkspaceKeyChain>, NodeError> {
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
    ) -> Result<Vec<&WorkspaceKey>, NodeError> {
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
) -> Result<Vec<u8>, NodeError> {
    Ok(seal_for(recipient_sealing_key, &chain.to_bytes())?)
}

pub(crate) fn open_key_chain(
    identity: &DeviceIdentity,
    sealed_key: &SealedWorkspaceKey,
) -> Result<WorkspaceKeyChain, NodeError> {
    let opened = open_sealed(identity, &sealed_key.sealed_key)?;
    let chain = WorkspaceKeyChain::from_bytes(&Zeroizing::new(opened))?;
    if chain.generation() != sealed_key.generation {
        return Err(SecurityError::InvalidKey.into());
    }
    Ok(chain)
}
