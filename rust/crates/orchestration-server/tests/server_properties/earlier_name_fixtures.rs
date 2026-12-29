use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use orchestration_api::catalog::SaveProjectRequest;
use orchestration_api::earlier_names::{
    EarlierNames, PlainNames, SealEarlierNamesRequest, SealedNames,
};
use orchestration_api::routes::{EARLIER_NAMES, PROJECTS};
use orchestration_api::work::TaskStart;
use orchestration_core::device::RunnerTarget;
use orchestration_core::workspace::{Project, Repository};
use orchestration_security::sealing::{WorkspaceKey, seal_address, seal_name};
use orchestration_server::StoredState;
use proptest::prelude::*;

use crate::fixtures::{
    Account, identity_from_seed, one_agent_task, sample_project, save_task,
};
use crate::local_folder_tests::folder_repository;
use crate::saved_state::read_state;
use crate::test_client::{TestResponse, TestServer};

const WORD_PATTERN: &str = "[a-z]{14}";
const MOST_TITLES: usize = 4;
const STRANGER_SEED: u8 = 72;

#[derive(Clone, Debug)]
pub struct NamedItems {
    pub project: String,
    pub folder: String,
    pub titles: Vec<String>,
}

pub fn named_items() -> impl Strategy<Value = NamedItems> {
    let titles = proptest::collection::vec(WORD_PATTERN, 1..=MOST_TITLES);
    (WORD_PATTERN, WORD_PATTERN, titles).prop_map(
        |(project, folder, titles)| NamedItems {
            project,
            folder,
            titles,
        },
    )
}

pub async fn save_named_items(
    test: &TestServer,
    account: &Account,
    items: &NamedItems,
) {
    let folder_path = format!("/{}", items.folder);
    let owner_id = account.owner.device_id();
    let repository: Repository = folder_repository(&owner_id, &folder_path);
    let request = SaveProjectRequest {
        project: Project {
            name: items.project.clone(),
            repositories: vec![repository],
            ..sample_project(account.workspace_id)
        },
    };
    let response = test.post(&account.owner, PROJECTS, &request).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    let project: Project = response.json();
    for title in &items.titles {
        let any_runner = RunnerTarget::AnyFreeRunner;
        let mut task = one_agent_task(project.id, any_runner, None);
        task.title.clone_from(title);
        save_task(test, account, task, TaskStart::Later).await;
    }
}

pub fn list_readable(test: &TestServer, items: &NamedItems) -> Vec<String> {
    let stored = serde_json::to_string(&read_state(test));
    let stored = stored.expect("the state encodes");
    let titles = items.titles.iter();
    titles
        .chain([&items.project, &items.folder])
        .filter(|name| stored.contains(*name))
        .cloned()
        .collect()
}

pub fn mark_log_plain(state: &mut StoredState) {
    state.plain_log_entries = state.audit_log.len();
}

pub async fn list_earlier(
    test: &TestServer,
    account: &Account,
) -> EarlierNames {
    let response = test.get(&account.owner, EARLIER_NAMES).await;
    assert_eq!(response.status, StatusCode::OK, "{response:?}");
    response.json()
}

pub fn seal_all(
    earlier: &EarlierNames,
    key: &WorkspaceKey,
) -> SealEarlierNamesRequest {
    let mut of_workspaces = BTreeMap::new();
    for (workspace_id, names) in &earlier.of_workspaces {
        of_workspaces.insert(*workspace_id, seal_names(names, key));
    }
    SealEarlierNamesRequest {
        of_workspaces,
        of_account: seal_names(&earlier.of_account, key),
    }
}

fn seal_names(names: &PlainNames, key: &WorkspaceKey) -> SealedNames {
    SealedNames {
        names: seal_each(&names.names, |name| {
            seal_name(&[key], name).expect("the name is sealed")
        }),
        addresses: seal_each(&names.addresses, |address| {
            seal_address(&[key], address).expect("the address is sealed")
        }),
    }
}

fn seal_each(
    plain_names: &BTreeSet<String>,
    seal: impl Fn(&str) -> String,
) -> BTreeMap<String, String> {
    let sealed = plain_names.iter().map(|name| (name.clone(), seal(name)));
    sealed.collect()
}

pub async fn send_sealed(
    test: &TestServer,
    account: &Account,
    request: &SealEarlierNamesRequest,
) -> TestResponse {
    test.put(&account.owner, EARLIER_NAMES, request).await
}

pub async fn seal_everything(
    test: &TestServer,
    account: &Account,
    key: &WorkspaceKey,
) {
    let request = seal_all(&list_earlier(test, account).await, key);
    let sent = send_sealed(test, account, &request).await;
    assert_eq!(sent.status, StatusCode::NO_CONTENT, "{sent:?}");
}

#[derive(Clone, Copy, Debug)]
pub enum LogRewrite {
    ReadableText,
    AnotherTime,
    AnotherDevice,
    FewerEntries,
}

pub fn any_log_rewrite() -> impl Strategy<Value = LogRewrite> {
    prop_oneof![
        Just(LogRewrite::ReadableText),
        Just(LogRewrite::AnotherTime),
        Just(LogRewrite::AnotherDevice),
        Just(LogRewrite::FewerEntries),
    ]
}

pub fn rewrite_log(state: &mut StoredState, rewrite: LogRewrite) {
    let entry = &mut state.audit_log[1];
    match rewrite {
        LogRewrite::ReadableText => entry.event.push_str(" (changed)"),
        LogRewrite::AnotherTime => entry.at += chrono::TimeDelta::seconds(1),
        LogRewrite::AnotherDevice => {
            let (_device, text) =
                entry.event.split_once(' ').expect("a device acted");
            let stranger = identity_from_seed(STRANGER_SEED).device_id();
            entry.event = format!("{} {text}", stranger.0);
        }
        LogRewrite::FewerEntries => state.audit_log.truncate(1),
    }
}
