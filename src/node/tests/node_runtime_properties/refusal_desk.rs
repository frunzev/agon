use orchestration_node::live_link_messages::RunnerMessage;

use crate::node_runtime_properties::fake_runner::RunnerAnswer;
use crate::node_runtime_properties::watch_desk::{WatchDesk, open_watch_desk};

pub const REFUSAL_REASON_PATTERN: &str = "[a-zA-Z0-9 .,]{1,40}";
pub const REFUSAL_START: &str = "the runner refused the live link: ";

pub fn open_refusing_desk(reason: &str) -> Result<WatchDesk, String> {
    let refusal = RunnerMessage::Refused {
        reason: reason.to_owned(),
    };
    open_watch_desk(RunnerAnswer::Reply(refusal))
}
