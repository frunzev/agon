use std::ops::RangeInclusive;

const INVISIBLE_CHARACTER_RANGES: [RangeInclusive<char>; 18] = [
    '\u{AD}'..='\u{AD}',
    '\u{34F}'..='\u{34F}',
    '\u{61C}'..='\u{61C}',
    '\u{115F}'..='\u{1160}',
    '\u{17B4}'..='\u{17B5}',
    '\u{180B}'..='\u{180F}',
    '\u{200B}'..='\u{200F}',
    '\u{2028}'..='\u{202E}',
    '\u{2060}'..='\u{206F}',
    '\u{3164}'..='\u{3164}',
    '\u{FE00}'..='\u{FE0F}',
    '\u{FEFF}'..='\u{FEFF}',
    '\u{FFA0}'..='\u{FFA0}',
    '\u{FFF0}'..='\u{FFF8}',
    '\u{FFFE}'..='\u{FFFF}',
    '\u{1BCA0}'..='\u{1BCA3}',
    '\u{1D173}'..='\u{1D17A}',
    '\u{E0000}'..='\u{E0FFF}',
];

#[must_use]
pub fn is_hidden_character(character: char) -> bool {
    let is_invisible = INVISIBLE_CHARACTER_RANGES
        .iter()
        .any(|range| range.contains(&character));
    character.is_control() || is_invisible
}

#[must_use]
pub fn write_out_hidden_characters(text: &str, layout: &[char]) -> String {
    let mut visible_text = String::new();
    for character in text.chars() {
        if is_hidden_character(character) && !layout.contains(&character) {
            visible_text.extend(character.escape_unicode());
        } else {
            visible_text.push(character);
        }
    }
    visible_text
}
