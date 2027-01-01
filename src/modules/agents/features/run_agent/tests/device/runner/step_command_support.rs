use std::collections::BTreeMap;
use std::path::PathBuf;

use agon_modules::agents::{AgentSandbox, SandboxKind, WorkspaceMounts};
use agon_shared::policies::ProtectedFiles;
use proptest::prelude::*;

use crate::support::runner::fake_agent::test_engine;

pub(crate) const TASK_FOLDER: &str = "/runner/worktrees/fix-the-build";
pub(crate) const TASK_MACHINE: &str = "run.fix-the-build.1";

pub(crate) fn sandbox_of(kind: SandboxKind) -> AgentSandbox {
    AgentSandbox {
        kind,
        engine: test_engine(),
        allowed_hosts: vec!["api.anthropic.com".to_string()],
        environment: BTreeMap::from([(
            "ANTHROPIC_API_KEY".to_string(),
            "test-key".to_string(),
        )]),
        machine: (kind == SandboxKind::Container)
            .then(|| TASK_MACHINE.to_owned()),
    }
}

pub(crate) fn task_mounts() -> WorkspaceMounts {
    WorkspaceMounts {
        project_folders: Vec::new(),
        task_folder: PathBuf::from(TASK_FOLDER),
        git_directories: Vec::new(),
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
