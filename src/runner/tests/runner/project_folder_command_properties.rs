use orchestration_core::agent_choice::AgentChoice;
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::workflow::AgentKind;
use orchestration_hub::project_folder_options::PROJECT_FOLDER_OPTION;
use orchestration_hub::workspace_mounts::WorkspaceMounts;
use orchestration_runner::step_command::{StepCommand, build_step_command};
use proptest::collection::btree_set;
use proptest::prelude::*;

use crate::step_command_support::{
    any_sandbox_kind, no_protected_files, sandbox_of, task_mounts,
};
use crate::support::to_case_error;

fn any_project_folders() -> impl Strategy<Value = Vec<String>> {
    btree_set("[a-z][a-z0-9-]{0,10}", 0..4)
        .prop_map(|folders| folders.into_iter().collect())
}

proptest! {
    #[test]
    fn test_build_step_command_property_claude_knows_the_project_folders(
        project_folders in any_project_folders(),
        kind in any_sandbox_kind(),
        agent in prop_oneof![
            Just(AgentKind::ClaudeCode),
            Just(AgentKind::Codex),
            Just(AgentKind::GeminiCli),
        ],
        approval_policy in prop_oneof![
            Just(ApprovalPolicy::NeverAsk),
            Just(ApprovalPolicy::AskBeforeRiskyActions),
        ],
    ) {
        let mounts = WorkspaceMounts {
            project_folders: project_folders.clone(),
            ..task_mounts()
        };
        let step_command = build_step_command(
            &sandbox_of(kind),
            &mounts,
            &AgentChoice::plain(agent),
            approval_policy,
            &no_protected_files(),
            "Fix the build",
            None,
        )
        .map_err(to_case_error)?;
        let command = match step_command {
            StepCommand::PromptInArguments(command) => command,
            StepCommand::PromptOnInput(control) => control.command,
        };

        let mut named_folders = Vec::new();
        for argument in &command.arguments {
            if let Some(folder) = argument.strip_prefix(PROJECT_FOLDER_OPTION) {
                named_folders.push(folder.to_string());
            }
        }
        let expected_folders = if agent == AgentKind::ClaudeCode {
            project_folders
        } else {
            Vec::new()
        };
        prop_assert_eq!(named_folders, expected_folders);
    }
}
