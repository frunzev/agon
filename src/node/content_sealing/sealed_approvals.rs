use orchestration_core::approval::{ApprovalAction, ApprovalRequest};
use orchestration_security::sealing::{WorkspaceKey, seal_address, seal_name};

use super::sealed_log_lines::{TextConversion, convert_texts};
use super::workspace_keyring::{UnreadableSealedText, WorkspaceKeyring};
use crate::node_error::NodeError;

pub fn seal_action(
    workspace_keys: &[&WorkspaceKey],
    action: &ApprovalAction,
) -> Result<ApprovalAction, NodeError> {
    convert_names(
        action,
        &|name| Ok(seal_name(workspace_keys, name)?),
        &|address| Ok(seal_address(workspace_keys, address)?),
    )
}

pub fn open_approval(
    keyring: &WorkspaceKeyring,
    approval: &ApprovalRequest,
) -> Result<ApprovalRequest, UnreadableSealedText> {
    let mut action = convert_names(
        &approval.action,
        &|name| Ok(keyring.open_name(name)?),
        &|address| Ok(keyring.open_address(address)?),
    )
    .map_err(|_| UnreadableSealedText)?;
    if let ApprovalAction::ImproveSkill {
        proposed_instructions,
        ..
    } = &mut action
    {
        *proposed_instructions = keyring.open_text(proposed_instructions)?;
    }
    Ok(ApprovalRequest {
        action,
        ..approval.clone()
    })
}

fn convert_names(
    action: &ApprovalAction,
    convert: &TextConversion,
    convert_address: &TextConversion,
) -> Result<ApprovalAction, NodeError> {
    Ok(match action {
        ApprovalAction::PushCommits {
            repository,
            branch,
            commits,
        } => ApprovalAction::PushCommits {
            repository: convert_address(repository)?,
            branch: convert(branch)?,
            commits: convert_texts(commits, convert)?,
        },
        ApprovalAction::Deploy { target } => ApprovalAction::Deploy {
            target: convert(target)?,
        },
        ApprovalAction::DeleteBranchOrFiles { repository, what } => {
            ApprovalAction::DeleteBranchOrFiles {
                repository: convert_address(repository)?,
                what: convert(what)?,
            }
        }
        ApprovalAction::RunCommand {
            tool,
            summary,
            command,
        } => ApprovalAction::RunCommand {
            tool: tool.clone(),
            summary: convert(summary)?,
            command: convert(command)?,
        },
        ApprovalAction::ImproveSkill {
            skill_id,
            summary,
            proposed_instructions,
        } => ApprovalAction::ImproveSkill {
            skill_id: *skill_id,
            summary: convert(summary)?,
            proposed_instructions: proposed_instructions.clone(),
        },
        ApprovalAction::SignWorkflow { .. } => action.clone(),
    })
}
