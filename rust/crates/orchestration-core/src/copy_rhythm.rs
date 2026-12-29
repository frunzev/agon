use std::time::Duration;

pub const LONGEST_COPY_PAUSE: Duration = Duration::from_secs(30);
const PAUSE_PER_SENDING: u32 = 3;

/// Leaves a slow line free for people between two copies of a server.
///
/// A server may hold a request for `longest_wait` before it sends anything, so
/// only the time beyond that was surely spent on sending.
#[must_use]
pub fn pause_after_copy(
    copying: Duration,
    longest_wait: Duration,
) -> Duration {
    let sending = copying.saturating_sub(longest_wait);
    sending
        .saturating_mul(PAUSE_PER_SENDING)
        .min(LONGEST_COPY_PAUSE)
}
