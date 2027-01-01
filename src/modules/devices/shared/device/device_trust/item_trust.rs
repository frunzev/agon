use agon_shared::encryption::{
    ItemProof, SignedItem, prove_item, verify_item,
};
use agon_shared::ids::WorkspaceId;
use agon_shared::scope::{WorkspaceScope, workspace_scope_includes};
use chrono::{DateTime, Utc};

use crate::devices::shared::{
    Device, DeviceSession, NodeError, SignedWorkProblem,
};
use crate::projects::is_trusted_client;

#[must_use]
pub fn find_client_proof<Item: SignedItem>(
    item: &Item,
    devices: &[Device],
    workspace_id: WorkspaceId,
) -> Option<DateTime<Utc>> {
    find_proof_by(item, devices, |device| {
        is_trusted_client(device, workspace_id)
    })
}

#[must_use]
pub fn find_member_proof<Item: SignedItem>(
    item: &Item,
    devices: &[Device],
    workspace_id: WorkspaceId,
) -> Option<DateTime<Utc>> {
    find_proof_by(item, devices, |device| {
        !device.revoked && device.workspaces.contains(&workspace_id)
    })
}

fn find_proof_by<Item: SignedItem>(
    item: &Item,
    devices: &[Device],
    may_sign: impl Fn(&Device) -> bool,
) -> Option<DateTime<Utc>> {
    let proof = item.proof()?;
    let signer = devices
        .iter()
        .find(|device| device.id == proof.signed_by && may_sign(device))?;
    verify_item(item, proof, &signer.signing_public_key).ok()?;
    Some(proof.signed_at)
}

impl DeviceSession {
    pub fn prove<Item: SignedItem>(
        &self,
        item: &Item,
    ) -> Result<ItemProof, NodeError> {
        Ok(prove_item(&self.identity, item, Utc::now())?)
    }

    pub async fn is_confirmed<Item: SignedItem>(
        &self,
        item: &Item,
        workspace_id: WorkspaceId,
    ) -> Result<bool, NodeError> {
        let devices = self.list_devices().await?;
        Ok(find_client_proof(item, &devices, workspace_id).is_some())
    }

    #[must_use]
    pub fn reaches(&self, scope: &WorkspaceScope) -> bool {
        self.keyring
            .workspace_ids()
            .any(|own_id| workspace_scope_includes(scope, own_id))
    }

    #[must_use]
    pub fn trusts<Item: SignedItem>(
        &self,
        item: &Item,
        scope: &WorkspaceScope,
        devices: &[Device],
    ) -> bool {
        let mut own_workspaces = self
            .keyring
            .workspace_ids()
            .filter(|own_id| workspace_scope_includes(scope, *own_id));
        self.reaches(scope)
            && own_workspaces.all(|own_id| {
                find_client_proof(item, devices, own_id).is_some()
            })
    }

    pub async fn require_confirmed<Item: SignedItem>(
        &self,
        item: &Item,
        workspace_id: WorkspaceId,
        kind: &'static str,
        name: &str,
    ) -> Result<(), NodeError> {
        if self.is_confirmed(item, workspace_id).await? {
            return Ok(());
        }
        Err(self.refuse_unconfirmed(kind, name))
    }

    pub async fn require_confirmed_in_scope<Item: SignedItem>(
        &self,
        item: &Item,
        scope: &WorkspaceScope,
        kind: &'static str,
        name: &str,
    ) -> Result<(), NodeError> {
        if self.trusts(item, scope, &self.list_devices().await?) {
            return Ok(());
        }
        Err(self.refuse_unconfirmed(kind, name))
    }

    #[must_use]
    pub fn refuse_unconfirmed(
        &self,
        kind: &'static str,
        name: &str,
    ) -> NodeError {
        NodeError::SignedWork(SignedWorkProblem::Unconfirmed {
            kind,
            name: self.keyring.open_names_within(name),
        })
    }
}
