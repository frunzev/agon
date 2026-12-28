use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::worktree_commands::{
    add_kept_branch_worktree_command, add_worktree_command,
};
use orchestration_hub::worktree_plan::WorktreePlan;

pub fn add_new_branch(plan: &WorktreePlan) -> CommandSpecification {
    let planned = &plan.repositories[0];
    add_worktree_command(
        &planned.cached_clone,
        &plan.branch,
        &planned.worktree,
        &planned.default_branch,
    )
}

pub fn add_kept_branch(plan: &WorktreePlan) -> CommandSpecification {
    let planned = &plan.repositories[0];
    add_kept_branch_worktree_command(
        &planned.cached_clone,
        &plan.branch,
        &planned.worktree,
    )
}
