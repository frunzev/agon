mod git_branch_check;
mod worktree_requests;
mod worktree_support;

use std::collections::BTreeMap;
use std::path::Path;

use git_branch_check::ask_git;
use orchestration_hub::command_specification::CommandSpecification;
use orchestration_hub::worktree_commands::{
    add_worktree_command, clone_command,
};
use orchestration_hub::worktree_plan::{RepositoryWorktreePlan, WorktreePlan};
use proptest::prelude::*;
use worktree_requests::any_worktree_request;
use worktree_support::{
    CACHE_ROOT, WORKTREES_ROOT, any_hostile_title, any_lifetime, any_task_id,
    plan_or_fail, request_for,
};

const GIT_FOLDER_VARIABLES: [&str; 2] = ["GIT_DIR", "GIT_COMMON_DIR"];
const GUARDED_ENVIRONMENT: [(&str, &str); 24] = [
    ("GIT_TERMINAL_PROMPT", "0"),
    ("GIT_ASKPASS", ""),
    ("SSH_ASKPASS", "false"),
    ("SSH_ASKPASS_REQUIRE", "force"),
    ("GCM_INTERACTIVE", "0"),
    ("GIT_NO_REPLACE_OBJECTS", "1"),
    ("GIT_GRAFT_FILE", "/dev/null/none"),
    ("GIT_CONFIG_COUNT", "8"),
    ("GIT_CONFIG_KEY_0", "core.fsmonitor"),
    ("GIT_CONFIG_VALUE_0", "false"),
    ("GIT_CONFIG_KEY_1", "submodule.recurse"),
    ("GIT_CONFIG_VALUE_1", "false"),
    ("GIT_CONFIG_KEY_2", "fetch.recurseSubmodules"),
    ("GIT_CONFIG_VALUE_2", "false"),
    ("GIT_CONFIG_KEY_3", "push.recurseSubmodules"),
    ("GIT_CONFIG_VALUE_3", "no"),
    ("GIT_CONFIG_KEY_4", "push.followTags"),
    ("GIT_CONFIG_VALUE_4", "false"),
    ("GIT_CONFIG_KEY_5", "maintenance.auto"),
    ("GIT_CONFIG_VALUE_5", "false"),
    ("GIT_CONFIG_KEY_6", "core.commitGraph"),
    ("GIT_CONFIG_VALUE_6", "false"),
    ("GIT_CONFIG_KEY_7", "core.hooksPath"),
    ("GIT_CONFIG_VALUE_7", "/dev/null"),
];

fn any_default_branch() -> impl Strategy<Value = String> {
    "[a-z]{1,8}(/[a-z0-9]{1,8}){0,2}"
}

fn git_command(
    working_directory: Option<&Path>,
    arguments: &[&str],
) -> CommandSpecification {
    let mut environment = BTreeMap::new();
    for (name, setting) in GUARDED_ENVIRONMENT {
        environment.insert(name.to_string(), setting.to_string());
    }
    if let Some(cached_clone) = working_directory {
        let git_folder = cached_clone.join(".git").display().to_string();
        for name in GIT_FOLDER_VARIABLES {
            environment.insert(name.to_string(), git_folder.clone());
        }
    }
    CommandSpecification {
        program: "git".to_string(),
        arguments: arguments.iter().map(ToString::to_string).collect(),
        environment,
        working_directory: working_directory.map(Path::to_path_buf),
    }
}

fn displayed(path: &Path) -> String {
    path.display().to_string()
}

fn first_repository(
    plan: &WorktreePlan,
) -> Result<RepositoryWorktreePlan, TestCaseError> {
    plan.repositories
        .first()
        .cloned()
        .ok_or_else(|| TestCaseError::fail("the plan has no repository"))
}

proptest! {
    #[test]
    fn test_plan_worktree_property_git_commands_are_exact(
        request in any_worktree_request(),
        default_branch in any_default_branch(),
    ) {
        let mut request = request;
        request.repositories[0].default_branch.clone_from(&default_branch);

        let plan = plan_or_fail(&request)?;
        let planned = first_repository(&plan)?;

        let cached_clone = planned.cached_clone.as_path();
        prop_assert!(cached_clone.starts_with(CACHE_ROOT));
        prop_assert!(planned.worktree.starts_with(WORKTREES_ROOT));
        let adding = add_worktree_command(
            cached_clone,
            &plan.branch,
            &planned.worktree,
            &planned.default_branch,
        );
        let worktree = displayed(&planned.worktree);
        let origin_branch = format!("origin/{default_branch}");
        let address = &request.repositories[0].address;
        let clone_url = format!("https://{address}.git");
        let clone_arguments = [
            "clone",
            "--no-checkout",
            "--",
            &clone_url,
            &displayed(cached_clone),
        ];
        let add_arguments = [
            "worktree",
            "add",
            "--no-track",
            "-b",
            &plan.branch,
            &worktree,
            &origin_branch,
        ];
        prop_assert_eq!(
            &clone_command(&planned.clone_url, cached_clone),
            &git_command(None, &clone_arguments),
        );
        prop_assert_eq!(
            &planned.fetch_command,
            &git_command(Some(cached_clone), &["fetch", "--prune", "origin"]),
        );
        prop_assert_eq!(
            &adding,
            &git_command(Some(cached_clone), &add_arguments),
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(6))]

    #[test]
    fn test_plan_worktree_property_branch_names_pass_git_check(
        task_id in any_task_id(),
        title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let request = request_for(task_id, &title, lifetime, vec![]);
        let plan = plan_or_fail(&request)?;

        let accepted = ask_git(&plan.branch)?;

        prop_assert!(accepted);
    }
}
