use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use crate::support::node_process::kill_if_running;
use crate::support::test_device::describe;

const SETUP_PROGRAM: &str = env!("CARGO_BIN_EXE_orchestration_node_setup");

#[derive(Debug)]
pub struct SetupRun {
    program: Child,
    keyboard: ChildStdin,
    terminal: BufReader<ChildStdout>,
}

#[derive(Debug)]
pub struct FinishedSetup {
    pub succeeded: bool,
    pub shown_text: String,
    pub problem_text: String,
}

impl SetupRun {
    pub fn start(arguments: &[String]) -> Result<Self, String> {
        let mut program = Command::new(SETUP_PROGRAM)
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(describe)?;
        let keyboard = program.stdin.take().ok_or("nothing can be typed")?;
        let output = program.stdout.take().ok_or("the setup has no output")?;
        Ok(Self {
            program,
            keyboard,
            terminal: BufReader::new(output),
        })
    }

    pub fn read_shown_line(&mut self) -> Result<String, String> {
        let mut line = String::new();
        self.terminal.read_line(&mut line).map_err(describe)?;
        Ok(line.trim_end().to_owned())
    }

    pub fn type_line(&mut self, line: &str) -> Result<(), String> {
        writeln!(self.keyboard, "{line}").map_err(describe)
    }

    pub fn finish(mut self) -> Result<FinishedSetup, String> {
        let mut shown_text = String::new();
        self.terminal
            .read_to_string(&mut shown_text)
            .map_err(describe)?;
        let mut problems =
            self.program.stderr.take().ok_or("the problems were read")?;
        let mut problem_text = String::new();
        problems
            .read_to_string(&mut problem_text)
            .map_err(describe)?;
        let exit = self.program.wait().map_err(describe)?;
        Ok(FinishedSetup {
            succeeded: exit.success(),
            shown_text,
            problem_text,
        })
    }
}

impl Drop for SetupRun {
    fn drop(&mut self) {
        kill_if_running(&mut self.program);
    }
}
