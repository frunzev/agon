use agon_shared::files::remove_file_if_present;

use super::{
    DeviceFiles, FORMER_SERVERS_FILE_NAME, SERVER_GROUP_FILE_NAME,
    read_device_record, write_json_file,
};
use crate::devices::shared::NodeError;

pub const HIGHEST_TERM_FILE_NAME: &str = "highest-server-term.json";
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
        self.restart_highest_term(seen_term)
    }

    pub fn restart_highest_term(&self, term: u64) -> Result<(), NodeError> {
        let path = self.data_directory.join(HIGHEST_TERM_FILE_NAME);
        write_json_file(&path, &term)
    }

    pub fn forget_server_group(&self) -> Result<(), NodeError> {
        for file_name in [
            SERVER_GROUP_FILE_NAME,
            HIGHEST_TERM_FILE_NAME,
            FORMER_SERVERS_FILE_NAME,
        ] {
            remove_file_if_present(&self.data_directory.join(file_name))?;
        }
        Ok(())
    }
}
