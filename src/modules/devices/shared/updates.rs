use agon_shared::changes::ChangeTopic;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use agon_shared::ids::DeviceId;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEntryView {
    pub index: u64,
    pub at: DateTime<Utc>,
    pub device_id: DeviceId,
    pub event: String,
    pub detail: Option<String>,
    pub previous_hash: String,
    pub hash: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditView {
    pub entries: Vec<AuditEntryView>,
    pub entry_count: u64,
    pub head_hash: String,
    pub intact: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub left_out: Vec<AuditEntryView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangeNotification {
    pub sequence: u64,
    pub topic: ChangeTopic,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventsResponse {
    pub notifications: Vec<ChangeNotification>,
    pub latest_sequence: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventsQuery {
    pub after: u64,
}
