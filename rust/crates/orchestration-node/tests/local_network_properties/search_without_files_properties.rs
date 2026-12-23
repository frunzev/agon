use std::env;
use std::fs::File;
use std::process::Command;

use orchestration_node::server_address::ServerAddress;

use crate::hosting_properties::hosting_desk::use_server_within;
use crate::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::support::test_device::describe;
use crate::support::test_rerun::{is_rerun, rerun_alone};

const TEST_NAME: &str = concat!(
    "local_network_properties::search_without_files_properties::",
    "test_find_moved_server_property_a_search_without_files_is_logged",
);
const SEARCH_LINE_START: &str =
    "the local network search for an app server failed: ";
const SHELL_PROGRAM: &str = "sh";
const LIMIT_FILES_SCRIPT: &str = "ulimit -n 256 && exec \"$0\" \"$@\"";
const ALWAYS_OPENING_FILE: &str = "/dev/null";

fn rerun_with_scarce_files() -> Result<String, String> {
    let mut test_program = Command::new(SHELL_PROGRAM);
    test_program
        .args(["-c", LIMIT_FILES_SCRIPT])
        .arg(env::current_exe().map_err(describe)?);
    rerun_alone(test_program, TEST_NAME)
}

fn take_every_free_file() -> Vec<File> {
    let mut taken_files = Vec::new();
    while let Ok(taken_file) = File::open(ALWAYS_OPENING_FILE) {
        taken_files.push(taken_file);
    }
    taken_files
}

fn ask_a_stopped_server_without_files() -> Result<(), String> {
    let server = CountingPeerServer::start()?;
    let address = ServerAddress::Peer(server.peer_address());
    drop(server);

    let answered = use_server_within(&address, async |client| {
        let _endpoint_opened = client.check_health().await;
        let _taken_files = take_every_free_file();
        client.check_health().await
    });
    if answered.is_ok() {
        return Err("a stopped server answered".to_owned());
    }
    Ok(())
}

#[test]
fn test_find_moved_server_property_a_search_without_files_is_logged() {
    if is_rerun() {
        let asked = ask_a_stopped_server_without_files();
        assert!(asked.is_ok(), "{asked:?}");
        return;
    }

    let rerun = rerun_with_scarce_files();

    let is_logged = rerun
        .as_ref()
        .is_ok_and(|logged_text| logged_text.contains(SEARCH_LINE_START));
    assert!(is_logged, "{rerun:?}");
}
