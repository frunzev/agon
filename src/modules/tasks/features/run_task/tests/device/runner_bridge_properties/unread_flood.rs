use std::thread;
use std::time::{Duration, Instant};

use agon_modules::tasks::{RunEvent, RunnerMessage};

use crate::run_task::device::runner_bridge_properties::scripted_desk::{
    ScriptedDesk, open_scripted_desk, read_events, session_events,
};
use crate::run_task::device::runner_bridge_properties::scripted_runner::Opening;
use crate::support::requirements::task_window_world::UnreadFlood;

const HEAVY_TEXT_LENGTH: usize = 1024 * 1024;
const SHORTEST_FILLING_PAUSE: Duration = Duration::from_secs(3);
const LONGEST_FILLING_PAUSE: Duration = Duration::from_secs(20);
const ARRIVALS_AWAITED: u32 = 8;

fn send_one_by_one(desk: &ScriptedDesk, events: &[RunEvent]) {
    for event in events {
        let events = vec![event.clone()];
        let message = RunnerMessage::Events { events };
        desk.runner.send_to_every_link(&message);
    }
}

fn measure_arrival(
    desk: &ScriptedDesk,
    heavy_text: &str,
) -> Result<Duration, String> {
    let started_at = Instant::now();
    send_one_by_one(desk, &session_events(heavy_text, 1));
    match desk.collect_events(1)?.len() {
        1 => Ok(started_at.elapsed()),
        count => Err(format!("{count} events arrived instead of one")),
    }
}

pub fn flood_unread_watch(event_count: usize) -> Result<UnreadFlood, String> {
    let desk = open_scripted_desk(Opening::Accept)?;
    desk.watch()?;
    let heavy_text = "h".repeat(HEAVY_TEXT_LENGTH);
    let filling_time = measure_arrival(&desk, &heavy_text)? * ARRIVALS_AWAITED;
    let sent = session_events(&heavy_text, event_count);

    let (taken_in_unread, taken_in_later) = thread::scope(|scope| {
        scope.spawn(|| send_one_by_one(&desk, &sent));
        thread::sleep(
            filling_time.clamp(SHORTEST_FILLING_PAUSE, LONGEST_FILLING_PAUSE),
        );
        let unread = read_events(&desk.watch()?)?;
        let missing_count = event_count.saturating_sub(unread.len());
        let later = desk.collect_events(missing_count)?;
        Ok::<_, String>((unread, later))
    })?;
    Ok(UnreadFlood {
        sent,
        taken_in_unread,
        taken_in_later,
    })
}
