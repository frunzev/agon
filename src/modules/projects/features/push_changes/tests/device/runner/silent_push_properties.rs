use std::future::pending;
use std::time::Duration;

use agon_modules::projects::{
    BranchPusher, GitBranchPusher, PushProblem, finish_push,
};
use proptest::prelude::*;
use tempfile::TempDir;
use tokio::runtime::Runtime;

use crate::push_changes::device::runner::branch_fetching_properties::{
    create_repository_of, has_ended,
};
use crate::support::runner::git_support::{commit_empty, describe_own_clone};
use crate::support::runner::silent_git_server::SilentGitServer;
use crate::support::runner::support::{TestResult, to_case_error};

const SILENT_CASES: u32 = 2;
const NO_SHRINKING: u32 = 0;
const SECONDS_PER_MINUTE: u64 = 60;
const SHORT_LIMIT: Duration = Duration::from_millis(500);
const PATIENCE: Duration = Duration::from_secs(60);

fn prepare_silent_push() -> TestResult<(SilentGitServer, TempDir, Runtime)> {
    let server = SilentGitServer::start()?;
    let repository = create_repository_of(&server)?;
    commit_empty(repository.path(), "Waits for the server")?;
    Ok((server, repository, Runtime::new()?))
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: SILENT_CASES,
        max_shrink_iters: NO_SHRINKING,
        ..ProptestConfig::default()
    })]

    #[test]
    fn test_finish_push_property_a_stop_ends_a_silent_push(
        branch in "task/[a-z]{1,20}",
    ) {
        let (mut server, repository, runtime) =
            prepare_silent_push().map_err(to_case_error)?;
        let worktree = describe_own_clone(repository.path());

        let (pushed, is_ended) = runtime.block_on(async {
            let stopped = async {
                server.accepted.recv().await;
            };
            let pushing =
                GitBranchPusher.push_branch(&worktree, "HEAD", &branch);
            let pushed = finish_push(pushing, PATIENCE, stopped).await;
            (pushed, has_ended(&mut server.ended).await)
        });

        prop_assert!(matches!(pushed, Err(PushProblem::Stopped)));
        prop_assert!(is_ended, "git still waits for the server");
    }

    #[test]
    fn test_finish_push_property_the_limit_ends_a_silent_push(
        branch in "task/[a-z]{1,20}",
    ) {
        let (mut server, repository, runtime) =
            prepare_silent_push().map_err(to_case_error)?;
        let worktree = describe_own_clone(repository.path());

        let (pushed, is_left_waiting) = runtime.block_on(async {
            let pushing =
                GitBranchPusher.push_branch(&worktree, "HEAD", &branch);
            let pushed = finish_push(pushing, SHORT_LIMIT, pending()).await;
            let has_connected = server.accepted.try_recv().is_ok();
            let is_left_waiting =
                has_connected && !has_ended(&mut server.ended).await;
            (pushed, is_left_waiting)
        });

        let is_too_slow = matches!(
            pushed,
            Err(PushProblem::TooSlow(limit)) if limit == SHORT_LIMIT
        );
        prop_assert!(is_too_slow, "{:?}", pushed);
        prop_assert!(!is_left_waiting, "git still waits for the server");
    }

    #[test]
    fn test_push_branch_property_the_end_of_the_app_ends_a_silent_push(
        branch in "task/[a-z]{1,20}",
    ) {
        let (mut server, repository, app) =
            prepare_silent_push().map_err(to_case_error)?;
        let worktree = describe_own_clone(repository.path());
        app.spawn(async move {
            GitBranchPusher.push_branch(&worktree, "HEAD", &branch).await
        });
        app.block_on(server.accepted.recv());

        drop(app);

        let runtime = Runtime::new().map_err(to_case_error)?;
        let is_ended = runtime.block_on(has_ended(&mut server.ended));
        prop_assert!(is_ended, "git still waits for the server");
    }
}

proptest! {
    #[test]
    fn test_finish_push_property_a_slow_push_says_where_its_commits_are(
        minutes in 1_u64..=600,
    ) {
        let limit = Duration::from_secs(minutes * SECONDS_PER_MINUTE);

        let told = PushProblem::TooSlow(limit).to_string();

        let expected_limit = format!("longer than {minutes} minutes");
        prop_assert!(told.contains(&expected_limit), "{}", told);
        let expected_place = "its commits stay in the folder of this task";
        prop_assert!(told.contains(expected_place), "{}", told);
    }
}
