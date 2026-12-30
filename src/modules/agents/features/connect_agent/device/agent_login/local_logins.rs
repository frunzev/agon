use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::Notify;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use super::agent_programs::AgentEnvironment;
use super::extra_logins::check_extra_logins;
use super::login_states::read_login_state;
use super::subscription_folders::SubscriptionFolders;
use crate::agents::shared::{AgentKind, AgentLoginState, RunnerAgent};
use crate::devices::NodeError;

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

#[derive(Debug)]
pub struct CheckedLogins {
    checked_at: Instant,
    logins: LocalLogins,
    extra_logins: Vec<RunnerAgent>,
}

#[derive(Debug)]
pub struct KnownLogins {
    subscription_folders: SubscriptionFolders,
    latest: Mutex<Option<CheckedLogins>>,
    refreshing: tokio::sync::Mutex<()>,
    just_checked: Notify,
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
    pub(crate) fn of_subscriptions(
        subscription_folders: SubscriptionFolders,
    ) -> Self {
        Self {
            subscription_folders,
            latest: Mutex::new(None),
            refreshing: tokio::sync::Mutex::new(()),
            just_checked: Notify::new(),
        }
    }

    pub const fn subscription_folders(&self) -> &SubscriptionFolders {
        &self.subscription_folders
    }

    pub(crate) fn list_extra_logins(&self) -> Vec<RunnerAgent> {
        match &*self.lock_latest() {
            Some(checked) => checked.extra_logins.clone(),
            None => Vec::new(),
        }
    }

    pub(crate) fn read_latest(&self) -> LocalLogins {
        match &*self.lock_latest() {
            Some(checked) => checked.logins,
            None => UNCHECKED_LOGINS,
        }
    }

    pub(crate) async fn refresh_when_stale(&self) -> Result<(), NodeError> {
        let Ok(_only_check) = self.refreshing.try_lock() else {
            return Ok(());
        };
        let is_fresh = self
            .lock_latest()
            .as_ref()
            .is_some_and(|checked| checked.checked_at.elapsed() < FRESH_FOR);
        if !is_fresh {
            self.check_again().await?;
        }
        Ok(())
    }

    pub(crate) async fn check_again(&self) -> Result<LocalLogins, NodeError> {
        let extra_logins =
            check_extra_logins(&self.subscription_folders).await?;
        let logins = check_logins(&self.subscription_folders).await;
        *self.lock_latest() = Some(CheckedLogins {
            checked_at: Instant::now(),
            logins,
            extra_logins,
        });
        self.just_checked.notify_one();
        Ok(logins)
    }

    pub(crate) async fn wait_for_check(&self) {
        self.just_checked.notified().await;
    }

    fn lock_latest(&self) -> MutexGuard<'_, Option<CheckedLogins>> {
        self.latest.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn check_logins(folders: &SubscriptionFolders) -> LocalLogins {
    let (claude_code, codex, gemini_cli) = tokio::join!(
        ask_unless_removed(AgentKind::ClaudeCode, folders),
        ask_unless_removed(AgentKind::Codex, folders),
        ask_unless_removed(AgentKind::GeminiCli, folders),
    );
    LocalLogins {
        claude_code,
        codex,
        gemini_cli,
    }
}

async fn ask_unless_removed(
    agent: AgentKind,
    folders: &SubscriptionFolders,
) -> AgentLoginState {
    if folders.is_removed(agent) {
        return AgentLoginState::NotLoggedIn;
    }
    ask_in_time(agent, AgentEnvironment::new()).await
}

pub(super) async fn ask_in_time(
    agent: AgentKind,
    environment: AgentEnvironment,
) -> AgentLoginState {
    let asking = spawn_blocking(move || read_login_state(agent, &environment));
    match timeout(STATUS_LIMIT, asking).await {
        Ok(Ok(state)) => state,
        _ => AgentLoginState::Unknown,
    }
}
