use orchestration_hub::worktree_plan::WorktreeRequest;
use proptest::prelude::*;

use crate::worktree_support::{
    any_canonical_address, any_hostile_title, any_lifetime, any_task_id,
    repository_at, request_for,
};

pub fn any_request_titled(
    titles: impl Strategy<Value = String>,
) -> impl Strategy<Value = WorktreeRequest> {
    let request_parts = (
        any_task_id(),
        titles,
        any_lifetime(),
        any_canonical_address(),
    );
    request_parts.prop_map(|(task_id, title, lifetime, address)| {
        let repositories = vec![repository_at(&address)];
        request_for(task_id, &title, lifetime, repositories)
    })
}

pub fn any_worktree_request() -> impl Strategy<Value = WorktreeRequest> {
    any_request_titled(any_hostile_title())
}
