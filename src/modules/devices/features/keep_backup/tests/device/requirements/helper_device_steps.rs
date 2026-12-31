use std::collections::{BTreeMap, BTreeSet};

use agon_modules::devices::{
    Device, DeviceRole, GrantedDevice, ServerKeys, ServerMember,
    SignedRevocation, StoredState, approve_revocation, sign_device_grant,
    sign_server_membership, sign_server_term,
};
use agon_shared::encryption::DeviceIdentity;
use chrono::Utc;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::error_description::describe;
use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::runners_steps::captured;

const TERM_LEAD: u64 = 10;

fn hand_over_to_a_helper(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let removed = world.machine(&captured(captures, 0)?)?;
    let removed_identity = removed.read_identity()?;
    let helper = match &world.helper {
        Some(helper) => copy_identity(helper)?,
        None => DeviceIdentity::generate().map_err(describe)?,
    };
    let mut state: StoredState =
        serde_json::from_value(removed.read_server_data()?)
            .map_err(describe)?;

    let helper_name = captured(captures, 1)?;
    let listed =
        let_helper_in(&state, &removed_identity, &helper, helper_name)?;
    state.devices.insert(listed.id.clone(), listed);
    name_as_leader(&mut state, &helper)?;
    make_known_by_a_revocation(&mut state, &helper)?;
    removed.write_server_data(&serde_json::to_value(state).map_err(describe)?)
}

fn copy_identity(helper: &DeviceIdentity) -> Result<DeviceIdentity, String> {
    DeviceIdentity::from_secret_bytes(helper.secret_bytes().as_slice())
        .map_err(describe)
}

fn let_helper_in(
    state: &StoredState,
    approver: &DeviceIdentity,
    helper: &DeviceIdentity,
    helper_name: String,
) -> Result<Device, String> {
    let approver_id = approver.device_id();
    let template = state
        .devices
        .get(&approver_id)
        .ok_or("the app server does not list its own device")?;
    let mut listed = describe_helper(helper, helper_name, template);
    let granted = GrantedDevice::from(&listed);
    listed.grant = Some(sign_device_grant(approver, &granted, Utc::now()));
    listed.approved_by = Some(approver_id);
    Ok(listed)
}

fn show_helper_to_one_device(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let approving = world.machine(&captured(captures, 1)?)?;
    let approver = approving.read_identity()?;
    let state: StoredState =
        serde_json::from_value(approving.read_server_data()?)
            .map_err(describe)?;
    let helper = DeviceIdentity::generate().map_err(describe)?;
    let helper_name = captured(captures, 2)?;
    let listed = let_helper_in(&state, &approver, &helper, helper_name)?;

    let shown = world.machine(&captured(captures, 0)?)?.trusted_devices();
    let is_trusted = shown
        .change(|record| {
            record.learn_grants(&[listed]);
            Ok(record.is_trusted_client(&helper.device_id()))
        })
        .map_err(describe)?;
    world.helper = Some(helper);
    if !is_trusted {
        return Err("the device did not trust the helper".to_owned());
    }
    Ok(())
}

pub fn describe_helper(
    helper: &DeviceIdentity,
    name: String,
    template: &Device,
) -> Device {
    let public = helper.public_identity();
    Device {
        id: public.device_id,
        name,
        role: DeviceRole::Client,
        signing_public_key: public.signing_public_key,
        sealing_public_key: public.sealing_public_key,
        workspace_proofs: BTreeMap::new(),
        approved_by: None,
        grant: None,
        peer_address: None,
        machine_fingerprint: None,
        revoked: false,
        ..template.clone()
    }
}

fn name_as_leader(
    state: &mut StoredState,
    helper: &DeviceIdentity,
) -> Result<(), String> {
    let group = &mut state.server_group;
    let term = group.term.clone().ok_or("the app server has no term")?;
    let own_member = group
        .find_member(&term.server_id)
        .ok_or("the app server is not in its own group")?
        .clone();
    let membership = own_member.membership;
    let server_keys = ServerKeys {
        signing_public_key: membership.server_signing_public_key,
        endpoint_public_key: membership.endpoint_public_key,
        door_public_key: membership.door_public_key,
    };
    group.members = vec![ServerMember {
        membership: sign_server_membership(helper, &server_keys, Utc::now()),
        address: own_member.address,
    }];
    let claimed_number = term.number + TERM_LEAD;
    group.term =
        Some(sign_server_term(helper, claimed_number, term.server_id));
    Ok(())
}

fn make_known_by_a_revocation(
    state: &mut StoredState,
    helper: &DeviceIdentity,
) -> Result<(), String> {
    let nobody = DeviceIdentity::generate().map_err(describe)?.device_id();
    let approval = approve_revocation(helper, &nobody, BTreeSet::new());
    let revocation = SignedRevocation {
        device_id: nobody.clone(),
        revoked_by: helper.device_id(),
        approval_signature: approval.approval_signature,
        kept_devices: approval.kept_devices,
    };
    state.signed_revocations.insert(nobody, revocation);
    Ok(())
}

pub const HELPER_DEVICE_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "{string} lets in {string} and names it the app server",
        handler: hand_over_to_a_helper,
    },
    StepDefinition {
        pattern: "only {string} knows since before that {string} let in \
                  {string}",
        handler: show_helper_to_one_device,
    },
];
