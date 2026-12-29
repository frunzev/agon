use proptest::collection::vec;
use proptest::prelude::*;

const WHITESPACE_CHARACTERS: [char; 10] = [
    ' ', '\t', '\n', '\r', '\u{b}', '\u{85}', '\u{a0}', '\u{2003}',
    '\u{2028}', '\u{3000}',
];
const MOST_WHITESPACE: usize = 6;

pub fn white_space_run() -> impl Strategy<Value = String> {
    vec(
        prop::sample::select(&WHITESPACE_CHARACTERS[..]),
        0..=MOST_WHITESPACE,
    )
    .prop_map(|characters| characters.into_iter().collect())
}
