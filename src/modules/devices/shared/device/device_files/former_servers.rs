use super::{DeviceFiles, read_device_record, write_json_file};
use crate::devices::shared::{
    NodeError, ServerGroup, ServerMember, note_former_servers,
};

pub const FORMER_SERVERS_FILE_NAME: &str = "former-app-servers.json";
const FORMER_SERVERS_RECORD_NAME: &str = "former app servers";

impl DeviceFiles {
    pub fn load_former_servers(&self) -> Result<Vec<ServerMember>, NodeError> {
        let path = self.data_directory.join(FORMER_SERVERS_FILE_NAME);
        let former = read_device_record(&path, FORMER_SERVERS_RECORD_NAME)?;
        Ok(former.unwrap_or_default())
    }

    pub fn follow_server_group(
        &self,
        followed: &ServerGroup,
    ) -> Result<(), NodeError> {
        let left = self.load_server_group()?.unwrap_or_default();
        let former = self.load_former_servers()?;
        let noted = note_former_servers(former.clone(), &left, followed);
        if noted != former {
            let path = self.data_directory.join(FORMER_SERVERS_FILE_NAME);
            write_json_file(&path, &noted)?;
        }
        self.save_server_group(followed)
    }
}
