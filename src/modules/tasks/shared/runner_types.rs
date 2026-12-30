use agon_shared::ids::DeviceId;
use serde::{Deserialize, Serialize};

use crate::agents::{AgentPlace, RunnerAgent};
use crate::devices::RunnerLink;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Runner {
    pub device_id: DeviceId,
    pub labels: Vec<String>,
    pub slots_total: u32,
    pub slots_busy: u32,
    pub link: RunnerLink,
    pub online: bool,
    pub accepting_new_runs: bool,
    #[serde(default)]
    pub offers: Vec<AgentPlace>,
    #[serde(default)]
    pub agents: Vec<RunnerAgent>,
    pub allowed_hosts: Vec<String>,
    #[serde(default)]
    pub cached_repositories: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RunnerTarget {
    AnyFreeRunner,
    SpecificRunner { device_id: DeviceId },
    RunnerWithLabels { labels: Vec<String> },
}
