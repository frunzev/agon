use serde_json::{Value, json};

use crate::support::client_pairing::CommandRunner;
use crate::support::words_confirmation::confirm_words_of;

const WAITING_STATE: &str = "waiting";

pub fn confirm_shown_words(
    run_on_joining: CommandRunner<'_>,
) -> Result<(), String> {
    let shown = run_on_joining(&json!({ "command": "join_status" }))?;
    run_on_joining(&confirm_words_of(&shown))?;
    Ok(())
}

pub fn finish_join(
    run_on_joining: CommandRunner<'_>,
) -> Result<Value, String> {
    let ask_status = json!({ "command": "join_status" });
    let shown = run_on_joining(&ask_status)?;
    if shown["state"] != WAITING_STATE {
        return Ok(shown);
    }
    run_on_joining(&confirm_words_of(&shown))?;
    run_on_joining(&ask_status)
}
