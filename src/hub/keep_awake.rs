use std::fmt;
use std::process::{self, Child, Command, Stdio};

use thiserror::Error;

use crate::keep_awake_command::{THIS_SYSTEM, describe_keep_awake_command};
use crate::process_supervisor::refuse_start;

pub struct KeepAwakeGuard {
    program: Child,
}

#[derive(Debug, Error)]
pub enum KeepAwakeError {
    #[error("could not keep the computer awake: {0}")]
    Unavailable(String),
}

impl KeepAwakeGuard {
    pub fn acquire() -> Result<Self, KeepAwakeError> {
        let command = describe_keep_awake_command(THIS_SYSTEM, process::id());
        let program = Command::new(&command.program)
            .args(&command.arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|problem| {
                let refusal = refuse_start(&command.program, &problem);
                KeepAwakeError::Unavailable(refusal.to_string())
            })?;
        Ok(Self { program })
    }
}

impl Drop for KeepAwakeGuard {
    fn drop(&mut self) {
        let _already_ended = self.program.kill();
        let _reaped_elsewhere = self.program.wait();
    }
}

impl fmt::Debug for KeepAwakeGuard {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("KeepAwakeGuard")
            .finish_non_exhaustive()
    }
}
