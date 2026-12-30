use agon_shared::ids::DeviceId;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::workflow::Workflow;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkflowListing {
    pub workflow: Workflow,
    pub signed_at: Option<DateTime<Utc>>,
    pub changed_at: Option<DateTime<Utc>>,
    pub changed_by: Option<DeviceId>,
}
