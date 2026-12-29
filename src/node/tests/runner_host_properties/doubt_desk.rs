use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use orchestration_api::work::RunEventsRequest;
use orchestration_core::identifiers::RunId;
use orchestration_core::peer_address::PeerAddress;
use orchestration_core::run::ChatAuthor;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, decode_link_message,
};
use orchestration_node::runner_bridge::{NodeRunnerServer, start_live_host};
use orchestration_p2p::peer_link::PeerLink;
use orchestration_runner::runner_server::RunnerServer;
use serde_json::json;
use tempfile::TempDir;
use tokio::runtime::Runtime;
use tokio::time::{Instant, sleep, timeout};

use crate::node_runtime_properties::listening_peer::start_listening_peer;
use crate::node_runtime_properties::peer_publishing::wait_for_announcement;
use crate::node_runtime_properties::separate_runner::join_separate_runner;
use crate::runner_host_properties::doubtful_server::{
    DeviceListTrouble, DoubtfulServer,
};
use crate::runner_host_properties::live_link_steps::{
    collect_frames_until_end, read_chat_texts, wait_for_chat,
};
use crate::runner_launch_properties::server_desk::chat_event;
use crate::support::command_builders::{
    create_project_command, create_task_command,
};
use crate::support::link_points::open_point;
use crate::support::live_link_exchange::exchange_message;
use crate::support::runner_access::{claim_next_assignment, test_runtime};
use crate::support::test_device::{
    StoppedDevice, TestDevice, describe, read_text,
};

const LINK_LIMIT: Duration = Duration::from_secs(30);
const TRUST_RECHECK_INTERVAL: Duration = Duration::from_millis(250);
const RECHECKS_BEFORE_DISTRUST: u32 = 12;
pub const LONGEST_TRUST: Duration =
    TRUST_RECHECK_INTERVAL.saturating_mul(RECHECKS_BEFORE_DISTRUST);
const POSTING_PAUSE: Duration = Duration::from_millis(100);
const WATCHED_DETAILS: &str = "Watch the live runner";
const WORD_IN_TIME: &str = "still trusted";
const NO_LAST_WORD: &str = "the watch ended without a word";

#[derive(Debug)]
pub struct DoubtDesk {
    pub run_id: RunId,
    server: DoubtfulServer,
    runtime: Runtime,
    runner: Arc<NodeRunnerServer>,
    client: LinkPoint,
    runner_address: PeerAddress,
    trouble_turn: Mutex<()>,
    _computer: TestDevice,
    _runner_runtime: Runtime,
    _cache_root: TempDir,
    _runner_device: StoppedDevice,
}

#[derive(Debug)]
pub struct DoubtedWatch {
    pub last_word: RunnerMessage,
    pub heard_until: Duration,
}

pub fn open_doubt_desk() -> Result<DoubtDesk, String> {
    let server = DoubtfulServer::start()?;
    let computer = TestDevice::start()?;
    let account = computer.run(&server.build_create_account_command()?)?;
    let workspace_id = read_text(&account, "/workspaces/0/id")?;
    let project = computer.run(&create_project_command(&workspace_id))?;
    let project_id = read_text(&project, "/id")?;
    let separate_runner =
        join_separate_runner(&server.address, &computer, &workspace_id)?;
    let runner = separate_runner.server;
    wait_for_announcement(&computer)?;

    let mut start_task =
        create_task_command(&workspace_id, &project_id, WATCHED_DETAILS);
    start_task["start"] = json!("now");
    computer.run(&start_task)?;
    let runtime = test_runtime()?;
    let assignment = claim_next_assignment(&runner, &runtime)?;

    let client_secret = computer.load_peer_secret()?;
    let client = {
        let _entered = runtime.enter();
        open_point(&client_secret).map_err(describe)?
    };
    let listening = start_listening_peer(client.address())?;
    let cache_root = TempDir::new().map_err(describe)?;
    start_live_host(
        listening.runtime.handle(),
        listening.link_point.endpoint(),
        Arc::clone(&runner),
        cache_root.path().to_path_buf(),
        TRUST_RECHECK_INTERVAL,
    );
    Ok(DoubtDesk {
        run_id: assignment.run.id,
        server,
        runtime,
        runner,
        client,
        runner_address: listening.link_point.address(),
        trouble_turn: Mutex::new(()),
        _computer: computer,
        _runner_runtime: listening.runtime,
        _cache_root: cache_root,
        _runner_device: separate_runner.device,
    })
}

impl DoubtDesk {
    pub fn ask_in_trouble(
        &self,
        trouble: DeviceListTrouble,
        request: &ClientMessage,
    ) -> Result<RunnerMessage, String> {
        let _turn = self
            .trouble_turn
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        self.server.trouble_the_device_list(trouble);
        let asked = self.runtime.block_on(self.ask(request));
        self.server.list_devices_again();
        asked.map(|(_link, answer)| answer)
    }

    pub fn watch_into_trouble(
        &self,
        trouble: DeviceListTrouble,
    ) -> Result<DoubtedWatch, String> {
        let _turn = self
            .trouble_turn
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let watched = self.runtime.block_on(self.watch_until_end(trouble));
        self.server.list_devices_again();
        watched
    }

    async fn watch_until_end(
        &self,
        trouble: DeviceListTrouble,
    ) -> Result<DoubtedWatch, String> {
        let watch = ClientMessage::Watch {
            run_id: self.run_id,
        };
        let (mut link, answer) = self.ask(&watch).await?;
        if answer != RunnerMessage::Accepted {
            return Err(format!("the watch was not accepted: {answer:?}"));
        }
        self.post_chat(WORD_IN_TIME).await?;
        wait_for_chat(&mut link, WORD_IN_TIME).await?;

        self.server.trouble_the_device_list(trouble);
        let troubled_since = Instant::now();
        let frames = tokio::select! {
            frames = collect_frames_until_end(&mut link) => frames?,
            problem = self.keep_posting_moments(troubled_since) => {
                return Err(problem);
            }
        };
        self.post_chat(WORD_IN_TIME).await?;
        read_doubted_watch(&frames)
    }

    async fn ask(
        &self,
        request: &ClientMessage,
    ) -> Result<(PeerLink, RunnerMessage), String> {
        let calling = self.client.call_device(&self.runner_address);
        let called = timeout(LINK_LIMIT, calling).await.map_err(describe)?;
        let mut link = called.map_err(describe)?;
        let answer = exchange_message(&mut link, request).await?;
        Ok((link, answer))
    }

    async fn post_chat(&self, text: &str) -> Result<(), String> {
        let request = RunEventsRequest {
            batch_id: None,
            events: vec![chat_event(ChatAuthor::Agent, text)],
        };
        let posting = self.runner.post_run_events(self.run_id, &request);
        posting.await.map_err(describe)
    }

    async fn keep_posting_moments(&self, since: Instant) -> String {
        loop {
            let moment = since.elapsed().as_millis().to_string();
            if let Err(problem) = self.post_chat(&moment).await {
                return problem;
            }
            sleep(POSTING_PAUSE).await;
        }
    }
}

fn read_doubted_watch(frames: &[Vec<u8>]) -> Result<DoubtedWatch, String> {
    let mut heard_until = Duration::ZERO;
    let mut last_word = None;
    for frame in frames {
        let message = decode_link_message(frame).map_err(describe)?;
        for moment in read_chat_texts(&message) {
            let moment = moment.parse::<u64>().map_err(describe)?;
            heard_until = heard_until.max(Duration::from_millis(moment));
        }
        last_word = Some(message);
    }
    Ok(DoubtedWatch {
        last_word: last_word.ok_or(NO_LAST_WORD)?,
        heard_until,
    })
}
