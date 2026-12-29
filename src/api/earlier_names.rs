use std::collections::{BTreeMap, BTreeSet};

use orchestration_core::identifiers::WorkspaceId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlainNames {
    pub names: BTreeSet<String>,
    pub addresses: BTreeSet<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EarlierNames {
    pub of_workspaces: BTreeMap<WorkspaceId, PlainNames>,
    pub of_account: PlainNames,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SealedNames {
    pub names: BTreeMap<String, String>,
    pub addresses: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SealEarlierNamesRequest {
    pub of_workspaces: BTreeMap<WorkspaceId, SealedNames>,
    pub of_account: SealedNames,
}
