use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SandboxSettings {
    LocalProcess,
    Container {
        image: String,
        allowed_hosts: Vec<String>,
    },
}
