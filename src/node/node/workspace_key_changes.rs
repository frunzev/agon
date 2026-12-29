use std::slice::from_ref;

use orchestration_api::accounts::{AccountView, SealedWorkspaceKey};
use orchestration_api::catalog::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest,
};
use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use orchestration_security::sealing::LONGEST_KEY_CHAIN;
use reqwest::StatusCode;

use super::earlier_account::renew_own_workspace_keys;
use super::{DeviceSession, Node};
use crate::content_sealing::{
    KeyRecipient, WorkspaceKeyProblem, hand_over_key,
};
use crate::device_trust::is_proven_member;
use crate::link_logging::{KEY_NOT_CHANGED, log_link_failure};
use crate::node_error::NodeError;

const CHANGE_ATTEMPTS: usize = 5;
const LONGEST_CHAIN_ON_REQUEST: u64 = LONGEST_KEY_CHAIN as u64 / 2;

#[derive(Debug)]
struct NextKey {
    own_key: SealedWorkspaceKey,
    request: ChangeWorkspaceKeyRequest,
}

impl Node {
    pub(crate) async fn replace_key_without(
        &self,
        workspace_id: WorkspaceId,
        departed: &DeviceId,
    ) -> Result<(), NodeError> {
        let _account_update = self.lock_account_updates().await;
        let change = self.replace_workspace_key(workspace_id, Some(departed));
        if let Err(problem) = change.await {
            log_link_failure(KEY_NOT_CHANGED, &problem);
            return Err(WorkspaceKeyProblem::NotReplaced.into());
        }
        Ok(())
    }

    pub(super) async fn answer_key_requests(&self, account: &AccountView) {
        if account.device.role == DeviceRole::Runner {
            return;
        }
        for held_key in &account.sealed_workspace_keys {
            let workspace_id = held_key.workspace_id;
            let is_asked =
                account.workspaces_needing_new_key.contains(&workspace_id);
            if !is_asked || held_key.generation >= LONGEST_CHAIN_ON_REQUEST {
                continue;
            }
            let change = self.replace_workspace_key(workspace_id, None);
            if let Err(problem) = change.await {
                log_link_failure(KEY_NOT_CHANGED, &problem);
            }
        }
    }

    pub(super) async fn catch_up_server(
        &self,
        account: &AccountView,
    ) -> Result<(), NodeError> {
        let session = self.open_session()?;
        let mut outdated_there = Vec::new();
        for workspace_id in session.keyring.workspace_ids() {
            let own = &account.device;
            if !is_proven_member(&session.keyring, own, workspace_id) {
                outdated_there.push(workspace_id);
            }
        }
        renew_own_workspace_keys(&session, &outdated_there).await
    }

    async fn replace_workspace_key(
        &self,
        workspace_id: WorkspaceId,
        departed: Option<&DeviceId>,
    ) -> Result<(), NodeError> {
        for _attempt in 0..CHANGE_ATTEMPTS {
            let session = self.open_session()?;
            let next_key =
                prepare_next_key(&session, workspace_id, departed).await?;
            let change = session
                .client()
                .change_workspace_key(workspace_id, &next_key.request)
                .await;
            match change {
                Ok(()) => return self.keep_own_key(next_key.own_key),
                Err(problem)
                    if problem.is_rejected_with(StatusCode::CONFLICT) => {}
                Err(problem) => return Err(problem),
            }

            let account = self.take_over_account(&session).await?;
            let is_still_asked =
                account.workspaces_needing_new_key.contains(&workspace_id);
            if departed.is_none() && !is_still_asked {
                return Ok(());
            }
        }
        Err(WorkspaceKeyProblem::NotReplaced.into())
    }

    fn keep_own_key(
        &self,
        own_key: SealedWorkspaceKey,
    ) -> Result<(), NodeError> {
        self.trusted_devices.remember_keys(from_ref(&own_key))?;
        let mut account = self.load_saved_account()?;
        let workspace_id = own_key.workspace_id;
        account
            .workspaces_needing_new_key
            .retain(|needing| *needing != workspace_id);
        account
            .device
            .workspace_proofs
            .insert(workspace_id, own_key.membership_proof.clone());
        account
            .sealed_workspace_keys
            .retain(|held| held.workspace_id != workspace_id);
        account.sealed_workspace_keys.push(own_key);
        self.device_files.save_account(&account)
    }
}

async fn prepare_next_key(
    session: &DeviceSession,
    workspace_id: WorkspaceId,
    departed: Option<&DeviceId>,
) -> Result<NextKey, NodeError> {
    let identity = &session.identity;
    let known_chain = session.keyring.chain_for(workspace_id)?;
    let next_chain = known_chain.renew()?;
    let hand_over = |recipient: KeyRecipient<'_>| {
        hand_over_key(identity, recipient, workspace_id, &next_chain)
    };

    let own = identity.public_identity();
    let own_key = hand_over(KeyRecipient::from(&own))?;
    let mut new_keys = vec![AddWorkspaceDeviceRequest {
        device_id: own.device_id.clone(),
        sealed_workspace_key: own_key.clone(),
    }];
    let mut left_out = Vec::new();
    let listed = session.client().list_unproven_devices().await?;
    let proven = session.prove_devices(listed.clone())?;
    for member in &listed {
        if member.id == own.device_id || !is_member(member, workspace_id) {
            continue;
        }
        let staying = proven.iter().find(|device| {
            device.id == member.id
                && is_member(device, workspace_id)
                && Some(&device.id) != departed
        });
        match staying {
            Some(device) => new_keys.push(AddWorkspaceDeviceRequest {
                device_id: device.id.clone(),
                sealed_workspace_key: hand_over(KeyRecipient::from(device))?,
            }),
            None => left_out.push(member.id.clone()),
        }
    }
    Ok(NextKey {
        own_key,
        request: ChangeWorkspaceKeyRequest {
            expected_generation: known_chain.generation(),
            new_keys,
            left_out,
        },
    })
}

fn is_member(device: &Device, workspace_id: WorkspaceId) -> bool {
    !device.revoked && device.workspaces.contains(&workspace_id)
}
