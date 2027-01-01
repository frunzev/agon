#[cfg(feature = "runner")]
mod app_end_watch;
#[cfg(feature = "runner")]
mod command_specification;
#[cfg(feature = "runner")]
mod ended_process;
#[cfg(feature = "runner")]
mod interactive_terminal;
#[cfg(feature = "runner")]
mod output_lines;
#[cfg(feature = "runner")]
mod piped_process;
#[cfg(all(feature = "runner", unix))]
mod process_group;
#[cfg(feature = "runner")]
mod process_supervisor;
#[cfg(feature = "runner")]
mod program_questions;
#[cfg(feature = "runner")]
mod program_search;
#[cfg(all(feature = "device", unix))]
mod reaper_safe_program;
#[cfg(feature = "runner")]
mod terminal_child;

#[cfg(feature = "runner")]
pub use command_specification::CommandSpecification;
#[cfg(feature = "runner")]
pub use ended_process::{run_to_its_end, run_with_input, wait_for_exit};
#[cfg(feature = "runner")]
pub use interactive_terminal::{
    InteractiveTerminal, TerminalKeyboard, TerminalProcess, TerminalResizer,
    TerminalStopper, start_interactive_terminal,
};
#[cfg(feature = "runner")]
pub use output_lines::{OutputLines, OutputSender, open_output_channel};
#[cfg(feature = "runner")]
pub use piped_process::{PipedProcess, start_piped_process};
#[cfg(all(feature = "runner", unix))]
pub use process_group::ProcessGroupLeader;
#[cfg(all(feature = "runner", unix))]
pub(crate) use process_group::start_group_watcher;
#[cfg(feature = "runner")]
pub use process_supervisor::{
    ProcessExit, RunningProcess, SupervisorError, refuse_start, start_process,
};
#[cfg(feature = "runner")]
pub use program_questions::{ProgramAnswer, ask_program};
#[cfg(feature = "runner")]
pub use program_search::{
    GuardProblem, SEARCH_PATH_VARIABLE, find_program, find_search_path,
};
#[cfg(all(feature = "device", unix))]
pub use reaper_safe_program::{ProgramOutcome, run_program};
