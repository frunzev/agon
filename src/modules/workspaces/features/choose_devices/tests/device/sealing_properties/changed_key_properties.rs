use std::collections::BTreeMap;

use agon_modules::workflows::{reseal_workflow, seal_workflow};
use agon_modules::workspaces::{
    DeviceProblem, KeyRecipient, SealedWorkspaceKey, WorkspaceDevice,
    WorkspaceKeyring, hand_over_key, keep_proven_workspaces,
};
use agon_shared::encryption::{
    DeviceIdentity, SecurityError, WorkspaceKeyChain, seal_text,
};
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::entity_strategies::{
    sample_workflow, secret_text_strategy, secret_texts_strategy,
};
use crate::support::property_failure::fail;
use crate::support::sealing_properties::sealing_samples::{
    change_key_often, is_unreadable, workspace_number,
};

const CHANGE_CASES: u32 = 16;
const MOST_CHANGES: usize = 5;
const WORKSPACE_NUMBER: u128 = 1;

fn hand_to(
    recipient: &DeviceIdentity,
    chain: &WorkspaceKeyChain,
) -> Result<SealedWorkspaceKey, TestCaseError> {
    let sender = DeviceIdentity::generate().map_err(fail)?;
    let public = recipient.public_identity();
    let recipient = KeyRecipient::from(&public);
    let workspace_id = workspace_number(WORKSPACE_NUMBER);
    hand_over_key(&sender, recipient, workspace_id, chain).map_err(fail)
}

fn open_keyring_at(
    device: &DeviceIdentity,
    chain: &WorkspaceKeyChain,
) -> Result<WorkspaceKeyring, TestCaseError> {
    let handed = hand_to(device, chain)?;
    WorkspaceKeyring::open_sealed_keys(device, &[handed]).map_err(fail)
}

fn is_proven_by(
    keyring: &WorkspaceKeyring,
    device: &DeviceIdentity,
    handed: SealedWorkspaceKey,
) -> bool {
    let public = device.public_identity();
    let workspace_id = handed.workspace_id;
    let listed = WorkspaceDevice {
        id: public.device_id,
        sealing_public_key: public.sealing_public_key,
        is_client: true,
        is_runner: false,
        is_revoked: false,
        workspaces: vec![workspace_id],
        workspace_proofs: BTreeMap::from([(
            workspace_id,
            handed.membership_proof,
        )]),
    };
    let kept = keep_proven_workspaces(keyring, listed);
    kept.workspaces == [workspace_id]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHANGE_CASES))]

    #[test]
    fn test_workspace_keyring_property_opens_only_what_its_keys_sealed(
        text in secret_text_strategy(),
        held_generation in 0..=MOST_CHANGES,
    ) {
        let device = DeviceIdentity::generate().map_err(fail)?;
        let chains = change_key_often(MOST_CHANGES).map_err(fail)?;
        let keyring = open_keyring_at(&device, &chains[held_generation])?;

        for (generation, chain) in chains.iter().enumerate() {
            let sealed = seal_text(chain.current(), &text).map_err(fail)?;
            let opened = keyring.open_text(&sealed);
            if generation <= held_generation {
                prop_assert_eq!(opened, Ok(text.clone()));
            } else {
                prop_assert!(is_unreadable(&opened));
            }
        }
    }

    #[test]
    fn test_workspace_keyring_property_seals_and_proves_with_the_current_key(
        change_count in 0..=MOST_CHANGES,
    ) {
        let device = DeviceIdentity::generate().map_err(fail)?;
        let chains = change_key_often(change_count).map_err(fail)?;
        let keyring = open_keyring_at(&device, &chains[change_count])?;
        let workspace_id = workspace_number(WORKSPACE_NUMBER);

        let current = keyring.key_for(workspace_id).map_err(fail)?;
        let first = keyring.first_key_for(workspace_id).map_err(fail)?;

        let expected = chains[change_count].current().to_bytes();
        prop_assert_eq!(current.to_bytes(), expected);
        let expected_first = chains[0].current().to_bytes();
        prop_assert_eq!(first.to_bytes(), expected_first);
        for (generation, chain) in chains.iter().enumerate() {
            let handed = hand_to(&device, chain)?;
            let is_proven = is_proven_by(&keyring, &device, handed);
            prop_assert_eq!(is_proven, generation == change_count);
        }
    }

    #[test]
    fn test_open_sealed_keys_property_a_wrong_generation_is_refused(
        change_count in 0..=MOST_CHANGES,
        stated_generation in 0..=MOST_CHANGES as u64,
    ) {
        let device = DeviceIdentity::generate().map_err(fail)?;
        let chains = change_key_often(change_count).map_err(fail)?;
        let mut handed = hand_to(&device, &chains[change_count])?;
        let is_honest = handed.generation == stated_generation;
        handed.generation = stated_generation;

        let opened = WorkspaceKeyring::open_sealed_keys(&device, &[handed]);

        let is_refused = matches!(
            opened,
            Err(DeviceProblem::Security(SecurityError::InvalidKey))
        );
        prop_assert_eq!(is_refused, !is_honest);
    }

    #[test]
    fn test_reseal_workflow_property_a_new_key_seals_only_changed_steps(
        agent_tasks in secret_texts_strategy(),
        changed_step in any::<Index>(),
        changed_task in secret_text_strategy(),
    ) {
        let changed_position = changed_step.index(agent_tasks.len());
        prop_assume!(agent_tasks[changed_position] != changed_task);
        let chains = change_key_often(1).map_err(fail)?;
        let (known, renewed) = (&chains[0], &chains[1]);
        let workflow = sample_workflow(&agent_tasks);
        let stored =
            seal_workflow(&[known.current()], &workflow).map_err(fail)?;
        let mut changed_tasks = agent_tasks.clone();
        changed_tasks[changed_position].clone_from(&changed_task);
        let changed_workflow = sample_workflow(&changed_tasks);

        let resealed =
            reseal_workflow(&[renewed], &changed_workflow, &stored)
                .map_err(fail)?;

        let step_pairs = resealed.agents.iter().zip(&stored.agents);
        for (position, (resealed_step, stored_step)) in step_pairs.enumerate()
        {
            let is_kept = resealed_step.task == stored_step.task;
            prop_assert_eq!(is_kept, position != changed_position);
        }
        let new_text = &resealed.agents[changed_position].task;
        prop_assert!(known.open_text(new_text).is_err());
        prop_assert_eq!(renewed.open_text(new_text).ok(), Some(changed_task));
    }
}
