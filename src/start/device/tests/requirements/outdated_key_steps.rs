use agon_modules::devices::NodeError;
use agon_modules::tasks::{SaveTaskRequest, Task, TaskStart, seal_task};
use agon_shared::ids::{TaskId, WorkspaceId};
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use uuid::Uuid;

use crate::support::error_description::describe;
use crate::support::requirements::key_change_steps::group_of;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::secure_world::{LockedTask, SecureWorld};
use crate::support::runner_access::test_runtime;

const CHANGED_KEY_STATUS: u16 = 428;
const NO_LOCKED_TASK: &str = "no task was locked";

fn lock_task(
    world: &mut SecureWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let details = captured(captures, 1)?;
    let group = group_of(world)?;
    let member = &group.members[group.find_member(&captured(captures, 0)?)?];
    group.read_on(member)?;
    let workspace_uuid =
        Uuid::parse_str(&group.prepared.workspace_id).map_err(describe)?;
    let session = member.device.open_node()?.open_session();
    let session = session.map_err(describe)?;

    let stored_tasks = test_runtime()?.block_on(session.client().list_tasks());
    let stored_tasks = stored_tasks.map_err(describe)?;
    let example = stored_tasks.first().ok_or("no task is stored")?;
    let written = Task {
        id: TaskId(Uuid::new_v4()),
        title: details.clone(),
        details,
        ..example.clone()
    };
    let key = session.keyring.key_for(WorkspaceId(workspace_uuid));
    let task = seal_task(key.map_err(describe)?, &written);
    let request = SaveTaskRequest {
        task: task.map_err(describe)?,
        start: TaskStart::Later,
    };
    world.locked_task = Some(LockedTask {
        session,
        request,
        refused_with: None,
    });
    Ok(())
}

fn send_locked_task(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let locked = world.locked_task.as_mut().ok_or(NO_LOCKED_TASK)?;
    let client = locked.session.client();
    let sent = test_runtime()?.block_on(client.save_task(&locked.request));
    locked.refused_with = sent.err();
    Ok(())
}

fn check_refused_for_key(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let locked = world.locked_task.as_ref().ok_or(NO_LOCKED_TASK)?;
    match &locked.refused_with {
        Some(NodeError::ServerRejected { status, .. })
            if *status == CHANGED_KEY_STATUS =>
        {
            Ok(())
        }
        Some(problem) => Err(format!("refused for another reason: {problem}")),
        None => Err("the app server took the task in".to_owned()),
    }
}

pub const OUTDATED_KEY_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "{string} locked the task {string} but has not sent it yet",
        handler: lock_task,
    },
    StepDefinition {
        pattern: "the locked task reaches the app server",
        handler: send_locked_task,
    },
    StepDefinition {
        pattern: "the app server refuses it because the key has changed",
        handler: check_refused_for_key,
    },
];
