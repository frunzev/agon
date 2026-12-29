use std::collections::BTreeMap;
use std::path::PathBuf;

use orchestration_core::device::SandboxKind;
use orchestration_core::protected_files::ProtectedFiles;
use orchestration_hub::container_network::ContainerNetwork;
use orchestration_hub::workspace_mounts::WorkspaceMounts;
use orchestration_runner::agent_sandbox::AgentSandbox;
use proptest::prelude::*;

use crate::fake_agent::test_container;

pub(crate) const TASK_FOLDER: &str = "/runner/worktrees/fix-the-build";

pub(crate) fn sandbox_of(kind: SandboxKind) -> AgentSandbox {
    AgentSandbox {
        kind,
        container: test_container(),
        allowed_hosts: vec!["api.anthropic.com".to_string()],
        environment: BTreeMap::from([(
            "ANTHROPIC_API_KEY".to_string(),
            "test-key".to_string(),
        )]),
        network: ContainerNetwork::Closed,
    }
}

pub(crate) fn task_mounts() -> WorkspaceMounts {
    WorkspaceMounts {
        project_folders: Vec::new(),
        task_folder: PathBuf::from(TASK_FOLDER),
        git_directories: Vec::new(),
        placeholder_mounts: Vec::new(),
    }
}

pub(crate) fn no_protected_files() -> ProtectedFiles {
    ProtectedFiles {
        patterns: Vec::new(),
    }
}

pub(crate) fn any_sandbox_kind() -> impl Strategy<Value = SandboxKind> {
    prop_oneof![
        Just(SandboxKind::LocalProcess),
        Just(SandboxKind::Container)
    ]
}
