use std::fmt::Display;
use std::io::{self, IsTerminal};
use std::path::Path;

use agon_shared::answering::ServerError;

pub fn log_scheduler_failure(problem: &ServerError) {
    eprintln!("scheduler could not start jobs: {problem}");
}

pub fn log_requeue_failure(problem: &ServerError) {
    eprintln!("scheduler could not requeue abandoned steps: {problem}");
}

pub fn log_outage_report_failure(problem: &ServerError) {
    eprintln!("scheduler could not report machine outages: {problem}");
}

pub fn log_file_removal_failure(problem: &ServerError) {
    eprintln!("scheduler could not remove old attached files: {problem}");
}

pub fn log_setup_code(setup_code: &str, saved_in: &Path) {
    let is_on_terminal = io::stderr().is_terminal();
    let shown = describe_setup_code(setup_code, saved_in, is_on_terminal);
    eprintln!("{shown}");
}

#[must_use]
pub fn describe_setup_code(
    setup_code: &str,
    saved_in: &Path,
    is_on_terminal: bool,
) -> String {
    if is_on_terminal {
        return format!("account setup code (shown once): {setup_code}");
    }
    format!(
        "account setup code saved in the file {}",
        saved_in.display()
    )
}

pub fn log_listening(listen_address: &str) {
    eprintln!("orchestration server listening on {listen_address}");
}

pub fn log_startup_failure(problem: &impl Display) {
    eprintln!("orchestration server could not start: {problem}");
}
