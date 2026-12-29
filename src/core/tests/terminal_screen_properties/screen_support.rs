use orchestration_core::terminal_screen::{TerminalScreen, TerminalSize};

pub const WIDE_SIZE: TerminalSize = TerminalSize {
    columns: 200,
    rows: 60,
};

pub fn show_text(size: TerminalSize, text: &str) -> Vec<String> {
    let mut screen = TerminalScreen::new(size);
    screen.feed(text);
    screen.lines()
}

pub fn show(text: &str) -> Vec<String> {
    show_text(WIDE_SIZE, text)
}

pub fn show_in_pieces(pieces: &[String]) -> Vec<String> {
    let mut screen = TerminalScreen::new(WIDE_SIZE);
    for piece in pieces {
        screen.feed(piece);
    }
    screen.lines()
}

pub fn shown_alone(text: &str) -> Vec<String> {
    let trimmed = text.trim_end();
    if trimmed.is_empty() {
        return Vec::new();
    }
    vec![trimmed.to_owned()]
}
