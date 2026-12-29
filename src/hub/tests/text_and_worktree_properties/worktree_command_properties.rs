use std::path::PathBuf;

use orchestration_hub::cached_clones::cached_clone_folder;
use orchestration_hub::clone_source::{ADDRESS_PLACEHOLDER, CloneSource};
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::worktree_commands::{
    clone_command, fetch_server_commits_command, fetch_task_branch_command,
    list_server_branches_command,
};
use orchestration_hub::worktree_plan::{
    RepositoryWorktreePlan, WorktreeLifetime, WorktreeRequest,
};
use proptest::prelude::*;

use crate::text_and_worktree_properties::adding_commands::add_new_branch;
use crate::worktree_requests::{any_request_titled, any_worktree_request};
use crate::worktree_support::{
    CACHE_ROOT, any_canonical_address, any_hostile_title, any_lifetime,
    any_task_id, plan_or_fail, repository_at, request_for,
};

const TERMINAL_PROMPT_VARIABLE: &str = "GIT_TERMINAL_PROMPT";
const SWITCHED_OFF: &str = "0";

fn displayed(path: &std::path::Path) -> String {
    path.display().to_string()
}

fn plan_one(
    request: &WorktreeRequest,
) -> Result<RepositoryWorktreePlan, TestCaseError> {
    let plan = plan_or_fail(request)?;
    plan.repositories
        .first()
        .cloned()
        .ok_or_else(|| TestCaseError::fail("the plan has no repository"))
}

fn any_option_like_template() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(format!("--upload-pack=touch{ADDRESS_PLACEHOLDER}")),
        Just(format!("-u{ADDRESS_PLACEHOLDER}")),
        Just(format!("--config=a.b={ADDRESS_PLACEHOLDER}")),
        Just(format!("https://{ADDRESS_PLACEHOLDER}.git")),
    ]
}

fn prompt_is_off(command: &CommandSpecification) -> bool {
    let prompt = command.environment.get(TERMINAL_PROMPT_VARIABLE);
    prompt.map(String::as_str) == Some(SWITCHED_OFF)
}

proptest! {
    #[test]
    fn test_clone_command_property_clones_without_checkout_into_cache(
        request in any_worktree_request(),
    ) {
        let planned = plan_one(&request)?;

        let address = &request.repositories[0].address;
        let cached_clone =
            cached_clone_folder(&PathBuf::from(CACHE_ROOT), address);
        let clone_url = format!("https://{address}.git");
        let expected = vec![
            "clone".to_owned(),
            "--no-checkout".to_owned(),
            "--".to_owned(),
            clone_url,
            displayed(&cached_clone),
        ];
        let cloning = clone_command(&planned.clone_url, &cached_clone);
        prop_assert_eq!(&cloning.arguments, &expected);
        prop_assert_eq!(planned.cached_clone, cached_clone);
    }

    #[test]
    fn test_clone_command_property_runs_anywhere_without_prompts(
        request in any_worktree_request(),
    ) {
        let planned = plan_one(&request)?;

        let cloning = clone_command(&planned.clone_url, &planned.cached_clone);
        prop_assert_eq!(&cloning.program, "git");
        prop_assert_eq!(&cloning.working_directory, &None);
        prop_assert!(prompt_is_off(&cloning));
    }

    #[test]
    fn test_clone_command_property_option_like_urls_stay_repositories(
        task_id in any_task_id(),
        address in any_canonical_address(),
        template in any_option_like_template(),
    ) {
        let clone_source = CloneSource::from_template(&template)
            .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
        let request = WorktreeRequest {
            clone_source,
            ..request_for(
                task_id,
                "Fix",
                WorktreeLifetime::PerTask,
                vec![repository_at(&address)],
            )
        };

        let planned = plan_one(&request)?;

        let cloning = clone_command(&planned.clone_url, &planned.cached_clone);
        let arguments = &cloning.arguments;
        let separator = arguments.iter().position(|argument| argument == "--");
        let clone_url = template.replacen(ADDRESS_PLACEHOLDER, &address, 1);
        let url_position =
            arguments.iter().position(|argument| *argument == clone_url);
        prop_assert_eq!(separator, Some(2));
        prop_assert_eq!(url_position, Some(3));
        prop_assert_eq!(arguments.len(), 5);
    }

    #[test]
    fn test_fetch_command_property_fetches_and_prunes_origin_in_the_clone(
        request in any_worktree_request(),
    ) {
        let planned = plan_one(&request)?;

        let expected = vec![
            "fetch".to_owned(),
            "--prune".to_owned(),
            "origin".to_owned(),
        ];
        prop_assert_eq!(&planned.fetch_command.arguments, &expected);
        prop_assert_eq!(
            planned.fetch_command.working_directory.as_ref(),
            Some(&planned.cached_clone)
        );
        prop_assert!(prompt_is_off(&planned.fetch_command));
    }

    #[test]
    fn test_fetch_command_property_is_the_same_for_every_task(
        (first_task, second_task) in (any_task_id(), any_task_id()),
        (first_title, second_title) in
            (any_hostile_title(), any_hostile_title()),
        (first_lifetime, second_lifetime) in (any_lifetime(), any_lifetime()),
        address in any_canonical_address(),
    ) {
        let first = request_for(
            first_task,
            &first_title,
            first_lifetime,
            vec![repository_at(&address)],
        );
        let second = request_for(
            second_task,
            &second_title,
            second_lifetime,
            vec![repository_at(&address)],
        );

        let first_planned = plan_one(&first)?;
        let second_planned = plan_one(&second)?;

        prop_assert_eq!(
            first_planned.fetch_command,
            second_planned.fetch_command
        );
        prop_assert_eq!(first_planned.clone_url, second_planned.clone_url);
    }

    #[test]
    fn test_fetch_task_branch_command_property_only_adds_its_own_branch(
        request in any_worktree_request(),
    ) {
        let plan = plan_or_fail(&request)?;
        let cached_clone = &plan.repositories[0].cached_clone;

        let fetching = fetch_task_branch_command(cached_clone, &plan.branch);

        let branch = &plan.branch;
        let own_branch =
            format!("+refs/heads/{branch}*:refs/remotes/origin/{branch}*");
        let source_and_branch = ["origin".to_owned(), own_branch];
        prop_assert_eq!(&fetching.arguments[0], "fetch");
        prop_assert!(fetching.arguments.ends_with(&source_and_branch));
        for kept in ["--no-prune", "--no-tags"] {
            prop_assert!(fetching.arguments.contains(&kept.to_owned()));
        }
        prop_assert_eq!(
            fetching.working_directory.as_ref(),
            Some(cached_clone)
        );
        prop_assert!(prompt_is_off(&fetching));
    }

    #[test]
    fn test_fetch_server_commits_command_property_names_no_reference(
        request in any_worktree_request(),
    ) {
        let plan = plan_or_fail(&request)?;
        let cached_clone = &plan.repositories[0].cached_clone;
        let commands = [
            list_server_branches_command(cached_clone),
            fetch_server_commits_command(cached_clone),
        ];

        for command in commands {
            for argument in &command.arguments {
                prop_assert!(!argument.contains("refs/"), "{}", argument);
            }
            prop_assert_eq!(
                command.working_directory.as_ref(),
                Some(cached_clone)
            );
            prop_assert!(prompt_is_off(&command));
        }
    }

    #[test]
    fn test_add_worktree_command_property_branches_off_the_remote_default(
        request in any_worktree_request(),
        default_branch in "[a-z]{1,8}(/[a-z0-9_]{1,8}){0,2}",
    ) {
        let mut request = request;
        request.repositories[0].default_branch.clone_from(&default_branch);
        let plan = plan_or_fail(&request)?;
        let planned = &plan.repositories[0];

        let expected = vec![
            "worktree".to_owned(),
            "add".to_owned(),
            "--no-track".to_owned(),
            "-b".to_owned(),
            plan.branch.clone(),
            displayed(&planned.worktree),
            format!("origin/{default_branch}"),
        ];
        let command = add_new_branch(&plan);
        prop_assert_eq!(&command.arguments, &expected);
        prop_assert_eq!(
            command.working_directory.as_ref(),
            Some(&planned.cached_clone)
        );
    }

    #[test]
    fn test_add_worktree_command_property_no_argument_reads_as_an_option(
        request in any_request_titled(prop_oneof![
            any_hostile_title(),
            Just("--force".to_owned()),
            Just("-b".to_owned()),
        ]),
    ) {
        let command = add_new_branch(&plan_or_fail(&request)?);

        for argument in &command.arguments[4..] {
            prop_assert!(!argument.starts_with('-'), "{}", argument);
        }
    }

    #[test]
    fn test_add_worktree_command_property_worktree_sits_in_the_task_folder(
        request in any_worktree_request(),
    ) {
        let plan = plan_or_fail(&request)?;

        let planned = &plan.repositories[0];
        let command = add_new_branch(&plan);

        prop_assert_eq!(
            &command.arguments[5],
            &displayed(&planned.worktree)
        );
        prop_assert_eq!(
            planned.worktree.parent(),
            Some(plan.task_folder.as_path())
        );
    }
}
