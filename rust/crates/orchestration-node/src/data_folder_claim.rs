use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs::{File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::node_error::NodeError;

pub(crate) const LOCK_FILE_NAME: &str = "data-folder.lock";
const SYSTEM_ALLOWS_LASTING_LOCKS: bool = !cfg!(target_os = "ios");

type HeldLocks = BTreeMap<PathBuf, HeldLock>;

static HELD_LOCKS: Mutex<HeldLocks> = Mutex::new(BTreeMap::new());

#[derive(Debug)]
struct HeldLock {
    lock_file: File,
    claim_count: usize,
}

impl Drop for HeldLock {
    fn drop(&mut self) {
        let _unlocked = self.lock_file.unlock();
    }
}

#[derive(Debug)]
pub(crate) struct DataFolderClaim {
    lock_path: PathBuf,
}

impl DataFolderClaim {
    pub(crate) fn take(data_directory: &Path) -> Result<Self, NodeError> {
        let lock_path = data_directory.join(LOCK_FILE_NAME);
        let mut held_locks = open_held_locks();
        let held_lock = match held_locks.entry(lock_path.clone()) {
            Entry::Occupied(held) => held.into_mut(),
            Entry::Vacant(free) => free.insert(HeldLock {
                lock_file: lock_out_other_processes(&lock_path)?,
                claim_count: 0,
            }),
        };
        held_lock.claim_count += 1;
        Ok(Self { lock_path })
    }
}

impl Drop for DataFolderClaim {
    fn drop(&mut self) {
        let mut held_locks = open_held_locks();
        if let Some(held_lock) = held_locks.get_mut(&self.lock_path) {
            held_lock.claim_count -= 1;
        }
        held_locks.retain(|_lock_path, held_lock| held_lock.claim_count > 0);
    }
}

fn open_held_locks() -> MutexGuard<'static, HeldLocks> {
    HELD_LOCKS.lock().unwrap_or_else(PoisonError::into_inner)
}

fn lock_out_other_processes(lock_path: &Path) -> Result<File, NodeError> {
    let lock_file = File::create(lock_path)?;
    if SYSTEM_ALLOWS_LASTING_LOCKS && !take_exclusive_lock(&lock_file)? {
        return Err(NodeError::DataFolderInUse);
    }
    Ok(lock_file)
}

fn take_exclusive_lock(lock_file: &File) -> io::Result<bool> {
    let locking = lock_file.try_lock();
    if matches!(locking, Err(TryLockError::WouldBlock)) {
        return Ok(false);
    }
    locking?;
    Ok(true)
}
