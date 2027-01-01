use std::fs::{self, File};
use std::io::Error;
use std::path::PathBuf;

use crate::agents::shared::SandboxEngine;
use crate::tasks::log_machine_claim_removal_failure;

#[derive(Debug)]
pub struct MachineClaim {
    path: PathBuf,
    _lock: File,
}

impl MachineClaim {
    pub(crate) fn take(
        engine: &SandboxEngine,
        machine: &str,
    ) -> Result<Self, Error> {
        let path = engine.folder.join(format!("{machine}.lock"));
        let lock = File::create(&path)?;
        lock.try_lock()?;
        Ok(Self { path, _lock: lock })
    }
}

impl Drop for MachineClaim {
    fn drop(&mut self) {
        if let Err(problem) = fs::remove_file(&self.path) {
            log_machine_claim_removal_failure(&problem);
        }
    }
}
