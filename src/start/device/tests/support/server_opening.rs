use std::fs;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::{STANDARD_SERVER_TIMINGS, Server, ServerSettings};
use agon_shared::clock::Clock;

use crate::support::error_description::describe;

const LONG_POLL_TIMEOUT: Duration = Duration::from_millis(50);
const SETUP_CODE_FILE_NAME: &str = "setup-code";

pub fn open_server(
    address: &str,
    data_directory: &Path,
    clock: Arc<dyn Clock>,
) -> Result<Server, String> {
    let settings = ServerSettings {
        data_directory: data_directory.to_path_buf(),
        public_address: address.to_owned(),
        long_poll_timeout: LONG_POLL_TIMEOUT,
        timings: STANDARD_SERVER_TIMINGS,
    };
    Server::open(settings, clock).map_err(describe)
}

pub fn read_setup_code_in(data_directory: &Path) -> Result<String, String> {
    let setup_code_path = data_directory.join(SETUP_CODE_FILE_NAME);
    let setup_code = fs::read_to_string(setup_code_path).map_err(describe)?;
    Ok(setup_code.trim().to_owned())
}
