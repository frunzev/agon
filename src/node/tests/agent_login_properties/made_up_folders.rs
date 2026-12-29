use std::fs;
use std::path::{Path, PathBuf};

use orchestration_core::agent_subscription::{
    ExtraSubscription, ExtraSubscriptionNumber,
};
use orchestration_core::workflow::AgentKind;
use orchestration_hub::subscription_folders::{
    SUBSCRIPTIONS_FOLDER_NAME, locate_subscription_folder,
};
use orchestration_node::agent_login::SubscriptionFolders;
use proptest::prelude::*;
use tempfile::TempDir;

use crate::support::test_device::fail;

pub const AGENTS: [AgentKind; 3] = [
    AgentKind::ClaudeCode,
    AgentKind::Codex,
    AgentKind::GeminiCli,
];

#[derive(Debug)]
pub struct MadeUpFolders {
    pub folders: SubscriptionFolders,
    data_folder: TempDir,
}

impl MadeUpFolders {
    pub fn new() -> Result<Self, TestCaseError> {
        let data_folder = TempDir::new().map_err(fail)?;
        let data_path = data_folder.path().to_path_buf();
        let folders = SubscriptionFolders::kept_in(data_path);
        Ok(Self {
            folders,
            data_folder,
        })
    }

    pub fn start_login(
        &self,
        agent: AgentKind,
        number: u32,
    ) -> Result<ExtraSubscription, TestCaseError> {
        let number =
            ExtraSubscriptionNumber::try_from(number).map_err(fail)?;
        let subscription = ExtraSubscription { agent, number };
        self.folders.create(subscription).map_err(fail)?;
        Ok(subscription)
    }

    pub fn finish_login(
        &self,
        agent: AgentKind,
        number: u32,
    ) -> Result<ExtraSubscription, TestCaseError> {
        let subscription = self.start_login(agent, number)?;
        self.folders
            .keep_finished_login(subscription)
            .map_err(fail)?;
        Ok(subscription)
    }

    pub fn block_with(&self, text: &str) -> Result<(), TestCaseError> {
        let subscriptions = self.data_path().join(SUBSCRIPTIONS_FOLDER_NAME);
        fs::write(subscriptions, text).map_err(fail)
    }

    pub fn data_path(&self) -> &Path {
        self.data_folder.path()
    }

    pub fn locate(&self, subscription: ExtraSubscription) -> PathBuf {
        locate_subscription_folder(self.data_path(), subscription)
    }

    pub fn list(&self) -> Result<Vec<ExtraSubscription>, TestCaseError> {
        self.folders.list().map_err(fail)
    }
}
