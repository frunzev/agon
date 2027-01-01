use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use agon_modules::agents::{ENGINE_PROGRAM, name_run_sandbox};

use crate::support::error_description::describe;
use crate::support::runner_bridge_properties::shell_desk::REQUEST_LIMIT;
use crate::support::simulated_engine::SimulatedEngine;
use crate::support::waiting::wait_for;

const EXECUTABLE_MODE: u32 = 0o755;
const STATE_FILE_NAME: &str = "engine-state";
const CALLS_FILE_NAME: &str = "engine-calls";
const SANDBOX_FILE_NAME: &str = "engine-sandbox";
const READY_ENGINE_FOLDER_NAME: &str = "ready-engine";
const SEARCH_CALL: &str = "search";
const ENTER_CALL: &str = "enter";
const ENGINE_SCRIPT: &str = "
case \"$2\" in
  exec) echo enter >> engine-calls; exec /bin/sh ;;
  ls) echo search >> engine-calls ;;
  *) exec ready-engine/sbx \"$@\" ;;
esac
while [ \"$(cat engine-state)\" = silent ]; do
  sleep 0.1
done
case \"$(cat engine-state)\" in
  stopped) exit 1 ;;
  with-sandbox) cat engine-sandbox ;;
esac
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineState {
    Silent,
    Stopped,
    WithoutSandbox,
    WithSandbox,
}

impl EngineState {
    fn name(self) -> &'static str {
        match self {
            Self::Silent => "silent",
            Self::Stopped => "stopped",
            Self::WithoutSandbox => "without-sandbox",
            Self::WithSandbox => "with-sandbox",
        }
    }
}

#[derive(Debug)]
pub struct StandInEngine {
    home: PathBuf,
}

impl StandInEngine {
    pub fn install(home: &Path) -> Result<SimulatedEngine, String> {
        let ready_engine = SimulatedEngine::new().map_err(describe)?;
        let ready_folder = home.join(READY_ENGINE_FOLDER_NAME);
        fs::create_dir(&ready_folder).map_err(describe)?;
        ready_engine
            .install(&ready_folder, None)
            .map_err(describe)?;

        let engine_path = home.join(ENGINE_PROGRAM);
        let records = home.display();
        let script =
            format!("#!/bin/sh\ncd '{records}' || exit 1{ENGINE_SCRIPT}");
        fs::write(&engine_path, script).map_err(describe)?;
        let executable = fs::Permissions::from_mode(EXECUTABLE_MODE);
        fs::set_permissions(engine_path, executable).map_err(describe)?;
        Ok(ready_engine)
    }

    pub fn find_installed() -> Result<Self, String> {
        let home = env::home_dir().ok_or("the test has no home folder")?;
        Ok(Self { home })
    }

    pub fn work_in(&self, task_folder: &Path) -> Result<(), String> {
        wait_for(REQUEST_LIMIT, "the search for left sandboxes", || {
            Ok(self.was_searched().then_some(()))
        })?;
        let sandbox = format!("{}\n", name_run_sandbox(task_folder));
        fs::write(self.home.join(SANDBOX_FILE_NAME), sandbox).map_err(describe)
    }

    pub fn enter_state(&self, state: EngineState) -> Result<(), String> {
        let calls_path = self.home.join(CALLS_FILE_NAME);
        fs::write(calls_path, "").map_err(describe)?;
        let state_path = self.home.join(STATE_FILE_NAME);
        fs::write(state_path, state.name()).map_err(describe)
    }

    pub fn was_searched(&self) -> bool {
        self.was_called_to(SEARCH_CALL)
    }

    pub fn was_entered(&self) -> bool {
        self.was_called_to(ENTER_CALL)
    }

    fn was_called_to(&self, call: &str) -> bool {
        let calls_path = self.home.join(CALLS_FILE_NAME);
        let calls = fs::read_to_string(calls_path).unwrap_or_default();
        calls.lines().any(|line| line == call)
    }
}
