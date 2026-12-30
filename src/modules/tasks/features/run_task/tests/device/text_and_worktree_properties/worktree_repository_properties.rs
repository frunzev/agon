use std::collections::BTreeSet;
use std::path::Path;

use agon_modules::tasks::WorktreeLifetime;
use agon_shared::texts::slugify;
use proptest::prelude::*;

use crate::run_task::device::text_and_worktree_properties::adding_commands::{
    add_kept_branch, add_new_branch,
};
use crate::support::worktree_support::{
    any_canonical_address, any_hostile_title, any_lifetime, any_task_id,
    plan_or_fail, repository_at, request_for,
};

fn folder_name_of(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default();
    name.to_string_lossy().into_owned()
}

fn name_of_address(address: &str) -> String {
    slugify(address.rsplit('/').next().unwrap_or_default())
}

proptest! {
    #[test]
    fn test_plan_repository_property_repositories_keep_their_order(
        task_id in any_task_id(),
        addresses in proptest::collection::vec(any_canonical_address(), 1..4),
    ) {
        let names: BTreeSet<String> =
            addresses.iter().map(|address| name_of_address(address)).collect();
        prop_assume!(names.len() == addresses.len() && !names.contains(""));
        let repositories = addresses
            .iter()
            .map(|address| repository_at(address))
            .collect();

        let plan = plan_or_fail(&request_for(
            task_id,
            "Fix",
            WorktreeLifetime::PerTask,
            repositories,
        ))?;

        let planned_names: Vec<String> = plan
            .repositories
            .iter()
            .map(|planned| folder_name_of(&planned.worktree))
            .collect();
        let expected_names: Vec<String> =
            addresses.iter().map(|address| name_of_address(address)).collect();
        prop_assert_eq!(planned_names, expected_names);
    }

    #[test]
    fn test_plan_repository_property_commands_share_the_cached_clone(
        task_id in any_task_id(),
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        address in any_canonical_address(),
    ) {
        let plan = plan_or_fail(&request_for(
            task_id,
            &title,
            lifetime,
            vec![repository_at(&address)],
        ))?;
        let planned = &plan.repositories[0];

        let working_commands = [
            &planned.fetch_command,
            &add_new_branch(&plan),
            &add_kept_branch(&plan),
        ];
        for command in working_commands {
            prop_assert_eq!(
                command.working_directory.as_ref(),
                Some(&planned.cached_clone)
            );
        }
    }

    #[test]
    fn test_plan_repository_property_default_branch_reaches_only_the_start(
        task_id in any_task_id(),
        address in any_canonical_address(),
        default_branch in "zz[a-z]{4,8}",
    ) {
        let mut repository = repository_at(&address);
        repository.default_branch = default_branch.clone();

        let plan = plan_or_fail(&request_for(
            task_id,
            "Fix",
            WorktreeLifetime::PerTask,
            vec![repository],
        ))?;

        let planned = &plan.repositories[0];
        let starting_point = format!("origin/{default_branch}");
        let command = add_new_branch(&plan);
        prop_assert_eq!(command.arguments.last(), Some(&starting_point));
        prop_assert!(!planned.clone_url.contains(&default_branch));
        let other_commands =
            [&planned.fetch_command, &add_kept_branch(&plan)];
        for command in other_commands {
            let mentions = command
                .arguments
                .iter()
                .any(|argument| argument.contains(&default_branch));
            prop_assert!(!mentions, "{:?}", command.arguments);
        }
    }
}
