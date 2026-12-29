use std::time::Duration;

use tokio::time::{Instant, sleep, timeout_at};

use crate::node_error::NodeError;

const PAUSES_WITHOUT_CONFIRMATION: u32 = 12;
const NO_CONFIRMATION: &str = "a terminal or a live view closes when it \
     stays out of reach for too long";

pub(super) async fn wait_for_lost_trust<Checking>(
    check_trust: impl Fn() -> Checking,
    mut trusted_since: Instant,
    trust_recheck_interval: Duration,
) -> NodeError
where
    Checking: Future<Output = Result<(), NodeError>>,
{
    loop {
        let trusted_until = trusted_since
            + trust_recheck_interval * PAUSES_WITHOUT_CONFIRMATION;
        let rechecking = async {
            sleep(trust_recheck_interval).await;
            let asked_at = Instant::now();
            check_trust().await.map(|()| asked_at)
        };
        match timeout_at(trusted_until, rechecking).await {
            Ok(Ok(asked_at)) => trusted_since = asked_at,
            Ok(Err(NodeError::ServerUnreachable(_))) => {}
            Ok(Err(problem)) => return problem,
            Err(_too_late) => {
                let reason = NO_CONFIRMATION.to_owned();
                return NodeError::ServerUnreachable(reason);
            }
        }
    }
}
