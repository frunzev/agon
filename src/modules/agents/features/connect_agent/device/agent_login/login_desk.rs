use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::{sleep, timeout};

use super::login_container::LoginContainer;
use super::login_logging::log_unsettled_login;
use super::login_session::{AgentLoginView, LoginSession};
use super::login_target::LoginTarget;

use crate::agents::shared::NetworkRemovals;
use crate::devices::NodeError;

const CLOSING_LIMIT: Duration = Duration::from_secs(20);
const ENDING_CHECK_PAUSE: Duration = Duration::from_millis(20);
const SLOW_STOP_PROBLEM: &str = "the login program did not stop in time";

pub type OpenSession = Option<LoginSession>;

#[derive(Debug, Default)]
pub struct AgentLoginDesk {
    session: Mutex<OpenSession>,
    removals: NetworkRemovals,
}

impl AgentLoginDesk {
    pub(crate) const fn removals(&self) -> &NetworkRemovals {
        &self.removals
    }

    pub(crate) fn is_busy(&self) -> bool {
        is_running(&self.lock_session())
    }

    pub(crate) fn open(
        &self,
        target: &LoginTarget,
        container: Option<LoginContainer>,
    ) -> Result<(), NodeError> {
        let mut session = self.lock_session();
        if is_running(&session) {
            return Err(NodeError::AgentLoginOpen);
        }
        target.create_folder()?;
        let started = LoginSession::start(target.clone(), container);
        if started.is_err()
            && let Err(problem) = target.discard_folder()
        {
            log_unsettled_login(&problem);
        }
        *session = Some(started?);
        Ok(())
    }

    pub(crate) fn read(&self) -> Option<AgentLoginView> {
        self.lock_session().as_ref().map(LoginSession::view)
    }

    pub(crate) fn type_keys(&self, keys: &str) -> Result<(), NodeError> {
        let mut session = self.lock_session();
        let running_session = session
            .as_mut()
            .filter(|open_session| !open_session.has_ended())
            .ok_or(NodeError::NoAgentLogin)?;
        running_session.type_keys(keys)
    }

    pub(crate) async fn close(&self) -> Result<(), NodeError> {
        self.stop_open_session()?;

        let stopping = self.wait_until_stopped();
        let stopped_in_time = timeout(CLOSING_LIMIT, stopping).await;
        self.lock_session()
            .take_if(|session| session.is_stop_requested());
        let slow_stop = NodeError::LoginTerminal(SLOW_STOP_PROBLEM.to_owned());
        stopped_in_time.or(Err(slow_stop))
    }

    fn stop_open_session(&self) -> Result<(), NodeError> {
        let mut session = self.lock_session();
        let Some(open_session) = session.as_mut() else {
            return Ok(());
        };
        let stopped = open_session.stop();
        if stopped.is_err() {
            *session = None;
        }
        stopped
    }

    async fn wait_until_stopped(&self) {
        while is_stopping(&self.lock_session()) {
            sleep(ENDING_CHECK_PAUSE).await;
        }
    }

    fn lock_session(&self) -> MutexGuard<'_, OpenSession> {
        self.session.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn is_running(session: &OpenSession) -> bool {
    session
        .as_ref()
        .is_some_and(|open_session| !open_session.has_ended())
}

fn is_stopping(session: &OpenSession) -> bool {
    let is_stop_requested = session
        .as_ref()
        .is_some_and(LoginSession::is_stop_requested);
    is_stop_requested && is_running(session)
}
