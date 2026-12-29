use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, TerminalRequest, decode_link_message,
    encode_link_message,
};
use orchestration_p2p::peer_link::{PeerLinkReceiver, PeerLinkSender};

use crate::support::test_device::describe;

pub async fn send_request(
    sender: &mut PeerLinkSender,
    request: TerminalRequest,
) -> Result<(), String> {
    let message = ClientMessage::Terminal { request };
    let frame = encode_link_message(&message).map_err(describe)?;
    sender.send_frame(&frame).await.map_err(describe)
}

pub async fn read_until_shown(
    receiver: &mut PeerLinkReceiver,
    expected_text: &str,
) -> Result<String, String> {
    let mut shown_text = String::new();
    while !shown_text.contains(expected_text) {
        let frame = receiver.receive_frame().await.map_err(describe)?;
        let frame = frame.ok_or("the shell ended early")?;
        let message = decode_link_message(&frame).map_err(describe)?;
        if let RunnerMessage::TerminalText { text } = message {
            shown_text.push_str(&text);
        }
    }
    Ok(shown_text)
}
