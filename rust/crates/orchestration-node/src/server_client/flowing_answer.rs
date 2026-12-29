use std::time::Duration;

use http_body_util::BodyExt;
use hyper::Response;
use hyper::body::{Body, Bytes};
use tokio::time::timeout;

use super::ServerAnswer;
use crate::node_error::NodeError;

const LATE_ANSWER: &str = "the app server did not answer in time";
// shortcut: one limit for every answer, wide enough for the copy of a whole
// app server; write copies straight to the disk when one outgrows it.
const LARGEST_ANSWER_BYTES: u64 = 512 * 1024 * 1024;
const TOO_LARGE_ANSWER: &str = "it is larger than 512 MB";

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
        let announced_rest = incoming_body.size_hint().lower();
        let size = announced_rest.saturating_add(body.len() as u64);
        if size > LARGEST_ANSWER_BYTES {
            return Err(NodeError::UnexpectedAnswer(
                TOO_LARGE_ANSWER.to_owned(),
            ));
        }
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
