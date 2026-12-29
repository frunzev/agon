use std::collections::BTreeMap;

use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::WorkspaceId;
use agon_workspaces::{
    AccountWorkspaces, KeyHandover, SealedWorkspaceKey, accept_workspaces,
    sign_key_handover,
};
use proptest::prelude::*;

use crate::made_up_account::MadeUpDesk;
use crate::samples::{
    chain_at, describe_device, describe_workspace, fail, hand_chain,
    new_identity, workspace_number,
};

const MOST_WORKSPACES: usize = 4;

#[derive(Clone, Copy, Debug)]
enum Flaw {
    FromStranger,
    ForAnotherDevice,
    ForAnotherWorkspace,
    WithoutSignature,
    WithChangedKey,
    WithOtherGeneration,
    Unopenable,
}

fn any_flaw() -> impl Strategy<Value = Flaw> {
    prop_oneof![
        Just(Flaw::FromStranger),
        Just(Flaw::ForAnotherDevice),
        Just(Flaw::ForAnotherWorkspace),
        Just(Flaw::WithoutSignature),
        Just(Flaw::WithChangedKey),
        Just(Flaw::WithOtherGeneration),
        Just(Flaw::Unopenable),
    ]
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
            device,
        }
    }

    pub fn accept(
        &self,
        known_keys: &[SealedWorkspaceKey],
        offered: &[SealedWorkspaceKey],
    ) -> Result<AccountWorkspaces, TestCaseError> {
        let account = self.account_with(offered);
        accept_workspaces(&self.desk, &self.desk.identity, known_keys, account)
            .map_err(fail)
    }

    fn hand_from(
        &self,
        sender: &DeviceIdentity,
        workspace_id: WorkspaceId,
    ) -> Result<SealedWorkspaceKey, TestCaseError> {
        hand_chain(sender, &self.desk.identity, workspace_id, &chain_at(0)?)
    }

    fn hand_flawed(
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
                let handover = KeyHandover {
                    workspace_id,
                    generation: foreign.generation,
                    recipient_sealing_key: &own.sealing_public_key,
                    sealed_key: &foreign.sealed_key,
                };
                SealedWorkspaceKey {
                    signature: sign_key_handover(&self.founder, &handover),
                    ..foreign
                }
            }
        })
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn test_accept_workspaces_property_keys_of_trusted_clients_are_kept(
        workspace_count in 0..MOST_WORKSPACES,
    ) {
        let joined = Joined::join()?;
        let mut handed = Vec::new();
        for number in 0..workspace_count {
            let id = workspace_number(number);
            handed.push(joined.hand_from(&joined.founder, id)?);
        }

        let accepted = joined.accept(&[], &handed)?;

        prop_assert_eq!(accepted, joined.account_with(&handed));
    }

    #[test]
    fn test_accept_workspaces_property_a_flawed_key_opens_no_workspace(
        flaw in any_flaw(),
    ) {
        let joined = Joined::join()?;
        let honest = joined.hand_from(&joined.founder, workspace_number(0))?;
        let flawed = joined.hand_flawed(flaw, workspace_number(1))?;

        let accepted = joined.accept(&[], &[flawed, honest.clone()])?;

        prop_assert_eq!(accepted, joined.account_with(&[honest]));
    }

    #[test]
    fn test_accept_workspaces_property_no_other_first_key_replaces_a_known(
        flaw in proptest::option::of(any_flaw()),
    ) {
        let joined = Joined::join()?;
        let id = workspace_number(0);
        let known = joined.hand_from(&joined.founder, id)?;
        let offered = match flaw {
            Some(flaw) => joined.hand_flawed(flaw, id)?,
            None => joined.hand_from(&joined.founder, id)?,
        };

        let accepted = joined.accept(&[known.clone()], &[offered])?;

        prop_assert_eq!(accepted.sealed_keys, vec![known]);
    }

    #[test]
    fn test_accept_workspaces_property_a_left_workspace_loses_its_key(
        known_count in 1..=MOST_WORKSPACES,
        kept_count in 0..=MOST_WORKSPACES,
    ) {
        let joined = Joined::join()?;
        let mut known = Vec::new();
        for number in 0..known_count {
            let id = workspace_number(number);
            known.push(joined.hand_from(&joined.founder, id)?);
        }
        let kept = &known[..kept_count.min(known_count)];

        let accepted = joined.accept(&known, kept)?;

        prop_assert_eq!(accepted, joined.account_with(kept));
    }
}
