use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

pub type CloneLock = Arc<tokio::sync::Mutex<()>>;

#[derive(Debug, Default)]
pub struct CloneLocks {
    locks: Mutex<HashMap<PathBuf, CloneLock>>,
}

impl CloneLocks {
    #[must_use]
    pub fn lock_for(&self, cached_clone: &Path) -> CloneLock {
        let mut locks =
            self.locks.lock().unwrap_or_else(PoisonError::into_inner);
        let clone_lock = locks.entry(cached_clone.to_path_buf()).or_default();
        Arc::clone(clone_lock)
    }
}
