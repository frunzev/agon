use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

pub const ESCAPE: &str = "\u{1b}";
pub const STRING_TERMINATOR: &str = "\u{1b}\\";
pub const BELL: &str = "\u{7}";
const LARGEST_CODE_COUNT: usize = 5;

pub fn any_plain_text() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9 é中😀.,;:!?'\"(){}<>/|@#$%^&*~`+=_\\[\\]\\\\-]{0,30}"
}

pub fn any_string_payload() -> impl Strategy<Value = String> {
    "[a-zA-Z0-9 ;:/.?=&é中\\[\\]-]{0,24}"
}

pub fn any_parameters() -> impl Strategy<Value = String> {
    "[0-9;]{0,10}"
}

pub fn any_charset_designation() -> impl Strategy<Value = String> {
    ("[ -/]{1,2}", "[0-9A-Za-z<=>@`]").prop_map(
        |(intermediates, final_character)| {
            format!("{ESCAPE}{intermediates}{final_character}")
        },
    )
}

pub fn any_two_character_escape() -> impl Strategy<Value = String> {
    "[0-9A-CF-LNOQ-WYZabd-z=>@`{|}~]"
        .prop_map(|final_character| format!("{ESCAPE}{final_character}"))
}

pub fn any_control_string() -> impl Strategy<Value = String> {
    let opener = prop_oneof![Just('P'), Just('X'), Just('^'), Just('_')];
    (opener, any_string_payload()).prop_map(|(opener, payload)| {
        format!("{ESCAPE}{opener}{payload}{STRING_TERMINATOR}")
    })
}

pub fn any_operating_system_command() -> impl Strategy<Value = String> {
    let terminator = prop_oneof![Just(BELL), Just(STRING_TERMINATOR)];
    (any_string_payload(), terminator).prop_map(|(payload, terminator)| {
        format!("{ESCAPE}]{payload}{terminator}")
    })
}

pub fn any_still_sequence() -> impl Strategy<Value = String> {
    let colour = any_parameters()
        .prop_map(|parameters| format!("{ESCAPE}[{parameters}m"));
    let private_mode = ("[?<=>]", "[0-9;]{0,6}", "[hlcnpqtu]").prop_map(
        |(marker, parameters, final_character)| {
            format!("{ESCAPE}[{marker}{parameters}{final_character}")
        },
    );
    prop_oneof![
        colour,
        private_mode,
        any_operating_system_command(),
        any_control_string(),
        any_charset_designation(),
        any_two_character_escape(),
    ]
}

pub fn any_code_placements(
    code: impl Strategy<Value = String>,
) -> impl Strategy<Value = Vec<(Index, String)>> {
    vec((any::<Index>(), code), 1..LARGEST_CODE_COUNT)
}

pub fn insert_codes(text: &str, placements: &[(Index, String)]) -> String {
    let characters: Vec<char> = text.chars().collect();
    let mut codes_before = vec![String::new(); characters.len() + 1];
    for (position, code) in placements {
        let slot = position.index(codes_before.len());
        codes_before[slot].push_str(code);
    }

    let mut coloured = String::new();
    for (slot, character) in characters.iter().enumerate() {
        coloured.push_str(&codes_before[slot]);
        coloured.push(*character);
    }
    coloured.push_str(&codes_before[characters.len()]);
    coloured
}
