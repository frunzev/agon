use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContainerEngineChoice {
    Docker,
    Podman,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SandboxSettings {
    LocalProcess,
    Container {
        engine: ContainerEngineChoice,
        image: String,
        allowed_hosts: Vec<String>,
    },
}
