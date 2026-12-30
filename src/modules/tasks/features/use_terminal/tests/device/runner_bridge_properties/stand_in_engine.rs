use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use crate::support::error_description::describe;

const ENGINE_PROGRAM: &str = "docker";
const EXECUTABLE_MODE: u32 = 0o755;
const STATE_FILE_NAME: &str = "engine-state";
const CALLS_FILE_NAME: &str = "engine-calls";
const SEARCH_CALL: &str = "search";
const ENTER_CALL: &str = "enter";
const ENGINE_SCRIPT: &str = "#!/bin/sh
cd \"$HOME\" || exit 1
case \"$*\" in
  exec*) echo enter >> engine-calls; exec /bin/sh ;;
  *task-folder=*) echo search >> engine-calls ;;
  *) exit 0 ;;
esac
while [ \"$(cat engine-state)\" = silent ]; do
  sleep 0.1
done
case \"$(cat engine-state)\" in
  stopped) exit 1 ;;
  with-container) echo running-container ;;
esac
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineState {
    Silent,
    Stopped,
    WithoutContainer,
    WithContainer,
}

impl EngineState {
    fn name(self) -> &'static str {
        match self {
            Self::Silent => "silent",
            Self::Stopped => "stopped",
            Self::WithoutContainer => "without-container",
            Self::WithContainer => "with-container",
        }
    }
}

#[derive(Debug)]
pub struct StandInEngine {
    home: PathBuf,
}

impl StandInEngine {
    pub fn install(home: &Path) -> Result<(), String> {
        let engine_path = home.join(ENGINE_PROGRAM);
        fs::write(&engine_path, ENGINE_SCRIPT).map_err(describe)?;
        let executable = fs::Permissions::from_mode(EXECUTABLE_MODE);
        fs::set_permissions(engine_path, executable).map_err(describe)
    }

    pub fn find_installed() -> Result<Self, String> {
        let home = env::home_dir().ok_or("the test has no home folder")?;
        Ok(Self { home })
    }

    pub fn enter_state(&self, state: EngineState) -> Result<(), String> {
        let calls_path = self.home.join(CALLS_FILE_NAME);
        fs::write(calls_path, "").map_err(describe)?;
        let state_path = self.home.join(STATE_FILE_NAME);
        fs::write(state_path, state.name()).map_err(describe)
    }

    pub fn was_searched(&self) -> Result<bool, String> {
        self.was_called_to(SEARCH_CALL)
    }

    pub fn was_entered(&self) -> Result<bool, String> {
        self.was_called_to(ENTER_CALL)
    }

    fn was_called_to(&self, call: &str) -> Result<bool, String> {
        let calls_path = self.home.join(CALLS_FILE_NAME);
        let calls = fs::read_to_string(calls_path).map_err(describe)?;
        Ok(calls.lines().any(|line| line == call))
    }
}
