use agon_shared::content::{EraseScope, SequenceReader, TerminalAction};
use proptest::prelude::*;

pub const ESCAPE: char = '\u{1b}';
pub const BELL: char = '\u{7}';
const LARGEST_COUNT: usize = 5000;

pub fn read_actions(
    reader: &mut SequenceReader,
    text: &str,
) -> Vec<TerminalAction> {
    text.chars()
        .filter_map(|character| reader.read(character))
        .collect()
}

pub fn read_fresh(text: &str) -> Vec<TerminalAction> {
    read_actions(&mut SequenceReader::default(), text)
}

pub fn printable_text() -> impl Strategy<Value = String> {
    "[ -~é世]{0,12}"
}

pub fn prints(text: &str) -> Vec<TerminalAction> {
    text.chars().map(TerminalAction::Print).collect()
}

pub fn erase_scope() -> impl Strategy<Value = EraseScope> {
    prop_oneof![
        Just(EraseScope::ToEnd),
        Just(EraseScope::ToStart),
        Just(EraseScope::All),
    ]
}

pub fn text_action() -> impl Strategy<Value = TerminalAction> {
    prop_oneof![
        "[ -~é世]".prop_map(|text| {
            TerminalAction::Print(text.chars().next().unwrap_or(' '))
        }),
        Just(TerminalAction::LineFeed),
        Just(TerminalAction::CarriageReturn),
        Just(TerminalAction::Backspace),
        Just(TerminalAction::Tab),
    ]
}

pub fn control_action() -> impl Strategy<Value = TerminalAction> {
    let count = 1..=LARGEST_COUNT;
    let position = (0..LARGEST_COUNT, 0..LARGEST_COUNT);
    prop_oneof![
        count.clone().prop_map(TerminalAction::MoveUp),
        count.clone().prop_map(TerminalAction::MoveDown),
        count.clone().prop_map(TerminalAction::MoveForward),
        count.clone().prop_map(TerminalAction::MoveBack),
        count.clone().prop_map(TerminalAction::MoveDownToLineStart),
        count.prop_map(TerminalAction::MoveUpToLineStart),
        (0..LARGEST_COUNT).prop_map(TerminalAction::MoveToColumn),
        position
            .prop_map(|(row, column)| TerminalAction::MoveTo { row, column }),
        erase_scope().prop_map(TerminalAction::EraseInLine),
        erase_scope().prop_map(TerminalAction::EraseInDisplay),
        Just(TerminalAction::EraseSavedLines),
        shift_action(),
    ]
}

fn shift_action() -> impl Strategy<Value = TerminalAction> {
    let count = 1..=LARGEST_COUNT;
    let region = (0..LARGEST_COUNT, proptest::option::of(0..LARGEST_COUNT));
    prop_oneof![
        count.clone().prop_map(TerminalAction::EraseCharacters),
        count.clone().prop_map(TerminalAction::InsertCharacters),
        count.clone().prop_map(TerminalAction::DeleteCharacters),
        count.clone().prop_map(TerminalAction::InsertLines),
        count.clone().prop_map(TerminalAction::DeleteLines),
        count.clone().prop_map(TerminalAction::ScrollUp),
        count.prop_map(TerminalAction::ScrollDown),
        Just(TerminalAction::Index),
        Just(TerminalAction::ReverseIndex),
        (0..LARGEST_COUNT).prop_map(TerminalAction::MoveToRow),
        region.prop_map(|(top, bottom)| TerminalAction::SetScrollRegion {
            top,
            bottom,
        }),
        Just(TerminalAction::Reset),
    ]
}

fn scope_number(scope: EraseScope) -> usize {
    match scope {
        EraseScope::ToEnd => 0,
        EraseScope::ToStart => 1,
        EraseScope::All => 2,
    }
}

pub fn write_action(action: TerminalAction) -> String {
    match action {
        TerminalAction::Print(character) => character.to_string(),
        TerminalAction::LineFeed => "\n".to_owned(),
        TerminalAction::CarriageReturn => "\r".to_owned(),
        TerminalAction::Backspace => "\u{8}".to_owned(),
        TerminalAction::Tab => "\t".to_owned(),
        TerminalAction::MoveUp(count) => format!("{ESCAPE}[{count}A"),
        TerminalAction::MoveDown(count) => format!("{ESCAPE}[{count}B"),
        TerminalAction::MoveForward(count) => format!("{ESCAPE}[{count}C"),
        TerminalAction::MoveBack(count) => format!("{ESCAPE}[{count}D"),
        TerminalAction::MoveDownToLineStart(count) => {
            format!("{ESCAPE}[{count}E")
        }
        TerminalAction::MoveUpToLineStart(count) => {
            format!("{ESCAPE}[{count}F")
        }
        TerminalAction::MoveToColumn(column) => {
            format!("{ESCAPE}[{}G", column + 1)
        }
        TerminalAction::MoveTo { row, column } => {
            format!("{ESCAPE}[{};{}H", row + 1, column + 1)
        }
        TerminalAction::EraseInLine(scope) => {
            format!("{ESCAPE}[{}K", scope_number(scope))
        }
        TerminalAction::EraseInDisplay(scope) => {
            format!("{ESCAPE}[{}J", scope_number(scope))
        }
        TerminalAction::EraseSavedLines => format!("{ESCAPE}[3J"),
        shift => write_shift(shift),
    }
}

fn write_shift(action: TerminalAction) -> String {
    match action {
        TerminalAction::EraseCharacters(count) => format!("{ESCAPE}[{count}X"),
        TerminalAction::InsertCharacters(count) => {
            format!("{ESCAPE}[{count}@")
        }
        TerminalAction::DeleteCharacters(count) => {
            format!("{ESCAPE}[{count}P")
        }
        TerminalAction::InsertLines(count) => format!("{ESCAPE}[{count}L"),
        TerminalAction::DeleteLines(count) => format!("{ESCAPE}[{count}M"),
        TerminalAction::ScrollUp(count) => format!("{ESCAPE}[{count}S"),
        TerminalAction::ScrollDown(count) => format!("{ESCAPE}[{count}T"),
        TerminalAction::Index => format!("{ESCAPE}D"),
        TerminalAction::ReverseIndex => format!("{ESCAPE}M"),
        TerminalAction::MoveToRow(row) => format!("{ESCAPE}[{}d", row + 1),
        TerminalAction::SetScrollRegion { top, bottom } => {
            let last = bottom.map(|row| (row + 1).to_string());
            format!("{ESCAPE}[{};{}r", top + 1, last.unwrap_or_default())
        }
        TerminalAction::Reset => format!("{ESCAPE}c"),
        _ => String::new(),
    }
}
