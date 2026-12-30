use agon_shared::encryption::{WorkspaceKey, seal_shared_text};

use crate::agents::features::edit_rules::Rule;
use crate::devices::NodeError;
use crate::workspaces::{UnreadableSealedText, WorkspaceKeyring};

pub fn seal_rule(
    workspace_keys: &[&WorkspaceKey],
    rule: &Rule,
) -> Result<Rule, NodeError> {
    Ok(Rule {
        details: seal_shared_text(workspace_keys, &rule.details)?,
        ..rule.clone()
    })
}

pub fn open_rule(
    keyring: &WorkspaceKeyring,
    rule: &Rule,
) -> Result<Rule, UnreadableSealedText> {
    Ok(Rule {
        details: keyring.open_text(&rule.details)?,
        ..rule.clone()
    })
}
