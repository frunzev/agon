use std::collections::{BTreeMap, BTreeSet};

use agon_shared::policies::ProtectedFiles;

use crate::agents::{
    RunGuard, SandboxSettings, describe_sandbox, hide_from_agents,
    start_run_guard,
};
use crate::devices::{Node, NodeError};
use crate::tasks::features::use_terminal::refuse_shell;
use crate::workspaces::list_workspaces;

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
