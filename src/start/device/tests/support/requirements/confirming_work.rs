use serde_json::{Value, json};

use crate::support::requirements::fleet::Fleet;

pub fn list_unconfirmed(fleet: &Fleet) -> Result<Vec<Value>, String> {
    let listed = fleet.run(&json!({ "command": "list_unconfirmed" }))?;
    let items = listed.as_array().ok_or("the list is no list")?;
    Ok(items.clone())
}

pub fn find_unconfirmed(fleet: &Fleet, name: &str) -> Result<Value, String> {
    list_unconfirmed(fleet)?
        .into_iter()
        .find(|item| item["name"] == name)
        .ok_or_else(|| format!("{name} does not wait to be confirmed"))
}

pub fn confirm_shown(fleet: &Fleet, shown: &Value) -> Result<(), String> {
    fleet.run(&json!({
        "command": "confirm_item",
        "kind": shown["kind"],
        "item_id": shown["item_id"],
        "fingerprint": shown["fingerprint"],
    }))?;
    Ok(())
}
