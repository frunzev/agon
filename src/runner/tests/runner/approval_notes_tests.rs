use chrono::DateTime;
use orchestration_api::work::RunEvent;
use orchestration_core::approval::ApprovalPolicy;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::local_folders::{LocalFolder, render_local_address};
use orchestration_core::run::StepStatus;
use orchestration_runner::approval_notes::{
    describe_automatic_push, describe_denied_push, describe_left_commits,
    describe_push, describe_step_start, note_in_log,
};
use proptest::prelude::*;

const BRANCH_PATTERN: &str = "task/[a-z-]{1,20}";
const ADDRESS_PATTERN: &str = "https://github\\.com/[a-z]{1,9}/[a-z]{1,9}";
const NAME_PATTERN: &str = "[a-z]{1,9}";
const MAXIMUM_COMMITS: usize = 500;

fn any_policy() -> impl Strategy<Value = ApprovalPolicy> {
    prop_oneof![
        Just(ApprovalPolicy::AskBeforeRiskyActions),
        Just(ApprovalPolicy::NeverAsk),
    ]
}

fn render_folder_address(
    device: String,
    name: &str,
) -> Result<String, TestCaseError> {
    let folder = LocalFolder {
        device_id: DeviceId(device),
        path: format!("/projects/{name}"),
    };
    render_local_address(&folder)
        .map_err(|problem| TestCaseError::fail(problem.to_string()))
}

fn count_log_lines(events: &[RunEvent]) -> usize {
    let mut log_line_count = 0;
    for event in events {
        if matches!(event, RunEvent::LogAppended { .. }) {
            log_line_count += 1;
        }
    }
    log_line_count
}

proptest! {
    #[test]
    fn test_describe_push_property_names_the_count_branch_and_address(
        commit_count in 0..MAXIMUM_COMMITS,
        branch in BRANCH_PATTERN,
        address in ADDRESS_PATTERN,
    ) {
        let text = describe_push(commit_count, &branch, &address);

        let noun = if commit_count == 1 { "commit" } else { "commits" };
        let expected =
            format!("Pushed {commit_count} {noun} to {branch} in {address}");
        prop_assert_eq!(text, expected);
    }

    #[test]
    fn test_describe_push_property_a_folder_reads_as_its_name(
        branch in BRANCH_PATTERN,
        device in "[0-9a-f]{32}",
        name in NAME_PATTERN,
    ) {
        let address = render_folder_address(device, &name)?;

        let text = describe_push(2, &branch, &address);

        let expected = format!("Pushed 2 commits to {branch} in {name}");
        prop_assert_eq!(text, expected);
    }

    #[test]
    fn test_describe_left_commits_property_names_the_count_and_branch(
        commit_count in 1..MAXIMUM_COMMITS,
        branch in BRANCH_PATTERN,
        address in ADDRESS_PATTERN,
    ) {
        let text = describe_left_commits(commit_count, &branch, &address);

        let noun = if commit_count == 1 { "commit" } else { "commits" };
        let expected = format!(
            "Left for the next push: {commit_count} {noun} on {branch} in \
             {address}"
        );
        prop_assert_eq!(text, expected);
    }

    #[test]
    fn test_describe_denied_push_property_a_folder_reads_as_its_name(
        branch in BRANCH_PATTERN,
        device in "[0-9a-f]{32}",
        name in NAME_PATTERN,
    ) {
        let address = render_folder_address(device, &name)?;

        let text = describe_denied_push(&branch, &address);

        let expected = format!(
            "You denied the push to {branch} in {name}, so nothing was \
             pushed."
        );
        prop_assert_eq!(text, expected);
    }

    #[test]
    fn test_describe_automatic_push_property_marks_the_push_as_auto(
        commit_count in 0..MAXIMUM_COMMITS,
        branch in BRANCH_PATTERN,
        address in ADDRESS_PATTERN,
    ) {
        let text = describe_automatic_push(commit_count, &branch, &address);

        let push = describe_push(commit_count, &branch, &address);
        let expected = format!("{push} (auto)");
        prop_assert_eq!(text, expected);
    }

    #[test]
    fn test_describe_step_start_property_notes_auto_tools_only_on_auto(
        step_name in "[a-z-]{1,20}",
        approval_policy in any_policy(),
    ) {
        let events = describe_step_start(
            &step_name,
            approval_policy,
            DateTime::UNIX_EPOCH,
        );

        let running = RunEvent::StepStatusChanged {
            step_name: step_name.clone(),
            status: StepStatus::Running,
        };
        let is_auto = approval_policy == ApprovalPolicy::NeverAsk;
        prop_assert_eq!(events.first(), Some(&running));
        prop_assert_eq!(count_log_lines(&events), usize::from(is_auto));
    }

    #[test]
    fn test_note_in_log_property_keeps_the_step_and_text(
        step_name in "[a-z-]{1,20}",
        text in "[A-Za-z ,()]{1,60}",
    ) {
        let event = note_in_log(&step_name, &text, DateTime::UNIX_EPOCH);

        let RunEvent::LogAppended { line } = event else {
            return Err(TestCaseError::fail("not a log line"));
        };
        prop_assert_eq!(line.step_name, step_name);
        prop_assert_eq!(line.text, text);
        prop_assert!(!line.is_error);
    }
}
