use agon_modules::devices::{Device, StoredState};
use agon_modules::tasks::{ClientMessage, TerminalPlace};
use agon_modules::workspaces::{
    KeyRecipient, SealedWorkspaceKey, Workspace, WorkspaceBook, hand_over_key,
};
use agon_shared::content::TerminalSize;
use agon_shared::encryption::{DeviceIdentity, WorkspaceKeyChain};
use agon_shared::ids::WorkspaceId;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::{from_value, json, to_value};
use uuid::Uuid;

use crate::support::client_pairing::{JoiningClient, pair_joining_client};
use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::link_points::open_point;
use crate::support::live_link_exchange::exchange_message;
use crate::support::requirements::backup_machines::BackupMachine;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::link_world::{ConnectionOutcome, LinkWorld};
use crate::support::requirements::lying_server_steps::{
    CLIENT_ROLE, rewrite_device,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::terminal_shells::choose_terminals;
use crate::support::requirements::terminal_world::describe_opening;
use crate::support::requirements::watched_runs::{
    find_runner_address, read_runner_reply,
};

const MADE_UP_WORKSPACE_NAME: &str = "made up";
const GUEST_WORKSPACE_NAME: &str = "guests";
const WORK_RUNNER_NAME: &str = "work-runner";
const TERMINAL_SIZE: TerminalSize = TerminalSize {
    columns: 80,
    rows: 24,
};

fn seal_made_up_key(
    device: &Device,
    workspace_id: WorkspaceId,
) -> Result<SealedWorkspaceKey, String> {
    let server_identity = DeviceIdentity::generate().map_err(describe)?;
    let server_key = WorkspaceKeyChain::begin().map_err(describe)?;
    let recipient = KeyRecipient {
        device_id: &device.id,
        sealing_public_key: &device.sealing_public_key,
    };
    hand_over_key(&server_identity, recipient, workspace_id, &server_key)
        .map_err(describe)
}

fn add_made_up_workspace(
    book: &WorkspaceBook,
    device: &Device,
    made_up_key: &SealedWorkspaceKey,
) -> Result<WorkspaceBook, String> {
    let first = book.list().next().ok_or("no workspace is saved")?;
    let made_up_workspace = Workspace {
        id: made_up_key.workspace_id,
        name: MADE_UP_WORKSPACE_NAME.to_owned(),
        ..first.clone()
    };
    let mut held_keys = book.list_keys(&device.id).to_vec();
    held_keys.push(made_up_key.clone());

    let workspace_text = made_up_key.workspace_id.0.to_string();
    let mut saved = to_value(book).map_err(describe)?;
    saved["workspaces"][workspace_text] = json!(made_up_workspace);
    saved["workspace_keys"][&device.id.0] = json!(held_keys);
    from_value(saved).map_err(describe)
}

fn list_made_up_workspace(
    state: &mut StoredState,
    device: &Device,
    made_up_key: &SealedWorkspaceKey,
) {
    let workspace_id = made_up_key.workspace_id;
    if let Some(listed) = state.devices.get_mut(&device.id) {
        listed.workspaces.push(workspace_id);
        let proof = made_up_key.membership_proof.clone();
        listed.workspace_proofs.insert(workspace_id, proof);
    }
}

fn offer_made_up_workspace(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let workspace_id = WorkspaceId(Uuid::new_v4());
    let fleet = world.fleet()?;
    fleet.pair_machine(&machine_name, CLIENT_ROLE)?;
    let state = fleet.server.read_stored_state()?;
    let mut devices = state.devices.into_values();
    let device = devices.find(|device| device.name == machine_name);
    let device = device.ok_or("the machine is not listed")?;

    let made_up_key = seal_made_up_key(&device, workspace_id)?;
    let book =
        add_made_up_workspace(&state.workspace_book, &device, &made_up_key)?;
    fleet.server.rewrite_state(|state| {
        state.workspace_book = book;
        list_made_up_workspace(state, &device, &made_up_key);
    })?;
    world.trust.made_up_workspace = Some(workspace_id);
    Ok(())
}

fn read_account_again(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let status_command = json!({ "command": "status" });
    let status = fleet.run_on_machine(&machine_name, &status_command)?;
    world.trust.account_status = Some(status);
    Ok(())
}

fn check_workspace_not_taken(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    let known_workspace = world.fleet()?.workspace_id.clone();
    let made_up = world.trust.made_up_workspace;
    let made_up = made_up.ok_or("no workspace was made up")?;
    let status = world.trust.account_status.take();
    let account = status.ok_or("the account was not read")?["account"].take();
    let is_real_kept = account["workspaces"][0]["id"] == known_workspace;
    let is_made_up_kept = account.to_string().contains(&made_up.0.to_string());
    if !is_real_kept || is_made_up_kept {
        return Err(format!("{machine_name} knows the account {account}"));
    }
    Ok(())
}

fn pair_guest(
    fleet: &Fleet,
    guest_name: &str,
) -> Result<BackupMachine, String> {
    let workspace = fleet.run(&json!({
        "command": "create_workspace",
        "name": GUEST_WORKSPACE_NAME,
    }))?;
    let workspace_id = read_text(&workspace, "/id")?;
    let mut guest = BackupMachine::start()?;
    let joining = JoiningClient {
        name: guest_name,
        server_address: &fleet.server.address,
        workspace_id: &workspace_id,
    };
    pair_joining_client(
        &|command| fleet.run(command),
        &|command| guest.run(command),
        &joining,
    )?;
    guest.stop();
    Ok(guest)
}

fn keep_guest_outside(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let guest_name = captured(captures, 0)?;
    world.workspace_name = Some(captured(captures, 1)?);
    let fleet = world.fleet()?;
    fleet.pair_runner(WORK_RUNNER_NAME)?;
    let guest = pair_guest(fleet, &guest_name)?;
    world.trust.guest = Some(guest);
    Ok(())
}

fn list_guest_in_workspace(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let guest_name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let workspace_id = Uuid::parse_str(&fleet.workspace_id);
    let workspace_id = WorkspaceId(workspace_id.map_err(describe)?);
    rewrite_device(fleet, &guest_name, |device| {
        device.workspaces.push(workspace_id);
    })
}

fn ask_for_terminal(
    world: &mut LinkWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let guest = world.trust.guest.as_ref().ok_or("no guest is paired")?;
    let guest_secret = guest.read_peer_secret()?;
    let fleet = world.fleet()?;
    choose_terminals(fleet, WORK_RUNNER_NAME, true)?;
    let runner_id = fleet.runner(WORK_RUNNER_NAME)?.device_id.clone();
    let runner_address = find_runner_address(fleet, &runner_id)?;
    let opening = ClientMessage::OpenTerminal {
        place: TerminalPlace::HomeFolder,
        size: TERMINAL_SIZE,
    };

    let runtime = world.runtime_handle()?;
    let answer = runtime.block_on(async {
        let link_point = open_point(&guest_secret).map_err(describe)?;
        let calling = link_point.call_device(&runner_address).await;
        let mut link = calling.map_err(describe)?;
        let answer = exchange_message(&mut link, &opening).await?;
        Ok::<_, String>((answer, link.sender.link_kind()))
    });
    world.outcome = Some(read_runner_reply(answer));
    Ok(())
}

fn check_guest_refused(
    world: &mut LinkWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let guest_name = captured(captures, 0)?;
    let Some(ConnectionOutcome::Refused(_reason)) = &world.outcome else {
        return Err(format!("{guest_name} got a terminal"));
    };
    let fleet = world.fleet()?;
    let runner_id = fleet.runner(WORK_RUNNER_NAME)?.device_id.clone();
    fleet.run(&describe_opening(&runner_id))?;
    Ok(())
}

pub const MADE_UP_MEMBERSHIP_STEPS: &[StepDefinition<LinkWorld>] = &[
    StepDefinition {
        pattern: "the app server offers {string} a workspace with its own key",
        handler: offer_made_up_workspace,
    },
    StepDefinition {
        pattern: "{string} reads its account again",
        handler: read_account_again,
    },
    StepDefinition {
        pattern: "{string} does not take the workspace",
        handler: check_workspace_not_taken,
    },
    StepDefinition {
        pattern: "no member let the client {string} into the workspace \
                  {string}",
        handler: keep_guest_outside,
    },
    StepDefinition {
        pattern: "the app server lists {string} in the workspace {string}",
        handler: list_guest_in_workspace,
    },
    StepDefinition {
        pattern: "{string} asks a runner of {string} for a terminal",
        handler: ask_for_terminal,
    },
    StepDefinition {
        pattern: "the runner refuses {string}",
        handler: check_guest_refused,
    },
];
