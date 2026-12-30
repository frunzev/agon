use proptest::collection::vec;
use proptest::prelude::*;

use crate::run_agent::device::agent_io_properties::log_support::UNICODE_SPACES;

const MOST_BLANK_CHARACTERS: usize = 4;

pub fn any_unicode_blank_text() -> impl Strategy<Value = String> {
    let space = proptest::sample::select(UNICODE_SPACES.to_vec());
    vec(space, 0..MOST_BLANK_CHARACTERS)
        .prop_map(|spaces| spaces.into_iter().collect())
}
