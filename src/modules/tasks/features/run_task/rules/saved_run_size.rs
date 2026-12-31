use std::collections::BTreeSet;
use std::io::{self, Write};
use std::mem;

use agon_shared::refusals::Refusal;
use serde::Serialize;

use crate::tasks::shared::LogLine;

pub const LONGEST_LOG_LINE: usize = 1024 * 1024;
pub const LONGEST_LOG: usize = 4 * 1024 * 1024;
pub const LARGEST_RUN: usize = 48 * 1024 * 1024;

#[derive(Debug, Default)]
struct ByteCount(usize);

impl Write for ByteCount {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0 += bytes.len();
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[must_use]
pub fn measure_saved(content: &impl Serialize) -> usize {
    let mut count = ByteCount::default();
    match serde_json::to_writer(&mut count, content) {
        Ok(()) => count.0,
        Err(_) => usize::MAX,
    }
}

pub fn fit_log_line(line: &LogLine) -> Result<LogLine, Refusal> {
    if measure_saved(line) <= LONGEST_LOG_LINE {
        return Ok(line.clone());
    }
    let bare_line = LogLine {
        tool_call: None,
        tool_output: None,
        ..line.clone()
    };
    if measure_saved(&bare_line) <= LONGEST_LOG_LINE {
        return Ok(bare_line);
    }
    Err(Refusal::Invalid("a line of the log is too long".to_owned()))
}

pub fn drop_oldest_lines(log: &mut Vec<LogLine>) {
    let mut kept_bytes = 0_usize;
    let mut steps_with_line = BTreeSet::new();
    let mut kept_lines = Vec::new();
    for line in mem::take(log).into_iter().rev() {
        kept_bytes = kept_bytes.saturating_add(measure_saved(&line));
        let is_newest_of_step = steps_with_line.insert(line.step_name.clone());
        if is_newest_of_step || kept_bytes <= LONGEST_LOG {
            kept_lines.push(line);
        }
    }
    kept_lines.reverse();
    *log = kept_lines;
}

pub fn refuse_too_large_run(run: &impl Serialize) -> Result<(), Refusal> {
    if measure_saved(run) <= LARGEST_RUN {
        return Ok(());
    }
    Err(Refusal::Conflict(
        "the run holds too much, so start a new one".to_owned(),
    ))
}
