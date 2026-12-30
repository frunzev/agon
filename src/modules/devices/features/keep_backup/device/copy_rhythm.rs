use std::time::Duration;

pub const LONGEST_COPY_PAUSE: Duration = Duration::from_secs(30);
const PAUSE_PER_SENDING: u32 = 3;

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
