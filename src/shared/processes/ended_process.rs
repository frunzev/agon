use std::time::Duration;

use tokio::time::{Instant, sleep, timeout_at};

use super::command_specification::CommandSpecification;
use super::piped_process::{PipedProcess, start_piped_process};
use super::process_supervisor::{
    ProcessExit, RunningProcess, SupervisorError,
};

const LINE_SEPARATOR: &str = "\n";
const EXIT_CHECK_INTERVAL: Duration = Duration::from_millis(20);
const LAST_LINES_LIMIT: Duration = Duration::from_secs(1);

#[derive(Debug)]
pub struct EndedProcess {
    pub exit: ProcessExit,
    pub output: String,
}

pub async fn run_to_its_end(
    command: &CommandSpecification,
) -> Result<EndedProcess, SupervisorError> {
    run_with_input(command, &[]).await
}

pub async fn run_with_input(
    command: &CommandSpecification,
    lines: &[String],
) -> Result<EndedProcess, SupervisorError> {
    let PipedProcess {
        mut process,
        input_lines,
    } = start_piped_process(command)?;
    for line in lines {
        let _reader_is_gone = input_lines.send(line.clone());
    }
    drop(input_lines);

    let mut output_lines = Vec::new();
    let exit = loop {
        while let Some(line) = process.output_lines.take_waiting() {
            output_lines.push(line);
        }
        if let Some(exit) = process.find_exit()? {
            break exit;
        }
        sleep(EXIT_CHECK_INTERVAL).await;
    };
    output_lines.extend(take_written_lines(&mut process).await);
    Ok(EndedProcess {
        exit,
        output: output_lines.join(LINE_SEPARATOR),
    })
}

pub async fn wait_for_exit(
    process: &mut RunningProcess,
) -> Result<ProcessExit, SupervisorError> {
    loop {
        if let Some(exit) = process.find_exit()? {
            return Ok(exit);
        }
        sleep(EXIT_CHECK_INTERVAL).await;
    }
}

async fn take_written_lines(process: &mut RunningProcess) -> Vec<String> {
    let deadline = Instant::now() + LAST_LINES_LIMIT;
    let mut written_lines = Vec::new();
    while let Ok(Some(line)) =
        timeout_at(deadline, process.output_lines.recv()).await
    {
        written_lines.push(line);
    }
    written_lines
}
