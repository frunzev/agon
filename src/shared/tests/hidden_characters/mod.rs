use agon_shared::content::{is_hidden_character, write_out_hidden_characters};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

const LAYOUT: [char; 2] = ['\n', '\t'];
const HIDDEN: [char; 10] = [
    '\u{0}',
    '\u{1b}',
    '\n',
    '\t',
    '\u{ad}',
    '\u{200b}',
    '\u{202e}',
    '\u{2066}',
    '\u{feff}',
    '\u{e0041}',
];

fn mixed_text() -> impl Strategy<Value = String> {
    let character = prop_oneof![select(HIDDEN.to_vec()), any::<char>()];
    vec(character, 0..40).prop_map(|characters| characters.iter().collect())
}

proptest! {
    #[test]
    fn test_write_out_hidden_characters_property_nothing_stays_hidden(
        text in mixed_text(),
    ) {
        let shown = write_out_hidden_characters(&text, &LAYOUT);

        let mut expected = String::new();
        for character in text.chars() {
            let is_layout = LAYOUT.contains(&character);
            if is_hidden_character(character) && !is_layout {
                let code = u32::from(character);
                let escape = format!("\\u{{{code:x}}}");
                expected.push_str(&escape);
            } else {
                expected.push(character);
            }
        }
        let has_hidden = shown.chars().any(|character| {
            is_hidden_character(character) && !LAYOUT.contains(&character)
        });
        prop_assert_eq!(&shown, &expected);
        prop_assert!(!has_hidden);
        prop_assert_eq!(write_out_hidden_characters(&shown, &LAYOUT), shown);
    }
}
