use std::collections::BTreeMap;

use super::sandbox_engine::SandboxEngine;
use crate::agents::shared::SandboxKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentSandbox {
    pub kind: SandboxKind,
    pub engine: SandboxEngine,
    pub allowed_hosts: Vec<String>,
    pub environment: BTreeMap<String, String>,
    pub machine: Option<String>,
}
