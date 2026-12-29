use std::convert::Infallible;
use std::env;
use std::io::{BufRead, BufReader};
use std::process::{ChildStderr, Command, Stdio};
use std::thread;
use std::time::Duration;

use orchestration_hub::process_supervisor::start_process;
use proptest::prelude::*;

use crate::process_and_cover_properties::group_support::{
    READY_LINE, ensure_no_survivors, read_members_until_ready,
    script_with_members,
};
use crate::process_and_cover_properties::process_support::{
    CaseOutcome, finish_within_time_limit, shell_command, start_piped,
};
use crate::process_and_cover_properties::target_folders::{
    create_target_folder, fail_with,
};
use crate::process_survival::process_life::is_process_alive;

const APP_CASES: u32 = 3;
const MOST_MEMBERS: usize = 3;
const PROGRAMS_OF_THE_APP: usize = 2;
const APP_SCRIPT_VARIABLE: &str = "ORCHESTRATION_ENDED_APP_SCRIPT";
const APP_TEST_NAME: &str = concat!(
    "process_and_cover_properties::app_end_properties::",
    "test_watch_for_app_end_property_no_program_outlives_the_app",
);
const IGNORE_HANG_UP: &str = "trap '' HUP; ";
const WATCHER_ANSWER_TIME: Duration = Duration::from_millis(400);

fn work_as_the_app(script: &str) -> Result<Infallible, TestCaseError> {
    let command = shell_command(script, &[]);
    let mut piped_program = start_piped(&command)?;
    let mut terminal_program =
        start_process(&command).map_err(|problem| fail_with(&problem))?;
    for program in [&mut piped_program.process, &mut terminal_program] {
        for member_id in read_members_until_ready(program)? {
            eprintln!("{member_id}");
        }
    }
    eprintln!("{READY_LINE}");
    loop {
        thread::park();
    }
}

fn read_reported_members(
    reports: Option<ChildStderr>,
) -> Result<Vec<String>, TestCaseError> {
    let reports =
        reports.ok_or_else(|| TestCaseError::fail("the app says nothing"))?;
    let mut member_ids = Vec::new();
    for line in BufReader::new(reports).lines() {
        let line = line.map_err(|problem| fail_with(&problem))?;
        if line == READY_LINE {
            return Ok(member_ids);
        }
        member_ids.push(line);
    }
    let last_words = member_ids.join("\n");
    Err(TestCaseError::fail(format!("the app ended: {last_words}")))
}

fn end_the_app_by_force(script: &str) -> Result<Vec<String>, TestCaseError> {
    let app_program =
        env::current_exe().map_err(|problem| fail_with(&problem))?;
    let mut app = Command::new(app_program)
        .args([APP_TEST_NAME, "--exact", "--nocapture"])
        .env(APP_SCRIPT_VARIABLE, script)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|problem| fail_with(&problem))?;
    let member_ids = read_reported_members(app.stderr.take());
    app.kill().map_err(|problem| fail_with(&problem))?;
    app.wait().map_err(|problem| fail_with(&problem))?;
    member_ids
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(APP_CASES))]

    #[test]
    fn test_watch_for_app_end_property_no_program_outlives_the_app(
        member_count in 1..=MOST_MEMBERS,
    ) {
        if let Ok(script) = env::var(APP_SCRIPT_VARIABLE) {
            work_as_the_app(&script)?;
        }
        finish_within_time_limit(move || -> CaseOutcome {
            let script = script_with_members(member_count, IGNORE_HANG_UP);

            let member_ids = end_the_app_by_force(&script)?;

            prop_assert_eq!(
                member_ids.len(),
                PROGRAMS_OF_THE_APP * member_count
            );
            ensure_no_survivors(&member_ids)
        })?;
    }

    #[test]
    fn test_start_group_watcher_property_a_program_hears_the_hang_up(
        farewell_name in "[a-z]{1,12}",
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let folder = create_target_folder()?;
            let farewell = folder.path().join(farewell_name);
            let answer = format!(
                "test -t 0 || trap 'touch \"{}\"; exit' HUP; echo $$; ",
                farewell.display()
            );

            let process_ids =
                end_the_app_by_force(&script_with_members(1, &answer))?;

            ensure_no_survivors(&process_ids)?;
            prop_assert!(farewell.exists());
            Ok(())
        })?;
    }

    #[test]
    fn test_app_end_watch_drop_property_ends_no_one_after_the_program(
        exit_code in 0_u32..256,
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let script = format!(
                "sleep 5 & echo $!; echo {READY_LINE}; exit {exit_code}"
            );
            let mut program =
                start_piped(&shell_command(&script, &[]))?.process;
            let member_ids = read_members_until_ready(&mut program)?;

            program
                .wait_for_exit()
                .map_err(|problem| fail_with(&problem))?;
            thread::sleep(WATCHER_ANSWER_TIME);

            let is_left_alone = is_process_alive(&member_ids[0])
                .map_err(|problem| fail_with(&problem))?;
            prop_assert!(is_left_alone);
            Ok(())
        })?;
    }
}
