use crate::feature_model::StepKind;

const FEATURE_KEYWORD: &str = "Feature:";
const RULE_KEYWORD: &str = "Rule:";
const SCENARIO_KEYWORD: &str = "Scenario:";
const OUTLINE_KEYWORD: &str = "Scenario Outline:";
const EXAMPLES_KEYWORD: &str = "Examples:";
const TAG_MARK: char = '@';
const TABLE_EDGE: char = '|';
const STEP_WORDS: [(&str, StepWord); 5] = [
    ("Given ", StepWord::Starting(StepKind::Given)),
    ("When ", StepWord::Starting(StepKind::When)),
    ("Then ", StepWord::Starting(StepKind::Then)),
    ("And ", StepWord::Continuing),
    ("But ", StepWord::Continuing),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StepWord {
    Starting(StepKind),
    Continuing,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum GherkinLine<'text> {
    Blank,
    Tags(Vec<String>),
    Feature(&'text str),
    Rule(&'text str),
    Scenario(&'text str),
    Outline(&'text str),
    Examples,
    Step(StepWord, &'text str),
    TableRow(Vec<String>),
    Description,
}

pub(crate) fn classify_line(line: &str) -> GherkinLine<'_> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return GherkinLine::Blank;
    }

    if let Some(name) = trimmed.strip_prefix(FEATURE_KEYWORD) {
        return GherkinLine::Feature(name.trim());
    }
    if let Some(name) = trimmed.strip_prefix(RULE_KEYWORD) {
        return GherkinLine::Rule(name.trim());
    }
    if let Some(name) = trimmed.strip_prefix(SCENARIO_KEYWORD) {
        return GherkinLine::Scenario(name.trim());
    }
    if let Some(name) = trimmed.strip_prefix(OUTLINE_KEYWORD) {
        return GherkinLine::Outline(name.trim());
    }
    if trimmed.starts_with(EXAMPLES_KEYWORD) {
        return GherkinLine::Examples;
    }

    for (word, step_word) in STEP_WORDS {
        if let Some(text) = trimmed.strip_prefix(word) {
            return GherkinLine::Step(step_word, text.trim());
        }
    }

    if let Some(cells) = split_table_row(trimmed) {
        return GherkinLine::TableRow(cells);
    }
    if let Some(tags) = split_tags(trimmed) {
        return GherkinLine::Tags(tags);
    }
    GherkinLine::Description
}

fn split_table_row(trimmed_line: &str) -> Option<Vec<String>> {
    let inner = trimmed_line
        .strip_prefix(TABLE_EDGE)?
        .strip_suffix(TABLE_EDGE)?;

    let mut cells = Vec::new();
    for cell in inner.split(TABLE_EDGE) {
        cells.push(cell.trim().to_owned());
    }
    Some(cells)
}

fn split_tags(trimmed_line: &str) -> Option<Vec<String>> {
    let mut tags = Vec::new();
    for word in trimmed_line.split_whitespace() {
        if !word.starts_with(TAG_MARK) {
            return None;
        }
        tags.push(word.to_owned());
    }
    Some(tags)
}
