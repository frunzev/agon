use std::fs;
use std::path::PathBuf;

use agon_modules::devices::{StateStorage, StoredState};
use agon_modules::workspaces::WorkspaceBook;
use agon_shared::changes::ChangeTopic;
use serde_json::{Value, from_value, json, to_value};

use crate::support::server_properties::test_client::TestServer;

const STATE_FILE_NAME: &str = "state.json";
const ATTACHED_FILES_FOLDER_NAME: &str = "attached-files";

pub fn read_state(test: &TestServer) -> StoredState {
    test.server.snapshot_state().expect("the state is readable")
}

pub fn list_topics_after(
    test: &TestServer,
    sequence: u64,
) -> Vec<ChangeTopic> {
    let mut topics = Vec::new();
    for notification in read_state(test).notifications {
        if notification.sequence > sequence {
            topics.push(notification.topic);
        }
    }
    topics
}

pub fn read_work(test: &TestServer) -> StoredState {
    let state = read_state(test);
    StoredState {
        workspace_book: list_only_workspaces(&state.workspace_book),
        projects: state.projects,
        workflows: state.workflows,
        skills: state.skills,
        rules: state.rules,
        tasks: state.tasks,
        runs: state.runs,
        ..StoredState::default()
    }
}

fn list_only_workspaces(book: &WorkspaceBook) -> WorkspaceBook {
    let mut only_workspaces = book.clone();
    rewrite_book(&mut only_workspaces, |saved| {
        saved["workspace_keys"] = json!({});
        saved["workspaces_needing_new_key"] = json!([]);
        saved["unread_new_keys"] = json!([]);
        saved["key_givers"] = json!({});
        saved["confirmed_keys"] = json!({});
    });
    only_workspaces
}

pub fn rewrite_book(
    book: &mut WorkspaceBook,
    change: impl FnOnce(&mut Value),
) {
    let mut saved = to_value(&*book).expect("the book is written");
    change(&mut saved);
    *book = from_value(saved).expect("the changed book is read");
}

pub fn block_state_file(test: &TestServer) -> PathBuf {
    let state_path = test.directory.path().join(STATE_FILE_NAME);
    fs::remove_file(&state_path).expect("the state file is removed");
    fs::create_dir(&state_path).expect("a folder takes its place");
    state_path
}

pub fn block_attached_files(test: &TestServer) {
    let files_folder = test.directory.path().join(ATTACHED_FILES_FOLDER_NAME);
    fs::write(files_folder, []).expect("a file takes the folder's place");
}

pub fn restart_after_change(
    test: &TestServer,
    change: impl FnOnce(&mut StoredState),
) -> TestServer {
    let mut state = read_state(test);
    change(&mut state);
    let storage = StateStorage::new(test.directory.path().to_path_buf());
    storage.save_state(&state).expect("the changed state saves");
    test.restart()
}
