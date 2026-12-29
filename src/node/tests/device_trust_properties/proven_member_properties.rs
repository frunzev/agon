use orchestration_core::device::{Device, DeviceRole};
use orchestration_core::identifiers::{DeviceId, WorkspaceId};
use orchestration_node::content_sealing::WorkspaceKeyring;
use orchestration_node::device_trust::keep_proven_workspaces;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::sealing::WorkspaceKey;
use orchestration_security::workspace_memberships::prove_membership;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::sealing_properties::sealing_samples::{
    SampleKeys, build_keyring, generate_sample_keys, workspace_number,
};
use crate::support::granted_devices::describe_device;
use crate::support::test_device::fail;

const MEMBER_CASES: u32 = 24;
const MOST_WORKSPACES: usize = 4;
const UNKNOWN_WORKSPACE: u128 = 99;

fn sample_device() -> Result<Device, TestCaseError> {
    let identity = DeviceIdentity::generate().map_err(fail)?;
    Ok(describe_device(&identity, DeviceRole::ClientAndRunner))
}

fn hold_every_key(
    samples: &SampleKeys,
) -> Result<WorkspaceKeyring, TestCaseError> {
    let every_position = Vec::from_iter(0..samples.keys.len());
    build_keyring(samples, &every_position).map_err(fail)
}

fn join_with_proof(
    device: &mut Device,
    workspace_id: WorkspaceId,
    proof: Vec<u8>,
) {
    device.workspaces.push(workspace_id);
    device.workspace_proofs.insert(workspace_id, proof);
}

fn prove(
    key: &WorkspaceKey,
    workspace_id: WorkspaceId,
    device_id: &DeviceId,
) -> Result<Vec<u8>, TestCaseError> {
    prove_membership(key, workspace_id, device_id).map_err(fail)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(MEMBER_CASES))]

    #[test]
    fn test_keep_proven_workspaces_property_members_keep_theirs(
        workspace_count in 1..MOST_WORKSPACES,
    ) {
        let samples = generate_sample_keys(workspace_count).map_err(fail)?;
        let keyring = hold_every_key(&samples)?;
        let mut member = sample_device()?;
        for (workspace_id, key) in
            samples.workspace_ids.iter().zip(&samples.keys)
        {
            let proof = prove(key, *workspace_id, &member.id)?;
            join_with_proof(&mut member, *workspace_id, proof);
        }

        let kept = keep_proven_workspaces(&keyring, vec![member.clone()]);

        prop_assert_eq!(kept, vec![member]);
    }

    #[test]
    fn test_keep_proven_workspaces_property_a_proof_of_another_is_worthless(
        is_other_device in any::<bool>(),
    ) {
        let samples = generate_sample_keys(2).map_err(fail)?;
        let keyring = build_keyring(&samples, &[0, 1]).map_err(fail)?;
        let member = sample_device()?;
        let mut intruder = sample_device()?;
        let claimed = samples.workspace_ids[0];
        let proof = if is_other_device {
            prove(&samples.keys[0], claimed, &member.id)?
        } else {
            let other_workspace = samples.workspace_ids[1];
            prove(&samples.keys[1], other_workspace, &intruder.id)?
        };
        join_with_proof(&mut intruder, claimed, proof);

        let kept = keep_proven_workspaces(&keyring, vec![intruder.clone()]);

        prop_assert_eq!(kept.len(), 1);
        prop_assert_eq!(&kept[0].id, &intruder.id);
        prop_assert!(kept[0].workspaces.is_empty());
    }

    #[test]
    fn test_keep_proven_workspaces_property_a_changed_proof_is_worthless(
        position in any::<Index>(),
        flipped_bits in 1_u8..=u8::MAX,
        is_missing in any::<bool>(),
    ) {
        let samples = generate_sample_keys(1).map_err(fail)?;
        let keyring = build_keyring(&samples, &[0]).map_err(fail)?;
        let workspace_id = samples.workspace_ids[0];
        let mut listed = sample_device()?;
        let mut proof = prove(&samples.keys[0], workspace_id, &listed.id)?;
        let byte_position = position.index(proof.len());
        proof[byte_position] ^= flipped_bits;
        join_with_proof(&mut listed, workspace_id, proof);
        if is_missing {
            listed.workspace_proofs.clear();
        }

        let kept = keep_proven_workspaces(&keyring, vec![listed]);

        prop_assert!(kept[0].workspaces.is_empty());
    }

    #[test]
    fn test_keep_proven_workspaces_property_unknown_workspaces_are_dropped(
        workspace_count in 1..MOST_WORKSPACES,
    ) {
        let samples = generate_sample_keys(workspace_count).map_err(fail)?;
        let keyring = hold_every_key(&samples)?;
        let unknown_key = WorkspaceKey::generate().map_err(fail)?;
        let unknown = workspace_number(UNKNOWN_WORKSPACE);
        let known = samples.workspace_ids[0];
        let mut listed = sample_device()?;
        let unknown_proof = prove(&unknown_key, unknown, &listed.id)?;
        let known_proof = prove(&samples.keys[0], known, &listed.id)?;
        join_with_proof(&mut listed, unknown, unknown_proof);
        join_with_proof(&mut listed, known, known_proof);

        let kept = keep_proven_workspaces(&keyring, vec![listed.clone()]);

        prop_assert_eq!(&kept[0].workspaces, &vec![known]);
        prop_assert_eq!(&kept[0].workspace_proofs, &listed.workspace_proofs);
    }
}
