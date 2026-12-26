use std::time::Duration;

use orchestration_core::step_limits::{StepLimits, describe_time_limit};
use tokio::time::{Instant, timeout_at};

#[derive(Clone, Debug)]
pub struct TimeLimit {
    ends_at: Instant,
    description: String,
}

#[must_use]
pub fn start_time_limit(limits: &StepLimits) -> Option<TimeLimit> {
    let seconds = limits.time_limit_seconds?;
    let allowed_time = Duration::from_secs(u64::from(seconds));
    Some(TimeLimit {
        ends_at: Instant::now() + allowed_time,
        description: describe_time_limit(seconds),
    })
}

pub async fn finish_in_time<Finished, Problem: From<TimeLimitReached>>(
    time_limit: Option<&TimeLimit>,
    work: impl Future<Output = Result<Finished, Problem>>,
) -> Result<Finished, Problem> {
    let Some(limit) = time_limit else {
        return work.await;
    };
    timeout_at(limit.ends_at, work).await.unwrap_or_else(|_| {
        Err(Problem::from(TimeLimitReached(limit.description.clone())))
    })
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the step took longer than its time limit of {0}")]
pub struct TimeLimitReached(pub String);
