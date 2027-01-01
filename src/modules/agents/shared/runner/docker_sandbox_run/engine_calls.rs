use std::io::{Error, ErrorKind};
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use agon_shared::processes::CommandSpecification;
use tokio::io::{AsyncRead, AsyncReadExt, BufReader, copy};
use tokio::process::{ChildStdout, Command};
use tokio::time::timeout;

const SMALL_ANSWER: u64 = 4 * 1024 * 1024;
const LONGEST_COMPLAINT: usize = 64 * 1024;
const ENGINE_LIMIT: Duration = Duration::from_secs(90);
const ANSWER_TOO_LARGE: &str = "the sandbox sent too much";
const SILENT_REFUSAL: &str = "the sandbox gave no reason";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CallLimits {
    pub time: Duration,
    pub answer_bytes: u64,
}

impl Default for CallLimits {
    fn default() -> Self {
        Self {
            time: ENGINE_LIMIT,
            answer_bytes: SMALL_ANSWER,
        }
    }
}

pub async fn call_engine(
    command: &CommandSpecification,
) -> Result<String, Error> {
    let limits = CallLimits::default();
    let answer = call_engine_with_input(command, &[], limits).await?;
    Ok(String::from_utf8_lossy(&answer).into_owned())
}

pub async fn call_engine_with_input(
    command: &CommandSpecification,
    input: &[u8],
    limits: CallLimits,
) -> Result<Vec<u8>, Error> {
    let calling = call_until_done(command, input, limits.answer_bytes);
    timeout(limits.time, calling).await?
}

pub async fn feed_engine(
    command: &CommandSpecification,
    beginning: &[u8],
    rest: impl AsyncRead + Unpin,
    limit: Duration,
) -> Result<(), Error> {
    let input = beginning.chain(rest);
    let reading = |answer| read_at_most(answer, SMALL_ANSWER);
    timeout(limit, talk_with_engine(command, input, reading)).await??;
    Ok(())
}

pub async fn draw_from_engine<Answer>(
    command: &CommandSpecification,
    input: &[u8],
    limit: Duration,
    take: impl AsyncFnOnce(BufReader<ChildStdout>) -> Result<Answer, Error>,
) -> Result<Answer, Error> {
    timeout(limit, talk_with_engine(command, input, take)).await?
}

async fn call_until_done(
    command: &CommandSpecification,
    input: &[u8],
    largest_answer: u64,
) -> Result<Vec<u8>, Error> {
    let reading = |answer| read_at_most(answer, largest_answer);
    talk_with_engine(command, input, reading).await
}

async fn talk_with_engine<Answer>(
    command: &CommandSpecification,
    mut input: impl AsyncRead + Unpin,
    take: impl AsyncFnOnce(BufReader<ChildStdout>) -> Result<Answer, Error>,
) -> Result<Answer, Error> {
    let mut engine = Command::new(&command.program);
    engine
        .args(&command.arguments)
        .envs(&command.environment)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    if let Some(folder) = &command.working_directory {
        engine.current_dir(folder);
    }
    let mut running = engine.spawn()?;
    let mut engine_input =
        running.stdin.take().ok_or(ErrorKind::BrokenPipe)?;
    let output = running.stdout.take().ok_or(ErrorKind::BrokenPipe)?;
    let complaints = running.stderr.take().ok_or(ErrorKind::BrokenPipe)?;

    let writing = async move {
        let written = copy(&mut input, &mut engine_input).await;
        drop(engine_input);
        written
    };
    let (written, answer, complaint) = tokio::join!(
        writing,
        take(BufReader::new(output)),
        read_last_words(complaints),
    );
    let ending = running.wait().await?;
    if !ending.success() {
        let complaint = complaint.unwrap_or_default();
        return Err(describe_refusal(ending, &complaint));
    }
    let answer = answer?;
    written?;
    Ok(answer)
}

async fn read_at_most(
    source: impl AsyncRead + Unpin,
    limit: u64,
) -> Result<Vec<u8>, Error> {
    let mut read_bytes = Vec::new();
    let mut limited = source.take(limit);
    limited.read_to_end(&mut read_bytes).await?;
    let has_reached_limit = limited.limit() == 0;
    if has_reached_limit {
        return Err(Error::new(ErrorKind::FileTooLarge, ANSWER_TOO_LARGE));
    }
    Ok(read_bytes)
}

async fn read_last_words(
    mut source: impl AsyncRead + Unpin,
) -> Result<Vec<u8>, Error> {
    let mut last_words = Vec::new();
    loop {
        last_words.reserve(LONGEST_COMPLAINT);
        if source.read_buf(&mut last_words).await? == 0 {
            return Ok(last_words);
        }
        let too_many = last_words.len().saturating_sub(LONGEST_COMPLAINT);
        last_words.drain(..too_many);
    }
}

fn describe_refusal(ending: ExitStatus, complaint: &[u8]) -> Error {
    let complaint = String::from_utf8_lossy(complaint);
    let reason = complaint.trim();
    if reason.is_empty() {
        return Error::other(format!("{SILENT_REFUSAL} ({ending})"));
    }
    Error::other(reason.to_owned())
}
