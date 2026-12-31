use std::io::{Error, ErrorKind};
use std::net::SocketAddr;
use std::process::{Output, Stdio};
use std::time::Duration;

use agon_shared::processes::CommandSpecification;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};
use tokio::time::timeout;

use crate::agents::shared::AgentSandbox;

const ENGINE_LIMIT: Duration = Duration::from_secs(60);

pub(crate) async fn run_engine_command(
    sandbox: &AgentSandbox,
    command: &CommandSpecification,
) -> Result<String, Error> {
    let running = prepare_engine(sandbox, command).output();
    read_answer(&timeout(ENGINE_LIMIT, running).await??)
}

pub(crate) async fn run_engine_with_input(
    sandbox: &AgentSandbox,
    command: &CommandSpecification,
    input: &[u8],
) -> Result<String, Error> {
    let mut engine = prepare_engine(sandbox, command)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut engine_input = engine.stdin.take().ok_or(ErrorKind::BrokenPipe)?;
    let running = async {
        let written = engine_input.write_all(input).await;
        drop(engine_input);
        let answer = read_answer(&engine.wait_with_output().await?)?;
        written.map(|()| answer)
    };
    timeout(ENGINE_LIMIT, running).await?
}

pub(super) async fn start_gate_container(
    sandbox: &AgentSandbox,
    command: &CommandSpecification,
) -> Result<(Child, SocketAddr), Error> {
    let mut gate = prepare_engine(sandbox, command)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let printed = gate.stdout.take().ok_or(ErrorKind::BrokenPipe)?;
    let mut printed = BufReader::new(printed);
    let mut printed_address = String::new();
    let reading = printed.read_line(&mut printed_address);
    timeout(ENGINE_LIMIT, reading).await??;
    if printed_address.is_empty() {
        let ending = timeout(ENGINE_LIMIT, gate.wait_with_output());
        return Err(describe_refusal(&ending.await??));
    }

    let printed_address = printed_address.trim();
    let address: SocketAddr = printed_address.parse().map_err(Error::other)?;
    Ok((gate, address))
}

fn prepare_engine(
    sandbox: &AgentSandbox,
    command: &CommandSpecification,
) -> Command {
    let mut engine = Command::new(&command.program);
    engine
        .args(&command.arguments)
        .envs(&sandbox.environment)
        .kill_on_drop(true);
    engine
}

fn read_answer(output: &Output) -> Result<String, Error> {
    if !output.status.success() {
        return Err(describe_refusal(output));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn describe_refusal(output: &Output) -> Error {
    let reason = String::from_utf8_lossy(&output.stderr);
    Error::other(reason.trim().to_owned())
}
