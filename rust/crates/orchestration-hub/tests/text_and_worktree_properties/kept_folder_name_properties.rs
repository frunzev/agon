use orchestration_hub::slugs::slugify;
use orchestration_hub::worktree_plan::WorktreeRequest;
use proptest::prelude::*;

use crate::worktree_support::{
    any_hostile_title, any_lifetime, any_task_id, plan_or_fail, request_for,
};

const TITLE: &str = "Fix login";

fn any_foreign_branch() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<String>(),
        "task/[a-z-]{0,12}",
        "task/[a-z]{1,8}-[0-9a-f]{32}(-run-[0-9]{1,3})?",
        "(refs/heads/)?[a-z]{1,8}/[a-z]{1,8}-[0-9a-f]{32}",
    ]
}

proptest! {
    #[test]
    fn test_name_task_folder_property_a_new_title_keeps_the_folder(
        task_id in any_task_id(),
        first_title in any_hostile_title(),
        new_title in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        let first_request =
            request_for(task_id, &first_title, lifetime, Vec::new());
        let first_plan = plan_or_fail(&first_request)?;
        let renamed_request = WorktreeRequest {
            earlier_branch: Some(first_plan.branch.clone()),
            ..request_for(task_id, &new_title, lifetime, Vec::new())
        };

        let renamed_plan = plan_or_fail(&renamed_request)?;

        prop_assert_eq!(renamed_plan, first_plan);
    }

    #[test]
    fn test_read_earlier_slug_property_foreign_branches_change_nothing(
        task_id in any_task_id(),
        title in any_hostile_title(),
        lifetime in any_lifetime(),
        foreign_branch in any_foreign_branch(),
    ) {
        let request = request_for(task_id, &title, lifetime, Vec::new());
        let own_plan = plan_or_fail(&request)?;
        let misled_request = WorktreeRequest {
            earlier_branch: Some(foreign_branch),
            ..request
        };

        prop_assert_eq!(plan_or_fail(&misled_request)?, own_plan);
    }

    #[test]
    fn test_read_earlier_slug_property_only_plain_names_are_kept(
        task_id in any_task_id(),
        hostile_name in any_hostile_title(),
        lifetime in any_lifetime(),
    ) {
        prop_assume!(slugify(&hostile_name) != hostile_name);
        let request = request_for(task_id, TITLE, lifetime, Vec::new());
        let own_plan = plan_or_fail(&request)?;
        let hostile_branch =
            own_plan.branch.replacen(&slugify(TITLE), &hostile_name, 1);
        let misled_request = WorktreeRequest {
            earlier_branch: Some(hostile_branch),
            ..request
        };

        prop_assert_eq!(plan_or_fail(&misled_request)?, own_plan);
    }
}
