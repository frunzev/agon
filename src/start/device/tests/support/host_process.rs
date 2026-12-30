use std::io::Write;
use std::process::{Child, ChildStdin, ExitStatus};
use std::time::Duration;

use serde_json::Value;

use crate::support::error_description::describe;
use crate::support::waiting::wait_for;

pub const STOP_LIMIT: Duration = Duration::from_secs(30);

pub fn write_command(
    commands: &mut Option<ChildStdin>,
    message: &Value,
) -> Result<(), String> {
    let commands = commands.as_mut().ok_or("the host input is closed")?;
    writeln!(commands, "{message}").map_err(describe)?;
    commands.flush().map_err(describe)
}

pub fn wait_for_host_exit(child: &mut Child) -> Result<ExitStatus, String> {
    wait_for(STOP_LIMIT, "the host to stop", || {
        child.try_wait().map_err(describe)
    })
}
