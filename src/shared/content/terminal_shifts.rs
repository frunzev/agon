use super::terminal_screen::{
    BLANK, ScreenLine, TerminalScreen, clear_broken_halves,
};
use super::terminal_sequences::{EraseScope, TerminalAction};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScrollRegion {
    pub top: usize,
    pub bottom: usize,
}

impl TerminalScreen {
    pub(super) fn shift(&mut self, action: TerminalAction) {
        match action {
            TerminalAction::EraseCharacters(count) => {
                self.erase_characters(count);
            }
            TerminalAction::InsertCharacters(count) => {
                self.insert_characters(count);
            }
            TerminalAction::DeleteCharacters(count) => {
                self.delete_characters(count);
            }
            TerminalAction::InsertLines(count) => {
                self.shift_lines_at_cursor(count, move_lines_down);
            }
            TerminalAction::DeleteLines(count) => {
                self.shift_lines_at_cursor(count, move_lines_up);
            }
            TerminalAction::ScrollUp(count) => self.scroll_up(count),
            TerminalAction::ScrollDown(count) => {
                let region = self.find_region();
                self.shift_lines(region, count, move_lines_down);
            }
            TerminalAction::Index => self.move_to_next_row(),
            TerminalAction::ReverseIndex => self.move_to_row_above(),
            TerminalAction::MoveToRow(row) => {
                self.row = self.find_screen_top() + row.min(self.rows - 1);
            }
            TerminalAction::SetScrollRegion { top, bottom } => {
                self.set_region(top, bottom);
            }
            TerminalAction::Reset => self.reset(),
            _ => {}
        }
    }

    pub(super) fn move_to_next_row(&mut self) {
        let screen_row = self.row - self.find_screen_top();
        let region = self.find_region();
        if self.region.is_none() {
            self.grow_below();
        } else if screen_row == region.bottom {
            self.scroll_up(1);
        } else if screen_row + 1 < self.rows {
            self.row += 1;
        }
    }

    fn move_to_row_above(&mut self) {
        let region = self.find_region();
        let screen_row = self.row - self.find_screen_top();
        if screen_row == region.top {
            self.shift_lines(region, 1, move_lines_down);
        } else {
            self.row -= usize::from(screen_row > 0);
        }
    }

    fn find_region(&self) -> ScrollRegion {
        self.region.unwrap_or(ScrollRegion {
            top: 0,
            bottom: self.rows - 1,
        })
    }

    fn set_region(&mut self, top: usize, bottom: Option<usize>) {
        let last_row = self.rows - 1;
        let region = ScrollRegion {
            top,
            bottom: bottom.unwrap_or(last_row).min(last_row),
        };
        if region.top >= region.bottom {
            return;
        }
        let is_whole_screen = region.top == 0 && region.bottom == last_row;
        self.region = (!is_whole_screen).then_some(region);
        self.row = self.find_screen_top();
        self.column = 0;
    }

    fn scroll_up(&mut self, count: usize) {
        let region = self.find_region();
        if region.top > 0 {
            self.shift_lines(region, count, move_lines_up);
            return;
        }

        self.fill_screen();
        let below_region = self.find_screen_top() + region.bottom + 1;
        let moved_count = count.min(region.bottom + 1);
        let new_lines = vec![ScreenLine::new(); moved_count];
        self.lines.splice(below_region..below_region, new_lines);
        self.row += moved_count;
        self.forget_oldest_lines();
    }

    fn shift_lines_at_cursor(&mut self, count: usize, shift: LineShift) {
        let region = self.find_region();
        let screen_row = self.row - self.find_screen_top();
        if !(region.top..=region.bottom).contains(&screen_row) {
            return;
        }
        let below_cursor = ScrollRegion {
            top: screen_row,
            ..region
        };
        self.shift_lines(below_cursor, count, shift);
        self.column = 0;
    }

    fn shift_lines(
        &mut self,
        region: ScrollRegion,
        count: usize,
        shift: LineShift,
    ) {
        self.fill_screen();
        let screen_top = self.find_screen_top();
        let moved = screen_top + region.top..=screen_top + region.bottom;
        shift(&mut self.lines[moved], count);
    }

    fn fill_screen(&mut self) {
        let screen_end = self.find_screen_top() + self.rows;
        if self.lines.len() < screen_end {
            self.lines.resize(screen_end, ScreenLine::new());
        }
    }

    fn erase_characters(&mut self, count: usize) {
        let column = self.column;
        let line = self.line_under_cursor();
        let end = column.saturating_add(count).min(line.len());
        let start = column.min(end);
        clear_broken_halves(line, start, end);
        for cell in &mut line[start..end] {
            BLANK.clone_into(cell);
        }
    }

    fn insert_characters(&mut self, count: usize) {
        let (column, columns) = (self.column, self.columns);
        let line = self.line_under_cursor();
        if line.len() <= column {
            return;
        }
        clear_broken_halves(line, column, column);
        let inserted_count = count.min(columns - column);
        let blanks = vec![BLANK.to_owned(); inserted_count];
        line.splice(column..column, blanks);
        if line.get(columns).is_some_and(String::is_empty) {
            BLANK.clone_into(&mut line[columns - 1]);
        }
        line.truncate(columns);
    }

    fn delete_characters(&mut self, count: usize) {
        let column = self.column;
        let line = self.line_under_cursor();
        let end = column.saturating_add(count).min(line.len());
        let start = column.min(end);
        clear_broken_halves(line, start, end);
        line.drain(start..end);
    }

    fn reset(&mut self) {
        self.region = None;
        self.erase_in_display(EraseScope::All);
        self.row = self.find_screen_top();
        self.column = 0;
    }
}

type LineShift = fn(&mut [ScreenLine], usize);

fn move_lines_down(lines: &mut [ScreenLine], count: usize) {
    let moved_count = count.min(lines.len());
    lines.rotate_right(moved_count);
    lines[..moved_count].fill(ScreenLine::new());
}

fn move_lines_up(lines: &mut [ScreenLine], count: usize) {
    let kept_count = lines.len().saturating_sub(count);
    lines.rotate_left(lines.len() - kept_count);
    lines[kept_count..].fill(ScreenLine::new());
}
