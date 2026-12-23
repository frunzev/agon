use std::time::{Duration, Instant};

use proptest::prelude::*;
use serde_json::{Value, json};

use crate::node_leftover_properties::slow_board::{
    SilentDesk, check_on_silent_desk,
};
use crate::rendezvous_pairing_properties::approver_desk::start_pairing;
use crate::rendezvous_pairing_properties::board_failure_checks::read_reply_problem;
use crate::rendezvous_pairing_properties::command_device::CommandDevice;
use crate::support::test_device::fail;

const LIMIT_CASES: u32 = 2;
const MOST_STARTS: usize = 2;
const SHORTEST_FAIR_WAIT: Duration = Duration::from_secs(1);
const LONGEST_CODE_WAIT: Duration = Duration::from_secs(12);
const QUICK_ANSWER_LIMIT: Duration = Duration::from_secs(3);
const SILENT_BOARD_START: &str = "the code could not be published or looked \
                                  up: the public record board could not be \
                                  reached: no answer within ";
const SECONDS_END: &str = " seconds";

#[derive(Debug)]
struct TimedStart {
    session: Value,
    waited: Duration,
}

fn start_and_time(silent: &SilentDesk) -> Result<TimedStart, TestCaseError> {
    let started_at = Instant::now();
    let session = start_pairing(&silent.desk.approver).map_err(fail)?;
    let waited = started_at.elapsed();
    Ok(TimedStart { session, waited })
}

fn read_waiting_seconds(problem: &str) -> Option<u64> {
    let rest = problem.strip_prefix(SILENT_BOARD_START)?;
    let seconds_text = rest.strip_suffix(SECONDS_END)?;
    seconds_text.parse().ok()
}

#[test]
fn test_publish_within_limit_property_the_board_gets_a_fair_wait() {
    check_on_silent_desk(
        LIMIT_CASES,
        &(1..=MOST_STARTS),
        |silent, start_count| {
            for _ in 0..start_count {
                let waited = start_and_time(silent)?.waited;

                prop_assert!(waited >= SHORTEST_FAIR_WAIT, "{:?}", waited);
                prop_assert!(waited < LONGEST_CODE_WAIT, "{:?}", waited);
            }
            Ok(())
        },
    );
}

#[test]
fn test_publish_within_limit_property_the_node_answers_at_once_after() {
    check_on_silent_desk(
        LIMIT_CASES,
        &(1..=MOST_STARTS),
        |silent, status_reads| {
            start_pairing(&silent.desk.approver).map_err(fail)?;

            for _ in 0..status_reads {
                let status_command = json!({ "command": "status" });
                let started_at = Instant::now();
                let status = silent.desk.approver.run(&status_command);
                let waited = started_at.elapsed();

                prop_assert!(status.is_ok(), "{:?}", status);
                prop_assert!(waited < QUICK_ANSWER_LIMIT, "{:?}", waited);
            }
            Ok(())
        },
    );
}

#[test]
fn test_publish_within_limit_property_a_silent_code_is_never_withdrawn() {
    check_on_silent_desk(
        LIMIT_CASES,
        &any::<bool>(),
        |silent, is_rejected| {
            let session =
                start_pairing(&silent.desk.approver).map_err(fail)?;
            let tunnels_before =
                silent.proxy.count_board_tunnels().map_err(fail)?;
            let command_name = if is_rejected {
                "reject_pairing"
            } else {
                "cancel_pairing"
            };
            let ending =
                json!({ "command": command_name, "code": session["code"] });

            let started_at = Instant::now();
            let ended = silent.desk.approver.run(&ending);
            let waited = started_at.elapsed();
            let tunnels_after =
                silent.proxy.count_board_tunnels().map_err(fail)?;

            prop_assert_eq!(ended, Ok(Value::Null));
            prop_assert_eq!(tunnels_after, tunnels_before);
            prop_assert!(waited < SHORTEST_FAIR_WAIT, "{:?}", waited);
            Ok(())
        },
    );
}

#[test]
fn test_describe_silent_board_property_names_the_limit_in_seconds() {
    check_on_silent_desk(
        LIMIT_CASES,
        &(1..=MOST_STARTS),
        |silent, start_count| {
            for _ in 0..start_count {
                let timed = start_and_time(silent)?;
                let waited = timed.waited;

                let problem = read_reply_problem(&timed.session);
                let seconds = read_waiting_seconds(&problem);
                let Some(seconds) = seconds else {
                    return Err(fail(problem));
                };
                prop_assert!(seconds >= 1, "{}", problem);
                prop_assert!(waited.as_secs() >= seconds, "{:?}", waited);
            }
            Ok(())
        },
    );
}

#[test]
fn test_describe_silent_board_property_every_start_names_the_same() {
    check_on_silent_desk(
        LIMIT_CASES,
        &(2..=MOST_STARTS + 1),
        |silent, start_count| {
            let mut problems = Vec::new();
            for _ in 0..start_count {
                let session =
                    start_pairing(&silent.desk.approver).map_err(fail)?;
                problems.push(read_reply_problem(&session));
            }

            let first_problem = problems[0].clone();
            prop_assert!(!first_problem.is_empty());
            for problem in &problems {
                prop_assert_eq!(problem, &first_problem);
            }
            Ok(())
        },
    );
}

#[test]
fn test_describe_silent_board_property_the_status_names_the_newest() {
    check_on_silent_desk(
        LIMIT_CASES,
        &any::<bool>(),
        |silent, cancels_the_code| {
            let session =
                start_pairing(&silent.desk.approver).map_err(fail)?;
            if cancels_the_code {
                let code = &session["code"];
                let cancelling =
                    json!({ "command": "cancel_pairing", "code": code });
                silent.desk.approver.run(&cancelling).map_err(fail)?;
            }
            let status_command = json!({ "command": "status" });
            let status =
                silent.desk.approver.run(&status_command).map_err(fail)?;

            let shown = &status["rendezvous_problem"];
            if cancels_the_code {
                prop_assert_eq!(shown, &Value::Null);
            } else {
                prop_assert_eq!(shown, &json!(read_reply_problem(&session)));
            }
            Ok(())
        },
    );
}
