use std::collections::BTreeMap;
use std::fs::Permissions;
use std::io::Error;
use std::os::unix::fs::PermissionsExt;

use agon_modules::agents::{
    AgentSandbox, KeptLogin, SandboxEngine, SandboxKind, list_kept_logins,
};
use proptest::collection::vec;
use proptest::prelude::*;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::support::simulated_engine::{PREPARED_IMAGE, SimulatedEngine};

pub const ENGINE_CASES: u32 = 5;
pub const TASK_FOLDER: &str = "/runner/worktrees/fix-the-build";
const SECRET_VARIABLE: &str = "MADE_UP_SECRET";
const LOGIN_NOTE: &str = ".agon/login";
const PROGRAMS_FOLDER: &str = "programs";
const RUNNABLE: u32 = 0o755;

pub struct Desk {
    pub simulated: SimulatedEngine,
    pub engine: SandboxEngine,
    pub runtime: Runtime,
    folders: TempDir,
}

pub fn prepare_desk() -> Result<Desk, Error> {
    let folders = TempDir::new()?;
    let programs = folders.path().join(PROGRAMS_FOLDER);
    std::fs::create_dir(&programs)?;
    let simulated = SimulatedEngine::new()?;
    simulated.install(&programs, None)?;
    let engine = SandboxEngine {
        folder: folders.path().join("sbx"),
        search_path: Some(programs.display().to_string()),
        image: PREPARED_IMAGE.to_owned(),
        login: None,
    };
    Ok(Desk {
        simulated,
        engine,
        runtime: Runtime::new()?,
        folders,
    })
}

impl Desk {
    pub fn plant_program(&self, name: &str, text: &str) -> Result<(), Error> {
        let program = self.folders.path().join(PROGRAMS_FOLDER).join(name);
        std::fs::write(&program, text)?;
        let runnable = Permissions::from_mode(RUNNABLE);
        std::fs::set_permissions(program, runnable)
    }

    pub fn sandbox(&self, hosts: &[String], secret: &str) -> AgentSandbox {
        AgentSandbox {
            kind: SandboxKind::Container,
            engine: self.engine.clone(),
            allowed_hosts: hosts.to_vec(),
            environment: BTreeMap::from([(
                SECRET_VARIABLE.to_owned(),
                secret.to_owned(),
            )]),
            machine: None,
        }
    }

    pub fn is_ever_told(&self, secret: &str) -> Result<bool, Error> {
        let calls = self.simulated.read_calls()?;
        Ok(calls.iter().any(|call| call.contains(secret)))
    }

    pub fn read_logins(&self) -> Result<Vec<(KeptLogin, String)>, Error> {
        let logins = self.runtime.block_on(list_kept_logins(&self.engine))?;
        let mut read_logins = Vec::new();
        for machine in self.simulated.list_machines()? {
            for login in &logins {
                if login.sandbox_name() == machine.name {
                    let note = machine.home.join(LOGIN_NOTE);
                    let secret = std::fs::read_to_string(note)?;
                    read_logins.push((*login, secret));
                }
            }
        }
        Ok(read_logins)
    }
}

pub fn any_secret() -> impl Strategy<Value = String> {
    "[A-Za-z0-9'\"$ -]{12,40}"
}

pub fn any_hosts() -> impl Strategy<Value = Vec<String>> {
    vec("[a-z]{1,8}\\.com", 0..4)
}
