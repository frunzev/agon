mod scope_parts;
mod scope_rules;

pub use scope_parts::{ProjectScope, Scope, WorkspaceScope};
pub use scope_rules::{applies_to, workspace_scope_includes};
