use std::collections::BTreeMap;

use agon_modules::workspaces::{
    AccountWorkspaces, SealedWorkspaceKey, accept_workspaces_of_proven_device,
};
use agon_shared::encryption::{DeviceIdentity, encode_canonical_message};
use agon_shared::ids::WorkspaceId;
use proptest::prelude::TestCaseError;

use crate::made_up_device::{
    MadeUpDesk, chain_at, describe_device, describe_workspace, fail,
    hand_chain, new_identity, workspace_number,
};

const FIRST_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/1";

#[derive(Clone, Copy, Debug)]
pub enum Flaw {
    FromStranger,
    ForAnotherDevice,
    ForAnotherWorkspace,
    WithoutSignature,
    WithChangedKey,
    WithOtherGeneration,
    Unopenable,
}

pub struct Joined {
    pub desk: MadeUpDesk,
    pub founder: DeviceIdentity,
}

impl Joined {
    pub fn join() -> Result<Self, TestCaseError> {
        let desk = MadeUpDesk::holding(&[])?;
        let founder = new_identity()?;
        desk.records().trust.clients.insert(founder.device_id());
        Ok(Self { desk, founder })
    }

    pub fn account_with(
        &self,
        keys: &[SealedWorkspaceKey],
    ) -> AccountWorkspaces {
        let mut device = describe_device(&self.desk.identity);
        let mut proofs = BTreeMap::new();
        for key in keys {
            device.workspaces.push(key.workspace_id);
            proofs.insert(key.workspace_id, key.membership_proof.clone());
        }
        device.workspace_proofs = proofs;
        AccountWorkspaces {
            workspaces: keys
                .iter()
                .map(|key| describe_workspace(key.workspace_id, "work"))
                .collect(),
            needing_new_key: device.workspaces.clone(),
            sealed_keys: keys.to_vec(),
            key_revision: 0,
            device,
        }
    }

    pub fn accept(
        &self,
        known_keys: &[SealedWorkspaceKey],
        offered: &[SealedWorkspaceKey],
    ) -> Result<AccountWorkspaces, TestCaseError> {
        let account = self.account_with(offered);
        accept_workspaces_of_proven_device(
            &self.desk,
            &self.desk.identity,
            known_keys,
            account,
        )
        .map_err(fail)
    }

    pub fn hand_from(
        &self,
        sender: &DeviceIdentity,
        workspace_id: WorkspaceId,
    ) -> Result<SealedWorkspaceKey, TestCaseError> {
        hand_chain(sender, &self.desk.identity, workspace_id, &chain_at(0)?)
    }

    pub fn hand_flawed(
        &self,
        flaw: Flaw,
        workspace_id: WorkspaceId,
    ) -> Result<SealedWorkspaceKey, TestCaseError> {
        let stranger = new_identity()?;
        let honest = self.hand_from(&self.founder, workspace_id)?;
        let foreign =
            hand_chain(&self.founder, &stranger, workspace_id, &chain_at(0)?)?;
        Ok(match flaw {
            Flaw::FromStranger => self.hand_from(&stranger, workspace_id)?,
            Flaw::ForAnotherDevice => foreign,
            Flaw::ForAnotherWorkspace => SealedWorkspaceKey {
                workspace_id,
                ..self.hand_from(&self.founder, workspace_number(99))?
            },
            Flaw::WithoutSignature => SealedWorkspaceKey {
                signature: Vec::new(),
                ..honest
            },
            Flaw::WithChangedKey => SealedWorkspaceKey {
                sealed_key: self
                    .hand_from(&stranger, workspace_id)?
                    .sealed_key,
                ..honest
            },
            Flaw::WithOtherGeneration => SealedWorkspaceKey {
                generation: honest.generation + 1,
                ..honest
            },
            Flaw::Unopenable => {
                let own = self.desk.identity.public_identity();
                let handover = encode_canonical_message(
                    FIRST_KEY_DOMAIN,
                    &[
                        workspace_id.0.as_bytes(),
                        &own.sealing_public_key,
                        &foreign.sealed_key,
                    ],
                );
                SealedWorkspaceKey {
                    signature: self.founder.sign(&handover),
                    ..foreign
                }
            }
        })
    }
}
