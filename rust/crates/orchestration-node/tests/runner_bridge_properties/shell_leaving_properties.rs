use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, TerminalPlace, TerminalRequest,
    decode_link_message, encode_link_message,
};
use orchestration_node::node_error::NodeError;
use orchestration_p2p::peer_link::{PeerLink, PeerLinkSender};
use serde_json::json;
use tempfile::TempDir;
use tokio::time::sleep;

use crate::runner_bridge_properties::shell_desk::{
    FIRST_RUN_NUMBER, REQUEST_LIMIT, ShellDesk, USUAL_SIZE, describe_opening,
    rerun_with_home, rerun_with_programs,
};
use crate::runner_host_properties::chat_watch_desk::open_chat_watch_desk;
use crate::support::link_points::open_point;
use crate::support::test_device::describe;
use crate::support::test_rerun::is_rerun;
use crate::support::waiting::{POLL_PAUSE, wait_for};

const EARLY_TEST_NAME: &str = concat!(
    "runner_bridge_properties::shell_leaving_properties::",
    "test_serve_terminal_property_leaving_before_the_answer_frees_a_place",
);
const OUTPUT_TEST_NAME: &str = concat!(
    "runner_bridge_properties::shell_leaving_properties::",
    "test_send_texts_property_a_client_that_stops_reading_frees_a_place",
);
const REMOVAL_TEST_NAME: &str = concat!(
    "runner_bridge_properties::shell_leaving_properties::",
    "test_wait_for_lost_trust_property_a_removed_client_loses_its_shell",
);
const ADDED_WORKSPACE_NAME: &str = "studio";
const FIRST_MESSAGE: &str = "Fix the login";
const MOST_OPEN_SHELLS: usize = 8;
const ENGINE_PROGRAM: &str = "docker";
const EXECUTABLE_MODE: u32 = 0o755;
const SEARCH_STARTED_NAME: &str = "search-started";
const SEARCH_HELD_NAME: &str = "search-held";
const HELD_SEARCH_SCRIPT: &str = "#!/bin/sh
: > \"$HOME/search-started\"
while [ -f \"$HOME/search-held\" ]; do
  sleep 0.1
done
";
const ENDLESS_OUTPUT_KEYS: &str = "yes endless-output\r";
const ENDLESS_OUTPUT: &str = "endless-output\r\nendless-output";

fn write_held_engine(folder: &Path) -> Result<(), String> {
    let engine_path = folder.join(ENGINE_PROGRAM);
    fs::write(&engine_path, HELD_SEARCH_SCRIPT).map_err(describe)?;
    let executable = fs::Permissions::from_mode(EXECUTABLE_MODE);
    fs::set_permissions(engine_path, executable).map_err(describe)
}

fn find_home() -> Result<PathBuf, String> {
    env::home_dir().ok_or_else(|| "the test has no home folder".to_owned())
}

fn wait_for_a_free_place(desk: &ShellDesk) -> Result<(), String> {
    let place = desk.place_of_run(FIRST_RUN_NUMBER);
    wait_for(REQUEST_LIMIT, "a free place for a shell", || {
        let answer = desk.read_opening_answer(place)?;
        Ok((answer == RunnerMessage::Accepted).then_some(()))
    })
}

fn leave_before_the_answer(
    desk: &ShellDesk,
    home: &Path,
) -> Result<(), String> {
    let search_started = home.join(SEARCH_STARTED_NAME);
    let search_held = home.join(SEARCH_HELD_NAME);
    fs::write(&search_held, "").map_err(describe)?;
    let opening = describe_opening(desk.place_of_run(FIRST_RUN_NUMBER));
    let opening_frame = encode_link_message(&opening).map_err(describe)?;

    let asking = async {
        let client = open_point(&desk.client_secret).map_err(describe)?;
        let calling = client.call_device(&desk.runner_address);
        let mut link = calling.await.map_err(describe)?;
        let sent = link.sender.send_frame(&opening_frame).await;
        sent.map_err(describe)?;
        Ok((client, link))
    };
    let (client, _link) = desk.block_in_time(asking)?;
    wait_for(REQUEST_LIMIT, "the search for a container", || {
        Ok(search_started.exists().then_some(()))
    })?;
    desk.runtime.block_on(client.close());

    fs::remove_file(search_started).map_err(describe)?;
    fs::remove_file(search_held).map_err(describe)
}

async fn send_request(
    sender: &mut PeerLinkSender,
    request: TerminalRequest,
) -> Result<(), String> {
    let message = ClientMessage::Terminal { request };
    let frame = encode_link_message(&message).map_err(describe)?;
    sender.send_frame(&frame).await.map_err(describe)
}

async fn wait_for_endless_output(link: &mut PeerLink) -> Result<(), String> {
    let mut shown_text = String::new();
    while !shown_text.contains(ENDLESS_OUTPUT) {
        let frame = link.receiver.receive_frame().await.map_err(describe)?;
        let frame = frame.ok_or("the shell ended early")?;
        let message = decode_link_message(&frame).map_err(describe)?;
        if let RunnerMessage::TerminalText { text } = message {
            shown_text.push_str(&text);
        }
    }
    Ok(())
}

async fn stop_reading_endless_output(desk: &ShellDesk) -> Result<(), String> {
    let mut link = desk.open_shell().await?;
    let endless_output = TerminalRequest::TypeKeys {
        keys: ENDLESS_OUTPUT_KEYS.to_owned(),
    };
    send_request(&mut link.sender, endless_output).await?;
    wait_for_endless_output(&mut link).await?;

    let PeerLink {
        mut sender,
        receiver,
    } = link;
    drop(receiver);
    let harmless = TerminalRequest::Resize { size: USUAL_SIZE };
    while send_request(&mut sender, harmless.clone()).await.is_ok() {
        sleep(POLL_PAUSE).await;
    }
    Ok(())
}

#[test]
fn test_serve_terminal_property_leaving_before_the_answer_frees_a_place()
-> Result<(), String> {
    if !is_rerun() {
        let home = TempDir::new().map_err(describe)?;
        write_held_engine(home.path())?;
        rerun_with_programs(home.path(), EARLY_TEST_NAME)?;
        return Ok(());
    }

    let desk = ShellDesk::start()?;
    let home = find_home()?;
    for _ in 0..MOST_OPEN_SHELLS {
        leave_before_the_answer(&desk, &home)?;
    }
    wait_for_a_free_place(&desk)
}

#[test]
fn test_wait_for_lost_trust_property_a_removed_client_loses_its_shell()
-> Result<(), String> {
    if !is_rerun() {
        let home = TempDir::new().map_err(describe)?;
        rerun_with_home(home.path(), REMOVAL_TEST_NAME)?;
        return Ok(());
    }

    let desk = open_chat_watch_desk(ADDED_WORKSPACE_NAME, FIRST_MESSAGE)?;
    let opening = describe_opening(TerminalPlace::HomeFolder);
    let workspace_id = json!(desk.computer.workspace_id);
    let last_word =
        desk.hear_last_word_after_removal(&opening, &workspace_id)?;

    let refused = RunnerMessage::Refused {
        reason: NodeError::UntrustedTerminalClient.to_string(),
    };
    assert_eq!(last_word, refused);
    Ok(())
}

#[test]
fn test_send_texts_property_a_client_that_stops_reading_frees_a_place()
-> Result<(), String> {
    if !is_rerun() {
        let home = TempDir::new().map_err(describe)?;
        rerun_with_home(home.path(), OUTPUT_TEST_NAME)?;
        return Ok(());
    }

    let desk = ShellDesk::start()?;
    for _ in 0..MOST_OPEN_SHELLS {
        desk.block_in_time(stop_reading_endless_output(&desk))?;
    }
    wait_for_a_free_place(&desk)
}
