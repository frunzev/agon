use agon_modules::devices::{NodeError, PeerLink};
use agon_modules::tasks::{
    RunnerMessage, TerminalPlace, TerminalRequest, encode_link_message,
};
use serde_json::json;
use tempfile::TempDir;
use tokio::time::sleep;

use crate::device::runner_host_properties::chat_watch_desk::open_chat_watch_desk;
use crate::support::error_description::describe;
use crate::support::link_points::open_point;
use crate::support::runner_bridge_properties::shell_desk::{
    FIRST_RUN_NUMBER, REQUEST_LIMIT, ShellDesk, USUAL_SIZE, describe_opening,
    rerun_with_home, rerun_with_programs,
};
use crate::support::test_rerun::is_rerun;
use crate::support::waiting::{POLL_PAUSE, wait_for};
use crate::use_terminal::device::runner_bridge_properties::shell_typing::{
    read_until_shown, send_request,
};
use crate::use_terminal::device::runner_bridge_properties::stand_in_engine::{
    EngineState, StandInEngine,
};

const EARLY_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_leaving_properties::",
    "test_serve_terminal_property_leaving_before_the_answer_frees_a_place",
);
const OUTPUT_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_leaving_properties::",
    "test_send_texts_property_a_client_that_stops_reading_frees_a_place",
);
const REMOVAL_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_leaving_properties::",
    "test_wait_for_lost_trust_property_a_removed_client_loses_its_shell",
);
const OUTAGE_TEST_NAME: &str = concat!(
    "use_terminal::device::runner_bridge_properties::",
    "shell_leaving_properties::",
    "test_wait_for_lost_trust_property_only_a_long_outage_ends_a_shell",
);
const ADDED_WORKSPACE_NAME: &str = "studio";
const FIRST_MESSAGE: &str = "Fix the login";
const OUT_OF_REACH: &str = "could not reach the app server";
const MOST_OPEN_SHELLS: usize = 8;
const ENDLESS_OUTPUT_KEYS: &str = "yes endless-output\r";
const ENDLESS_OUTPUT: &str = "endless-output\r\nendless-output";

fn wait_for_a_free_place(desk: &ShellDesk) -> Result<(), String> {
    let place = desk.place_of_run(FIRST_RUN_NUMBER);
    wait_for(REQUEST_LIMIT, "a free place for a shell", || {
        let answer = desk.read_opening_answer(place)?;
        Ok((answer == RunnerMessage::Accepted).then_some(()))
    })
}

fn leave_before_the_answer(
    desk: &ShellDesk,
    engine: &StandInEngine,
) -> Result<(), String> {
    engine.enter_state(EngineState::Silent)?;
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
    wait_for(REQUEST_LIMIT, "the search for the sandbox", || {
        Ok(engine.was_searched().then_some(()))
    })?;
    desk.runtime.block_on(client.close());
    engine.enter_state(EngineState::WithSandbox)
}

async fn stop_reading_endless_output(desk: &ShellDesk) -> Result<(), String> {
    let mut link = desk.open_shell().await?;
    let endless_output = TerminalRequest::TypeKeys {
        keys: ENDLESS_OUTPUT_KEYS.to_owned(),
    };
    send_request(&mut link.sender, endless_output).await?;
    read_until_shown(&mut link.receiver, ENDLESS_OUTPUT).await?;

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
        let _ready_engine = StandInEngine::install(home.path())?;
        rerun_with_programs(home.path(), EARLY_TEST_NAME)?;
        return Ok(());
    }

    let engine = StandInEngine::find_installed()?;
    let desk = ShellDesk::start_in_sandbox()?;
    engine.work_in(&desk.task_folder())?;
    for _ in 0..MOST_OPEN_SHELLS {
        leave_before_the_answer(&desk, &engine)?;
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
    let last_word = desk.hear_last_word_after(&opening, || {
        desk.remove_tablet_from(&workspace_id)
    })?;

    let refused = RunnerMessage::Refused {
        reason: NodeError::UntrustedTerminalClient.to_string(),
    };
    assert_eq!(last_word, refused);
    Ok(())
}

#[test]
fn test_wait_for_lost_trust_property_only_a_long_outage_ends_a_shell()
-> Result<(), String> {
    if !is_rerun() {
        let home = TempDir::new().map_err(describe)?;
        rerun_with_home(home.path(), OUTAGE_TEST_NAME)?;
        return Ok(());
    }

    let desk = open_chat_watch_desk(ADDED_WORKSPACE_NAME, FIRST_MESSAGE)?;
    let opening = describe_opening(TerminalPlace::HomeFolder);
    let server = &desk.computer.server;
    let workspace_id = json!(desk.computer.workspace_id);
    let after_long_outage =
        desk.hear_last_word_after(&opening, || server.stop())?;
    server.start_again()?;
    let after_short_outage = desk.hear_last_word_after(&opening, || {
        server.stop()?;
        server.start_again()?;
        desk.remove_tablet_from(&workspace_id)
    })?;

    let RunnerMessage::Refused { reason } = after_long_outage else {
        return Err(format!("the last word was {after_long_outage:?}"));
    };
    assert!(reason.starts_with(OUT_OF_REACH), "{reason}");
    let refused = RunnerMessage::Refused {
        reason: NodeError::UntrustedTerminalClient.to_string(),
    };
    assert_eq!(after_short_outage, refused);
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
