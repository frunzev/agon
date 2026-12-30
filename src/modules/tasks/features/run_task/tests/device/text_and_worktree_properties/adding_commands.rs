use agon_modules::tasks::{
    WorktreePlan, add_kept_branch_worktree_command, add_worktree_command,
};
use agon_shared::processes::CommandSpecification;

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
