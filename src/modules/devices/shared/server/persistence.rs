use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use agon_shared::answering::ServerError;
use agon_shared::encryption::DeviceIdentity;
use agon_shared::files::{replace_private_file, storage_error};
use chrono::{DateTime, Utc};

use super::stored_state::StoredState;
use super::stored_state_decoding::decode_stored_state;
use crate::devices::SetupCode;

const STATE_FILE_NAME: &str = "state.json";
const IDENTITY_FILE_NAME: &str = "server-identity.key";
const KEPT_ASIDE_DIRECTORY_NAME: &str = "kept-aside";
const MOST_STATES_KEPT_ASIDE: usize = 3;
const SETUP_CODE_FILE_NAME: &str = "setup-code";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StateStorage {
    data_directory: PathBuf,
}

impl StateStorage {
    #[must_use]
    pub fn new(data_directory: PathBuf) -> Self {
        Self { data_directory }
    }

    pub fn load_state(&self) -> Result<StoredState, ServerError> {
        let state_path = self.data_directory.join(STATE_FILE_NAME);
        if !state_path.exists() {
            return Ok(StoredState::default());
        }
        let state_bytes = fs::read(&state_path).map_err(storage_error)?;
        decode_stored_state(&state_bytes).map_err(damaged_data_error)
    }

    pub fn save_state(&self, state: &StoredState) -> Result<(), ServerError> {
        self.save_encoded_state(&encode_state(state)?)
    }

    pub fn save_encoded_state(
        &self,
        state_bytes: &[u8],
    ) -> Result<(), ServerError> {
        self.write_atomically(STATE_FILE_NAME, state_bytes)
    }

    pub fn keep_state_aside(
        &self,
        state: &StoredState,
    ) -> Result<(), ServerError> {
        let directory = self.data_directory.join(KEPT_ASIDE_DIRECTORY_NAME);
        fs::create_dir_all(&directory).map_err(storage_error)?;
        let term_number = state.server_group.term_number();
        let revision = state.revision;
        let file_name = format!("state-{term_number:020}-{revision:020}.json");
        let state_bytes = encode_state(state)?;
        replace_private_file(&directory.join(file_name), &state_bytes)
            .map_err(storage_error)?;
        drop_oldest_states(&directory)
    }

    pub fn read_saved_at(&self) -> Result<DateTime<Utc>, ServerError> {
        let state_path = self.data_directory.join(STATE_FILE_NAME);
        let state_details =
            fs::metadata(&state_path).map_err(storage_error)?;
        let saved_at = state_details.modified().map_err(storage_error)?;
        Ok(DateTime::from(saved_at))
    }

    pub fn load_or_create_identity(
        &self,
    ) -> Result<DeviceIdentity, ServerError> {
        let identity_path = self.data_directory.join(IDENTITY_FILE_NAME);
        if identity_path.exists() {
            let secret_bytes =
                fs::read(&identity_path).map_err(storage_error)?;
            return DeviceIdentity::from_secret_bytes(&secret_bytes)
                .map_err(damaged_data_error);
        }
        let identity = DeviceIdentity::generate().map_err(storage_error)?;
        let secret_bytes = identity.secret_bytes();
        self.write_atomically(IDENTITY_FILE_NAME, secret_bytes.as_slice())?;
        Ok(identity)
    }

    #[must_use]
    pub fn setup_code_path(&self) -> PathBuf {
        self.data_directory.join(SETUP_CODE_FILE_NAME)
    }

    pub fn load_setup_code(&self) -> Result<Option<SetupCode>, ServerError> {
        let setup_code_path = self.setup_code_path();
        if !setup_code_path.exists() {
            return Ok(None);
        }
        let saved_text =
            fs::read_to_string(&setup_code_path).map_err(storage_error)?;
        if SetupCode::is_earlier_code(&saved_text) {
            return Ok(None);
        }
        let setup_code = SetupCode::parse(&saved_text).ok_or_else(|| {
            ServerError::Storage(
                "the saved setup code is malformed".to_owned(),
            )
        })?;
        Ok(Some(setup_code))
    }

    pub fn save_setup_code(
        &self,
        setup_code: &SetupCode,
    ) -> Result<(), ServerError> {
        let display_text = setup_code.display();
        self.write_atomically(SETUP_CODE_FILE_NAME, display_text.as_bytes())
    }

    pub fn remove_setup_code(&self) -> Result<(), ServerError> {
        let setup_code_path = self.setup_code_path();
        match fs::remove_file(&setup_code_path) {
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => {
                Ok(())
            }
            removal => removal.map_err(storage_error),
        }
    }

    fn write_atomically(
        &self,
        file_name: &str,
        contents: &[u8],
    ) -> Result<(), ServerError> {
        fs::create_dir_all(&self.data_directory).map_err(storage_error)?;
        let final_path = self.data_directory.join(file_name);
        replace_private_file(&final_path, contents).map_err(storage_error)
    }
}

pub fn encode_state(state: &StoredState) -> Result<Vec<u8>, ServerError> {
    serde_json::to_vec(state).map_err(storage_error)
}

fn drop_oldest_states(directory: &Path) -> Result<(), ServerError> {
    let mut kept_paths = Vec::new();
    for entry in fs::read_dir(directory).map_err(storage_error)? {
        kept_paths.push(entry.map_err(storage_error)?.path());
    }
    kept_paths.sort();
    let excess = kept_paths.len().saturating_sub(MOST_STATES_KEPT_ASIDE);
    for outdated_path in kept_paths.iter().take(excess) {
        fs::remove_file(outdated_path).map_err(storage_error)?;
    }
    Ok(())
}

fn damaged_data_error(problem: impl Display) -> ServerError {
    ServerError::DamagedSavedData(problem.to_string())
}
