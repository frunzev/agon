use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::Notify;
use tokio::task::spawn_blocking;
use tokio::time::timeout;

use super::agent_programs::AgentEnvironment;
use super::extra_logins::check_extra_logins;
use super::login_states::read_login_state;
use super::subscription_folders::SubscriptionFolders;
use crate::agents::shared::{
    AgentKind, AgentLoginState, LoginVolume, RunnerAgent,
};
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

#[derive(Clone, Debug)]
pub struct CheckedLogins {
    pub logins: LocalLogins,
    pub extra_logins: Vec<RunnerAgent>,
    pub kept_logins: Option<Vec<LoginVolume>>,
}

#[derive(Debug)]
struct LatestCheck {
    found: CheckedLogins,
    checked_at: Instant,
}

#[derive(Debug)]
pub struct KnownLogins {
    subscription_folders: SubscriptionFolders,
    latest: Mutex<Option<LatestCheck>>,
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

    pub(crate) fn read_latest(&self) -> CheckedLogins {
        let latest = self.lock_latest();
        let found = latest.as_ref().map(|check| check.found.clone());
        found.unwrap_or(CheckedLogins {
            logins: UNCHECKED_LOGINS,
            extra_logins: Vec::new(),
            kept_logins: None,
        })
    }

    pub(crate) fn needs_check(&self) -> bool {
        self.lock_latest()
            .as_ref()
            .is_none_or(|check| check.checked_at.elapsed() >= FRESH_FOR)
    }

    pub(crate) fn begin_refresh(
        &self,
    ) -> Option<tokio::sync::MutexGuard<'_, ()>> {
        self.refreshing.try_lock().ok()
    }

    pub(crate) async fn check_again(
        &self,
        asks_this_computer: bool,
        kept_logins: Option<Vec<LoginVolume>>,
    ) -> Result<(), NodeError> {
        let folders = &self.subscription_folders;
        let (extra_logins, logins) = if asks_this_computer {
            (
                check_extra_logins(folders).await?,
                check_logins(folders).await,
            )
        } else {
            (Vec::new(), UNCHECKED_LOGINS)
        };
        let found = CheckedLogins {
            logins,
            extra_logins,
            kept_logins,
        };
        *self.lock_latest() = Some(LatestCheck {
            found,
            checked_at: Instant::now(),
        });
        self.just_checked.notify_one();
        Ok(())
    }

    pub(crate) async fn wait_for_check(&self) {
        self.just_checked.notified().await;
    }

    fn lock_latest(&self) -> MutexGuard<'_, Option<LatestCheck>> {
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
