use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::devices::shared::{
    DeviceFiles, NodeError, read_json_file, write_json_file,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComputerPermission {
    OpenPages,
    OpenTerminals,
}

impl ComputerPermission {
    const fn file_name(self) -> &'static str {
        match self {
            Self::OpenPages => "agents-open-pages.json",
            Self::OpenTerminals => "others-open-terminals.json",
        }
    }
}

impl DeviceFiles {
    pub fn allows(
        &self,
        permission: ComputerPermission,
    ) -> Result<bool, NodeError> {
        let choice = read_json_file(&self.permission_path(permission))?;
        Ok(choice.unwrap_or_default())
    }

    pub fn choose_permission(
        &self,
        permission: ComputerPermission,
        allowed: bool,
    ) -> Result<(), NodeError> {
        write_json_file(&self.permission_path(permission), &allowed)
    }

    fn permission_path(&self, permission: ComputerPermission) -> PathBuf {
        self.data_directory.join(permission.file_name())
    }
}
