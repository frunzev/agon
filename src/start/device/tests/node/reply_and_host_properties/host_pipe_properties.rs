use std::io::{BufRead, BufReader, Write};
use std::process::Stdio;
use std::thread::sleep;
use std::time::Duration;

use tempfile::TempDir;

use crate::reply_and_host_properties::host_inputs::STATUS_COMMAND;
use crate::support::reply_and_host_properties::host_runs::{
    quiet_configuration, spawn_host, wait_for_host_end,
};
use crate::support::test_device::describe;

const MOST_READ_REPLIES: usize = 4;
const MOST_UNANSWERED_LINES: usize = 100;
const ASKING_PAUSE: Duration = Duration::from_millis(50);
const FAILURE_EXIT_CODE: i32 = 1;

fn list_input_lines(data_directory: &TempDir) -> Vec<String> {
    let mut input_lines =
        vec![quiet_configuration(data_directory).to_string()];
    for _ in 0..MOST_READ_REPLIES {
        input_lines.push(STATUS_COMMAND.to_owned());
    }
    input_lines
}

fn stop_reading_after(read_count: usize) -> Result<Option<i32>, String> {
    let data_directory = TempDir::new().map_err(describe)?;
    let input_lines = list_input_lines(&data_directory);
    let mut host = spawn_host(Stdio::piped())?;
    let mut commands = host.stdin.take().ok_or("the host has no input")?;
    let output = host.stdout.take().ok_or("the host has no output")?;

    let mut replies = BufReader::new(output);
    for input_line in &input_lines[..read_count] {
        writeln!(commands, "{input_line}").map_err(describe)?;
        let mut reply_line = String::new();
        replies.read_line(&mut reply_line).map_err(describe)?;
    }
    drop(replies);
    let unanswered_line = &input_lines[read_count];
    for _ in 0..MOST_UNANSWERED_LINES {
        if writeln!(commands, "{unanswered_line}").is_err() {
            break;
        }
        sleep(ASKING_PAUSE);
    }

    wait_for_host_end(&mut host)
}

#[test]
fn test_main_property_an_app_that_stops_reading_ends_the_host() {
    for read_count in 0..=MOST_READ_REPLIES {
        let exit_code = stop_reading_after(read_count);

        assert_eq!(exit_code, Ok(Some(FAILURE_EXIT_CODE)), "{read_count}");
    }
}
