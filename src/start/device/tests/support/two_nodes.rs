use std::path::Path;

use serde_json::json;
use tempfile::TempDir;

use crate::support::client_pairing::CommandRunner;
use crate::support::error_description::describe;
use crate::support::fake_agent_process::start_process_with_fake_agent;
use crate::support::git_origin::create_local_origin;
use crate::support::json_text::read_text;
use crate::support::node_process::NodeProcess;
use crate::support::runtime_configuration::THIS_COMPUTER;
use crate::support::test_device::{RUNNER_CLAIM_SECONDS, TestDevice};
use crate::support::test_server::TestServer;
use crate::support::words_confirmation::confirm_words_of;

const RUNNER_NAME: &str = "office-runner";

#[derive(Debug)]
pub struct TwoNodes {
    pub server: TestServer,
    pub client: TestDevice,
    pub runner: NodeProcess,
    pub workspace_id: String,
    pub records: TempDir,
    pub origin_root: TempDir,
    pub runner_data: TempDir,
}

#[derive(Clone, Copy, Debug)]
pub struct RunnerFolders<'folders> {
    pub runner_data: &'folders Path,
    pub origin_root: &'folders Path,
    pub records: &'folders Path,
}

pub fn start_runner_process(
    folders: RunnerFolders<'_>,
) -> Result<NodeProcess, String> {
    let RunnerFolders {
        runner_data,
        origin_root,
        records,
    } = folders;
    let clone_template =
        format!("file://{}/{{address}}", origin_root.display());
    let configuration = json!({
        "data_directory": runner_data,
        "machine_identity": { "named": runner_data },
        "identity_store": "hardware_or_file",
        "link_network": THIS_COMPUTER,
        "runner_claim_seconds": RUNNER_CLAIM_SECONDS,
        "runner": {
            "labels": ["mac"],
            "slot_capacity": 1,
            "sandbox": { "kind": "local_process" },
            "clone_url_template": clone_template,
        },
    });
    start_process_with_fake_agent(&configuration, records)
}

#[derive(Clone, Copy)]
pub struct RunnerJoin<'join> {
    pub server_address: &'join str,
    pub client: &'join TestDevice,
    pub run_on_runner: CommandRunner<'join>,
    pub workspace_id: &'join str,
    pub device_name: &'join str,
}

pub fn pair_runner(join: RunnerJoin<'_>) -> Result<String, String> {
    let session = join.client.run(&json!({ "command": "start_pairing" }))?;
    (join.run_on_runner)(&json!({
        "command": "join_with_code",
        "server_address": join.server_address,
        "code": read_text(&session, "/display_code")?,
        "device_name": join.device_name,
        "role": "runner",
    }))?;
    let request = join.client.run(&json!({
        "command": "pairing_request",
        "code": session["code"],
    }))?;
    let waiting = (join.run_on_runner)(&json!({ "command": "join_status" }))?;
    if request["joining"]["fingerprint_words"] != waiting["fingerprint_words"]
    {
        return Err("the two devices show different words".to_owned());
    }
    (join.run_on_runner)(&confirm_words_of(&waiting))?;
    join.client.run(&json!({
        "command": "approve_pairing",
        "code": session["code"],
        "workspace_ids": [join.workspace_id],
    }))?;
    let status = (join.run_on_runner)(&json!({ "command": "join_status" }))?;
    if status["state"] != "approved" {
        return Err(format!("the join ended as {status}"));
    }
    read_text(&status, "/device/id")
}

#[derive(Debug)]
pub struct AccountWithOrigin {
    pub server: TestServer,
    pub client: TestDevice,
    pub workspace_id: String,
    pub origin_root: TempDir,
    pub records: TempDir,
}

pub fn start_account_with_origin() -> Result<AccountWithOrigin, String> {
    let server = TestServer::start()?;
    let client = TestDevice::start()?;
    let account = client.create_account(&server, "acme")?;
    let workspace_id = read_text(&account, "/workspaces/0/id")?;
    let origin_root = TempDir::new().map_err(describe)?;
    create_local_origin(origin_root.path())?;
    let records = TempDir::new().map_err(describe)?;
    Ok(AccountWithOrigin {
        server,
        client,
        workspace_id,
        origin_root,
        records,
    })
}

fn start_two_nodes() -> Result<TwoNodes, String> {
    let AccountWithOrigin {
        server,
        client,
        workspace_id,
        origin_root,
        records,
    } = start_account_with_origin()?;
    let runner_data = TempDir::new().map_err(describe)?;
    let folders = RunnerFolders {
        runner_data: runner_data.path(),
        origin_root: origin_root.path(),
        records: records.path(),
    };
    let runner = start_runner_process(folders)?;
    let nodes = TwoNodes {
        server,
        client,
        runner,
        workspace_id,
        records,
        origin_root,
        runner_data,
    };
    pair_runner(RunnerJoin {
        server_address: &nodes.server.address,
        client: &nodes.client,
        run_on_runner: &|command| nodes.runner.run(command),
        workspace_id: &nodes.workspace_id,
        device_name: RUNNER_NAME,
    })?;
    Ok(nodes)
}

pub fn start_two_nodes_or_panic() -> TwoNodes {
    match start_two_nodes() {
        Ok(nodes) => nodes,
        Err(message) => panic!("the two nodes start and pair: {message}"),
    }
}
