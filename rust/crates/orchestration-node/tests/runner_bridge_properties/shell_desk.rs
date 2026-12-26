use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use orchestration_core::identifiers::TaskId;
use orchestration_core::peer_address::PeerAddress;
use orchestration_core::terminal_screen::TerminalSize;
use orchestration_node::identity_store::{FileIdentityStore, IdentityStore};
use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, TerminalPlace,
};
use orchestration_p2p::peer_endpoint::PeerEndpoint;
use orchestration_p2p::peer_link::PeerLink;
use tokio::runtime::Runtime;
use tokio::time::timeout;
use uuid::Uuid;

use crate::runner_launch_properties::launch_desk::local_settings;
use crate::support::direct_endpoint::bind_direct_endpoint;
use crate::support::hosted_runner::WORKTREES_FOLDER_NAME;
use crate::support::live_link_exchange::exchange_message;
use crate::support::paired_nodes::{PairedNodes, read_announced_address};
use crate::support::runner_access::test_runtime;
use crate::support::test_device::describe;
use crate::support::test_rerun::rerun_alone;
use crate::support::waiting::wait_for;

pub const REQUEST_LIMIT: Duration = Duration::from_secs(30);
const SHELL_VARIABLE: &str = "SHELL";
pub const FIRST_RUN_NUMBER: u32 = 1;
pub const USUAL_SIZE: TerminalSize = TerminalSize {
    columns: 80,
    rows: 24,
};
const IDENTITY_FILE_NAME: &str = "device-identity.key";
const HOME_VARIABLE: &str = "HOME";
const SEARCH_PATH_VARIABLE: &str = "PATH";
const SAFE_SHELL: &str = "/bin/sh";
const SAFE_SEARCH_PATH: &str = "/usr/bin:/bin";

#[derive(Debug)]
pub struct ShellDesk {
    pub task_id: TaskId,
    pub runner_address: PeerAddress,
    pub client_secret: [u8; 32],
    pub runtime: Runtime,
    client_endpoint: PeerEndpoint,
    nodes: PairedNodes,
}

impl ShellDesk {
    pub fn start() -> Result<Self, String> {
        let nodes =
            PairedNodes::start(local_settings(&["mac".to_owned()], 1))?;
        let runner_address =
            wait_for(REQUEST_LIMIT, "the runner's address", || {
                read_announced_address(&nodes.runner)
            })?;
        wait_for(REQUEST_LIMIT, "the client's address", || {
            read_announced_address(&nodes.client)
        })?;

        let identity_path = nodes.client_data.path().join(IDENTITY_FILE_NAME);
        let client_store = FileIdentityStore::new(identity_path);
        let client_secret = client_store.load_peer_secret();
        let client_secret = client_secret
            .map_err(describe)?
            .ok_or("the client has no peer secret")?;
        let runtime = test_runtime()?;
        let client_endpoint =
            runtime.block_on(bind_direct_endpoint(*client_secret))?;
        let desk = Self {
            task_id: TaskId(Uuid::new_v4()),
            runner_address,
            client_secret: *client_secret,
            runtime,
            client_endpoint,
            nodes,
        };
        let run_folder = desk.worktrees_folder().join(desk.run_folder_name());
        fs::create_dir_all(run_folder).map_err(describe)?;
        Ok(desk)
    }

    pub fn worktrees_folder(&self) -> PathBuf {
        self.nodes.runner_data.path().join(WORKTREES_FOLDER_NAME)
    }

    pub fn place_of_run(&self, run_number: u32) -> TerminalPlace {
        TerminalPlace::TaskFolder {
            task_id: self.task_id,
            run_number,
        }
    }

    pub async fn open_shell(&self) -> Result<PeerLink, String> {
        let place = self.place_of_run(FIRST_RUN_NUMBER);
        let (link, answer) = self.ask_for_shell(place).await?;
        if answer != RunnerMessage::Accepted {
            return Err(format!("the terminal did not open: {answer:?}"));
        }
        Ok(link)
    }

    pub fn read_opening_answer(
        &self,
        place: TerminalPlace,
    ) -> Result<RunnerMessage, String> {
        let (_link, answer) = self.block_in_time(self.ask_for_shell(place))?;
        Ok(answer)
    }

    pub fn block_in_time<Output>(
        &self,
        asking: impl Future<Output = Result<Output, String>>,
    ) -> Result<Output, String> {
        self.runtime.block_on(async {
            timeout(REQUEST_LIMIT, asking).await.map_err(describe)?
        })
    }

    async fn ask_for_shell(
        &self,
        place: TerminalPlace,
    ) -> Result<(PeerLink, RunnerMessage), String> {
        let connecting = self.client_endpoint.connect(&self.runner_address);
        let mut link = connecting.await.map_err(describe)?;
        let opening = describe_opening(place);
        let answer = exchange_message(&mut link, &opening).await?;
        Ok((link, answer))
    }

    fn run_folder_name(&self) -> String {
        let task_uuid = self.task_id.0.simple();
        format!("task-{task_uuid}-run-{FIRST_RUN_NUMBER}")
    }
}

pub fn describe_opening(place: TerminalPlace) -> ClientMessage {
    ClientMessage::OpenTerminal {
        place,
        size: USUAL_SIZE,
    }
}

pub fn rerun_with_shell(
    home: &Path,
    shell: &Path,
    test_name: &str,
) -> Result<String, String> {
    let mut test_program = describe_rerun(home)?;
    test_program.env(SHELL_VARIABLE, shell);
    rerun_alone(test_program, test_name)
}

pub fn rerun_without_shell(
    home: &Path,
    test_name: &str,
) -> Result<String, String> {
    let mut test_program = describe_rerun(home)?;
    test_program.env_remove(SHELL_VARIABLE);
    rerun_alone(test_program, test_name)
}

pub fn rerun_with_programs(
    home: &Path,
    test_name: &str,
) -> Result<String, String> {
    let search_path = format!("{}:{SAFE_SEARCH_PATH}", home.display());
    let mut test_program = describe_rerun(home)?;
    test_program.env(SEARCH_PATH_VARIABLE, search_path);
    rerun_alone(test_program, test_name)
}

pub fn rerun_with_home(
    home: &Path,
    test_name: &str,
) -> Result<String, String> {
    rerun_alone(describe_rerun(home)?, test_name)
}

fn describe_rerun(home: &Path) -> Result<Command, String> {
    let mut test_program = Command::new(env::current_exe().map_err(describe)?);
    test_program
        .env(HOME_VARIABLE, home)
        .env(SEARCH_PATH_VARIABLE, SAFE_SEARCH_PATH)
        .env(SHELL_VARIABLE, SAFE_SHELL);
    Ok(test_program)
}
