use agon_modules::devices::PeerLink;
use agon_modules::tasks::{
    ClientMessage, RunnerMessage, decode_link_message, encode_link_message,
};

use crate::support::error_description::describe;

const RUNNER_HUNG_UP: &str = "the runner hung up";

pub async fn exchange_message(
    link: &mut PeerLink,
    message: &ClientMessage,
) -> Result<RunnerMessage, String> {
    let frame = encode_link_message(message).map_err(describe)?;
    link.sender.send_frame(&frame).await.map_err(describe)?;
    let reply = link.receiver.receive_frame().await.map_err(describe)?;
    let reply = reply.ok_or_else(|| RUNNER_HUNG_UP.to_owned())?;
    decode_link_message(&reply).map_err(describe)
}
