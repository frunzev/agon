use std::collections::BTreeMap;

use orchestration_core::peer_address::DOOR_PUBLIC_KEY_LENGTH;
use orchestration_core::server_group::ServerGroup;
use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer};
use serde_json::Value;

const EARLIER_PAIRING_CODE_LENGTH: usize = 6;
const CODE_POINTER: &str = "/session/code";
const NO_DOOR: [u8; DOOR_PUBLIC_KEY_LENGTH] = [0; DOOR_PUBLIC_KEY_LENGTH];

pub fn read_records_with_codes<'saved, Source, Key, Record>(
    source: Source,
) -> Result<BTreeMap<Key, Record>, Source::Error>
where
    Source: Deserializer<'saved>,
    Key: Deserialize<'saved> + Ord,
    Record: DeserializeOwned,
{
    let saved_records = BTreeMap::<Key, Value>::deserialize(source)?;
    let mut records = BTreeMap::new();
    for (key, saved_record) in saved_records {
        if has_earlier_code(&saved_record) {
            continue;
        }
        let record =
            serde_json::from_value(saved_record).map_err(Error::custom)?;
        records.insert(key, record);
    }
    Ok(records)
}

pub fn drop_backups_without_door(group: ServerGroup) -> ServerGroup {
    let active_server_id = group.active_server_id().cloned();
    let mut members = Vec::new();
    for member in group.members {
        let server_id = Some(&member.membership.server_id);
        let is_active = server_id == active_server_id.as_ref();
        let has_door = member.membership.door_public_key != NO_DOOR;
        if is_active || has_door {
            members.push(member);
        }
    }
    ServerGroup { members, ..group }
}

fn has_earlier_code(saved_record: &Value) -> bool {
    let code = saved_record.pointer(CODE_POINTER).and_then(Value::as_str);
    code.is_some_and(|code| {
        code.len() == EARLIER_PAIRING_CODE_LENGTH
            && code.chars().all(|symbol| symbol.is_ascii_alphanumeric())
    })
}
