use std::fmt::Write;
use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use tempfile::TempDir;

const ENGINE_SCRIPT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../modules/agents/tests/device/fixtures/sandbox_engine/sbx.sh"
);
pub const ENGINE_FILE_NAME: &str = "sbx";
pub const PREPARED_IMAGE: &str = "agon-agents:sandbox-1";
const EXECUTABLE_MODE: u32 = 0o755;
const REFUSED_ARGUMENTS_FILE: &str = "refused.txt";
const TEMPLATES_FILE: &str = "templates.txt";
const INSTALLED_FILE: &str = "installed.txt";
const INSTALL_ENDING_FILE: &str = "install-ending";
const CALLS_FILE: &str = "calls.txt";
const HELD_FILE: &str = "held.txt";
const OPEN_NETWORK_FILE: &str = "network-left-open";
const EVERY_FIRST_CALL: &str = "daemon";
pub const READINESS_CALL: &str = "template ls";
const RUNNING_MARK: &str = "running";
const MACHINES_FOLDER: &str = "machines";
const CREATIONS_FOLDER: &str = "creations";
const SETTINGS_FOLDER: &str = "settings";
const INSISTED_FOLDER: &str = "insisted";
const HOME_FOLDER: &str = "home";
const OPTIONS_ENDING: &str = "options";
const SITES_ENDING: &str = "sites";
const LOGIN_NAME_START: &str = "login.";
const HOME_INSIDE: &str = "/home/agent";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineState {
    Ready,
    NotSetUp,
    Broken,
}

#[derive(Clone, Debug)]
pub struct RecordedCreation {
    pub machine: String,
    pub options: Vec<String>,
    pub sites: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct SimulatedMachine {
    pub name: String,
    pub home: PathBuf,
}

impl RecordedCreation {
    #[must_use]
    pub fn has_pair(&self, name: &str, value: &str) -> bool {
        self.options.windows(2).any(|pair| pair == [name, value])
    }
}

impl SimulatedMachine {
    pub fn keeps_login(&self) -> bool {
        self.name.starts_with(LOGIN_NAME_START)
    }
}

#[derive(Debug)]
pub struct SimulatedEngine {
    state: TempDir,
}

impl SimulatedEngine {
    pub fn new() -> io::Result<Self> {
        let engine = Self::without_template()?;
        engine.prepare_template(PREPARED_IMAGE)?;
        Ok(engine)
    }

    pub fn in_state(state: EngineState) -> io::Result<Self> {
        match state {
            EngineState::Ready => Self::new(),
            EngineState::NotSetUp => Self::without_template(),
            EngineState::Broken => {
                let engine = Self::without_template()?;
                engine.refuse(EVERY_FIRST_CALL)?;
                Ok(engine)
            }
        }
    }

    pub fn without_template() -> io::Result<Self> {
        let state = TempDir::new()?;
        for folder in [MACHINES_FOLDER, CREATIONS_FOLDER, SETTINGS_FOLDER] {
            fs::create_dir(state.path().join(folder))?;
        }
        fs::write(state.path().join(TEMPLATES_FILE), "")?;
        Ok(Self { state })
    }

    pub fn describe_program(&self, records: Option<&Path>) -> String {
        let mut program = String::from("#!/bin/sh\n");
        if let Some(records) = records {
            let records = records.display();
            let _always_written =
                writeln!(program, "export AGENT_RECORDS='{records}'");
        }
        let state = self.state.path().display();
        let _always_written = writeln!(
            program,
            "ENGINE_STATE='{state}' exec sh '{ENGINE_SCRIPT}' \"$@\""
        );
        program
    }

    pub fn install(
        &self,
        folder: &Path,
        records: Option<&Path>,
    ) -> io::Result<()> {
        let program = folder.join(ENGINE_FILE_NAME);
        fs::write(&program, self.describe_program(records))?;
        fs::set_permissions(program, Permissions::from_mode(EXECUTABLE_MODE))
    }

    pub fn refuse(&self, argument: &str) -> io::Result<()> {
        let refused = self.state.path().join(REFUSED_ARGUMENTS_FILE);
        fs::write(refused, format!("{argument}\n"))
    }

    pub fn refuse_nothing(&self) -> io::Result<()> {
        fs::write(self.state.path().join(REFUSED_ARGUMENTS_FILE), "")
    }

    pub fn prepare_template(&self, image: &str) -> io::Result<()> {
        let templates = self.state.path().join(TEMPLATES_FILE);
        fs::write(templates, format!("{image}\n"))
    }

    pub fn list_templates(&self) -> io::Result<Vec<String>> {
        self.read_lines(Path::new(TEMPLATES_FILE))
    }

    pub fn read_calls(&self) -> io::Result<Vec<String>> {
        self.read_lines(Path::new(CALLS_FILE))
    }

    pub fn count_calls(&self, start: &str) -> io::Result<usize> {
        let calls = self.read_calls()?;
        Ok(calls.iter().filter(|call| call.starts_with(start)).count())
    }

    pub fn hold(&self, start: &str) -> io::Result<()> {
        fs::write(self.state.path().join(HELD_FILE), start)
    }

    pub fn release(&self) -> io::Result<()> {
        fs::remove_file(self.state.path().join(HELD_FILE))
    }

    pub fn read_installed_script(&self) -> io::Result<String> {
        fs::read_to_string(self.state.path().join(INSTALLED_FILE))
    }

    pub fn let_installing_fail(&self, exit_code: u8) -> io::Result<()> {
        let ending = self.state.path().join(INSTALL_ENDING_FILE);
        fs::write(ending, exit_code.to_string())
    }

    pub fn insist_on(&self, key: &str, value: &str) -> io::Result<()> {
        let insisted = self.state.path().join(INSISTED_FOLDER);
        fs::create_dir_all(&insisted)?;
        fs::write(insisted.join(key), value)
    }

    pub fn read_setting(&self, key: &str) -> io::Result<String> {
        let settings = self.state.path().join(SETTINGS_FOLDER);
        fs::read_to_string(settings.join(key))
    }

    pub fn leave_network_open(&self) -> io::Result<()> {
        fs::write(self.state.path().join(OPEN_NETWORK_FILE), "")
    }

    #[must_use]
    pub fn is_running(&self) -> bool {
        self.state.path().join(RUNNING_MARK).is_file()
    }

    pub fn list_machines(&self) -> io::Result<Vec<SimulatedMachine>> {
        let mut machines = Vec::new();
        for entry in fs::read_dir(self.state.path().join(MACHINES_FOLDER))? {
            let entry = entry?;
            machines.push(SimulatedMachine {
                name: entry.file_name().to_string_lossy().into_owned(),
                home: entry.path().join(HOME_FOLDER),
            });
        }
        machines.sort_by(|one, other| one.name.cmp(&other.name));
        Ok(machines)
    }

    pub fn list_working_machines(&self) -> io::Result<Vec<SimulatedMachine>> {
        let mut machines = self.list_machines()?;
        machines.retain(|machine| !machine.keeps_login());
        Ok(machines)
    }

    pub fn find_on_computer(&self, folder: &Path) -> io::Result<PathBuf> {
        let Ok(place) = folder.strip_prefix(HOME_INSIDE) else {
            return Ok(folder.to_owned());
        };
        for machine in self.list_working_machines()? {
            let found = machine.home.join(place);
            if found.is_dir() {
                return Ok(found);
            }
        }
        Err(io::ErrorKind::NotFound.into())
    }

    pub fn read_creations(&self) -> io::Result<Vec<RecordedCreation>> {
        let folder = self.state.path().join(CREATIONS_FOLDER);
        let mut creations = Vec::new();
        for entry in fs::read_dir(folder)? {
            let file_name = entry?.file_name();
            let file_name = file_name.to_string_lossy();
            let Some(machine) =
                file_name.strip_suffix(&format!(".{OPTIONS_ENDING}"))
            else {
                continue;
            };
            let records = Path::new(CREATIONS_FOLDER);
            let sites = format!("{machine}.{SITES_ENDING}");
            creations.push(RecordedCreation {
                machine: machine.to_owned(),
                options: self.read_lines(&records.join(&*file_name))?,
                sites: self.read_lines(&records.join(sites))?,
            });
        }
        Ok(creations)
    }

    fn read_lines(&self, path: &Path) -> io::Result<Vec<String>> {
        match fs::read_to_string(self.state.path().join(path)) {
            Ok(text) => Ok(text.lines().map(str::to_owned).collect()),
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => {
                Ok(Vec::new())
            }
            Err(problem) => Err(problem),
        }
    }
}
