use orchestration_core::terminal_screen::TerminalScreen;
use proptest::prelude::*;

use crate::sandbox_and_screen_properties::screen_operations::{
    any_operations, any_size, any_unicode_print, apply_to_reference, render,
};

const FRESH_LINE_MARK: &str = "#";
const FILLING_CHARACTER: &str = "x";

proptest! {
    #[test]
    fn test_cursor_property_matches_the_reference_screen(
        size in any_size(),
        operations in any_operations(any_unicode_print()),
    ) {
        let mut screen = TerminalScreen::new(size);
        screen.feed(&render(&operations));

        let reference = apply_to_reference(size, &operations);
        prop_assert_eq!(screen.cursor(), reference.cursor());
    }

    #[test]
    fn test_resize_property_shown_text_stays_as_it_was(
        first_size in any_size(),
        next_size in any_size(),
        operations in any_operations(any_unicode_print()),
    ) {
        let mut screen = TerminalScreen::new(first_size);
        screen.feed(&render(&operations));
        let lines_before = screen.lines();

        screen.resize(next_size);

        prop_assert_eq!(screen.lines(), lines_before);
    }

    #[test]
    fn test_resize_property_later_text_wraps_at_the_new_width(
        first_size in any_size(),
        next_size in any_size(),
        text_length in 0_usize..40,
    ) {
        let mut screen = TerminalScreen::new(first_size);
        screen.resize(next_size);
        let text = FILLING_CHARACTER.repeat(text_length);
        screen.feed(&format!("{FRESH_LINE_MARK}{text}"));

        let columns = usize::from(next_size.columns);
        let lines = screen.lines();
        prop_assert_eq!(lines.len(), (text_length + 1).div_ceil(columns));
        for line in lines {
            prop_assert!(line.chars().count() <= columns);
        }
    }
}
