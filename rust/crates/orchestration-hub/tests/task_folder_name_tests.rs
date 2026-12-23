mod worktree_requests;
mod worktree_support;

use orchestration_hub::branch_names::TASK_BRANCH_PREFIX;
use orchestration_hub::task_folder_names::read_task_id;
use proptest::prelude::*;
use worktree_requests::any_worktree_request;
use worktree_support::plan_or_fail;

proptest! {
    #[test]
    fn test_read_task_id_property_reads_back_every_planned_folder(
        request in any_worktree_request(),
    ) {
        let plan = plan_or_fail(&request)?;
        let task_id = request.task_id;
        let folder_name = plan
            .task_folder
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_owned();
        let branch_folder_name = plan
            .branch
            .strip_prefix(TASK_BRANCH_PREFIX)
            .unwrap_or_default()
            .to_owned();

        prop_assert_eq!(read_task_id(&folder_name), Some(task_id));
        prop_assert_eq!(read_task_id(&branch_folder_name), Some(task_id));
    }

    #[test]
    fn test_read_task_id_property_never_panics_on_any_name(
        folder_name in any::<String>(),
    ) {
        let task_id = read_task_id(&folder_name);

        if let Some(task_id) = task_id {
            let identifier = task_id.0.simple().to_string();
            prop_assert!(folder_name.contains(&identifier));
        }
    }

    #[test]
    fn test_read_task_id_property_ignores_names_without_a_task_id(
        folder_name in "[a-z-]{0,40}",
    ) {
        prop_assert_eq!(read_task_id(&folder_name), None);
    }
}
