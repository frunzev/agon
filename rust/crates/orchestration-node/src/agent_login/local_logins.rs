use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use orchestration_core::runner_agents::AgentLoginState;
use orchestration_core::workflow::AgentKind;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use super::login_states::read_login_state;

const STATUS_LIMIT: Duration = Duration::from_secs(20);
const FRESH_FOR: Duration = Duration::from_secs(60);
const UNCHECKED_LOGINS: LocalLogins = LocalLogins {
    claude_code: AgentLoginState::Unknown,
    codex: AgentLoginState::Unknown,
    gemini_cli: AgentLoginState::Unknown,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalLogins {
    pub claude_code: AgentLoginState,
    pub codex: AgentLoginState,
    pub gemini_cli: AgentLoginState,
}

#[derive(Clone, Copy, Debug)]
struct CheckedLogins {
    checked_at: Instant,
    logins: LocalLogins,
}

#[derive(Debug, Default)]
pub(crate) struct KnownLogins {
    latest: Mutex<Option<CheckedLogins>>,
    refreshing: tokio::sync::Mutex<()>,
}

impl LocalLogins {
    #[must_use]
    pub const fn state_of(self, agent: AgentKind) -> AgentLoginState {
        match agent {
            AgentKind::ClaudeCode => self.claude_code,
            AgentKind::Codex => self.codex,
            AgentKind::GeminiCli => self.gemini_cli,
        }
    }
}

impl KnownLogins {
    pub(crate) fn read_latest(&self) -> LocalLogins {
        match *self.lock_latest() {
            Some(checked) => checked.logins,
            None => UNCHECKED_LOGINS,
        }
    }

    pub(crate) async fn refresh_when_stale(&self) {
        let Ok(_only_check) = self.refreshing.try_lock() else {
            return;
        };
        let is_fresh = self
            .lock_latest()
            .is_some_and(|checked| checked.checked_at.elapsed() < FRESH_FOR);
        if !is_fresh {
            self.check_again().await;
        }
    }

    pub(crate) async fn check_again(&self) -> LocalLogins {
        let checked = check_logins().await;
        *self.lock_latest() = Some(checked);
        checked.logins
    }

    fn lock_latest(&self) -> MutexGuard<'_, Option<CheckedLogins>> {
        self.latest.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn check_logins() -> CheckedLogins {
    let (claude_code, codex, gemini_cli) = tokio::join!(
        ask_in_time(AgentKind::ClaudeCode),
        ask_in_time(AgentKind::Codex),
        ask_in_time(AgentKind::GeminiCli),
    );
    CheckedLogins {
        checked_at: Instant::now(),
        logins: LocalLogins {
            claude_code,
            codex,
            gemini_cli,
        },
    }
}

async fn ask_in_time(agent: AgentKind) -> AgentLoginState {
    let asking = spawn_blocking(move || read_login_state(agent));
    match timeout(STATUS_LIMIT, asking).await {
        Ok(Ok(state)) => state,
        _ => AgentLoginState::Unknown,
    }
}
