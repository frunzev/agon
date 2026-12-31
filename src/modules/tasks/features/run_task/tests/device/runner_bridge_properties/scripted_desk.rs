use std::thread;
use std::time::{Duration, Instant};

use agon_modules::tasks::{RunEvent, StepStatus};
use serde_json::{Value, json};

use crate::run_task::device::runner_bridge_properties::scripted_runner::{
    Opening, ScriptedRunner,
};
use crate::support::command_builders::prepare_workspace;
use crate::support::error_description::describe;
use crate::support::node_runtime_properties::peer_publishing::{
    publish_address_for, wait_for_announcement,
};
use crate::support::node_runtime_properties::separate_runner::pair_separate_runner;
use crate::support::node_runtime_properties::watch_desk::{
    UNREACHABLE_LINK, post_step_status, watch_run,
};
use crate::support::runner_access::{
    ClaimedRun, claim_task_with, started_task_command,
};
use crate::support::test_device::StoppedDevice;
use crate::support::waiting::wait_for;

pub const LINK_LIMIT: Duration = Duration::from_secs(20);
pub const QUIET_PAUSE: Duration = Duration::from_millis(600);
const WATCHED_DETAILS: &str = "Watch the scripted runner";
const EVENTS_FIELD: &str = "events";
const PARALLEL_WATCHERS: usize = 3;
const POLL_PAUSE: Duration = Duration::from_millis(100);

#[derive(Debug)]
pub struct ScriptedDesk {
    pub claimed: ClaimedRun,
    pub runner: ScriptedRunner,
    runner_id: String,
    _runner_device: StoppedDevice,
}

impl ScriptedDesk {
    pub fn run_id(&self) -> String {
        self.claimed.assignment.run.id.0.to_string()
    }

    pub fn watch(&self) -> Result<Value, String> {
        watch_run(&self.claimed.prepared.device, &self.run_id())
    }

    pub fn stop_watching(&self) -> Result<Value, String> {
        self.claimed.prepared.device.run(&json!({
            "command": "stop_watching_run",
            "run_id": self.run_id(),
        }))
    }

    pub fn show_run(&self) -> Result<Value, String> {
        self.claimed.prepared.device.run(&json!({
            "command": "show_run",
            "run_id": self.run_id(),
        }))
    }

    pub fn send_chat(&self, text: &str) -> Result<Value, String> {
        self.claimed.prepared.device.run(&json!({
            "command": "send_chat_message",
            "workspace_id": self.claimed.prepared.workspace_id,
            "run_id": self.run_id(),
            "text": text,
        }))
    }

    pub fn revoke_runner(&self) -> Result<Value, String> {
        self.claimed.prepared.device.run(&json!({
            "command": "revoke_device",
            "device_id": self.runner_id,
        }))
    }

    pub fn change_step(&self, status: StepStatus) -> Result<(), String> {
        post_step_status(
            &self.claimed.runner,
            &self.claimed.runtime,
            &self.claimed.assignment,
            status,
        )
    }

    pub fn collect_events(
        &self,
        expected_count: usize,
    ) -> Result<Vec<RunEvent>, String> {
        let mut last_arrival = Instant::now();
        let mut collected = Vec::new();
        while collected.len() < expected_count
            && last_arrival.elapsed() < LINK_LIMIT
        {
            let arrived = read_events(&self.watch()?)?;
            if !arrived.is_empty() {
                last_arrival = Instant::now();
            }
            collected.extend(arrived);
            thread::sleep(POLL_PAUSE);
        }
        thread::sleep(QUIET_PAUSE);
        collected.extend(read_events(&self.watch()?)?);
        Ok(collected)
    }

    pub fn wait_until_lost(&self) -> Result<Value, String> {
        wait_for(LINK_LIMIT, "the watch to lose its link", || {
            let shown = self.show_run()?;
            let is_lost = shown["link"] == json!(UNREACHABLE_LINK);
            Ok(is_lost.then_some(shown))
        })
    }
}

pub fn open_scripted_desk(opening: Opening) -> Result<ScriptedDesk, String> {
    let prepared = prepare_workspace()?;
    let separate_runner = pair_separate_runner(&prepared)?;
    let client_address = wait_for_announcement(&prepared.device)?;
    let runner = ScriptedRunner::start(opening, client_address)?;
    publish_address_for(
        &prepared.server.address,
        &separate_runner.identity,
        &runner.address,
    )?;
    let task_command = started_task_command(&prepared, WATCHED_DETAILS);
    let claimed =
        claim_task_with(separate_runner.server, prepared, &task_command)?;
    let desk = ScriptedDesk {
        claimed,
        runner,
        runner_id: separate_runner.identity.device_id().0,
        _runner_device: separate_runner.device,
    };
    desk.change_step(StepStatus::Running)?;
    Ok(desk)
}

pub fn watch_in_parallel(desk: &ScriptedDesk) -> Vec<Result<Value, String>> {
    thread::scope(|scope| {
        let mut watching = Vec::new();
        for _ in 0..PARALLEL_WATCHERS {
            watching.push(scope.spawn(|| desk.watch()));
        }
        let mut replies = Vec::new();
        for watcher in watching {
            let reply = watcher.join();
            replies.push(reply.unwrap_or_else(|_| Err("panicked".to_owned())));
        }
        replies
    })
}

pub fn read_events(view: &Value) -> Result<Vec<RunEvent>, String> {
    let events = view[EVENTS_FIELD].clone();
    serde_json::from_value(events).map_err(describe)
}

pub fn session_events(prefix: &str, event_count: usize) -> Vec<RunEvent> {
    let mut events = Vec::new();
    for position in 0..event_count {
        events.push(RunEvent::SessionStarted {
            session: format!("{prefix}-{position}"),
            step_name: None,
        });
    }
    events
}

pub fn is_linked_view(view: &Value) -> bool {
    view["link"] != json!(UNREACHABLE_LINK) && view["problem"].is_null()
}
