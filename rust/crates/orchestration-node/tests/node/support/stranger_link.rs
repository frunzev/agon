use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, decode_link_message, encode_link_message,
};
use orchestration_p2p::peer_address::PeerAddress;
use orchestration_p2p::peer_configuration::{
    PeerConfiguration, RelayChoice, SECRET_KEY_LENGTH,
};
use orchestration_p2p::peer_endpoint::PeerEndpoint;

use crate::support::runner_access::test_runtime;
use crate::support::test_device::describe;

pub type StrangerSecret = [u8; SECRET_KEY_LENGTH];

async fn send_as_stranger(
    address: &PeerAddress,
    secret_key: StrangerSecret,
    request: &ClientMessage,
) -> Result<RunnerMessage, String> {
    let stranger = PeerEndpoint::bind(PeerConfiguration {
        secret_key,
        relay: RelayChoice::Disabled,
    })
    .await
    .map_err(describe)?;
    let mut link = stranger.connect(address).await.map_err(describe)?;
    let frame = encode_link_message(request).map_err(describe)?;
    link.sender.send_frame(&frame).await.map_err(describe)?;
    let reply = link.receiver.receive_frame().await.map_err(describe)?;
    stranger.close().await;
    let reply = reply.ok_or_else(|| "the runner hung up".to_owned())?;
    decode_link_message::<RunnerMessage>(&reply).map_err(describe)
}

pub fn assert_stranger_is_refused(
    address: &PeerAddress,
    secret_key: StrangerSecret,
    request: &ClientMessage,
) {
    let Ok(runtime) = test_runtime() else {
        panic!("a runtime starts");
    };

    let answer =
        runtime.block_on(send_as_stranger(address, secret_key, request));

    let Ok(RunnerMessage::Refused { reason }) = answer else {
        panic!("the stranger is refused: {answer:?}");
    };
    assert!(reason.contains("trusted"), "{reason}");
}
