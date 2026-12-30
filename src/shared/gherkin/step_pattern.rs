const QUOTED_TEXT_PLACEHOLDER: &str = "{string}";
const WHOLE_NUMBER_PLACEHOLDER: &str = "{int}";
const WORD_PLACEHOLDER: &str = "{word}";
const QUOTE: char = '"';

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepCaptures {
    pub texts: Vec<String>,
    pub numbers: Vec<u64>,
}

#[must_use]
pub fn match_step_pattern(
    pattern: &str,
    step_text: &str,
) -> Option<StepCaptures> {
    let mut captures = StepCaptures::default();
    let mut remaining_pattern = pattern;
    let mut remaining_text = step_text;

    loop {
        if let Some(after_placeholder) =
            remaining_pattern.strip_prefix(QUOTED_TEXT_PLACEHOLDER)
        {
            let (quoted_text, after_text) = take_quoted_text(remaining_text)?;
            captures.texts.push(quoted_text.to_owned());
            remaining_pattern = after_placeholder;
            remaining_text = after_text;
            continue;
        }

        if let Some(after_placeholder) =
            remaining_pattern.strip_prefix(WHOLE_NUMBER_PLACEHOLDER)
        {
            let (number, after_text) = take_whole_number(remaining_text)?;
            captures.numbers.push(number);
            remaining_pattern = after_placeholder;
            remaining_text = after_text;
            continue;
        }

        if let Some(after_placeholder) =
            remaining_pattern.strip_prefix(WORD_PLACEHOLDER)
        {
            let (word, after_text) = take_word(remaining_text)?;
            captures.texts.push(word.to_owned());
            remaining_pattern = after_placeholder;
            remaining_text = after_text;
            continue;
        }

        let mut pattern_characters = remaining_pattern.chars();
        let Some(pattern_character) = pattern_characters.next() else {
            break;
        };
        remaining_text = remaining_text.strip_prefix(pattern_character)?;
        remaining_pattern = pattern_characters.as_str();
    }

    remaining_text.is_empty().then_some(captures)
}

fn take_quoted_text(text: &str) -> Option<(&str, &str)> {
    text.strip_prefix(QUOTE)?.split_once(QUOTE)
}

fn take_word(text: &str) -> Option<(&str, &str)> {
    let word_end = text.find(char::is_whitespace).unwrap_or(text.len());
    if word_end == 0 {
        return None;
    }
    Some(text.split_at(word_end))
}

fn take_whole_number(text: &str) -> Option<(u64, &str)> {
    let digit_count = text.bytes().take_while(u8::is_ascii_digit).count();
    if digit_count == 0 {
        return None;
    }

    let (digits, after_number) = text.split_at(digit_count);
    let number = digits.parse::<u64>().ok()?;
    Some((number, after_number))
}
