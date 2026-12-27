use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use orchestration_hub::interactive_terminal::TerminalStopper;

use super::agent_programs::AgentEnvironment;
use super::login_progress::{LoginProgress, lock_progress};
use super::login_states::has_gemini_login_file;

const LOGIN_CHECK_INTERVAL: Duration = Duration::from_millis(500);

pub(super) fn stop_once_logged_in(
    mut stopper: TerminalStopper,
    progress: &Arc<Mutex<LoginProgress>>,
    environment: &AgentEnvironment,
) {
    loop {
        let is_logged_in = has_gemini_login_file(environment);
        thread::sleep(LOGIN_CHECK_INTERVAL);
        if lock_progress(progress).has_exited {
            return;
        }
        if is_logged_in && stopper.stop().is_ok() {
            return;
        }
    }
}
