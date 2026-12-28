use std::sync::{Mutex, MutexGuard, PoisonError};

use orchestration_node::link_point::LinkPoint;
use orchestration_node::live_link_messages::{
    ClientMessage, FileRequest, RepositoryReference, RunnerMessage,
};
use serde_json::{Value, json};

use crate::runner_bridge_properties::file_host_fixture::FileHost;
use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::link_points::open_point;
use crate::support::live_link_exchange::exchange_message;
use crate::support::runner_access::test_runtime;
use crate::support::test_device::describe;

static ONE_PLACE_PER_DEVICE: Mutex<()> = Mutex::new(());

fn speak_as_the_only_place() -> MutexGuard<'static, ()> {
    ONE_PLACE_PER_DEVICE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

pub fn repository_of(
    host: &FileHost,
    address: &str,
) -> Result<RepositoryReference, String> {
    let project_id =
        serde_json::from_value(json!(host.project_id)).map_err(describe)?;
    Ok(RepositoryReference {
        project_id,
        address: address.to_owned(),
    })
}

pub fn own_repository(host: &FileHost) -> Result<RepositoryReference, String> {
    repository_of(host, LOCAL_REPOSITORY_ADDRESS)
}

pub fn ask_raw(
    host: &FileHost,
    request: FileRequest,
) -> Result<RunnerMessage, String> {
    let _only_place = speak_as_the_only_place();
    let runtime = test_runtime()?;
    runtime.block_on(async {
        let client = open_point(&host.client_secret).map_err(describe)?;
        let asked = ask_over(&client, host, request).await;
        client.close().await;
        asked
    })
}

async fn ask_over(
    client: &LinkPoint,
    host: &FileHost,
    request: FileRequest,
) -> Result<RunnerMessage, String> {
    let calling = client.call_device(&host.runner_address);
    let mut link = calling.await.map_err(describe)?;
    exchange_message(&mut link, &ClientMessage::Browse { request }).await
}

pub fn ask_client(host: &FileHost, command: &str, extra: &Value) -> Value {
    let mut request = json!({
        "command": command,
        "project_id": host.project_id,
        "repository_address": LOCAL_REPOSITORY_ADDRESS,
        "runner_id": host.runner_id,
    });
    if let (Some(fields), Some(extra_fields)) =
        (request.as_object_mut(), extra.as_object())
    {
        for (name, value) in extra_fields {
            fields.insert(name.clone(), value.clone());
        }
    }
    let _only_place = speak_as_the_only_place();
    host.nodes.client.send(&request)
}

pub fn read_file(host: &FileHost, branch: &str, path: &str) -> Value {
    ask_client(
        host,
        "read_repository_file",
        &json!({ "branch": branch, "path": path }),
    )
}

pub fn list_folder(host: &FileHost, branch: &str, folder: &str) -> Value {
    ask_client(
        host,
        "list_repository_files",
        &json!({ "branch": branch, "folder": folder }),
    )
}

pub fn entry_names(reply: &Value) -> Vec<String> {
    let entries = reply["ok"]["entries"].as_array().cloned();
    let mut names = Vec::new();
    for entry in entries.unwrap_or_default() {
        if let Some(name) = entry["name"].as_str() {
            names.push(name.to_owned());
        }
    }
    names
}
