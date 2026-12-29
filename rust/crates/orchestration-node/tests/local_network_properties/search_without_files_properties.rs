use std::env;
use std::fs::File;
use std::process::Command;
use std::time::Duration;

use orchestration_node::node_error::NodeError;
use orchestration_security::peer_addresses::generate_peer_secret;
use tokio::time::sleep;

use crate::local_network_properties::counting_peer_server::CountingPeerServer;
use crate::support::server_access::use_peer_server;
use crate::support::test_device::describe;
use crate::support::test_rerun::{is_rerun, rerun_alone};

const SEARCHING_TEST_NAME: &str = concat!(
    "local_network_properties::search_without_files_properties::",
    "test_find_moved_server_property_a_search_without_files_is_logged",
);
const HEALTHY_TEST_NAME: &str = concat!(
    "local_network_properties::search_without_files_properties::",
    "test_find_moved_server_property_a_healthy_link_asks_nobody_else",
);
const SEARCH_LINE_START: &str =
    "the local network search for an app server failed: ";
const SHELL_PROGRAM: &str = "sh";
const LIMIT_FILES_SCRIPT: &str = "ulimit -n 256 && exec \"$0\" \"$@\"";
const FILE_RETURN_PAUSE: Duration = Duration::from_millis(500);
const ALWAYS_OPENING_FILE: &str = "/dev/null";

fn rerun_with_scarce_files(test_name: &str) -> Result<String, String> {
    let mut test_program = Command::new(SHELL_PROGRAM);
    test_program
        .args(["-c", LIMIT_FILES_SCRIPT])
        .arg(env::current_exe().map_err(describe)?);
    rerun_alone(test_program, test_name)
}

fn take_every_free_file() -> Vec<File> {
    let mut taken_files = Vec::new();
    while let Ok(taken_file) = File::open(ALWAYS_OPENING_FILE) {
        taken_files.push(taken_file);
    }
    taken_files
}

// The search before may still be giving files back, so take them as well.
async fn take_files_until_none_return() -> Vec<File> {
    let mut taken_files = take_every_free_file();
    loop {
        sleep(FILE_RETURN_PAUSE).await;
        let returned_files = take_every_free_file();
        if returned_files.is_empty() {
            return taken_files;
        }
        taken_files.extend(returned_files);
    }
}

fn ask_a_stopped_server_without_files() -> Result<(), String> {
    let server = CountingPeerServer::start()?;
    let address = server.peer_address();
    drop(server);
    let caller_secret = generate_peer_secret().map_err(describe)?;

    let answered = use_peer_server(&caller_secret, &address, async |client| {
        let _endpoint_opened = client.check_health().await;
        let _taken_files = take_files_until_none_return().await;
        client.check_health().await
    });
    if answered.is_ok() {
        return Err("a stopped server answered".to_owned());
    }
    Ok(())
}

fn ask_a_healthy_server_without_files() -> Result<(), String> {
    let server = CountingPeerServer::start()?;
    let address = server.peer_address();
    let caller_secret = generate_peer_secret().map_err(describe)?;
    server.know_caller(&caller_secret)?;

    use_peer_server(&caller_secret, &address, async |client| {
        let _taken_files = take_every_free_file();
        match client.check_health().await {
            Err(NodeError::ServerRejected { .. }) => Ok(()),
            answer => answer,
        }
    })
}

#[test]
fn test_find_moved_server_property_a_healthy_link_asks_nobody_else() {
    if is_rerun() {
        let asked = ask_a_healthy_server_without_files();
        assert_eq!(asked, Ok(()));
        return;
    }

    let rerun = rerun_with_scarce_files(HEALTHY_TEST_NAME);

    let searches_nobody = rerun
        .as_ref()
        .is_ok_and(|logged_text| !logged_text.contains(SEARCH_LINE_START));
    assert!(searches_nobody, "{rerun:?}");
}

#[test]
fn test_find_moved_server_property_a_search_without_files_is_logged() {
    if is_rerun() {
        let asked = ask_a_stopped_server_without_files();
        assert!(asked.is_ok(), "{asked:?}");
        return;
    }

    let rerun = rerun_with_scarce_files(SEARCHING_TEST_NAME);

    let is_logged = rerun
        .as_ref()
        .is_ok_and(|logged_text| logged_text.contains(SEARCH_LINE_START));
    assert!(is_logged, "{rerun:?}");
}
