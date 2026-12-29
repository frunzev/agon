use agon_shared::ids::{ProjectId, WorkspaceId};
use agon_shared::scope::{ProjectScope, Scope, WorkspaceScope};
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

const DISTINCT_IDENTIFIER_COUNT: u128 = 4;
const MAXIMUM_SCOPE_ENTRIES: usize = 4;

pub fn workspace_identifier() -> impl Strategy<Value = WorkspaceId> {
    (0..DISTINCT_IDENTIFIER_COUNT)
        .prop_map(|number| WorkspaceId(Uuid::from_u128(number)))
}

pub fn project_identifier() -> impl Strategy<Value = ProjectId> {
    (0..DISTINCT_IDENTIFIER_COUNT)
        .prop_map(|number| ProjectId(Uuid::from_u128(number)))
}

pub fn workspace_scope() -> impl Strategy<Value = WorkspaceScope> {
    prop_oneof![
        Just(WorkspaceScope::AllWorkspaces),
        vec(workspace_identifier(), 0..MAXIMUM_SCOPE_ENTRIES).prop_map(
            |workspaces| WorkspaceScope::OnlyWorkspaces { workspaces }
        ),
    ]
}

pub fn project_scope() -> impl Strategy<Value = ProjectScope> {
    prop_oneof![
        Just(ProjectScope::AllProjects),
        vec(project_identifier(), 0..MAXIMUM_SCOPE_ENTRIES)
            .prop_map(|projects| ProjectScope::OnlyProjects { projects }),
    ]
}

pub fn scope() -> impl Strategy<Value = Scope> {
    (workspace_scope(), project_scope()).prop_map(|(workspaces, projects)| {
        Scope {
            workspaces,
            projects,
        }
    })
}
