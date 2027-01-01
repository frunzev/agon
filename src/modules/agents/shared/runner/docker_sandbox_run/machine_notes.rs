use std::io::Error;

use zeroize::Zeroizing;

use super::engine_calls::{CallLimits, call_engine_with_input};
use crate::agents::shared::SandboxEngine;

const LARGEST_NOTE: u64 = 64 * 1024 + 1;
const READING_SCRIPT: &str = "cat \"$HOME/$1\"";
const WRITING_SCRIPT: &str = include_str!("write_note.sh");
const NOT_A_TEXT: &str = "the sandbox sent something that is no text";

pub(super) const LOGIN_NOTE: &str = ".agon/login";
pub(super) const ENVIRONMENT_NOTE: &str = ".agon/environment";
pub(super) const ACCOUNT_NOTE: &str = ".codex/auth.json";

pub(super) async fn write_note(
    engine: &SandboxEngine,
    machine: &str,
    note: &str,
    text: &str,
) -> Result<(), Error> {
    place_in_sandbox(engine, machine, note, text.as_bytes()).await
}

pub async fn place_in_sandbox(
    engine: &SandboxEngine,
    machine: &str,
    path: &str,
    contents: &[u8],
) -> Result<(), Error> {
    let length = contents.len().to_string();
    let command =
        engine.describe_script(machine, WRITING_SCRIPT, &[path, &length]);
    let limits = CallLimits::default();
    call_engine_with_input(&command, contents, limits).await?;
    Ok(())
}

pub(super) async fn read_note(
    engine: &SandboxEngine,
    machine: &str,
    note: &str,
) -> Result<Zeroizing<String>, Error> {
    let command = engine.describe_script(machine, READING_SCRIPT, &[note]);
    let limits = CallLimits {
        answer_bytes: LARGEST_NOTE,
        ..CallLimits::default()
    };
    let note = call_engine_with_input(&command, &[], limits).await?;
    let text =
        String::from_utf8(note).map_err(|_| Error::other(NOT_A_TEXT))?;
    Ok(Zeroizing::new(text))
}
