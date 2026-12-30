use std::io::{self, ErrorKind, Read};
use std::process::{ChildStdout, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use portable_pty::Child;

use super::command_specification::CommandSpecification;
use super::piped_process::{build_piped_command, supervise_with_its_children};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgramAnswer {
    pub has_succeeded: bool,
    pub printed_text: String,
}

pub fn ask_program(
    question: &CommandSpecification,
    answer_limit: Duration,
) -> io::Result<Option<ProgramAnswer>> {
    let mut started = build_piped_command(question)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    let output = started.stdout.take().ok_or(ErrorKind::BrokenPipe)?;
    let program = supervise_with_its_children(Box::new(started))?;
    let mut killer = program.clone_killer();

    let (answer_sender, answer_receiver) = mpsc::channel();
    thread::spawn(move || {
        let _asker_has_left = answer_sender.send(read_answer(program, output));
    });
    if let Ok(answer) = answer_receiver.recv_timeout(answer_limit) {
        return answer.map(Some);
    }
    killer.kill()?;
    Ok(None)
}

fn read_answer(
    mut program: Box<dyn Child + Send + Sync>,
    mut output: ChildStdout,
) -> io::Result<ProgramAnswer> {
    let mut printed_bytes = Vec::new();
    output.read_to_end(&mut printed_bytes)?;
    let exit = program.wait()?;
    Ok(ProgramAnswer {
        has_succeeded: exit.success(),
        printed_text: String::from_utf8_lossy(&printed_bytes).into_owned(),
    })
}
