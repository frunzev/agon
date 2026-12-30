use serde_json::json;

use crate::featureless_node::{FeaturelessNode, create_account};
use crate::support::test_server::TestServer;
use crate::support::words_confirmation::confirm_words_of;

const RUNNER_NAME: &str = "office-runner";

pub fn join_as_runner(
    node: &FeaturelessNode,
    server: &TestServer,
) -> Result<(), String> {
    let founder = FeaturelessNode::start()?;
    let account = create_account(&founder, server)?;
    let session = founder.run(&json!({ "command": "start_pairing" }))?;

    node.run(&json!({
        "command": "join_with_code",
        "server_address": server.address,
        "code": session["display_code"],
        "device_name": RUNNER_NAME,
        "role": "runner",
    }))?;
    founder.run(&json!({
        "command": "pairing_request",
        "code": session["code"],
    }))?;
    let waiting = node.run(&json!({ "command": "join_status" }))?;
    node.run(&confirm_words_of(&waiting))?;
    founder.run(&json!({
        "command": "approve_pairing",
        "code": session["code"],
        "workspace_ids": [account["workspaces"][0]["id"]],
    }))?;

    let joined = node.run(&json!({ "command": "join_status" }))?;
    if joined["state"] != "approved" {
        return Err(format!("the join ended as {joined}"));
    }
    Ok(())
}
