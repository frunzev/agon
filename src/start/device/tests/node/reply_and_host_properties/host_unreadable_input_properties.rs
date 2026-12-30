use std::io::Write;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::Stdio;

use proptest::prelude::*;
use tempfile::TempDir;

use crate::reply_and_host_properties::host_inputs::STATUS_COMMAND;
use crate::support::property_failure::fail;
use crate::support::reply_and_host_properties::host_runs::{
    finish_host, quiet_configuration, spawn_host,
};

const INPUT_CASES: u32 = 2;
const MOST_COMMANDS: usize = 3;
const FAILURE_EXIT_CODE: i32 = 1;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(INPUT_CASES))]

    #[test]
    fn test_main_property_a_broken_input_ends_the_host_after_its_replies(
        command_count in 0..=MOST_COMMANDS,
    ) {
        let data_directory = TempDir::new().map_err(fail)?;
        let configuration = quiet_configuration(&data_directory);
        let (mut app_side, host_side) = UnixStream::pair().map_err(fail)?;
        host_side.set_nonblocking(true).map_err(fail)?;
        writeln!(app_side, "{configuration}").map_err(fail)?;
        for _ in 0..command_count {
            writeln!(app_side, "{STATUS_COMMAND}").map_err(fail)?;
        }

        let host_input = Stdio::from(OwnedFd::from(host_side));
        let host = spawn_host(host_input).map_err(fail)?;
        let host_run = finish_host(host).map_err(fail)?;

        prop_assert_eq!(host_run.exit_code, Some(FAILURE_EXIT_CODE));
        prop_assert_eq!(host_run.reply_lines.len(), command_count + 1);
    }
}
