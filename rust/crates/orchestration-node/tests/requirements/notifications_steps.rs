use std::thread;
use std::time::Duration;

use chrono::TimeDelta;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::backups_world::BackupsWorld;
use crate::fleet_work::CLAIM_LIMIT;
use crate::listed_runners::{is_runner_online, wait_for_runner_online};
use crate::machine_communication_steps::join_step_tables;
use crate::notifications_world::NotificationsWorld;
use crate::runners_steps::captured;
use crate::task_notification_steps::TASK_NOTIFICATION_STEPS;
use crate::waiting::wait_for;

pub const NOTIFICATIONS_FEATURE: &str = "notifications.feature";
const SCHEDULER_PAUSE: Duration = Duration::from_secs(3);
const FALSE_OUTAGE_PAUSE: Duration = Duration::from_secs(13);

fn name_clients(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.name_clients(vec![captured(captures, 0)?, captured(captures, 1)?]);
    Ok(())
}

fn bring_runner_online(
    world: &mut NotificationsWorld,
    name: &str,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    fleet.pair_runner(name)?;
    let device_id = fleet.runner(name)?.device_id.clone();
    wait_for_runner_online(fleet, &device_id)
}

fn pair_online_runner(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    bring_runner_online(world, &captured(captures, 0)?)
}

fn keep_backup(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut backups = BackupsWorld::default();
    for (position, client) in world.list_client_names().iter().enumerate() {
        if position == 0 {
            backups.host_on(client)?;
        } else {
            backups.pair(client)?;
        }
    }
    backups.start_backup_on(&captured(captures, 0)?)?;
    world.backups = Some(backups);
    Ok(())
}

fn silence_machine(
    world: &mut NotificationsWorld,
    name: &str,
) -> Result<(), String> {
    world.start_listening()?;
    if let Some(backups) = &mut world.backups {
        backups.machine_mut(name)?.stop();
        return Ok(());
    }
    world.fleet()?.runner_mut(name)?.kill();
    Ok(())
}

fn stop_answering(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    silence_machine(world, &captured(captures, 0)?)
}

fn stopped_answering(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    bring_runner_online(world, &name)?;
    silence_machine(world, &name)?;
    world.wait_until_user_notified(&format!("{name} is offline"))
}

fn check_both_clients_notified(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let text = captured(captures, 2)?;
    world.wait_until_notified(&captured(captures, 0)?, &text)?;
    world.wait_until_notified(&captured(captures, 1)?, &text)
}

fn check_user_notified(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.wait_until_user_notified(&captured(captures, 0)?)
}

fn stay_silent_for_an_hour(
    world: &mut NotificationsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let hour = TimeDelta::try_hours(1).ok_or("an hour is too long")?;
    world.agents.clock.move_forward(hour);
    thread::sleep(SCHEDULER_PAUSE);
    Ok(())
}

fn check_no_other_notification(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let events = world.list_machine_events(&name)?;
    if events != [format!("{name} is offline")] {
        return Err(format!("the user was notified {events:?}"));
    }
    Ok(())
}

fn answer_again(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    world.start_listening()?;
    world.fleet()?.restart_machine(&name)
}

fn restart_app_server(
    world: &mut NotificationsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let clock = world.agents.clock.clone();
    world.fleet()?.server.restart(clock)
}

fn check_still_online(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let name = captured(captures, 0)?;
    let fleet = world.fleet()?;
    let device_id = &fleet.runner(&name)?.device_id;
    // The restart may break the app's first request, so its first answer counts.
    let is_online =
        wait_for(CLAIM_LIMIT, "the restarted app server to answer", || {
            Ok(is_runner_online(fleet, device_id).ok())
        })?;
    if !is_online {
        return Err(format!("the app shows {name} as offline"));
    }
    Ok(())
}

fn answer_after_restart(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let fleet = world.fleet()?;
    let runner = fleet.runner(&captured(captures, 0)?)?;
    wait_for(CLAIM_LIMIT, "the runner to answer again", || {
        Ok(fleet.server.has_heard(&runner.device_id)?.then_some(()))
    })
}

fn check_never_notified(
    world: &mut NotificationsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    thread::sleep(FALSE_OUTAGE_PAUSE);
    let events = world.list_machine_events(&captured(captures, 0)?)?;
    if !events.is_empty() {
        return Err(format!("the user was notified {events:?}"));
    }
    Ok(())
}

const MACHINE_NOTIFICATION_STEPS: &[StepDefinition<NotificationsWorld>] = &[
    StepDefinition {
        pattern: "the clients {string} and {string} are paired",
        handler: name_clients,
    },
    StepDefinition {
        pattern: "the runner {string} is paired",
        handler: pair_online_runner,
    },
    StepDefinition {
        pattern: "the runner {string} is online",
        handler: pair_online_runner,
    },
    StepDefinition {
        pattern: "{string} keeps a backup of the app server",
        handler: keep_backup,
    },
    StepDefinition {
        pattern: "{string} stops answering",
        handler: stop_answering,
    },
    StepDefinition {
        pattern: "the runner {string} stopped answering",
        handler: stopped_answering,
    },
    StepDefinition {
        pattern: "{string} and {string} are notified {string}",
        handler: check_both_clients_notified,
    },
    StepDefinition {
        pattern: "the user was notified {string}",
        handler: check_user_notified,
    },
    StepDefinition {
        pattern: "the user is notified {string}",
        handler: check_user_notified,
    },
    StepDefinition {
        pattern: "{string} stays silent for another hour",
        handler: stay_silent_for_an_hour,
    },
    StepDefinition {
        pattern: "the user gets no other notification about {string}",
        handler: check_no_other_notification,
    },
    StepDefinition {
        pattern: "{string} answers again",
        handler: answer_again,
    },
    StepDefinition {
        pattern: "the app server stops and starts again",
        handler: restart_app_server,
    },
    StepDefinition {
        pattern: "the app still shows {string} as online",
        handler: check_still_online,
    },
    StepDefinition {
        pattern: "{string} answers again within a minute",
        handler: answer_after_restart,
    },
    StepDefinition {
        pattern: "the user gets no notification about {string}",
        handler: check_never_notified,
    },
];

pub fn list_notification_steps() -> Vec<StepDefinition<NotificationsWorld>> {
    join_step_tables(&[MACHINE_NOTIFICATION_STEPS, TASK_NOTIFICATION_STEPS])
}
