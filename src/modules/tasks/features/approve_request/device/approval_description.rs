use std::collections::BTreeMap;

use agon_shared::content::write_out_hidden_characters;
use agon_shared::ids::WorkflowId;

use crate::tasks::shared::ApprovalAction;

const LAYOUT_CHARACTERS: [char; 2] = ['\n', '\t'];
const UNLISTED_WORKFLOW_TITLE: &str = "Sign a workflow";

#[must_use]
pub fn describe_approval_action(
    action: &ApprovalAction,
    workflow_names: &BTreeMap<WorkflowId, String>,
) -> String {
    match action {
        ApprovalAction::PushCommits {
            branch, commits, ..
        } => {
            let commit_word = if commits.len() == 1 {
                "commit"
            } else {
                "commits"
            };
            format!("Push {} {commit_word} to {branch}", commits.len())
        }
        ApprovalAction::Deploy { target } => format!("Deploy to {target}"),
        ApprovalAction::DeleteBranchOrFiles { repository, what } => {
            format!("Delete {what} in {repository}")
        }
        ApprovalAction::SignWorkflow { workflow_id } => {
            match workflow_names.get(workflow_id) {
                Some(workflow_name) => {
                    format!("Sign workflow {workflow_name}")
                }
                None => UNLISTED_WORKFLOW_TITLE.to_owned(),
            }
        }
        ApprovalAction::RunCommand { summary, .. } => summary.clone(),
        ApprovalAction::ImproveSkill { summary, .. } => {
            format!("Improve a skill: {summary}")
        }
    }
}

#[must_use]
pub fn show_hidden_characters(action: ApprovalAction) -> ApprovalAction {
    let show = |text: &str| write_out_hidden_characters(text, &[]);
    match action {
        ApprovalAction::PushCommits {
            repository,
            branch,
            commits,
        } => ApprovalAction::PushCommits {
            repository: show(&repository),
            branch: show(&branch),
            commits: commits.iter().map(|commit| show(commit)).collect(),
        },
        ApprovalAction::Deploy { target } => ApprovalAction::Deploy {
            target: show(&target),
        },
        ApprovalAction::DeleteBranchOrFiles { repository, what } => {
            ApprovalAction::DeleteBranchOrFiles {
                repository: show(&repository),
                what: show(&what),
            }
        }
        ApprovalAction::RunCommand {
            tool,
            summary,
            command,
        } => ApprovalAction::RunCommand {
            tool: show(&tool),
            summary: show(&summary),
            command: write_out_hidden_characters(&command, &LAYOUT_CHARACTERS),
        },
        ApprovalAction::ImproveSkill {
            skill_id,
            summary,
            proposed_instructions,
        } => ApprovalAction::ImproveSkill {
            skill_id,
            summary: show(&summary),
            proposed_instructions: write_out_hidden_characters(
                &proposed_instructions,
                &LAYOUT_CHARACTERS,
            ),
        },
        ApprovalAction::SignWorkflow { .. } => action,
    }
}
