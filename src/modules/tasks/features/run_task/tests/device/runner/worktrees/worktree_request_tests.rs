use std::path::PathBuf;

use agon_modules::projects::AgentAccess;
use agon_modules::tasks::{
    CloneSource, Schedule, Task, TimeOfDay, WorktreeLifetime, WorktreeRoots,
    describe_worktree_request,
};
use chrono::Weekday;
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;

use crate::support::runner::assignments::{assignment_for, claude_task};
use crate::support::runner::git_support::repository_at;
use crate::support::runner::support::to_case_error;

fn any_schedule() -> impl Strategy<Value = Schedule> {
    let at = TimeOfDay { hour: 2, minute: 0 };
    prop_oneof![
        Just(Schedule::Hour { minute: 15 }),
        Just(Schedule::every_day(at)),
        Just(Schedule::every_week(Weekday::Mon, at)),
    ]
}

proptest! {
    #[test]
    fn test_describe_worktree_request_property_gives_jobs_a_run_folder(
        schedule in option::of(any_schedule()),
        run_number in 1_u32..1000,
        title in "[a-zA-Z ]{1,30}",
        earlier_branch in option::of("task/[a-z0-9-]{1,30}"),
        origins in vec("/origins/[a-z]{1,8}", 0..3),
        template in "file:///[a-z]{1,8}/\\{address\\}(\\.git)?",
    ) {
        let repositories: Vec<_> = origins
            .iter()
            .map(|origin| {
                repository_at(&PathBuf::from(origin), AgentAccess::ReadOnly)
            })
            .collect();
        let is_job = schedule.is_some();
        let task = Task {
            schedule,
            ..claude_task(7, &title)
        };
        let mut assignment = assignment_for(task, None, repositories, 7)
            .map_err(to_case_error)?;
        assignment.run.number = run_number;
        assignment.run.worktree_branch.clone_from(&earlier_branch);
        let roots = WorktreeRoots {
            cache_root: PathBuf::from("/runner/cache"),
            worktrees_root: PathBuf::from("/runner/worktrees"),
        };

        let clone_source = CloneSource::from_template(&template)
            .map_err(to_case_error)?;

        let request =
            describe_worktree_request(&assignment, &roots, &clone_source);

        let expected_lifetime = if is_job {
            WorktreeLifetime::PerJobRun { run_number }
        } else {
            WorktreeLifetime::PerTask
        };
        prop_assert_eq!(request.lifetime, expected_lifetime);
        prop_assert_eq!(request.task_id, assignment.task.id);
        prop_assert_eq!(&request.task_title, &title);
        prop_assert_eq!(request.earlier_branch, earlier_branch);
        let project_repositories = assignment
            .project
            .as_ref()
            .map(|project| project.repositories.clone());
        prop_assert_eq!(Some(request.repositories), project_repositories);
        prop_assert_eq!(&request.cache_root, &roots.cache_root);
        prop_assert_eq!(&request.worktrees_root, &roots.worktrees_root);
        prop_assert_eq!(&request.clone_source, &clone_source);
    }
}
