use std::collections::BTreeMap;

use super::container_network::ContainerNetwork;
use super::sandbox::ContainerSettings;
use crate::agents::shared::SandboxKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentSandbox {
    pub kind: SandboxKind,
    pub container: ContainerSettings,
    pub allowed_hosts: Vec<String>,
    pub environment: BTreeMap<String, String>,
    pub network: ContainerNetwork,
}
