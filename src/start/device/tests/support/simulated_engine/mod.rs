use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::PathBuf;

use tempfile::TempDir;

const ENGINE_SCRIPT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../modules/agents/tests/device/fixtures/container_engine/engine.sh"
);
const REFUSED_ARGUMENTS_FILE: &str = "refused.txt";
const VOLUMES_FOLDER: &str = "volumes";
const ITEM_FOLDERS: [&str; 3] = ["networks", "containers", VOLUMES_FOLDER];
const RUNS_FOLDER: &str = "runs";
const OPTIONS_ENDING: &str = "options";
const MOUNTS_ENDING: &str = "mounts";
const FIELD_SEPARATOR: char = '\t';

#[derive(Clone, Debug)]
pub struct RecordedMount {
    pub target: String,
    pub kind: String,
    pub source: PathBuf,
}

#[derive(Clone, Debug)]
pub struct RecordedRun {
    pub options: Vec<String>,
    pub mounts: Vec<RecordedMount>,
}

impl RecordedMount {
    fn read(line: &str) -> Option<Self> {
        let mut fields = line.split(FIELD_SEPARATOR);
        Some(Self {
            target: fields.next()?.to_owned(),
            kind: fields.next()?.to_owned(),
            source: PathBuf::from(fields.next()?),
        })
    }
}

#[derive(Debug)]
pub struct SimulatedEngine {
    state: TempDir,
}

impl SimulatedEngine {
    pub fn new() -> io::Result<Self> {
        let state = TempDir::new()?;
        for folder in ITEM_FOLDERS.into_iter().chain([RUNS_FOLDER]) {
            fs::create_dir(state.path().join(folder))?;
        }
        Ok(Self { state })
    }

    pub fn describe_program(&self) -> String {
        let state = self.state.path().display();
        format!(
            "#!/bin/sh\n\
             ENGINE_STATE='{state}' exec sh '{ENGINE_SCRIPT}' \"$@\"\n"
        )
    }

    pub fn refuse(&self, argument: &str) -> io::Result<()> {
        let refused = self.state.path().join(REFUSED_ARGUMENTS_FILE);
        fs::write(refused, format!("{argument}\n"))
    }

    pub fn list_volumes(&self) -> io::Result<Vec<PathBuf>> {
        let mut volumes = Vec::new();
        for volume in fs::read_dir(self.state.path().join(VOLUMES_FOLDER))? {
            volumes.push(volume?.path());
        }
        Ok(volumes)
    }

    pub fn read_runs(&self) -> io::Result<Vec<RecordedRun>> {
        let mut runs = Vec::new();
        for entry in fs::read_dir(self.state.path().join(RUNS_FOLDER))? {
            let options_file = entry?.path();
            if options_file.extension() != Some(OsStr::new(OPTIONS_ENDING)) {
                continue;
            }
            let mounts_file = options_file.with_extension(MOUNTS_ENDING);
            let options = fs::read_to_string(options_file)?;
            let mounts = fs::read_to_string(mounts_file)?;
            runs.push(RecordedRun {
                options: options.lines().map(str::to_owned).collect(),
                mounts: mounts
                    .lines()
                    .filter_map(RecordedMount::read)
                    .collect(),
            });
        }
        Ok(runs)
    }

    pub fn list_items(&self) -> io::Result<Vec<PathBuf>> {
        let mut items = Vec::new();
        for folder in ITEM_FOLDERS {
            for engine_item in fs::read_dir(self.state.path().join(folder))? {
                items.push(engine_item?.path());
            }
        }
        Ok(items)
    }
}
