use serde_json::{Value, json};

use crate::own_computer_node::OwnComputerNode;
use crate::support::json_text::read_text;
use crate::support::words_confirmation::confirm_words_of;

pub const NO_SERVER_ACCEPTED_CODE: &str = "no app server accepted the code";

#[derive(Debug)]
pub struct OpenPairing {
    pub server_address: String,
    pub code: String,
    workspace_id: Value,
}

pub fn start_host() -> Result<OwnComputerNode, String> {
    let host = OwnComputerNode::start()?;
    host.run(&json!({
        "command": "create_hosted_account",
        "workspace_name": "personal",
        "device_name": "main-mac",
        "role": "client",
    }))?;
    Ok(host)
}

pub fn read_server_address(host: &OwnComputerNode) -> Result<String, String> {
    let status = host.run(&json!({ "command": "status" }))?;
    read_text(&status, "/hosted_server_address")
}

pub fn open_pairing(host: &OwnComputerNode) -> Result<OpenPairing, String> {
    let session = host.run(&json!({ "command": "start_pairing" }))?;
    let workspaces = host.run(&json!({ "command": "list_workspaces" }))?;
    Ok(OpenPairing {
        server_address: read_server_address(host)?,
        code: read_text(&session, "/display_code")?,
        workspace_id: workspaces[0]["workspace"]["id"].clone(),
    })
}

pub fn ask_to_join(
    joiner: &OwnComputerNode,
    pairing: &OpenPairing,
    code: &str,
) -> Result<Value, String> {
    joiner.run(&json!({
        "command": "join_with_code",
        "server_address": pairing.server_address,
        "code": code,
        "device_name": "mac-mini",
        "role": "client",
    }))
}

pub fn finish_pairing(
    host: &OwnComputerNode,
    joiner: &OwnComputerNode,
    pairing: &OpenPairing,
) -> Result<(), String> {
    let shown = host.run(&json!({
        "command": "pairing_request",
        "code": pairing.code,
    }))?;
    let waiting = joiner.run(&json!({ "command": "join_status" }))?;
    if shown["joining"]["fingerprint_words"] != waiting["fingerprint_words"] {
        return Err("the two devices show different words".to_owned());
    }
    joiner.run(&confirm_words_of(&waiting))?;
    host.run(&json!({
        "command": "approve_pairing",
        "code": pairing.code,
        "workspace_ids": [pairing.workspace_id],
    }))?;
    let ended = joiner.run(&json!({ "command": "join_status" }))?;
    if ended["state"] != "approved" {
        return Err(format!("the join ended as {ended}"));
    }
    Ok(())
}

pub fn pair(
    host: &OwnComputerNode,
    joiner: &OwnComputerNode,
) -> Result<(), String> {
    let pairing = open_pairing(host)?;
    ask_to_join(joiner, &pairing, &pairing.code)?;
    finish_pairing(host, joiner, &pairing)
}

pub fn count_devices(node: &OwnComputerNode) -> Result<usize, String> {
    let devices = node.run(&json!({ "command": "list_devices" }))?;
    let listed = devices.as_array().ok_or("the devices are no list")?;
    Ok(listed.len())
}
