use std::thread;
use std::time::Duration;

use agon_shared::processes::{open_output_channel, run_to_its_end};
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::support::process_and_cover_properties::process_support::{
    CaseOutcome, finish_within_time_limit, run_piped_to_end, shell_command,
};
use crate::support::process_and_cover_properties::target_folders::fail_with;

const PROCESS_CASES: u32 = 3;
const MEBIBYTE: usize = 1024 * 1024;
const LONGEST_KEPT_LINE: usize = 16 * MEBIBYTE;
const MOST_WAITING_BYTES: usize = 64 * MEBIBYTE;
const LEFT_OUT_LINE: &str = "(left out a line of more than 16 MB)";
const PRINT_ONE_LONG_LINE: &str =
    "echo before; head -c \"$1\" /dev/zero | tr '\\0' x; echo; echo after";
const SETTLING_TIME: Duration = Duration::from_millis(300);

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROCESS_CASES))]

    #[test]
    fn test_forward_output_lines_property_an_endless_line_is_left_out(
        length in prop_oneof![
            1..LONGEST_KEPT_LINE,
            LONGEST_KEPT_LINE + 1..LONGEST_KEPT_LINE * 3,
        ],
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let command =
                shell_command(PRINT_ONE_LONG_LINE, &[length.to_string()]);

            let (lines, _exit) = run_piped_to_end(&command)?;

            prop_assert_eq!(lines.len(), 3);
            prop_assert_eq!(&lines[0], "before");
            prop_assert_eq!(&lines[2], "after");
            if length < LONGEST_KEPT_LINE {
                prop_assert_eq!(lines[1].len(), length);
            } else {
                prop_assert_eq!(&lines[1], LEFT_OUT_LINE);
            }
            Ok(())
        })?;
    }

    #[test]
    fn test_run_to_its_end_property_much_output_does_not_hold_it_up(
        extra in 1..MEBIBYTE,
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let length = MOST_WAITING_BYTES * 2 + extra;
            let script = "head -c \"$1\" /dev/zero | tr '\\0' x | fold -w 99";
            let command = shell_command(script, &[length.to_string()]);

            let ended = Runtime::new()
                .map_err(|problem| fail_with(&problem))?
                .block_on(run_to_its_end(&command))
                .map_err(|problem| fail_with(&problem))?;

            let kept_count = ended.output.matches('x').count();
            prop_assert_eq!(kept_count, length);
            Ok(())
        })?;
    }

    #[test]
    fn test_output_channel_property_unread_lines_wait_within_a_limit(
        line_length in MEBIBYTE..LONGEST_KEPT_LINE,
        closes in any::<bool>(),
    ) {
        finish_within_time_limit(move || -> CaseOutcome {
            let (sender, mut lines) = open_output_channel();
            let line_count = MOST_WAITING_BYTES * 2 / line_length;
            let writing = thread::spawn(move || {
                (0..line_count)
                    .take_while(|_| sender.send("x".repeat(line_length)))
                    .count()
            });
            thread::sleep(SETTLING_TIME);
            prop_assert!(!writing.is_finished());

            let mut read_count = 0;
            if closes {
                lines.close();
            } else {
                while let Some(line) = lines.blocking_recv() {
                    prop_assert_eq!(line.len(), line_length);
                    read_count += 1;
                }
            }

            let sent_count = writing
                .join()
                .map_err(|_| TestCaseError::fail("the writer failed"))?;
            if closes {
                let most_waiting = MOST_WAITING_BYTES / line_length + 1;
                prop_assert!(sent_count <= most_waiting);
            } else {
                prop_assert_eq!(sent_count, line_count);
                prop_assert_eq!(read_count, line_count);
            }
            Ok(())
        })?;
    }
}
