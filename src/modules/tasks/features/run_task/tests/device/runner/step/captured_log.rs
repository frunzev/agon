use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

use crate::support::runner::support::hold;

const ONLY_SPAN: u64 = 1;
const FIELD_SEPARATOR: &str = " ";

#[derive(Clone, Debug, Default)]
pub struct CapturedLog {
    lines: Arc<Mutex<Vec<String>>>,
}

#[derive(Default)]
struct LogLine {
    fields: Vec<String>,
}

impl CapturedLog {
    pub fn lines(&self) -> Vec<String> {
        hold(&self.lines).clone()
    }
}

impl Visit for LogLine {
    fn record_debug(&mut self, field: &Field, shown: &dyn Debug) {
        self.fields.push(format!("{field}={shown:?}"));
    }
}

impl Subscriber for CapturedLog {
    fn enabled(&self, _metadata: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _attributes: &Attributes<'_>) -> Id {
        Id::from_u64(ONLY_SPAN)
    }

    fn record(&self, _span: &Id, _fields: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _earlier_span: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut line = LogLine::default();
        event.record(&mut line);
        hold(&self.lines).push(line.fields.join(FIELD_SEPARATOR));
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}
