use std::io;
use std::process::Command;

const KILL_PROGRAM: &str = "/bin/kill";
const PROCESS_EXISTS_SIGNAL: &str = "-0";

pub fn is_process_alive(process_id: &str) -> io::Result<bool> {
    let existence_check = Command::new(KILL_PROGRAM)
        .args([PROCESS_EXISTS_SIGNAL, process_id])
        .output()?;
    Ok(existence_check.status.success())
}
