use std::thread::sleep;
use std::time::Duration;

use orchestration_api::work::{RunAssignment, StepInWork};
use orchestration_core::identifiers::RunId;
use orchestration_core::peer_address::PeerAddress;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, decode_link_message,
};
use orchestration_node::runner_bridge::{NodeRunnerServer, start_live_host};
use orchestration_p2p::peer_link::PeerLink;
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::runtime::Runtime;
use tokio::time::timeout;

use crate::node_runtime_properties::listening_peer::start_listening_peer;
use crate::node_runtime_properties::peer_publishing::wait_for_announcement;
use crate::node_runtime_properties::separate_runner::pair_separate_runner;
use crate::runner_host_properties::live_link_steps::collect_frames_until_end;
use crate::support::client_pairing::{JoiningClient, pair_joining_client};
use crate::support::command_builders::{PreparedWorkspace, prepare_workspace};
use crate::support::link_points::open_point;
use crate::support::live_link_exchange::exchange_message;
use crate::support::runner_access::{
    NO_RUN_GIVEN, claim_beside, started_task_command, test_runtime,
};
use crate::support::test_device::{
    StoppedDevice, TestDevice, describe, read_device_id,
};

const WATCH_LIMIT: Duration = Duration::from_secs(30);
const TRUST_RECHECK_INTERVAL: Duration = Duration::from_millis(500);
const RECHECKS_BEFORE_CHANGE: u32 = 2;
const NO_LAST_WORD: &str = "the watch ended without a word";
const TABLET_NAME: &str = "tablet";
const TASK_DETAILS: &str = "Fix the login";

#[derive(Debug)]
pub struct ChatWatchDesk {
    pub task_run_id: RunId,
    pub chat_run_id: RunId,
    pub computer: PreparedWorkspace,
    pub added_workspace: Value,
    tablet: TestDevice,
    tablet_point: LinkPoint,
    runner_address: PeerAddress,
    runtime: Runtime,
    _runner_runtime: Runtime,
    _cache_root: TempDir,
    pub runner_device: StoppedDevice,
}

fn pair_tablet(computer: &PreparedWorkspace) -> Result<TestDevice, String> {
    let tablet = TestDevice::start()?;
    pair_joining_client(
        &|command| computer.device.run(command),
        &|command| tablet.run(command),
        &JoiningClient {
            name: TABLET_NAME,
            server_address: &computer.server.address,
            workspace_id: &computer.workspace_id,
        },
    )?;
    wait_for_announcement(&tablet)?;
    Ok(tablet)
}

fn start_and_claim(
    computer: &PreparedWorkspace,
    runner: &NodeRunnerServer,
    runtime: &Runtime,
    start_command: &Value,
    steps_in_work: &[StepInWork],
) -> Result<RunAssignment, String> {
    computer.device.run(start_command)?;
    let assignment = claim_beside(runner, runtime, steps_in_work)?;
    assignment.ok_or_else(|| NO_RUN_GIVEN.to_owned())
}

pub fn open_chat_watch_desk(
    added_workspace_name: &str,
    first_message: &str,
) -> Result<ChatWatchDesk, String> {
    let computer = prepare_workspace()?;
    let added_workspace = computer.device.run(&json!({
        "command": "create_workspace",
        "name": added_workspace_name,
    }))?;
    let tablet = pair_tablet(&computer)?;
    let separate_runner = pair_separate_runner(&computer)?;
    let runner = separate_runner.server;

    let runtime = test_runtime()?;
    let start_task = started_task_command(&computer, TASK_DETAILS);
    let start_chat = json!({
        "command": "start_agon_chat",
        "workspace_id": computer.workspace_id,
        "message": first_message,
    });
    let task_work =
        start_and_claim(&computer, &runner, &runtime, &start_task, &[])?;
    let steps_in_work = [task_work.step_in_work()];
    let chat_work = start_and_claim(
        &computer,
        &runner,
        &runtime,
        &start_chat,
        &steps_in_work,
    )?;

    let tablet_secret = tablet.load_peer_secret()?;
    let tablet_point = {
        let _entered = runtime.enter();
        open_point(&tablet_secret).map_err(describe)?
    };
    let listening = start_listening_peer(tablet_point.address())?;
    let cache_root = TempDir::new().map_err(describe)?;
    start_live_host(
        listening.runtime.handle(),
        listening.link_point.endpoint(),
        runner,
        cache_root.path().to_path_buf(),
        TRUST_RECHECK_INTERVAL,
    );
    Ok(ChatWatchDesk {
        task_run_id: task_work.run.id,
        chat_run_id: chat_work.run.id,
        computer,
        added_workspace,
        tablet,
        tablet_point,
        runner_address: listening.link_point.address(),
        runtime,
        _runner_runtime: listening.runtime,
        _cache_root: cache_root,
        runner_device: separate_runner.device,
    })
}

impl ChatWatchDesk {
    pub fn ask_to_watch(
        &self,
        run_id: RunId,
    ) -> Result<RunnerMessage, String> {
        self.ask_for_answer(&ClientMessage::Watch { run_id })
    }

    pub fn ask_for_answer(
        &self,
        request: &ClientMessage,
    ) -> Result<RunnerMessage, String> {
        let (_link, answer) = self.runtime.block_on(self.ask(request))?;
        Ok(answer)
    }

    pub fn hear_last_word_after(
        &self,
        request: &ClientMessage,
        change: impl FnOnce() -> Result<(), String>,
    ) -> Result<RunnerMessage, String> {
        let (mut link, answer) = self.runtime.block_on(self.ask(request))?;
        if answer != RunnerMessage::Accepted {
            return Err(format!("the request was not accepted: {answer:?}"));
        }
        sleep(TRUST_RECHECK_INTERVAL * RECHECKS_BEFORE_CHANGE);
        change()?;
        let collecting = collect_frames_until_end(&mut link);
        let frames = self.runtime.block_on(collecting)?;
        let last_frame = frames.last().ok_or(NO_LAST_WORD)?;
        decode_link_message(last_frame).map_err(describe)
    }

    pub fn remove_tablet_from(
        &self,
        workspace_id: &Value,
    ) -> Result<(), String> {
        self.change_tablet_membership(
            "remove_device_from_workspace",
            workspace_id,
        )
    }

    async fn ask(
        &self,
        request: &ClientMessage,
    ) -> Result<(PeerLink, RunnerMessage), String> {
        let calling = self.tablet_point.call_device(&self.runner_address);
        let called = timeout(WATCH_LIMIT, calling).await.map_err(describe)?;
        let mut link = called.map_err(describe)?;
        let answer = exchange_message(&mut link, request).await?;
        Ok((link, answer))
    }

    pub fn add_tablet_to_every_workspace(&self) -> Result<(), String> {
        self.change_tablet_membership(
            "add_device_to_workspace",
            &self.added_workspace["id"],
        )
    }

    fn change_tablet_membership(
        &self,
        command_name: &str,
        workspace_id: &Value,
    ) -> Result<(), String> {
        self.computer.device.run(&json!({
            "command": command_name,
            "workspace_id": workspace_id,
            "device_id": read_device_id(&self.tablet)?,
        }))?;
        Ok(())
    }
}
