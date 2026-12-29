use serde::{Deserialize, Serialize};

use crate::ids::RunId;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "topic", rename_all = "snake_case")]
pub enum ChangeTopic {
    Account,
    Pairing,
    Devices,
    Workspaces,
    Projects,
    Workflows,
    Skills,
    Rules,
    Tasks,
    Run { run_id: RunId },
    Runners,
    Approvals,
    Audit,
    ServerGroup,
}
