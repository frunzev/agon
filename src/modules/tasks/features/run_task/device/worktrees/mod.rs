mod clone_source;
mod fresh_start;
mod leftover_cleanup;
mod leftover_removal;
mod whole_clones;
mod whole_worktrees;
mod worktree_creation;
mod worktree_departure;
mod worktree_locks;
mod worktree_plan;
mod worktree_request;

pub use clone_source::{
    ADDRESS_PLACEHOLDER, CloneSource, CloneSourceProblem,
    STANDARD_CLONE_TEMPLATE,
};
pub use fresh_start::find_fresh_start;
pub use leftover_cleanup::{LeftoverError, send_heartbeat_removing_leftovers};
pub use leftover_removal::{
    remove_forgotten_tasks, remove_task_folder, remove_unused_clones,
};
pub use worktree_creation::{
    PreparedWorkspace, WorktreeOrigin, create_worktrees, is_git_checkout,
};
pub use worktree_departure::{leave_worktree, leave_worktree_with_changes};
pub use worktree_locks::{SharedWorkingSteps, WorktreeLocks};
pub use worktree_plan::{
    RepositoryWorktreePlan, WorktreeLifetime, WorktreePlan, WorktreeProblem,
    WorktreeRequest, plan_worktree,
};
pub use worktree_request::describe_worktree_request;
