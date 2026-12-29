use std::fs::{self, File};
use std::io::Error;
use std::path::{Path, PathBuf};

use crate::runner_log::log_network_claim_removal_failure;

pub(crate) struct NetworkClaim {
    path: PathBuf,
    _lock: File,
}

impl NetworkClaim {
    pub(crate) fn take(
        runner_data: &Path,
        network: &str,
    ) -> Result<Self, Error> {
        let path = runner_data.join(format!("{network}.lock"));
        let lock = File::create(&path)?;
        lock.try_lock()?;
        Ok(Self { path, _lock: lock })
    }
}

impl Drop for NetworkClaim {
    fn drop(&mut self) {
        if let Err(problem) = fs::remove_file(&self.path) {
            log_network_claim_removal_failure(&problem);
        }
    }
}
