use orchestration_hub::piped_process::PipedProcess;
use orchestration_hub::process_supervisor::start_process;
use proptest::prelude::*;
use proptest::sample::select;

use crate::process_and_cover_properties::group_support::{
    READY_LINE, ensure_no_survivors, read_members_until_ready,
    script_with_members,
};
use crate::process_and_cover_properties::process_support::{
    CaseOutcome, finish_within_time_limit, list_survivors, read_next_line,
    read_process_group, run_piped_to_end, shell_command, start_piped,
};
use crate::process_and_cover_properties::target_folders::fail_with;

const PROCESS_CASES: u32 = 6;
const PRINT_OWN_GROUP: &str = "echo $$; ps -o pgid= -p $$";
const NESTED_MEMBERS: &str =
    "(sleep 30 & echo $!; sleep 30 & echo $!; wait) & echo ready; wait";
const IGNORING_MEMBERS: &str =
    "trap '' HUP; sleep 30 & echo $!; echo ready; wait";
const HANG_UP_ANSWERS: [&str; 2] = ["", "trap '' HUP; "];
const MOST_MEMBERS: usize = 3;

fn stop_and_list_survivors(
    script: &str,
) -> Result<Vec<String>, TestCaseError> {
    let PipedProcess {
        mut process,
        input_lines,
    } = start_piped(&shell_command(script, &[]))?;
    let member_ids = read_members_until_ready(&mut process)?;

    process.stop().map_err(|problem| fail_with(&problem))?;
    process
        .wait_for_exit()
        .map_err(|problem| fail_with(&problem))?;
    drop(input_lines);

    list_survivors(&member_ids)
}

fn check_both_lines_share_a_group(script: &str) -> CaseOutcome {
    let (lines, _exit) = run_piped_to_end(&shell_command(script, &[]))?;

    prop_assert_eq!(lines.len(), 2);
    prop_assert_eq!(lines[1].trim(), lines[0].trim());
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROCESS_CASES))]

    #[test]
    fn test_start_in_own_process_group_property_leads_its_own_group(
        _attempt in 0_u8..3,
    ) {
        finish_within_time_limit(|| check_both_lines_share_a_group(
            PRINT_OWN_GROUP,
        ))?;
    }

    #[test]
    fn test_start_in_own_process_group_property_differs_from_the_hub_group(
        _attempt in 0_u8..3,
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let hub_process_id = std::process::id().to_string();
            let hub_group = read_process_group(&hub_process_id)?;

            let (lines, _exit) =
                run_piped_to_end(&shell_command(PRINT_OWN_GROUP, &[]))?;

            prop_assert_ne!(lines[1].trim(), hub_group);
            Ok(())
        })?;
    }

    #[test]
    fn test_supervise_with_its_children_property_stop_ends_nested_children(
        _attempt in 0_u8..3,
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let survivors = stop_and_list_survivors(NESTED_MEMBERS)?;

            prop_assert!(survivors.is_empty(), "still running: {survivors:?}");
            Ok(())
        })?;
    }

    #[test]
    fn test_supervise_with_its_children_property_stop_ends_ignoring_children(
        _attempt in 0_u8..3,
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let survivors = stop_and_list_survivors(IGNORING_MEMBERS)?;

            prop_assert!(survivors.is_empty(), "still running: {survivors:?}");
            Ok(())
        })?;
    }

    #[test]
    fn test_running_process_drop_property_ends_the_program_and_its_children(
        member_count in 1..=MOST_MEMBERS,
        hang_up_answer in select(HANG_UP_ANSWERS.to_vec()),
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let script = script_with_members(member_count, hang_up_answer);
            let mut started = start_piped(&shell_command(&script, &[]))?;
            let member_ids = read_members_until_ready(&mut started.process)?;

            drop(started);

            ensure_no_survivors(&member_ids)
        })?;
    }

    #[test]
    fn test_running_process_drop_property_ends_a_program_in_a_terminal(
        waiting_seconds in 20_u8..40,
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let script = format!("echo $$; exec sleep {waiting_seconds}");
            let mut process = start_process(&shell_command(&script, &[]))
                .map_err(|problem| fail_with(&problem))?;
            let process_id = read_next_line(&mut process)?;

            drop(process);

            ensure_no_survivors(&[process_id])
        })?;
    }

    #[test]
    fn test_running_process_drop_property_ends_everyone_in_a_terminal(
        member_count in 1..=MOST_MEMBERS,
        hang_up_answer in select(HANG_UP_ANSWERS.to_vec()),
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let script = script_with_members(member_count, hang_up_answer);
            let mut process = start_process(&shell_command(&script, &[]))
                .map_err(|problem| fail_with(&problem))?;
            let member_ids = read_members_until_ready(&mut process)?;

            drop(process);

            ensure_no_survivors(&member_ids)
        })?;
    }

    #[test]
    fn test_find_exit_property_nobody_goes_on_after_a_killed_leader(
        member_count in 1..=MOST_MEMBERS,
        is_in_terminal: bool,
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let members = "sleep 30 & echo $!; ".repeat(member_count);
            let script = format!(
                "trap '' HUP; {members}echo {READY_LINE}; kill -KILL $$"
            );
            let command = shell_command(&script, &[]);
            let mut process = if is_in_terminal {
                start_process(&command)
                    .map_err(|problem| fail_with(&problem))?
            } else {
                start_piped(&command)?.process
            };
            let member_ids = read_members_until_ready(&mut process)?;

            process
                .wait_for_exit()
                .map_err(|problem| fail_with(&problem))?;

            ensure_no_survivors(&member_ids)
        })?;
    }
}
