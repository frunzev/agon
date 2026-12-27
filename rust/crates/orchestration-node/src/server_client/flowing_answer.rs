use std::time::Duration;

use http_body_util::BodyExt;
use hyper::Response;
use hyper::body::{Body, Bytes};
use tokio::time::timeout;

use super::ServerAnswer;
use crate::node_error::NodeError;

const LATE_ANSWER: &str = "the app server did not answer in time";

pub(super) fn describe_late_answer() -> NodeError {
    NodeError::ServerUnreachable(LATE_ANSWER.to_owned())
}

pub(super) async fn read_flowing_answer<AnswerBody>(
    response: Response<AnswerBody>,
    longest_silence: Duration,
) -> Result<ServerAnswer, NodeError>
where
    AnswerBody: Body<Data = Bytes> + Unpin,
    NodeError: From<AnswerBody::Error>,
{
    let status = response.status();
    let mut incoming_body = response.into_body();
    let mut body = Vec::new();
    loop {
        let arrived = timeout(longest_silence, incoming_body.frame()).await;
        let next_frame = arrived.map_err(|_| describe_late_answer())?;
        let Some(frame) = next_frame else {
            return Ok(ServerAnswer { status, body });
        };
        if let Ok(piece) = frame?.into_data() {
            body.extend_from_slice(&piece);
        }
    }
}
