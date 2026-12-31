use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use agon_shared::ids::DeviceId;

use super::own_removal::ignore_own_removal;
use crate::devices::shared::{
    Device, NodeError, TrustRecord, read_device_record, write_json_file,
};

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
        own_id: &DeviceId,
        listed: Vec<Device>,
    ) -> Result<Vec<Device>, NodeError> {
        let listed = ignore_own_removal(own_id, listed);
        self.change(|record| {
            record.forget_own_removal(own_id);
            Ok(record.keep_proven(listed))
        })
    }

    pub fn revoke_here(&self, device_id: &DeviceId) -> Result<(), NodeError> {
        self.change(|record| {
            record.revoke_here(device_id);
            Ok(())
        })
    }

    pub fn learn(
        &self,
        own_id: &DeviceId,
        listed: Vec<Device>,
    ) -> Result<TrustRecord, NodeError> {
        self.keep_proven(own_id, listed)?;
        self.read()
    }

    pub fn learn_from_copy(
        &self,
        own_id: &DeviceId,
        take_copy: impl FnOnce(&TrustRecord) -> Result<TrustRecord, NodeError>,
    ) -> Result<(), NodeError> {
        self.change(|record| {
            record.forget_own_removal(own_id);
            *record = take_copy(record)?;
            record.forget_own_removal(own_id);
            Ok(())
        })
    }

    pub fn remove(&self, device_id: &DeviceId) -> Result<(), NodeError> {
        self.change(|record| {
            record.remove(device_id);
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
