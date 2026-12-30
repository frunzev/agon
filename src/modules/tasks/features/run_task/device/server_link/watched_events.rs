use crate::tasks::shared::RunEvent;

#[must_use]
pub fn keep_watched_events(events: &[RunEvent]) -> Vec<RunEvent> {
    let mut watched_events = Vec::new();
    for event in events {
        let is_unfinished_work =
            matches!(event, RunEvent::UnfinishedWorkSaved { .. });
        if !is_unfinished_work {
            watched_events.push(event.clone());
        }
    }
    watched_events
}
