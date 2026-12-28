use std::path::PathBuf;

use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::worktree_commands::{
    clone_command, move_worktree_command,
};
use orchestration_hub::worktree_plan::{WorktreePlan, WorktreeRequest};
use proptest::prelude::*;

use crate::text_and_worktree_properties::adding_commands::{
    add_kept_branch, add_new_branch,
};
use crate::worktree_requests::any_worktree_request;
use crate::worktree_support::plan_or_fail;

const TERMINAL_PROMPT_VARIABLE: &str = "GIT_TERMINAL_PROMPT";
const GIT_FOLDER_VARIABLES: [&str; 2] = ["GIT_DIR", "GIT_COMMON_DIR"];

fn any_hostile_root() -> impl Strategy<Value = PathBuf> {
    proptest::collection::vec("[a-zA-Z0-9 '\"$`;&|*?é中-]{1,10}", 1..4)
        .prop_map(|folders| PathBuf::from(format!("/{}", folders.join("/"))))
        .prop_filter("names are never dots", |root| {
            root.to_str().is_some_and(|text| {
                !text.contains("/./") && !text.contains("/../")
            })
        })
}

fn every_command(plan: &WorktreePlan) -> [CommandSpecification; 5] {
    let planned = &plan.repositories[0];
    [
        clone_command(&planned.clone_url, &planned.cached_clone),
        planned.fetch_command.clone(),
        add_new_branch(plan),
        add_kept_branch(plan),
        move_worktree_command(
            &planned.cached_clone,
            &planned.unfinished_worktrees,
            &planned.worktree,
        ),
    ]
}

fn any_request_with_hostile_roots() -> impl Strategy<Value = WorktreeRequest> {
    (
        any_worktree_request(),
        any_hostile_root(),
        any_hostile_root(),
    )
        .prop_map(|(request, cache_root, worktrees_root)| {
            WorktreeRequest {
                cache_root,
                worktrees_root,
                ..request
            }
        })
}

proptest! {
    #[test]
    fn test_git_command_property_every_command_runs_git_without_prompts(
        request in any_worktree_request(),
    ) {
        let plan = plan_or_fail(&request)?;

        for command in every_command(&plan) {
            prop_assert_eq!(&command.program, "git");
            let prompt = command.environment.get(TERMINAL_PROMPT_VARIABLE);
            prop_assert_eq!(prompt.map(String::as_str), Some("0"));
        }
    }

    #[test]
    fn test_git_command_property_git_never_searches_for_the_clone(
        request in any_request_with_hostile_roots(),
    ) {
        let plan = plan_or_fail(&request)?;

        for command in every_command(&plan) {
            let expected = command
                .working_directory
                .as_ref()
                .map(|directory| directory.join(".git"));
            for variable in GIT_FOLDER_VARIABLES {
                let named =
                    command.environment.get(variable).map(PathBuf::from);
                prop_assert_eq!(&named, &expected);
            }
        }
    }

    #[test]
    fn test_git_command_property_arguments_are_never_quoted(
        request in any_request_with_hostile_roots(),
    ) {
        let plan = plan_or_fail(&request)?;
        let planned = &plan.repositories[0];

        let cloning = clone_command(&planned.clone_url, &planned.cached_clone);
        let clone_destination = cloning.arguments.last().map(PathBuf::from);
        let worktree_argument =
            PathBuf::from(&add_new_branch(&plan).arguments[5]);
        prop_assert_eq!(clone_destination, Some(planned.cached_clone.clone()));
        prop_assert_eq!(worktree_argument, planned.worktree.clone());
    }
}
