use orchestration_core::approval::{ApprovalAction, ApprovalDecision};

const SINGLE_COMMIT: usize = 1;

pub fn describe_request(action: &ApprovalAction) -> String {
    let asked_action = describe_action_in_progress(action);
    format!("Asked for approval of {asked_action}")
}

pub fn describe_decision(
    decision: ApprovalDecision,
    action: &ApprovalAction,
) -> String {
    let verb = match decision {
        ApprovalDecision::Approved => "Approved",
        ApprovalDecision::Denied => "Denied",
    };
    format!("{verb} {}", describe_action_in_progress(action))
}

fn describe_action_in_progress(action: &ApprovalAction) -> String {
    match action {
        ApprovalAction::PushCommits { commits, .. } => {
            format!("pushing {}", count_commits(commits.len()))
        }
        ApprovalAction::Deploy { target } => format!("deploying to {target}"),
        ApprovalAction::DeleteBranchOrFiles { what, .. } => {
            format!("deleting {what}")
        }
        ApprovalAction::SignWorkflow { .. } => "signing a workflow".to_owned(),
        ApprovalAction::RunCommand { summary, .. } => format!("“{summary}”"),
        ApprovalAction::ImproveSkill { summary, .. } => {
            format!("improving a skill ({summary})")
        }
    }
}

fn count_commits(commit_count: usize) -> String {
    if commit_count == SINGLE_COMMIT {
        return format!("{commit_count} commit");
    }
    format!("{commit_count} commits")
}
