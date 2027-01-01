use crate::terminal_screen::reference_screen::{
    BLANK, ReferenceScreen, blank_line, clear_broken_halves, erase_cells,
    first_count,
};
use crate::terminal_screen::screen_operations::ScreenOperation;

impl ReferenceScreen {
    pub fn shift(&mut self, operation: ScreenOperation) {
        let (top, bottom) = (self.top, self.bottom);
        let is_in_region = (top..=bottom).contains(&self.row);
        match operation {
            ScreenOperation::EraseCharacters(count) => {
                let end = (self.column + first_count(count)).min(self.columns);
                erase_cells(&mut self.screen[self.row], self.column, end);
            }
            ScreenOperation::InsertCharacters(count) => {
                self.insert_blanks(first_count(count));
            }
            ScreenOperation::DeleteCharacters(count) => {
                self.delete_cells(first_count(count));
            }
            ScreenOperation::InsertLines(count) if is_in_region => {
                self.push_down(self.row, first_count(count));
                self.column = 0;
            }
            ScreenOperation::DeleteLines(count) if is_in_region => {
                for _ in 0..first_count(count).min(self.rows) {
                    self.screen.remove(self.row);
                    self.screen.insert(bottom, blank_line(self.columns));
                }
                self.column = 0;
            }
            ScreenOperation::ScrollUp(count) => {
                for _ in 0..first_count(count).min(bottom - top + 1) {
                    self.scroll_up();
                }
            }
            ScreenOperation::ScrollDown(count) => {
                self.push_down(top, first_count(count));
            }
            ScreenOperation::Index => self.index(),
            ScreenOperation::ReverseIndex if self.row == top => {
                self.push_down(top, 1);
            }
            ScreenOperation::ReverseIndex => {
                self.row = self.row.saturating_sub(1);
            }
            ScreenOperation::Row(row) => {
                self.row = (first_count(row) - 1).min(self.rows - 1);
            }
            ScreenOperation::Region(first, last) => {
                let top = first_count(first) - 1;
                let bottom = last.checked_sub(1).unwrap_or(self.rows);
                self.set_region(top, bottom.min(self.rows - 1));
            }
            ScreenOperation::WholeRegion => self.set_region(0, self.rows - 1),
            ScreenOperation::Reset => {
                (self.top, self.bottom) = (0, self.rows - 1);
                (self.row, self.column) = (0, 0);
                self.screen = vec![blank_line(self.columns); self.rows];
            }
            _ => {}
        }
    }

    fn set_region(&mut self, top: usize, bottom: usize) {
        if top < bottom {
            (self.top, self.bottom) = (top, bottom);
            (self.row, self.column) = (0, 0);
        }
    }

    fn push_down(&mut self, first_row: usize, count: usize) {
        for _ in 0..count.min(self.rows) {
            self.screen.remove(self.bottom);
            self.screen.insert(first_row, blank_line(self.columns));
        }
    }

    fn insert_blanks(&mut self, count: usize) {
        let line = &mut self.screen[self.row];
        clear_broken_halves(line, self.column, self.column);
        for _ in 0..count.min(self.columns - self.column) {
            line.insert(self.column, BLANK.to_owned());
            let pushed_out = line.pop();
            if pushed_out.is_some_and(|cell| cell.is_empty())
                && let Some(broken) = line.last_mut()
            {
                BLANK.clone_into(broken);
            }
        }
    }

    fn delete_cells(&mut self, count: usize) {
        let end = (self.column + count).min(self.columns);
        let line = &mut self.screen[self.row];
        clear_broken_halves(line, self.column, end);
        line.drain(self.column..end);
        line.resize(self.columns, BLANK.to_owned());
    }
}
