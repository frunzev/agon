use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, decode_link_message, encode_link_message,
};
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_link::PeerLink;
use proptest::prelude::*;
use serde_json::json;
use tokio::runtime::Runtime;

use crate::runner_bridge_properties::file_host_fixture::{
    FileHost, prepare_file_host,
};
use crate::runner_host_properties::live_chat_messages::chat;
use crate::runner_host_properties::live_link_steps::{
    LinkSide, ask, collect_frames_until_end, link_side, open_link,
    receive_message, send_client_message,
};
use crate::runner_host_properties::run_view_steps::finish_new_run;
use crate::runner_host_properties::watcher_steps::{
    link_and_wait, unlink_and_wait,
};
use crate::support::direct_endpoint::{
    bind_direct_caller, bind_direct_endpoint,
};
use crate::support::pairing_steps::{
    approve_into_first_workspace, join_at_address, start_pairing_or_panic,
};
use crate::support::runner_access::test_runtime;
use crate::support::test_device::{TestDevice, describe, fail};

const LOST_CASES: u32 = 1;
const UNTRUSTED_WATCHER: &str =
    "the peer is not a trusted client of this run's workspace";

struct WatchedHost {
    host: FileHost,
    runtime: Runtime,
    link: PeerLink,
    _endpoint: PeerEndpoint,
}

impl WatchedHost {
    fn hear_until_let_go(&mut self) -> Result<Vec<RunnerMessage>, String> {
        let collecting = collect_frames_until_end(&mut self.link);
        let frames = self.runtime.block_on(collecting)?;
        let mut messages = Vec::new();
        for frame in frames {
            messages.push(decode_link_message(&frame).map_err(describe)?);
        }
        Ok(messages)
    }
}

fn watch_a_new_host() -> Result<WatchedHost, String> {
    let host = prepare_file_host()?;
    let watch_request = ClientMessage::Watch {
        run_id: finish_new_run(&host)?,
    };
    let runtime = test_runtime()?;
    let (endpoint, link) = runtime.block_on(async {
        let endpoint = bind_direct_endpoint(host.client_secret).await?;
        let mut link = open_link(&endpoint, &host).await?;
        send_client_message(&mut link, &watch_request).await?;
        let reply = receive_message(&mut link).await?;
        if reply != RunnerMessage::Accepted {
            return Err(format!("the watch was not accepted: {reply:?}"));
        }
        Ok((endpoint, link))
    })?;
    Ok(WatchedHost {
        host,
        runtime,
        link,
        _endpoint: endpoint,
    })
}

fn revoke_the_client(host: &FileHost) -> Result<(), String> {
    let client = &host.nodes.client;
    let revoker = TestDevice::start()?;
    let (session, code) = start_pairing_or_panic(client);
    join_at_address(&revoker, &host.nodes.server.address, &code)?;
    let account = json!({ "workspaces": [{ "id": host.nodes.workspace_id }] });
    approve_into_first_workspace(client, &session, &account)?;
    revoker.run(&json!({ "command": "join_status" }))?;
    revoker.run(&json!({
        "command": "revoke_device",
        "device_id": client.load_identity()?.device_id().0,
    }))?;
    Ok(())
}

async fn watch_without_listening(side: &LinkSide) -> Result<(), String> {
    let PeerLink {
        mut sender,
        receiver,
    } = open_link(&side.client, side.host).await?;
    drop(receiver);
    let watch_request = ClientMessage::Watch {
        run_id: side.lone_run,
    };
    let frame = encode_link_message(&watch_request).map_err(describe)?;
    sender.send_frame(&frame).await.map_err(describe)?;
    sender.close().await.map_err(describe)
}

async fn speak_another_protocol(
    side: &LinkSide,
    protocol_name: &str,
) -> Result<bool, String> {
    let endpoint = bind_direct_caller().await?;
    let connected = endpoint
        .connect(&side.host.runner_address, protocol_name.as_bytes())
        .await;
    endpoint.close().await;
    Ok(connected.is_ok())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOST_CASES))]

    #[test]
    fn test_wait_for_lost_trust_property_a_revoked_watcher_is_let_go(
        _round in 0_u8..1,
    ) {
        let mut watched = watch_a_new_host().map_err(fail)?;

        revoke_the_client(&watched.host).map_err(fail)?;
        let messages = watched.hear_until_let_go().map_err(fail)?;

        let refusal = RunnerMessage::Refused {
            reason: UNTRUSTED_WATCHER.to_owned(),
        };
        prop_assert_eq!(messages.last(), Some(&refusal));
    }

    #[test]
    fn test_relay_watcher_chat_property_an_undelivered_chat_ends_the_link(
        text in "[a-z]{1,12}",
    ) {
        let mut watched = watch_a_new_host().map_err(fail)?;

        watched.host.nodes.server.stop().map_err(fail)?;
        let last_words = chat(&text);
        let sending = send_client_message(&mut watched.link, &last_words);
        watched.runtime.block_on(sending).map_err(fail)?;
        let heard = watched.hear_until_let_go();

        prop_assert!(heard.is_ok(), "{heard:?}");
    }

    #[test]
    fn test_serve_watcher_property_a_deaf_watcher_is_never_counted(
        deaf_count in 1_usize..3,
    ) {
        let side = link_side().map_err(fail)?;
        let _turn = side.take_lone_run_turn();

        for _ in 0..deaf_count {
            let watching = watch_without_listening(side);
            side.runtime.block_on(watching).map_err(fail)?;
        }

        let links = link_and_wait(side, 1).map_err(fail)?;
        let unlinked = unlink_and_wait(side, links);
        prop_assert!(unlinked.is_ok(), "{unlinked:?}");
    }

    #[test]
    fn test_start_live_host_property_survives_another_protocol(
        protocol_name in "[a-z]{1,12}/[0-9]",
    ) {
        let side = link_side().map_err(fail)?;

        let speaking = speak_another_protocol(side, &protocol_name);
        let is_connected = side.runtime.block_on(speaking).map_err(fail)?;
        let watch_request = ClientMessage::Watch {
            run_id: side.shared_run,
        };
        let asking = ask(&side.client, side.host, &watch_request);
        let reply = side.runtime.block_on(asking).map_err(fail)?;

        prop_assert!(!is_connected);
        prop_assert_eq!(reply, RunnerMessage::Accepted);
    }
}
