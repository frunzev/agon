use chrono::{DateTime, Utc};

pub const FIRST_IMPOSSIBLE_NUMBER: u64 = 1 << 63;
const RESTARTING_POINT: u64 = 1 << 62;

#[must_use]
pub const fn is_possible_number(number: u64) -> bool {
    number < FIRST_IMPOSSIBLE_NUMBER
}

#[must_use]
pub fn restart_impossible_number(number: u64, now: DateTime<Utc>) -> u64 {
    if is_possible_number(number) {
        return number;
    }
    RESTARTING_POINT + now.timestamp_millis().unsigned_abs()
}

#[must_use]
pub fn choose_term_after(seen_terms: &[u64], now: DateTime<Utc>) -> u64 {
    let highest_possible = seen_terms
        .iter()
        .copied()
        .filter(|number| is_possible_number(*number))
        .max();
    match highest_possible {
        Some(number) => number + 1,
        None => restart_impossible_number(FIRST_IMPOSSIBLE_NUMBER, now),
    }
}
