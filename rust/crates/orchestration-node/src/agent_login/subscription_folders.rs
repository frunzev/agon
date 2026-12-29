use std::fs::{self, DirBuilder};
use std::io::{self, ErrorKind};
#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
use std::path::PathBuf;

use orchestration_core::agent_subscription::{
    ExtraSubscription, describe_subscription,
};
use orchestration_core::runner_agents::AgentLoginState;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::agent_command::{CLAUDE_PROGRAM, CODEX_PROGRAM};
use orchestration_hub::subscription_folders::{
    SUBSCRIPTIONS_FOLDER_NAME, build_subscription_environment,
    is_agent_removed, locate_removal_mark, locate_subscription_folder,
};
use serde::Serialize;

use super::agent_programs::{AgentEnvironment, has_program_succeeded};
use super::login_states::read_login_state;
use crate::node_error::NodeError;

#[cfg(unix)]
const OWNER_ONLY: u32 = 0o700;
const UNFINISHED_LOGIN_ENDING: &str = ".login-unfinished";
const CLAUDE_LOGOUT_ARGUMENTS: &[&str] = &["auth", "logout"];
const CODEX_LOGOUT_ARGUMENTS: &[&str] = &["logout"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RemovedLogin {
    Ended,
    MayStayValid,
}

#[derive(Clone, Debug)]
pub struct SubscriptionFolders {
    data_directory: PathBuf,
}

impl SubscriptionFolders {
    #[must_use]
    pub const fn kept_in(data_directory: PathBuf) -> Self {
        Self { data_directory }
    }

    pub fn list(&self) -> io::Result<Vec<ExtraSubscription>> {
        let mut subscriptions = Vec::new();
        for name in self.list_names()? {
            subscriptions.extend(ExtraSubscription::from_label(&name));
        }
        subscriptions.retain(|subscription| {
            !self.locate_unfinished_mark(*subscription).exists()
        });
        subscriptions.sort_by_key(|subscription| subscription.label());
        Ok(subscriptions)
    }

    pub fn list_unfinished(&self) -> io::Result<Vec<ExtraSubscription>> {
        let mut subscriptions = Vec::new();
        for name in self.list_names()? {
            let label = name.strip_suffix(UNFINISHED_LOGIN_ENDING);
            subscriptions
                .extend(label.and_then(ExtraSubscription::from_label));
        }
        Ok(subscriptions)
    }

    pub fn create(&self, subscription: ExtraSubscription) -> io::Result<()> {
        let folder = self.locate(subscription);
        if folder.is_dir() {
            return Ok(());
        }

        let builder = build_private_folders();
        builder.create(self.locate_parent())?;
        fs::write(self.locate_unfinished_mark(subscription), "")?;
        builder.create(folder)
    }

    pub fn stop_using(&self, agent: AgentKind) -> io::Result<()> {
        build_private_folders().create(self.locate_parent())?;
        fs::write(locate_removal_mark(&self.data_directory, agent), "")
    }

    pub fn use_again(&self, agent: AgentKind) -> io::Result<()> {
        let mark = locate_removal_mark(&self.data_directory, agent);
        match fs::remove_file(mark) {
            Err(problem) if problem.kind() != ErrorKind::NotFound => {
                Err(problem)
            }
            _ => Ok(()),
        }
    }

    #[must_use]
    pub fn is_removed(&self, agent: AgentKind) -> bool {
        is_agent_removed(&self.data_directory, agent)
    }

    pub fn keep_finished_login(
        &self,
        subscription: ExtraSubscription,
    ) -> io::Result<()> {
        let mark = self.locate_unfinished_mark(subscription);
        if mark.exists() {
            fs::remove_file(mark)?;
        }
        Ok(())
    }

    pub fn discard_unfinished_login(
        &self,
        subscription: ExtraSubscription,
    ) -> Result<(), NodeError> {
        if !self.locate_unfinished_mark(subscription).exists() {
            return Ok(());
        }

        let logged_out = self.log_out(subscription);
        self.remove_unfinished(subscription)?;
        logged_out
    }

    pub fn settle_left_login(
        &self,
        subscription: ExtraSubscription,
        state: AgentLoginState,
    ) -> io::Result<()> {
        match state {
            AgentLoginState::LoggedIn => {
                self.keep_finished_login(subscription)
            }
            AgentLoginState::NotLoggedIn => {
                self.remove_unfinished(subscription)
            }
            AgentLoginState::NotInstalled | AgentLoginState::Unknown => Ok(()),
        }
    }

    #[must_use]
    pub fn build_environment(
        &self,
        subscription: ExtraSubscription,
    ) -> AgentEnvironment {
        let folder = self.locate(subscription);
        build_subscription_environment(subscription.agent, &folder)
    }

    pub fn remove(
        &self,
        subscription: ExtraSubscription,
    ) -> Result<RemovedLogin, NodeError> {
        let folder = self.locate(subscription);
        if !folder.is_dir() {
            return Err(NodeError::NotFound {
                kind: "subscription",
                identifier: subscription.label(),
            });
        }
        let logged_out = self.log_out(subscription);
        fs::remove_dir_all(folder)?;
        Ok(match logged_out {
            Ok(()) => RemovedLogin::Ended,
            Err(_not_logged_out) => RemovedLogin::MayStayValid,
        })
    }

    fn log_out(
        &self,
        subscription: ExtraSubscription,
    ) -> Result<(), NodeError> {
        let environment = self.build_environment(subscription);
        let state = read_login_state(subscription.agent, &environment);
        if state == AgentLoginState::NotLoggedIn {
            return Ok(());
        }
        run_logout_program(subscription, &environment)
    }

    fn remove_unfinished(
        &self,
        subscription: ExtraSubscription,
    ) -> io::Result<()> {
        let mark = self.locate_unfinished_mark(subscription);
        if !mark.exists() {
            return Ok(());
        }

        let folder = self.locate(subscription);
        if folder.exists() {
            fs::remove_dir_all(folder)?;
        }
        fs::remove_file(mark)
    }

    fn list_names(&self) -> io::Result<Vec<String>> {
        let entries = match fs::read_dir(self.locate_parent()) {
            Ok(entries) => entries,
            Err(problem) if problem.kind() == ErrorKind::NotFound => {
                return Ok(Vec::new());
            }
            Err(problem) => return Err(problem),
        };

        let mut names = Vec::new();
        for entry in entries {
            names.push(entry?.file_name().to_string_lossy().into_owned());
        }
        Ok(names)
    }

    fn locate_parent(&self) -> PathBuf {
        self.data_directory.join(SUBSCRIPTIONS_FOLDER_NAME)
    }

    fn locate_unfinished_mark(
        &self,
        subscription: ExtraSubscription,
    ) -> PathBuf {
        let label = subscription.label();
        self.locate_parent()
            .join(format!("{label}{UNFINISHED_LOGIN_ENDING}"))
    }

    fn locate(&self, subscription: ExtraSubscription) -> PathBuf {
        locate_subscription_folder(&self.data_directory, subscription)
    }
}

fn build_private_folders() -> DirBuilder {
    let mut builder = DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    builder.mode(OWNER_ONLY);
    builder
}

fn run_logout_program(
    subscription: ExtraSubscription,
    environment: &AgentEnvironment,
) -> Result<(), NodeError> {
    let agent = subscription.agent;
    let (program, arguments) = match agent {
        AgentKind::ClaudeCode => (CLAUDE_PROGRAM, CLAUDE_LOGOUT_ARGUMENTS),
        AgentKind::Codex => (CODEX_PROGRAM, CODEX_LOGOUT_ARGUMENTS),
        AgentKind::GeminiCli => return Ok(()),
    };
    let has_logged_out =
        has_program_succeeded(program, arguments, environment)
            .unwrap_or_default();
    if !has_logged_out {
        let name = describe_subscription(agent, Some(subscription.number));
        return Err(NodeError::SubscriptionNotLoggedOut(name));
    }
    Ok(())
}
