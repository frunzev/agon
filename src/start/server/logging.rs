use std::fmt::Display;
use std::io::{self, IsTerminal};
use std::path::Path;

use agon_modules::devices::describe_setup_code;

pub fn log_setup_code(setup_code: &str, saved_in: &Path) {
    let is_on_terminal = io::stderr().is_terminal();
    let shown = describe_setup_code(setup_code, saved_in, is_on_terminal);
    eprintln!("{shown}");
}

pub fn log_listening(listen_address: &str) {
    eprintln!("orchestration server listening on {listen_address}");
}

pub fn log_startup_failure(problem: &impl Display) {
    eprintln!("orchestration server could not start: {problem}");
}
