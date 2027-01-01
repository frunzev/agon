use agon_modules::devices::StoredState;
use agon_modules::tasks::{
    ChatAuthor, ChatMessage, LONGEST_LOG, LONGEST_LOG_LINE, LogLine,
    MOST_EVENTS_AT_ONCE, Run, RunEvent,
};
use agon_shared::content::measure_saved;
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::fixtures::SEALED_DETAILS;
use crate::support::server_properties::run_fixtures::{
    ClaimedRun, numbered_log_events, post_events, start_claimed_run,
};
use crate::support::server_properties::saved_state::{
    read_state, restart_after_change,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const CASES: u32 = 4;
const MOST_EVENTS: usize = 12;
const MOST_BEYOND: usize = 20;
const MOST_LONG_LINES: usize = 9;

#[derive(Clone, Copy, Debug)]
enum Report {
    Log,
    Said,
    Read(usize),
    Commands,
    Finished,
}

fn any_report() -> impl Strategy<Value = Report> {
    prop_oneof![
        3 => Just(Report::Log),
        3 => Just(Report::Said),
        1 => (0..MOST_EVENTS).prop_map(Report::Read),
        1 => Just(Report::Commands),
        1 => Just(Report::Finished),
    ]
}

fn write_event(
    test: &TestServer,
    step_name: &str,
    position: usize,
    report: Report,
) -> RunEvent {
    let step_name = step_name.to_owned();
    let words = format!("{SEALED_DETAILS}{position}");
    match report {
        Report::Log => RunEvent::LogAppended {
            line: write_line(test, &step_name, words),
        },
        Report::Said => RunEvent::ChatAppended {
            message: ChatMessage {
                at: test.now(),
                author: ChatAuthor::Agent,
                text: words,
                is_error: false,
                waiting_to_send: false,
                choice: None,
                for_step: None,
                read_at: None,
                proof: None,
            },
        },
        Report::Read(count) => RunEvent::MessagesRead {
            count,
            step_name: Some(step_name),
        },
        Report::Commands => RunEvent::SlashCommandsListed {
            step_name,
            commands: vec![words],
        },
        Report::Finished => RunEvent::Finished,
    }
}

fn write_line(test: &TestServer, step_name: &str, words: String) -> LogLine {
    LogLine {
        at: test.now(),
        step_name: step_name.to_owned(),
        text: words,
        is_error: false,
        tool_call: None,
        tool_output: None,
    }
}

fn claim_run(test: &TestServer) -> (ClaimedRun, StoredState) {
    let claimed = block_on(start_claimed_run(test));
    let state = read_state(test);
    (claimed, state)
}

fn report_in_parts(
    test: &TestServer,
    claimed: &ClaimedRun,
    events: &[RunEvent],
    part_length: usize,
) -> (Vec<StatusCode>, Run) {
    let statuses = block_on(async {
        let mut statuses = Vec::new();
        for part in events.chunks(part_length) {
            let (holder, run) = (&claimed.holder, &claimed.run);
            let (status, _run) =
                post_events(test, holder, run, part.to_vec()).await;
            statuses.push(status);
        }
        statuses
    });
    let run = read_state(test).runs[&claimed.run.id].run.clone();
    (statuses, run)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_apply_run_event_property_parts_give_the_same_run_as_the_whole(
        reports in vec(any_report(), 1..MOST_EVENTS),
        part_length in 1..MOST_EVENTS,
    ) {
        let test = TestServer::start();
        let (claimed, before) = claim_run(&test);
        let step_name = claimed.run.steps[0].name.clone();
        let mut events = Vec::new();
        for (position, report) in reports.iter().enumerate() {
            events.push(write_event(&test, &step_name, position, *report));
            if matches!(report, Report::Finished) {
                break;
            }
        }

        let (whole_statuses, whole) =
            report_in_parts(&test, &claimed, &events, events.len());
        let test = restart_after_change(&test, |state| *state = before);
        let (part_statuses, parts) =
            report_in_parts(&test, &claimed, &events, part_length);

        for status in whole_statuses.iter().chain(&part_statuses) {
            prop_assert_eq!(*status, StatusCode::OK);
        }
        prop_assert_eq!(whole, parts);
    }

    #[test]
    fn test_record_run_events_property_too_many_events_change_nothing(
        beyond_count in 1..MOST_BEYOND,
    ) {
        let test = TestServer::start();
        let (claimed, before) = claim_run(&test);
        let step_name = &claimed.run.steps[0].name;
        let count = MOST_EVENTS_AT_ONCE + beyond_count;
        let mut events = numbered_log_events(test.now(), step_name, count);

        let (refused, run) =
            report_in_parts(&test, &claimed, &events, count);
        events.truncate(MOST_EVENTS_AT_ONCE);
        let (accepted, _run) =
            report_in_parts(&test, &claimed, &events, count);

        prop_assert_eq!(refused, [StatusCode::UNPROCESSABLE_ENTITY]);
        prop_assert_eq!(&run, &before.runs[&claimed.run.id].run);
        prop_assert_eq!(accepted, [StatusCode::OK]);
    }

    #[test]
    fn test_record_run_events_property_the_saved_log_stays_short(
        line_count in 1..MOST_LONG_LINES,
    ) {
        let test = TestServer::start();
        let (claimed, _before) = claim_run(&test);
        let step_name = &claimed.run.steps[0].name;
        let mut events = Vec::new();
        for letter in ('a'..='z').take(line_count) {
            let filling = letter.to_string().repeat(LONGEST_LOG_LINE * 9 / 10);
            let text = format!("{SEALED_DETAILS}{filling}");
            let line = write_line(&test, step_name, text);
            events.push(RunEvent::LogAppended { line });
        }

        let (statuses, run) = report_in_parts(&test, &claimed, &events, 1);

        prop_assert!(statuses.iter().all(|status| *status == StatusCode::OK));
        let kept_bytes: usize = run.log.iter().map(measure_saved).sum();
        prop_assert!(kept_bytes <= LONGEST_LOG);
        prop_assert_eq!(run.log.len(), line_count.min(4));
        let mut newest = Vec::new();
        for line in run.log {
            newest.push(RunEvent::LogAppended { line });
        }
        prop_assert_eq!(&events[events.len() - newest.len()..], newest);
    }
}
