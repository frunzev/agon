use std::time::Duration;

use agon_modules::devices::ServerAddress;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;

use crate::support::announcement_watching::{
    AnnouncementBrowser, WatchedAnnouncement,
};
use crate::support::error_description::describe;
use crate::support::requirements::backup_machines::BackupMachine;
use crate::support::requirements::backups_world::BackupsWorld;
use crate::support::requirements::runners_steps::captured;

const HEARING_LIMIT: Duration = Duration::from_secs(60);

fn hear(machine: &BackupMachine) -> Result<WatchedAnnouncement, String> {
    let address = ServerAddress::parse(&machine.read_hosted_address()?)
        .map_err(describe)?;
    let place = address.direct_addresses().first();
    let port = place.ok_or("the app server is nowhere")?.port();
    AnnouncementBrowser::start()?.wait_for_announcement(
        |service| service.get_port() == port,
        HEARING_LIMIT,
    )
}

fn hear_around_a_restart(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine = world.machine_mut(&captured(captures, 0)?)?;
    let before = hear(machine)?;
    machine.stop();
    machine.start_again()?;
    let after = hear(machine)?;
    world.heard_announcements = vec![before, after];
    Ok(())
}

fn check_no_key_heard(
    world: &mut BackupsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let address = ServerAddress::parse(&world.host()?.read_hosted_address()?)
        .map_err(describe)?;
    let ServerAddress::Peer(server) = address else {
        return Err("the app server has no keys".to_owned());
    };
    for heard in &world.heard_announcements {
        for text in heard.list_texts() {
            for key in [server.endpoint_public_key, server.door_public_key] {
                if text.contains(&hex::encode(key)) {
                    return Err(format!("the listener heard {text}"));
                }
            }
        }
    }
    Ok(())
}

fn check_nothing_repeated(
    world: &mut BackupsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let [before, after] = world.heard_announcements.as_slice() else {
        return Err("the listener did not hear twice".to_owned());
    };
    let earlier_texts = before.list_texts();
    for text in after.list_texts() {
        if earlier_texts.contains(&text) {
            return Err(format!("the listener heard {text} again"));
        }
    }
    Ok(())
}

pub const ANNOUNCEMENT_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "a listener hears {string} before and after a restart",
        handler: hear_around_a_restart,
    },
    StepDefinition {
        pattern: "the listener finds no key of the app server",
        handler: check_no_key_heard,
    },
    StepDefinition {
        pattern: "the listener hears nothing twice",
        handler: check_nothing_repeated,
    },
];
