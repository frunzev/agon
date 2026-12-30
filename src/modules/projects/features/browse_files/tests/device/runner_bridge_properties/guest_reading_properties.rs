use proptest::prelude::*;
use serde_json::{Value, json};

use crate::support::client_pairing::{JoiningClient, pair_joining_client};
use crate::support::command_handler_properties::handler_desk::create_workspace;
use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::property_failure::fail;
use crate::support::runner_bridge_properties::file_host_fixture::{
    FileHost, MAIN_BRANCH, file_host,
};
use crate::support::runner_bridge_properties::file_host_steps::read_file;
use crate::support::test_device::{TestDevice, read_device_id};

const GUEST_CASES: u32 = 1;
const FILE_NAME: &str = "README.md";
const REFUSED_READER: &str = "not a trusted client";

fn pair_guest(host: &FileHost, name: &str) -> Result<TestDevice, String> {
    let nodes = &host.nodes;
    let guest = TestDevice::start()?;
    pair_joining_client(
        &|command| nodes.client.run(command),
        &|command| guest.run(command),
        &JoiningClient {
            name,
            server_address: &nodes.server.address,
            workspace_id: &nodes.workspace_id,
        },
    )?;
    nodes.client.run(&json!({
        "command": "remove_device_from_workspace",
        "workspace_id": nodes.workspace_id,
        "device_id": read_device_id(&guest)?,
    }))?;
    Ok(guest)
}

fn read_through_own_project(
    host: &FileHost,
    guest: &TestDevice,
    workspace_id: &str,
) -> Result<Value, String> {
    let project = guest.run(&json!({
        "command": "create_project",
        "workspace_id": workspace_id,
        "name": "copy",
        "repositories": [{
            "address": LOCAL_REPOSITORY_ADDRESS,
            "default_branch": MAIN_BRANCH,
            "agent_access": "read_only",
        }],
    }))?;
    Ok(guest.send(&json!({
        "command": "read_repository_file",
        "project_id": project["id"],
        "repository_address": LOCAL_REPOSITORY_ADDRESS,
        "runner_id": host.runner_id,
        "branch": MAIN_BRANCH,
        "path": FILE_NAME,
    })))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(GUEST_CASES))]

    #[test]
    fn test_answer_file_request_property_a_guest_reads_no_foreign_code(
        name in "[a-z]{3,12}",
    ) {
        let host = file_host().map_err(fail)?;
        let guest = pair_guest(host, &name).map_err(fail)?;
        let workspace_id = create_workspace(&guest, &name).map_err(fail)?;

        let adding = guest.send(&json!({
            "command": "add_device_to_workspace",
            "workspace_id": workspace_id,
            "device_id": host.runner_id,
        }));
        let guest_reading =
            read_through_own_project(host, &guest, &workspace_id)
                .map_err(fail)?;
        let member_reading = read_file(host, MAIN_BRANCH, FILE_NAME);

        prop_assert!(member_reading["ok"].is_object(), "{member_reading}");
        prop_assert!(adding["error"].is_string(), "{adding}");
        let reason = guest_reading["error"].to_string();
        prop_assert!(reason.contains(REFUSED_READER), "{guest_reading}");
    }
}
