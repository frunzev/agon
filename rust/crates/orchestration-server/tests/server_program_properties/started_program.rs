use std::path::Path;
use std::process::{Command, Stdio};

const PROGRAM_PATH: &str = env!("CARGO_BIN_EXE_orchestration-server");
const LISTEN_OPTION: &str = "--listen";
const DATA_DIRECTORY_OPTION: &str = "--data-directory";
pub const SETUP_CODE_FILE_NAME: &str = "setup-code";
pub const SHOWN_CODE_LINE_START: &str = "account setup code (shown once): ";
pub const SAVED_CODE_LINE_START: &str =
    "account setup code saved in the file ";

pub fn server_program() -> Command {
    let mut program = Command::new(PROGRAM_PATH);
    program.stderr(Stdio::piped());
    program
}

pub fn server_program_on(
    listen_address: &str,
    data_directory: &Path,
) -> Command {
    let mut program = server_program();
    program
        .arg(LISTEN_OPTION)
        .arg(listen_address)
        .arg(DATA_DIRECTORY_OPTION)
        .arg(data_directory);
    program
}
