use std::io::{self, Write};

use serde::Serialize;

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
