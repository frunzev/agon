use chrono::DateTime;
use orchestration_core::agents_markdown::render_agents_markdown;
use orchestration_core::identifiers::{ProjectId, RuleId, WorkspaceId};
use orchestration_core::library::Rule;
use orchestration_core::scope::Scope;
use uuid::Uuid;

pub fn rule_everywhere(title: String, details: String) -> Rule {
    Rule {
        id: RuleId(Uuid::nil()),
        title,
        details,
        scope: Scope::everywhere(),
        enabled: true,
        added_at: DateTime::UNIX_EPOCH,
    }
}

pub fn render_lone_rule(rule: Rule) -> String {
    let workspace_id = WorkspaceId(Uuid::nil());
    let project_id = ProjectId(Uuid::nil());
    render_agents_markdown(&[rule], workspace_id, project_id)
}
