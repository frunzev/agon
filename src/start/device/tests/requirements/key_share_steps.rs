use agon_modules::workspaces::{
    AccountServer, AccountUpdates, AddWorkspaceDeviceRequest,
    ChangeWorkspaceKeyRequest, KeyRecipient, RequestMethod, ServerRequest,
    hand_over_key,
};
use agon_shared::encryption::WorkspaceKeyChain;
use agon_shared::ids::WorkspaceId;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use uuid::Uuid;

use crate::support::changing_group::ChangingGroup;
use crate::support::error_description::describe;
use crate::support::kept_keys::copy_kept_keys;
use crate::support::requirements::key_change_steps::group_of;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::SecureWorld;
use crate::support::runner_access::test_runtime;

const REFUSED_WORDS: &str = "changed the key of the workspace too often today";

fn change_key_times(
    group: &ChangingGroup,
    member_name: &str,
    times: u64,
) -> Result<(), String> {
    let member = &group.members[group.find_member(member_name)?];
    group.read_on(member)?;
    let workspace_uuid =
        Uuid::parse_str(&group.prepared.workspace_id).map_err(describe)?;
    let workspace_id = WorkspaceId(workspace_uuid);
    let keyring = copy_kept_keys(member.device.data_directory.path())?;
    let mut chain = keyring
        .chain_for(workspace_id)
        .and_then(|kept| Ok(WorkspaceKeyChain::from_bytes(&kept.to_bytes())?))
        .map_err(describe)?;
    let node = member.device.open_node()?;
    let session = AccountUpdates::open_session(&*node).map_err(describe)?;
    let runtime = test_runtime()?;

    for _ in 0..times {
        let next_chain = chain.renew().map_err(describe)?;
        let change =
            hand_over_to_all(group, member_name, &chain, &next_chain)?;
        let path = format!("/workspaces/{workspace_uuid}/key");
        let request =
            ServerRequest::with_body(RequestMethod::Put, &path, &change)
                .map_err(describe)?;
        runtime.block_on(session.ask(request)).map_err(describe)?;
        chain = next_chain;
    }
    Ok(())
}

fn hand_over_to_all(
    group: &ChangingGroup,
    sender_name: &str,
    chain: &WorkspaceKeyChain,
    next_chain: &WorkspaceKeyChain,
) -> Result<ChangeWorkspaceKeyRequest, String> {
    let sender = &group.members[group.find_member(sender_name)?];
    let sender = sender.device.load_identity()?;
    let workspace_uuid =
        Uuid::parse_str(&group.prepared.workspace_id).map_err(describe)?;
    let mut devices = vec![&group.prepared.device];
    devices.extend(group.members.iter().map(|member| &member.device));

    let mut new_keys = Vec::new();
    for device in devices {
        let recipient = device.load_identity()?.public_identity();
        let sealed_workspace_key = hand_over_key(
            &sender,
            KeyRecipient::from(&recipient),
            WorkspaceId(workspace_uuid),
            next_chain,
        )
        .map_err(describe)?;
        new_keys.push(AddWorkspaceDeviceRequest {
            device_id: recipient.device_id.clone(),
            sealed_workspace_key,
        });
    }
    Ok(ChangeWorkspaceKeyRequest {
        expected_generation: chain.generation(),
        new_keys,
        left_out: Vec::new(),
    })
}

fn change_key_often(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let times = captures.numbers.first().ok_or("no number of changes")?;
    change_key_times(group_of(world)?, &captured(captures, 0)?, *times)
}

fn check_refused_change(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let member_name = captured(captures, 0)?;
    match change_key_times(group_of(world)?, &member_name, 1) {
        Err(problem) if problem.contains(REFUSED_WORDS) => Ok(()),
        outcome => Err(format!("the change ended with {outcome:?}")),
    }
}

fn check_accepted_change(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    change_key_times(group_of(world)?, &captured(captures, 0)?, 1)
}

pub const KEY_SHARE_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "{string} changes the key of the workspace {int} times on \
                  one day",
        handler: change_key_often,
    },
    StepDefinition {
        pattern: "the app server refuses the next change of the key by \
                  {string}",
        handler: check_refused_change,
    },
    StepDefinition {
        pattern: "{string} can change the key of the workspace",
        handler: check_accepted_change,
    },
];
