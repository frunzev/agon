use serde_json::{Value, json};

use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::{
    CLAIM_LIMIT, ask_agent_to_log,
};
use crate::support::waiting::wait_for;

const LIVE_LOG_SUFFIX: &str = " is under way";
const LOG_EVENT_KIND: &str = "log_appended";

pub fn describe_live_line(title: &str) -> String {
    format!("{title}{LIVE_LOG_SUFFIX}")
}

fn holds_log_line(watch_view: &Value, line_text: &str) -> bool {
    let events = watch_view["events"].as_array().cloned().unwrap_or_default();
    events.iter().any(|event| {
        event["kind"] == LOG_EVENT_KIND && event["line"]["text"] == line_text
    })
}

pub fn wait_for_live_line(
    fleet: &Fleet,
    run_id: &str,
    agent_key: &str,
    line_text: &str,
) -> Result<(), String> {
    let watch = json!({ "command": "watch_run", "run_id": run_id });
    fleet.run(&watch)?;
    ask_agent_to_log(fleet, agent_key, line_text)?;
    wait_for(CLAIM_LIMIT, "the live log on the client", || {
        let watch_view = fleet.run(&watch)?;
        Ok(holds_log_line(&watch_view, line_text).then_some(()))
    })
}
