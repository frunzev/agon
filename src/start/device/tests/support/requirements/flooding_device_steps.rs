use agon_modules::devices::{
    DEVICES, MOST_ADDED_BYTES_A_DAY, MOST_COUNTED_REQUESTS,
};
use agon_modules::tasks::{SaveTaskRequest, TASKS, Task, TaskStart};
use agon_shared::clock::Clock;
use agon_shared::ids::TaskId;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use uuid::Uuid;

use crate::support::error_description::describe;
use crate::support::requirements::communication_world::CommunicationWorld;
use crate::support::requirements::fleet_work::create_workflow_task;
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::signed_calls::{
    CLAIMING_METHOD, READING_METHOD, send_call, sign_call, sign_call_with_body,
};

const ONE_MEGABYTE: usize = 1024 * 1024;
const FILLING_TITLE: &str = "Fill the app server";
const FILLING_DETAILS: &str = "more and more";
const FILLING_LETTER: &str = "A";

fn use_up_requests(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let device_id = world.identity_of(&captured(captures, 0)?)?.device_id();
    world.fleet()?.server.rewrite_state(|state| {
        let counted = state.counted_requests.entry(device_id);
        let nonces = counted.or_default();
        for number in 0..MOST_COUNTED_REQUESTS {
            nonces.insert(format!("made-up-{number}"));
        }
    })
}

fn write_large_task(
    world: &mut CommunicationWorld,
    megabytes: usize,
) -> Result<Task, String> {
    let step = world.plan_step();
    let fleet = world.fleet()?;
    let task_id =
        create_workflow_task(fleet, FILLING_TITLE, FILLING_DETAILS, &[step])?;
    let state = fleet.server.read_stored_state()?;
    let mut task = state
        .tasks
        .into_values()
        .find(|task| task.id.0.to_string() == task_id)
        .ok_or("the app server holds no such task")?;
    let filling = FILLING_LETTER.repeat(megabytes * ONE_MEGABYTE);
    task.details.push_str(&filling);
    Ok(task)
}

fn fill_up(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let identity = world.identity_of(&captured(captures, 0)?)?;
    let megabytes = captures.numbers.first().ok_or("no size captured")?;
    let megabytes = usize::try_from(*megabytes).map_err(describe)?;
    let task = write_large_task(world, megabytes)?;
    let server_address = world.fleet()?.server.address.clone();

    let most_tasks = MOST_ADDED_BYTES_A_DAY / (megabytes * ONE_MEGABYTE);
    for _ in 0..=most_tasks {
        let request = SaveTaskRequest {
            task: Task {
                id: TaskId(Uuid::new_v4()),
                ..task.clone()
            },
            start: TaskStart::Later,
        };
        let body = serde_json::to_string(&request).map_err(describe)?;
        let signed_at = world.server_clock.now();
        let call = sign_call_with_body(
            &identity,
            CLAIMING_METHOD,
            TASKS,
            body,
            signed_at,
        )?;
        let answer = send_call(&server_address, &call)?;
        let is_refused = answer.is_refused();
        world.last_answer = Some(answer);
        if is_refused {
            return Ok(());
        }
    }
    Err("the app server took in every task".to_owned())
}

fn check_still_answered(
    world: &mut CommunicationWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let identity = world.identity_of(&captured(captures, 0)?)?;
    let signed_at = world.server_clock.now();
    let call = sign_call(&identity, READING_METHOD, DEVICES, signed_at)?;
    let server_address = world.fleet()?.server.address.clone();
    let answer = send_call(&server_address, &call)?;
    if answer.is_refused() {
        return Err(format!("the server answered {answer:?}"));
    }
    Ok(())
}

pub const FLOODING_DEVICE_STEPS: &[StepDefinition<CommunicationWorld>] = &[
    StepDefinition {
        pattern: "{string} has sent as many requests as one device may",
        handler: use_up_requests,
    },
    StepDefinition {
        pattern: "{string} saves one task of {int} MB after the other",
        handler: fill_up,
    },
    StepDefinition {
        pattern: "the app server still answers {string}",
        handler: check_still_answered,
    },
];
