use super::{DeviceFiles, read_device_record, write_json_file};
use crate::node_error::NodeError;

pub(super) const HIGHEST_TERM_FILE_NAME: &str = "highest-server-term.json";
const HIGHEST_TERM_RECORD_NAME: &str = "highest server term";

impl DeviceFiles {
    pub fn load_highest_term(&self) -> Result<u64, NodeError> {
        let path = self.data_directory.join(HIGHEST_TERM_FILE_NAME);
        let highest_term: Option<u64> =
            read_device_record(&path, HIGHEST_TERM_RECORD_NAME)?;
        Ok(highest_term.unwrap_or_default())
    }

    pub fn raise_highest_term(&self, seen_term: u64) -> Result<(), NodeError> {
        if seen_term <= self.load_highest_term()? {
            return Ok(());
        }
        let path = self.data_directory.join(HIGHEST_TERM_FILE_NAME);
        write_json_file(&path, &seen_term)
    }
}
