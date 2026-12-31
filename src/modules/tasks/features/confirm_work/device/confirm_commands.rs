use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::facts::{Fact, describe_facts};
use super::saved_items::SavedItems;
use super::unconfirmed_item::{ItemKind, UnconfirmedItem};
use crate::agents::log_left_out_item;
use crate::devices::{DeviceSession, Node, NodeError, encode_reply};

pub const CONFIRM_COMMAND_NAMES: [&str; 2] =
    ["list_unconfirmed", "confirm_item"];

#[derive(Debug, Deserialize)]
#[serde(tag = "command", rename_all = "snake_case", deny_unknown_fields)]
pub enum ConfirmCommand {
    ListUnconfirmed {},
    ConfirmItem {
        kind: ItemKind,
        item_id: Uuid,
        fingerprint: String,
    },
}

#[derive(Debug, Serialize)]
struct UnconfirmedView {
    kind: ItemKind,
    item_id: Uuid,
    name: String,
    is_finished: bool,
    facts: Vec<Fact>,
    fingerprint: String,
}

pub async fn handle_confirm_command(
    node: &Node,
    command: ConfirmCommand,
) -> Result<Value, NodeError> {
    let session = node.open_session()?;
    match command {
        ConfirmCommand::ListUnconfirmed {} => {
            encode_reply(&list_unconfirmed(&session).await?)
        }
        ConfirmCommand::ConfirmItem {
            kind,
            item_id,
            fingerprint,
        } => {
            let saved = SavedItems::read(&session).await?;
            let unconfirmed = saved.list_unconfirmed(&session).await?;
            let item = unconfirmed
                .iter()
                .find(|item| item.kind() == kind && item.id() == item_id)
                .ok_or_else(|| NodeError::NotFound {
                    kind: "unconfirmed item",
                    identifier: item_id.to_string(),
                })?;
            if item.fingerprint()? != fingerprint {
                return Err(NodeError::ChangedApproval);
            }
            item.confirm(&session).await?;
            Ok(Value::Null)
        }
    }
}

async fn list_unconfirmed(
    session: &DeviceSession,
) -> Result<Vec<UnconfirmedView>, NodeError> {
    let saved = SavedItems::read(session).await?;
    let names = saved.list_names(session).await?;
    let mut views = Vec::new();
    for item in saved.list_unconfirmed(session).await? {
        match view_item(session, &item, &names) {
            Ok(view) => views.push(view),
            Err(_unreadable) => log_left_out_item("item", item.id()),
        }
    }
    Ok(views)
}

fn view_item(
    session: &DeviceSession,
    item: &UnconfirmedItem,
    names: &BTreeMap<String, String>,
) -> Result<UnconfirmedView, NodeError> {
    let opened = item.open(&session.keyring)?;
    Ok(UnconfirmedView {
        kind: item.kind(),
        item_id: item.id(),
        name: opened.name,
        is_finished: item.is_finished(),
        facts: describe_facts(&opened.content, names),
        fingerprint: item.fingerprint()?,
    })
}
