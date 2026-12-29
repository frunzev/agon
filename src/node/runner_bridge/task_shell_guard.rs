use std::collections::{BTreeMap, BTreeSet};

use agon_modules::workspaces::list_workspaces;
use agon_shared::policies::ProtectedFiles;
use orchestration_runner::run_guard::{RunGuard, start_run_guard};

use super::configuration_building::{describe_sandbox, hide_from_agents};
use crate::node::Node;
use crate::node_error::NodeError;
use crate::runner_settings::SandboxSettings;
use crate::terminals::refuse_shell;

pub(super) async fn guard_task_shell(
    node: &Node,
) -> Result<Option<RunGuard>, NodeError> {
    let sandbox =
        describe_sandbox(&SandboxSettings::LocalProcess, BTreeMap::new());
    let hidden_folders =
        hide_from_agents(node.device_files().data_directory())?;
    let protected_files = list_protected_files(node).await?;

    start_run_guard(&sandbox, &hidden_folders, &protected_files)
        .await
        .map_err(refuse_shell)
}

async fn list_protected_files(
    node: &Node,
) -> Result<ProtectedFiles, NodeError> {
    let session = node.open_session()?;
    let mut patterns = BTreeSet::new();
    for workspace in list_workspaces(&session).await? {
        patterns.extend(workspace.protected_files.patterns);
    }
    Ok(ProtectedFiles {
        patterns: patterns.into_iter().collect(),
    })
}
