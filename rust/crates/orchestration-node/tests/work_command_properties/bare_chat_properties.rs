use orchestration_node::node_configuration::PeerRelayChoice;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::rendezvous_pairing_properties::approver_desk::ApproverDesk;
use crate::support::bare_node::BareNode;
use crate::support::command_builders::{
    create_project_command, create_task_command,
};
use crate::support::test_device::{fail, read_text};
use crate::work_command_properties::work_desk::START_NOW;

const CHAT_CASES: u32 = 2;
const MESSAGE_PATTERN: &str = "[a-z]{3,12}( [a-z]{1,8}){0,3}";

fn start_run_on_bare_node(
    desk: &ApproverDesk<BareNode>,
) -> Result<(String, String), String> {
    let node = &desk.approver;
    let workspace_id = read_text(&desk.account, "/workspaces/0/id")?;
    let project = node.dispatch(&create_project_command(&workspace_id))?;
    let project_id = read_text(&project, "/id")?;
    let mut task = create_task_command(&workspace_id, &project_id, "work");
    task["start"] = json!(START_NOW);
    let created = node.dispatch(&task)?;
    let runs = node.dispatch(&json!({
        "command": "list_runs",
        "task_id": created["id"],
    }))?;
    Ok((workspace_id, read_text(&runs, "/0/id")?))
}

fn list_chat_texts(shown_run: &Value) -> Vec<Value> {
    let mut texts = Vec::new();
    for message in shown_run["run"]["chat"].as_array().into_iter().flatten() {
        texts.push(message["text"].clone());
    }
    texts
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CHAT_CASES))]

    #[test]
    fn test_send_over_live_link_property_a_node_without_links_uses_the_server(
        text in MESSAGE_PATTERN,
    ) {
        let desk = ApproverDesk::open_bare(PeerRelayChoice::Disabled)
            .map_err(fail)?;
        let (workspace_id, run_id) =
            start_run_on_bare_node(&desk).map_err(fail)?;

        let sent = desk.approver.dispatch(&json!({
            "command": "send_chat_message",
            "workspace_id": workspace_id,
            "run_id": run_id,
            "text": text,
        }));
        let shown_run = desk
            .approver
            .dispatch(&json!({ "command": "show_run", "run_id": run_id }))
            .map_err(fail)?;

        prop_assert!(sent.is_ok(), "{:?}", sent);
        prop_assert_eq!(list_chat_texts(&shown_run), vec![json!(text)]);
    }
}
