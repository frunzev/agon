use agon_shared::ids::{ProjectId, RuleId, WorkspaceId, generate_uuid};
use agon_shared::scope::{Scope, workspace_scope_includes};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::sealed_rule::{open_rule, seal_rule};
use crate::agents::features::edit_rules::rules::{
    render_agents_markdown, validate_rule_title,
};
use crate::agents::features::edit_rules::{
    Rule, SaveRuleRequest, SetRuleEnabledRequest,
};
use crate::agents::shared::log_left_out_item;
use crate::devices::{
    DeviceSession, Node, NodeError, SignedServerClient, encode_reply,
};
use crate::workspaces::UnreadableSealedText;

const RULE_KIND: &str = "rule";

pub const RULE_COMMAND_NAMES: [&str; 6] = [
    "list_rules",
    "create_rule",
    "set_rule_enabled",
    "show_agents_markdown",
    "update_rule",
    "delete_rule",
];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum RuleCommand {
    ListRules {
        workspace_id: WorkspaceId,
    },
    CreateRule {
        workspace_id: WorkspaceId,
        title: String,
        details: String,
        scope: Scope,
    },
    SetRuleEnabled {
        rule_id: RuleId,
        enabled: bool,
    },
    ShowAgentsMarkdown {
        workspace_id: WorkspaceId,
        project_id: ProjectId,
    },
    UpdateRule {
        workspace_id: WorkspaceId,
        rule_id: RuleId,
        title: String,
        details: String,
        scope: Scope,
    },
    DeleteRule {
        rule_id: RuleId,
    },
}

#[derive(Debug, Serialize)]
struct AgentsMarkdownView {
    markdown: String,
}

pub async fn handle_rule_command(
    node: &Node,
    command: RuleCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    let client = session.client();
    match command {
        RuleCommand::ListRules { workspace_id } => encode_reply(
            &list_rules_in(&session, &client, workspace_id).await?,
        ),
        RuleCommand::CreateRule {
            workspace_id,
            title,
            details,
            scope,
        } => encode_reply(
            &create_rule(
                &session,
                &client,
                workspace_id,
                title,
                details,
                scope,
            )
            .await?,
        ),
        RuleCommand::SetRuleEnabled { rule_id, enabled } => {
            switch_rule(&session, &client, rule_id, enabled).await?;
            Ok(Value::Null)
        }
        RuleCommand::ShowAgentsMarkdown {
            workspace_id,
            project_id,
        } => {
            let rules = list_rules_in(&session, &client, workspace_id).await?;
            let markdown =
                render_agents_markdown(&rules, workspace_id, project_id);
            encode_reply(&AgentsMarkdownView { markdown })
        }
        RuleCommand::UpdateRule {
            workspace_id,
            rule_id,
            title,
            details,
            scope,
        } => {
            let rule = Rule {
                id: rule_id,
                title,
                details,
                scope,
                enabled: true,
                added_at: Utc::now(),
                proof: None,
            };
            let stored =
                replace_rule(&session, &client, workspace_id, &rule).await?;
            encode_reply(&stored)
        }
        RuleCommand::DeleteRule { rule_id } => {
            client.delete_rule(rule_id).await?;
            Ok(Value::Null)
        }
    }
}

async fn list_rules_in(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
) -> Result<Vec<Rule>, NodeError> {
    session.keyring.key_for(workspace_id)?;
    let mut usable_rules = Vec::new();
    for rule in client.list_rules().await? {
        if workspace_scope_includes(&rule.scope.workspaces, workspace_id) {
            match open_rule(&session.keyring, &rule) {
                Ok(opened_rule) => usable_rules.push(opened_rule),
                Err(UnreadableSealedText) => {
                    log_left_out_item("rule", rule.id.0);
                }
            }
        }
    }
    Ok(usable_rules)
}

async fn create_rule(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
    title: String,
    details: String,
    scope: Scope,
) -> Result<Rule, NodeError> {
    validate_rule_title(&title)?;
    let rule = Rule {
        id: RuleId(generate_uuid()),
        title,
        details,
        scope,
        enabled: true,
        added_at: Utc::now(),
        proof: None,
    };
    let workspaces = &rule.scope.workspaces;
    let workspace_keys =
        session.keyring.keys_for_scope(workspace_id, workspaces)?;
    let sealed = seal_rule(&workspace_keys, &rule)?;
    let request = SaveRuleRequest {
        rule: Rule {
            proof: Some(session.prove(&sealed)?),
            ..sealed
        },
    };
    client.save_rule(&request).await?;
    Ok(rule)
}

async fn replace_rule(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    workspace_id: WorkspaceId,
    rule: &Rule,
) -> Result<Rule, NodeError> {
    validate_rule_title(&rule.title)?;
    let workspaces = &rule.scope.workspaces;
    let workspace_keys =
        session.keyring.keys_for_scope(workspace_id, workspaces)?;
    let earlier = read_confirmed_rule(session, client, rule.id).await?;
    let sealed = Rule {
        enabled: earlier.enabled,
        proof: earlier.proof,
        ..seal_rule(&workspace_keys, rule)?
    };
    let request = SaveRuleRequest {
        rule: Rule {
            proof: Some(session.prove(&sealed)?),
            ..sealed
        },
    };
    let stored = client.update_rule(rule.id, &request).await?;
    Ok(open_rule(&session.keyring, &stored)?)
}

async fn switch_rule(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    rule_id: RuleId,
    enabled: bool,
) -> Result<(), NodeError> {
    let earlier = read_confirmed_rule(session, client, rule_id).await?;
    let switched = Rule { enabled, ..earlier };
    let request = SetRuleEnabledRequest {
        enabled,
        proof: Some(session.prove(&switched)?),
    };
    client.set_rule_enabled(rule_id, &request).await
}

async fn read_confirmed_rule(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    rule_id: RuleId,
) -> Result<Rule, NodeError> {
    let rules = client.list_rules().await?;
    let stored = rules.into_iter().find(|rule| rule.id == rule_id);
    let stored = stored.ok_or_else(|| NodeError::NotFound {
        kind: RULE_KIND,
        identifier: rule_id.0.to_string(),
    })?;
    let (scope, title) = (&stored.scope.workspaces, &stored.title);
    session
        .require_confirmed_in_scope(&stored, scope, RULE_KIND, title)
        .await?;
    Ok(stored)
}
