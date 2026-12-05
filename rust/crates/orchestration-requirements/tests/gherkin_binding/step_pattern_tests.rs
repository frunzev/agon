use orchestration_requirements::step_pattern::{
    StepCaptures, match_step_pattern,
};
use proptest::collection::vec;
use proptest::prelude::*;

const LITERAL_PATTERN: &str = "[a-z ]{1,6}";
const QUOTED_VALUE_PATTERN: &str = "[a-z0-9 .:/-]{0,10}";
const PLAIN_TEXT_PATTERN: &str = "[a-z ]{0,20}";
const LARGEST_PIECE_COUNT: usize = 6;

#[derive(Clone, Debug)]
enum StepPiece {
    Literal(String),
    QuotedText(String),
    WholeNumber(u64),
}

fn step_piece() -> impl Strategy<Value = StepPiece> {
    prop_oneof![
        LITERAL_PATTERN.prop_map(StepPiece::Literal),
        QUOTED_VALUE_PATTERN.prop_map(StepPiece::QuotedText),
        any::<u64>().prop_map(StepPiece::WholeNumber),
    ]
}

fn has_no_adjacent_numbers(pieces: &[StepPiece]) -> bool {
    for pair in pieces.windows(2) {
        let is_adjacent_numbers = matches!(
            pair,
            [StepPiece::WholeNumber(_), StepPiece::WholeNumber(_)]
        );
        if is_adjacent_numbers {
            return false;
        }
    }
    true
}

fn step_pieces() -> impl Strategy<Value = Vec<StepPiece>> {
    vec(step_piece(), 0..=LARGEST_PIECE_COUNT)
        .prop_filter("two numbers side by side have no border", |pieces| {
            has_no_adjacent_numbers(pieces)
        })
}

fn render_pattern_and_text(
    pieces: &[StepPiece],
) -> (String, String, StepCaptures) {
    let mut pattern = String::new();
    let mut step_text = String::new();
    let mut captures = StepCaptures::default();
    for piece in pieces {
        match piece {
            StepPiece::Literal(literal) => {
                pattern.push_str(literal);
                step_text.push_str(literal);
            }
            StepPiece::QuotedText(value) => {
                pattern.push_str("{string}");
                step_text.push('"');
                step_text.push_str(value);
                step_text.push('"');
                captures.texts.push(value.clone());
            }
            StepPiece::WholeNumber(number) => {
                pattern.push_str("{int}");
                step_text.push_str(&number.to_string());
                captures.numbers.push(*number);
            }
        }
    }
    (pattern, step_text, captures)
}

fn captured(texts: &[&str], numbers: &[u64]) -> StepCaptures {
    let mut captures = StepCaptures::default();
    for text in texts {
        captures.texts.push((*text).to_owned());
    }
    captures.numbers.extend_from_slice(numbers);
    captures
}

#[test]
fn a_string_placeholder_captures_the_quoted_text() {
    let captures = match_step_pattern(
        "the runner {string} is paired",
        "the runner \"office-pc\" is paired",
    );

    assert_eq!(captures, Some(captured(&["office-pc"], &[])));
}

#[test]
fn an_int_placeholder_captures_the_whole_number() {
    let captures =
        match_step_pattern("ran it with {int} lines", "ran it with 500 lines");

    assert_eq!(captures, Some(captured(&[], &[500])));
}

#[test]
fn texts_and_numbers_keep_their_own_order() {
    let captures = match_step_pattern(
        "{string} has {int} tasks and {string} has {int}",
        "\"a\" has 2 tasks and \"\" has 7",
    );

    assert_eq!(captures, Some(captured(&["a", ""], &[2, 7])));
}

#[test]
fn only_the_whole_text_matches() {
    assert_eq!(match_step_pattern("a step", "a step more"), None);
    assert_eq!(match_step_pattern("a step more", "a step"), None);
    assert_eq!(
        match_step_pattern("a step", "a step"),
        Some(captured(&[], &[]))
    );
}

#[test]
fn a_string_placeholder_needs_quotes() {
    let captures =
        match_step_pattern("the runner {string}", "the runner office-pc");

    assert_eq!(captures, None);
}

#[test]
fn an_int_placeholder_takes_only_digits() {
    assert_eq!(match_step_pattern("{int} lines", "-5 lines"), None);
    assert_eq!(match_step_pattern("{int} lines", "five lines"), None);
    assert_eq!(match_step_pattern("{int} lines", " lines"), None);
    let too_large = "99999999999999999999 lines";
    assert_eq!(match_step_pattern("{int} lines", too_large), None);
}

#[test]
fn other_braces_are_plain_text() {
    let captures = match_step_pattern("a {name} b", "a {name} b");

    assert_eq!(captures, Some(captured(&[], &[])));
}

proptest! {
    #[test]
    fn test_match_step_pattern_property_captures_exactly_the_values(
        pieces in step_pieces(),
    ) {
        let (pattern, step_text, expected) = render_pattern_and_text(&pieces);

        let captures = match_step_pattern(&pattern, &step_text);

        prop_assert_eq!(captures, Some(expected));
    }

    #[test]
    fn test_match_step_pattern_property_extra_text_never_matches(
        pieces in step_pieces(),
        extra in "[a-z]{1,4}",
    ) {
        let (pattern, step_text, _) = render_pattern_and_text(&pieces);

        let with_suffix = format!("{step_text} {extra}");
        let with_prefix = format!("{extra} {step_text}");
        prop_assert_eq!(match_step_pattern(&pattern, &with_suffix), None);
        prop_assert_eq!(match_step_pattern(&pattern, &with_prefix), None);
    }

    #[test]
    fn test_match_step_pattern_property_plain_text_matches_only_itself(
        pattern in PLAIN_TEXT_PATTERN,
        step_text in PLAIN_TEXT_PATTERN,
    ) {
        let captures = match_step_pattern(&pattern, &step_text);

        let expected = (pattern == step_text).then(StepCaptures::default);
        prop_assert_eq!(captures, expected);
    }

    #[test]
    fn test_take_quoted_text_property_unquoted_text_never_matches(
        prefix in LITERAL_PATTERN,
        value in "[a-z0-9]{1,10}",
    ) {
        let pattern = format!("{prefix}{{string}}");
        let step_text = format!("{prefix}{value}");

        prop_assert_eq!(match_step_pattern(&pattern, &step_text), None);
    }

    #[test]
    fn test_take_quoted_text_property_an_unclosed_quote_never_matches(
        prefix in LITERAL_PATTERN,
        value in "[a-z0-9 ]{0,10}",
    ) {
        let pattern = format!("{prefix}{{string}}");
        let step_text = format!("{prefix}\"{value}");

        prop_assert_eq!(match_step_pattern(&pattern, &step_text), None);
    }

    #[test]
    fn test_take_whole_number_property_words_never_match(
        prefix in LITERAL_PATTERN,
        word in "[a-z-][a-z0-9]{0,6}",
    ) {
        let pattern = format!("{prefix}{{int}}");
        let step_text = format!("{prefix}{word}");

        prop_assert_eq!(match_step_pattern(&pattern, &step_text), None);
    }
}
