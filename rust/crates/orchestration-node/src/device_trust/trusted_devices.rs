use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use orchestration_api::accounts::SealedWorkspaceKey;
use orchestration_core::device::Device;
use orchestration_core::identifiers::DeviceId;
use orchestration_security::trust_record::TrustRecord;

use crate::device_files::{read_device_record, write_json_file};
use crate::node_error::NodeError;

const TRUSTED_DEVICES_RECORD_NAME: &str = "trusted devices";

#[derive(Debug)]
pub struct TrustedDevices {
    record_path: PathBuf,
    record_use: Mutex<()>,
}

impl TrustedDevices {
    #[must_use]
    pub fn kept_in(record_path: PathBuf) -> Self {
        Self {
            record_path,
            record_use: Mutex::new(()),
        }
    }

    pub fn save(&self, record: &TrustRecord) -> Result<(), NodeError> {
        let _record_use = self.lock_record();
        write_json_file(&self.record_path, record)
    }

    pub fn read(&self) -> Result<TrustRecord, NodeError> {
        let _record_use = self.lock_record();
        self.load()
    }

    pub fn keep_proven(
        &self,
        listed: Vec<Device>,
    ) -> Result<Vec<Device>, NodeError> {
        self.change(|record| Ok(record.keep_proven(listed)))
    }

    pub fn learn(
        &self,
        listed: Vec<Device>,
    ) -> Result<TrustRecord, NodeError> {
        self.change(|record| {
            record.keep_proven(listed);
            Ok(record.clone())
        })
    }

    pub fn remove(&self, device_id: &DeviceId) -> Result<(), NodeError> {
        self.change(|record| {
            record.remove(device_id);
            Ok(())
        })
    }

    pub fn remember_keys(
        &self,
        held_keys: &[SealedWorkspaceKey],
    ) -> Result<(), NodeError> {
        self.change(|record| {
            for held in held_keys {
                record.remember_key(held.workspace_id, held.generation);
            }
            Ok(())
        })
    }

    pub fn change<Answer, Change>(
        &self,
        change_record: Change,
    ) -> Result<Answer, NodeError>
    where
        Change: FnOnce(&mut TrustRecord) -> Result<Answer, NodeError>,
    {
        let _record_use = self.lock_record();
        let known = self.load()?;
        let mut record = known.clone();
        let answer = change_record(&mut record)?;
        if record != known {
            write_json_file(&self.record_path, &record)?;
        }
        Ok(answer)
    }

    fn load(&self) -> Result<TrustRecord, NodeError> {
        let record = read_device_record(
            &self.record_path,
            TRUSTED_DEVICES_RECORD_NAME,
        )?;
        record.ok_or(NodeError::NotLetIn)
    }

    fn lock_record(&self) -> MutexGuard<'_, ()> {
        self.record_use
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}
