use agon_modules::tasks::{
    AgentQuestion, RepositoryPatch, RunEvent, RunFailure, StepStatus,
};
use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use proptest::prelude::*;

use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::follow_up_fixtures::{
    change_step_status, send_person_message,
};
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, post_events, start_claimed_run,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const MADE_UP_CASES: u32 = 4;
const ENDING_PATTERN: &str = "[a-z]{1,12}";
const WORDS_PATTERN: &str = "[a-z][a-z ]{0,20}";
const PATCHED_REPOSITORY: &str = "github.com/acme/app";

fn list_events_of(
    step_name: &str,
    words: &str,
    at: DateTime<Utc>,
) -> Vec<RunEvent> {
    let step_name = step_name.to_owned();
    let words = words.to_owned();
    vec![
        RunEvent::StepStatusChanged {
            step_name: step_name.clone(),
            status: StepStatus::Done,
        },
        RunEvent::SessionStarted {
            session: words.clone(),
            step_name: Some(step_name.clone()),
        },
        RunEvent::MessagesRead {
            count: 1,
            step_name: Some(step_name.clone()),
        },
        RunEvent::SlashCommandsListed {
            step_name: step_name.clone(),
            commands: vec![words.clone()],
        },
        RunEvent::QuestionAsked {
            step_name: step_name.clone(),
            question: AgentQuestion {
                text: words.clone(),
                choices: Vec::new(),
                asked_at: at,
            },
        },
        RunEvent::Failed {
            failure: RunFailure {
                step_name: step_name.clone(),
                runner: None,
                reason: words.clone(),
                retry_runs_on_same_runner: true,
            },
        },
        RunEvent::StepResultRecorded {
            step_name: step_name.clone(),
            result: words.clone(),
            outcome: None,
        },
        RunEvent::UnfinishedWorkSaved {
            step_name,
            changes: vec![RepositoryPatch {
                address: PATCHED_REPOSITORY.to_owned(),
                patch: words,
                saved_by: None,
            }],
        },
    ]
}

async fn start_talking_run(test: &TestServer, session: &str) -> ClaimedRun {
    let claimed = start_claimed_run(test).await;
    change_step_status(test, &claimed, StepStatus::Running).await;
    let talking = RunEvent::SessionStarted {
        session: session.to_owned(),
        step_name: None,
    };
    let (status, _run) =
        post_events(test, &claimed.holder, &claimed.run, vec![talking]).await;
    assert_eq!(status, StatusCode::OK);
    send_person_message(test, &claimed.account.owner, &claimed.run, 0).await;
    claimed
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(MADE_UP_CASES))]

    #[test]
    fn test_require_held_step_property_a_made_up_step_changes_nothing(
        ending in ENDING_PATTERN,
        words in WORDS_PATTERN,
    ) {
        let test = TestServer::start();
        let (answers, before, after) = block_on(async {
            let claimed = start_talking_run(&test, &words).await;
            let run = &claimed.run;
            let near_name = format!("{}{ending}", run.steps[0].name);
            let before = read_state(&test).runs[&run.id].clone();
            let mut answers = Vec::new();
            for made_up_name in [&ending, &near_name] {
                let events = list_events_of(made_up_name, &words, test.now());
                for event in events {
                    let holder = &claimed.holder;
                    let (status, _run) =
                        post_events(&test, holder, run, vec![event]).await;
                    answers.push(status);
                }
            }
            let after = read_state(&test).runs[&run.id].clone();
            (answers, before, after)
        });

        let are_all_refused = answers
            .iter()
            .all(|status| *status == StatusCode::FORBIDDEN);
        prop_assert!(are_all_refused, "{:?}", answers);
        prop_assert_eq!(after, before);
    }
}
