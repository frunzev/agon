use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use orchestration_core::agent_place::AgentPlace;
use orchestration_core::identifiers::TaskId;
use orchestration_core::peer_address::PeerAddress;
use orchestration_core::terminal_screen::TerminalSize;
use orchestration_hub::leftover_removal::remove_task_folder;
use orchestration_hub::task_places::note_task_place;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, TerminalPlace,
};
use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_link::PeerLink;
use serde_json::{Value, json};
use tokio::runtime::Runtime;
use tokio::time::timeout;
use uuid::Uuid;

use crate::runner_launch_properties::engine_desk::{
    container_sandbox, local_sandbox, runner_settings,
};
use crate::support::command_builders::choose_terminals_command;
use crate::support::hosted_runner::WORKTREES_FOLDER_NAME;
use crate::support::link_points::open_point;
use crate::support::live_link_exchange::exchange_message;
use crate::support::paired_nodes::{PairedNodes, read_announced_address};
use crate::support::runner_access::test_runtime;
use crate::support::saved_peer_secret::load_saved_peer_secret;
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
const RUNNER_LABEL: &str = "mac";

#[derive(Debug)]
pub struct ShellDesk {
    pub task_id: TaskId,
    pub runner_address: PeerAddress,
    pub client_secret: EndpointSecret,
    pub runtime: Runtime,
    client: LinkPoint,
    nodes: PairedNodes,
}

impl ShellDesk {
    pub fn start() -> Result<Self, String> {
        Self::start_offering(&local_sandbox())
    }

    pub fn start_in_docker() -> Result<Self, String> {
        Self::start_offering(&container_sandbox(&[]))
    }

    fn start_offering(sandbox: &Value) -> Result<Self, String> {
        let settings = runner_settings(sandbox, &[RUNNER_LABEL.to_owned()]);
        let nodes = PairedNodes::start(settings)?;
        let runner_address =
            wait_for(REQUEST_LIMIT, "the runner's address", || {
                read_announced_address(&nodes.runner)
            })?;
        wait_for(REQUEST_LIMIT, "the client's address", || {
            read_announced_address(&nodes.client)
        })?;

        let identity_path = nodes.client_data.path().join(IDENTITY_FILE_NAME);
        let client_secret = load_saved_peer_secret(&identity_path)?;
        let runtime = test_runtime()?;
        let client = {
            let _entered = runtime.enter();
            open_point(&client_secret).map_err(describe)?
        };
        let desk = Self {
            task_id: TaskId(Uuid::new_v4()),
            runner_address,
            client_secret,
            runtime,
            client,
            nodes,
        };
        desk.note_places(&[])?;
        desk.choose_terminals(true)?;
        Ok(desk)
    }

    pub fn note_places(&self, places: &[AgentPlace]) -> Result<(), String> {
        let run_folder = self.task_folder();
        remove_task_folder(&run_folder).map_err(describe)?;
        fs::create_dir_all(&run_folder).map_err(describe)?;
        for place in places {
            note_task_place(&run_folder, *place).map_err(describe)?;
        }
        Ok(())
    }

    pub fn choose_terminals(&self, allowed: bool) -> Result<(), String> {
        self.nodes.runner.run(&choose_terminals_command(allowed))?;
        Ok(())
    }

    pub fn worktrees_folder(&self) -> PathBuf {
        self.nodes.runner_data.path().join(WORKTREES_FOLDER_NAME)
    }

    pub fn task_folder(&self) -> PathBuf {
        let task_uuid = self.task_id.0.simple();
        let folder_name = format!("task-{task_uuid}-run-{FIRST_RUN_NUMBER}");
        self.worktrees_folder().join(folder_name)
    }

    pub fn protect_file(&self, file_name: &str) -> Result<(), String> {
        let client = &self.nodes.client;
        let views = client.run(&json!({ "command": "list_workspaces" }))?;
        client.run(&json!({
            "command": "set_protected_files",
            "workspace_id": views[0]["workspace"]["id"],
            "patterns": [file_name],
        }))?;
        Ok(())
    }

    pub fn place_of_run(&self, run_number: u32) -> TerminalPlace {
        TerminalPlace::TaskFolder {
            task_id: self.task_id,
            run_number,
        }
    }

    pub async fn open_shell(&self) -> Result<PeerLink, String> {
        let place = self.place_of_run(FIRST_RUN_NUMBER);
        self.open_shell_in(place).await
    }

    pub async fn open_shell_in(
        &self,
        place: TerminalPlace,
    ) -> Result<PeerLink, String> {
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

    pub async fn ask_for_shell(
        &self,
        place: TerminalPlace,
    ) -> Result<(PeerLink, RunnerMessage), String> {
        let calling = self.client.call_device(&self.runner_address);
        let mut link = calling.await.map_err(describe)?;
        let opening = describe_opening(place);
        let answer = exchange_message(&mut link, &opening).await?;
        Ok((link, answer))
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
