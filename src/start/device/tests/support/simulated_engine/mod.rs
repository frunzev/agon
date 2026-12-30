use std::fs;
use std::io;
use std::path::PathBuf;

use tempfile::TempDir;

const ENGINE_SCRIPT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../modules/agents/tests/device/fixtures/container_engine/engine.sh"
);
const REFUSED_ARGUMENTS_FILE: &str = "refused.txt";
const ITEM_FOLDERS: [&str; 2] = ["networks", "containers"];

#[derive(Debug)]
pub struct SimulatedEngine {
    state: TempDir,
}

impl SimulatedEngine {
    pub fn new() -> io::Result<Self> {
        let state = TempDir::new()?;
        for folder in ITEM_FOLDERS {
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
