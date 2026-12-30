use std::fs;
use std::sync::Arc;

use agon_modules::devices::{
    EVENTS_LONG_POLL_TIMEOUT, STANDARD_SERVER_TIMINGS, Server, ServerSettings,
    describe_setup_code,
};
use agon_shared::clock::SystemClock;
use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use tempfile::TempDir;

use crate::support::error_description::describe;
use crate::support::requirements::secure_world::SecureWorld;

const PUBLIC_ADDRESS: &str = "http://127.0.0.1:1";

#[derive(Debug)]
pub struct FirstServerStart {
    _data_folder: TempDir,
    log: String,
    setup_code: String,
    code_path: String,
}

fn start_without_terminal(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let data_folder = TempDir::new().map_err(describe)?;
    let settings = ServerSettings {
        data_directory: data_folder.path().to_path_buf(),
        public_address: PUBLIC_ADDRESS.to_owned(),
        long_poll_timeout: EVENTS_LONG_POLL_TIMEOUT,
        timings: STANDARD_SERVER_TIMINGS,
    };
    let server =
        Server::open(settings, Arc::new(SystemClock)).map_err(describe)?;
    let issued = server.newly_issued_setup_code();
    let code_path = server.setup_code_path();
    world.first_server_start = Some(FirstServerStart {
        log: describe_setup_code(
            issued.ok_or("the app server has no setup code")?,
            &code_path,
            false,
        ),
        setup_code: fs::read_to_string(&code_path).map_err(describe)?,
        code_path: code_path.display().to_string(),
        _data_folder: data_folder,
    });
    Ok(())
}

fn first_start(world: &SecureWorld) -> Result<&FirstServerStart, String> {
    let started = world.first_server_start.as_ref();
    started.ok_or_else(|| "no app server was started".to_owned())
}

fn check_file_named(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let started = first_start(world)?;
    if started.log.contains(&started.code_path) {
        return Ok(());
    }
    Err(format!("the log says {:?}", started.log))
}

fn check_code_absent(
    world: &mut SecureWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let started = first_start(world)?;
    if started.log.contains(started.setup_code.trim()) {
        return Err(format!("the log says {:?}", started.log));
    }
    Ok(())
}

pub const SETUP_CODE_STEPS: &[StepDefinition<SecureWorld>] = &[
    StepDefinition {
        pattern: "an app server starts for the first time without a terminal",
        handler: start_without_terminal,
    },
    StepDefinition {
        pattern: "its log names the file of the setup code",
        handler: check_file_named,
    },
    StepDefinition {
        pattern: "its log does not hold the setup code",
        handler: check_code_absent,
    },
];
