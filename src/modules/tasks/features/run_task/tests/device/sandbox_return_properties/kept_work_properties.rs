use agon_modules::tasks::{RepositoryPatch, RunOutcome};
use agon_shared::ids::DeviceId;
use proptest::prelude::*;

use super::return_desk::{
    HIDDEN_NAME, OPEN_FILE, OPEN_TEXT, ReturnDesk, StepEnd,
};
use crate::support::runner::event_queries::log_texts;
use crate::support::runner::support::{TestResult, to_case_error};

const KEPT_WORK_CASES: u32 = 4;
const LOST_RUNNER: &str = "office-pc";
const SHOW_KEPT_WORK: &str = "cat ../*.patch";
const KEPT_NOTE: &str = "could not be joined";

fn describe_lost_work(text: &str, secret: Option<&str>) -> String {
    let change = format!(
        "diff --git a/{OPEN_FILE} b/{OPEN_FILE}\n--- a/{OPEN_FILE}\n\
         +++ b/{OPEN_FILE}\n@@ -1 +1 @@\n-{OPEN_TEXT}+{text}\n"
    );
    let added_secret = secret.map(|secret| {
        format!(
            "diff --git a/{HIDDEN_NAME} b/{HIDDEN_NAME}\n\
             new file mode 100644\n--- /dev/null\n+++ b/{HIDDEN_NAME}\n\
             @@ -0,0 +1 @@\n+{secret}\n"
        )
    });
    change + &added_secret.unwrap_or_default()
}

fn go_on_beside_lost_work(
    own_text: &str,
    patch: String,
) -> TestResult<StepEnd> {
    let mut desk = ReturnDesk::new(&[(OPEN_FILE, OPEN_TEXT)])?;
    desk.run_step(&format!("echo {own_text} > {OPEN_FILE}"))?;
    desk.write(OPEN_FILE, own_text)?;
    let assignment = &mut desk.agent.scenario.assignment;
    let project = assignment.project.as_ref().ok_or("no project")?;
    assignment.unfinished_work = vec![RepositoryPatch {
        address: project.repositories[0].address.clone(),
        patch,
        saved_by: Some(DeviceId(LOST_RUNNER.to_owned())),
    }];
    desk.run_step(SHOW_KEPT_WORK)
}

fn tells_of_kept_work(end: &StepEnd) -> bool {
    let notes = log_texts(&end.events);
    notes.iter().any(|note| note.contains(KEPT_NOTE))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(KEPT_WORK_CASES))]

    #[test]
    fn test_hand_over_kept_patches_property_only_open_work_enters_the_sandbox(
        own_text in "own[a-z]{1,8}",
        lost_text in "lost[a-z]{1,8}",
        secret in prop::option::of("secret[a-z]{4,8}"),
    ) {
        let patch = describe_lost_work(&lost_text, secret.as_deref());

        let end = go_on_beside_lost_work(&own_text, patch)
            .map_err(to_case_error)?;

        prop_assert_eq!(end.outcome, RunOutcome::Finished);
        prop_assert!(tells_of_kept_work(&end), "{}", end.describe());
        let is_handed_over = end.output.contains(&lost_text);
        prop_assert_eq!(
            is_handed_over,
            secret.is_none(),
            "{}",
            end.describe()
        );
        if let Some(secret) = secret {
            prop_assert!(!end.output.contains(&secret));
        }
    }
}
