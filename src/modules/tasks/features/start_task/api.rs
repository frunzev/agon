#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "device")]
pub use device::{
    TASK_COMMAND_NAMES, TaskSummary, describe_task_summary,
    handle_task_command, queue_task, summarize_tasks,
};
#[cfg(feature = "server")]
pub use server::answer_requests;
