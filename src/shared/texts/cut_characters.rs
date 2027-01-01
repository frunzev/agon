use std::borrow::Cow;
use std::ops::RangeInclusive;

const ESCAPE_MARK: char = '\\';
const UNIT_ESCAPE_OPENING: &str = "\\u";
const UNIT_DIGITS: usize = 4;
const UNIT_ESCAPE_LENGTH: usize = 6;
const REPLACEMENT_ESCAPE: &str = "\\ufffd";
const FIRST_HALVES: RangeInclusive<u16> = 0xd800..=0xdbff;
const SECOND_HALVES: RangeInclusive<u16> = 0xdc00..=0xdfff;

#[must_use]
pub fn mend_cut_json_characters(line: &str) -> Cow<'_, str> {
    let mut mended = String::new();
    let mut copied_until = 0;
    let mut position = 0;
    while let Some(distance) = line[position..].find(ESCAPE_MARK) {
        let start = position + distance;
        let rest = &line[start..];
        let length = measure_escape(rest);
        if is_half_character(rest, length) {
            mended.push_str(&line[copied_until..start]);
            mended.push_str(REPLACEMENT_ESCAPE);
            copied_until = start + length;
        }
        position = start + length;
    }
    if copied_until == 0 {
        return Cow::Borrowed(line);
    }
    mended.push_str(&line[copied_until..]);
    Cow::Owned(mended)
}

fn measure_escape(text: &str) -> usize {
    match read_escaped_unit(text) {
        Some(unit) if FIRST_HALVES.contains(&unit) => {
            let next_unit = read_escaped_unit(&text[UNIT_ESCAPE_LENGTH..]);
            let is_whole =
                next_unit.is_some_and(|next| SECOND_HALVES.contains(&next));
            if is_whole {
                UNIT_ESCAPE_LENGTH * 2
            } else {
                UNIT_ESCAPE_LENGTH
            }
        }
        Some(_) => UNIT_ESCAPE_LENGTH,
        None => text.chars().take(2).map(char::len_utf8).sum(),
    }
}

fn is_half_character(text: &str, escape_length: usize) -> bool {
    escape_length == UNIT_ESCAPE_LENGTH
        && read_escaped_unit(text).is_some_and(|unit| {
            FIRST_HALVES.contains(&unit) || SECOND_HALVES.contains(&unit)
        })
}

fn read_escaped_unit(text: &str) -> Option<u16> {
    let digits = text.strip_prefix(UNIT_ESCAPE_OPENING)?.get(..UNIT_DIGITS)?;
    if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
        return None;
    }
    u16::from_str_radix(digits, 16).ok()
}
