use agon_shared::content::{EraseScope, SequenceReader, TerminalAction};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;

use crate::terminal_screen::terminal_sequence_support::{
    BELL, ESCAPE, control_action, printable_text, prints, read_actions,
    read_fresh, text_action, write_action,
};

const LONGEST_READER_DESCRIPTION: usize = 200;

proptest! {
    #[test]
    fn test_read_property_written_actions_come_back(
        actions in vec(prop_oneof![text_action(), control_action()], 0..20),
    ) {
        let written: String =
            actions.iter().copied().map(write_action).collect();

        prop_assert_eq!(read_fresh(&written), actions);
    }

    #[test]
    fn test_read_property_both_position_letters_mean_the_same(
        row in 0_usize..500,
        column in 0_usize..500,
    ) {
        let position = format!("{ESCAPE}[{row};{column}");

        let with_capital = read_fresh(&format!("{position}H"));
        let with_small = read_fresh(&format!("{position}f"));

        prop_assert_eq!(with_capital, with_small);
    }

    #[test]
    fn test_read_property_missing_and_zero_counts_mean_one(
        letter in "[A-H]",
    ) {
        let with_one = read_fresh(&format!("{ESCAPE}[1;1{letter}"));

        prop_assert_eq!(with_one.len(), 1);
        for parameters in ["", "0", ";", "0;0"] {
            let shortened = format!("{ESCAPE}[{parameters}{letter}");
            prop_assert_eq!(read_fresh(&shortened), with_one.clone());
        }
    }

    #[test]
    fn test_read_property_erasing_without_a_scope_erases_to_the_end(
        text in printable_text(),
    ) {
        let erasing = format!("{ESCAPE}[K{ESCAPE}[J{text}");

        let mut expected = vec![
            TerminalAction::EraseInLine(EraseScope::ToEnd),
            TerminalAction::EraseInDisplay(EraseScope::ToEnd),
        ];
        expected.extend(prints(&text));
        prop_assert_eq!(read_fresh(&erasing), expected);
    }

    #[test]
    fn test_read_property_unknown_erase_scopes_do_nothing(
        scope in 4_usize..1000,
        letter in select(vec!['J', 'K']),
        text in printable_text(),
    ) {
        let written = format!("{ESCAPE}[{scope}{letter}{text}");

        prop_assert_eq!(read_fresh(&written), prints(&text));
    }

    #[test]
    fn test_read_property_other_sequences_leave_only_the_text(
        parameters in "[0-9;]{0,8}",
        marker in select(vec!['?', '<', '=', '>']),
        intermediate in "[ -/]",
        known_letter in "[A-HJKLMPSTX@dfr]",
        unknown_letter in "[IZa-ceg-qs-z~]",
        text in printable_text(),
    ) {
        let sequences = [
            format!("{ESCAPE}[{marker}{parameters}{known_letter}{text}"),
            format!("{ESCAPE}[{parameters}{intermediate}{known_letter}{text}"),
            format!("{ESCAPE}[{parameters}{unknown_letter}{text}"),
        ];

        for sequence in sequences {
            prop_assert_eq!(read_fresh(&sequence), prints(&text));
        }
    }

    #[test]
    fn test_read_property_control_strings_are_never_shown(
        opener in select(vec![']', 'P', 'X', '^', '_']),
        hidden in "[ -~\\n\\t]{0,20}",
        ending in select(vec![BELL.to_string(), format!("{ESCAPE}\\")]),
        text in printable_text(),
    ) {
        let written = format!("{ESCAPE}{opener}{hidden}{ending}{text}");

        prop_assert_eq!(read_fresh(&written), prints(&text));
    }

    #[test]
    fn test_read_property_short_escapes_are_never_shown(
        (intermediates, ending) in prop_oneof![
            (Just(String::new()), "[0-9A-CF-LNOQ-WYZabd-z]"),
            ("[ -/]{1,3}", "[0-9A-OQ-WYZa-z]"),
        ],
        text in printable_text(),
    ) {
        let written = format!("{ESCAPE}{intermediates}{ending}{text}");

        prop_assert_eq!(read_fresh(&written), prints(&text));
    }

    #[test]
    fn test_read_property_an_escape_interrupts_any_sequence(
        unfinished in "(\\[[0-9;]{0,5}|\\][a-z]{0,5}|[ -/]{0,2})",
        action in control_action(),
    ) {
        let written = format!("{ESCAPE}{unfinished}{}", write_action(action));

        prop_assert_eq!(read_fresh(&written), vec![action]);
    }

    #[test]
    fn test_read_property_other_control_characters_do_nothing(
        control in any::<char>().prop_filter("other control", |character| {
            let is_known = "\n\r\t\u{8}\u{1b}".contains(*character);
            character.is_control() && !is_known
        }),
        text in printable_text(),
    ) {
        let written = format!("{control}{text}");

        prop_assert_eq!(read_fresh(&written), prints(&text));
    }

    #[test]
    fn test_read_property_endless_parameters_are_not_all_kept(
        digit_count in 100_usize..5000,
        text in printable_text(),
    ) {
        let mut reader = SequenceReader::default();
        let digits = "9".repeat(digit_count);

        let unfinished =
            read_actions(&mut reader, &format!("{ESCAPE}[{digits}"));

        prop_assert!(unfinished.is_empty());
        let description = format!("{reader:?}");
        prop_assert!(description.len() < LONGEST_READER_DESCRIPTION);
        let finished = read_actions(&mut reader, &format!("A{text}"));
        let (first, rest) = finished
            .split_first()
            .ok_or_else(|| TestCaseError::fail("the move was lost"))?;
        prop_assert!(matches!(first, TerminalAction::MoveUp(1..)));
        prop_assert_eq!(rest.to_vec(), prints(&text));
    }
}
