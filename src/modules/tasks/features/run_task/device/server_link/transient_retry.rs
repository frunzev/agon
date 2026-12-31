use std::time::Duration;

use crate::devices::{DeviceSession, Node, NodeError};

pub const FIRST_RETRY_DELAY: Duration = Duration::from_millis(500);
pub const LONGEST_RETRY_DELAY: Duration = Duration::from_secs(30);
const RETRY_GROWTH_FACTOR: u32 = 2;
const NOT_ACTIVE_SERVER_STATUS: u16 = 421;
const TOO_MANY_REQUESTS_STATUS: u16 = 429;
const FIRST_SERVER_ERROR_STATUS: u16 = 500;
const LAST_SERVER_ERROR_STATUS: u16 = 599;

#[must_use]
pub fn is_transient_failure(problem: &NodeError) -> bool {
    match problem {
        NodeError::ServerUnreachable(_) | NodeError::OutsideOwnNetwork => true,
        NodeError::ServerRejected { status, .. } => {
            let is_server_error = (FIRST_SERVER_ERROR_STATUS
                ..=LAST_SERVER_ERROR_STATUS)
                .contains(status);
            is_server_error
                || *status == NOT_ACTIVE_SERVER_STATUS
                || *status == TOO_MANY_REQUESTS_STATUS
        }
        _ => false,
    }
}

#[must_use]
pub fn next_retry_delay(previous_delay: Duration) -> Duration {
    let grown_delay = previous_delay.saturating_mul(RETRY_GROWTH_FACTOR);
    grown_delay.min(LONGEST_RETRY_DELAY)
}

pub async fn retry_transient<Answer, Attempt>(
    mut attempt: impl FnMut() -> Attempt,
) -> Result<Answer, NodeError>
where
    Attempt: Future<Output = Result<Answer, NodeError>>,
{
    let mut delay = FIRST_RETRY_DELAY;
    loop {
        match attempt().await {
            Err(problem) if is_transient_failure(&problem) => {
                tokio::time::sleep(delay).await;
                delay = next_retry_delay(delay);
            }
            outcome => return outcome,
        }
    }
}

pub(super) async fn retry_in_new_sessions<Answer, Asking>(
    node: &Node,
    ask: impl Fn(DeviceSession) -> Asking,
) -> Result<Answer, NodeError>
where
    Asking: Future<Output = Result<Answer, NodeError>>,
{
    retry_transient(|| node.ask_with_current_keys(&ask)).await
}
