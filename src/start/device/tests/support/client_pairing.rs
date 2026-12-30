use serde_json::{Value, json};

use crate::support::words_confirmation::confirm_words_of;

const CLIENT_ROLE: &str = "client";

pub type CommandRunner<'device> =
    &'device dyn Fn(&Value) -> Result<Value, String>;

pub struct JoiningClient<'text> {
    pub name: &'text str,
    pub server_address: &'text str,
    pub workspace_id: &'text str,
}

pub fn pair_joining_client(
    run_on_host: CommandRunner<'_>,
    run_on_joining: CommandRunner<'_>,
    client: &JoiningClient<'_>,
) -> Result<(), String> {
    pair_in_role(run_on_host, run_on_joining, client, CLIENT_ROLE)
}

pub fn pair_in_role(
    run_on_host: CommandRunner<'_>,
    run_on_joining: CommandRunner<'_>,
    machine: &JoiningClient<'_>,
    role: &str,
) -> Result<(), String> {
    let session = run_on_host(&json!({ "command": "start_pairing" }))?;
    run_on_joining(&json!({
        "command": "join_with_code",
        "server_address": machine.server_address,
        "code": session["display_code"],
        "device_name": machine.name,
        "role": role,
    }))?;
    run_on_host(&json!({
        "command": "pairing_request",
        "code": session["code"],
    }))?;
    let shown = run_on_joining(&json!({ "command": "join_status" }))?;
    run_on_joining(&confirm_words_of(&shown))?;
    run_on_host(&json!({
        "command": "approve_pairing",
        "code": session["code"],
        "workspace_ids": [machine.workspace_id],
    }))?;
    let status = run_on_joining(&json!({ "command": "join_status" }))?;
    if status["state"] != "approved" {
        return Err(format!("the join ended as {status}"));
    }
    Ok(())
}
