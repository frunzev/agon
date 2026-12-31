use std::cell::RefCell;

use orchestration_requirements::feature_model::DataTable;
use orchestration_requirements::scenario_running::StepDefinition;
use orchestration_requirements::step_pattern::StepCaptures;
use serde_json::json;
use tempfile::TempDir;

use crate::support::client_pairing::{JoiningClient, pair_in_role};
use crate::support::error_description::describe;
use crate::support::git_origin::{
    LOCAL_REPOSITORY_ADDRESS, create_local_origin, run_git,
};
use crate::support::json_text::read_text;
use crate::support::requirements::agent_starts::wait_for_start_under;
use crate::support::requirements::approvals_world::{
    APPROVED, find_waiting_approval,
};
use crate::support::requirements::backups_world::{
    ACTIVE_STANDING, BackupsWorld,
};
use crate::support::requirements::conversing_agent::install_conversing_agent;
use crate::support::requirements::fleet_machines::MachineFolders;
use crate::support::requirements::fleet_pairing::RUNNER_ROLE;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::push_steps::{
    CHANGED_FILE, finish_with_changed_file,
};
use crate::support::requirements::runner_process::{
    RUNNER_CLAIM_SECONDS, RunnerFolders, RunnerProcess, STANDARD_RUNNER_LABEL,
    STANDARD_SLOT_CAPACITY, StartingPlace,
};
use crate::support::requirements::runners_steps::captured;
use crate::support::requirements::starting_turns::StartingTurn;
use crate::support::requirements::task_agents::ASKING_POLICY;
use crate::support::shown_approvals::decide_as_shown;
use crate::support::waiting::wait_for;

const AGENT_KEY: &str = "agent-key-1";
const NO_WAITING_AGENT: &str = "no agent asked to push its work";

#[derive(Debug)]
struct WorkingRunner {
    process: RunnerProcess,
    folders: MachineFolders,
    origin_root: TempDir,
    records: TempDir,
}

#[derive(Debug)]
pub struct WaitingAgent {
    runner: WorkingRunner,
    run_id: String,
    approval_id: String,
}

impl WorkingRunner {
    fn start() -> Result<Self, String> {
        let _turn = StartingTurn::wait_for_one();
        let folders = MachineFolders::create()?;
        let origin_root = TempDir::new().map_err(describe)?;
        let records = TempDir::new().map_err(describe)?;
        create_local_origin(origin_root.path())?;
        install_conversing_agent(folders.home.path())?;

        let runner_folders = RunnerFolders {
            identity: folders.data.path(),
            runner_data: folders.data.path(),
            home: folders.home.path(),
            origin_root: origin_root.path(),
            records: records.path(),
            starting_place: StartingPlace::default(),
        };
        let labels = [STANDARD_RUNNER_LABEL.to_owned()];
        let process = RunnerProcess::start(
            runner_folders,
            &labels,
            STANDARD_SLOT_CAPACITY,
            RUNNER_CLAIM_SECONDS,
        )?;
        Ok(Self {
            process,
            folders,
            origin_root,
            records,
        })
    }

    fn pair_with_host(
        &mut self,
        world: &BackupsWorld,
        runner_name: &str,
    ) -> Result<(), String> {
        let host = world.host()?;
        let machine = JoiningClient {
            name: runner_name,
            server_address: &host.read_hosted_address()?,
            workspace_id: world.workspace_id()?,
        };
        let process = RefCell::new(&mut self.process);
        pair_in_role(
            &|command| host.run(command),
            &|command| process.borrow_mut().run(command),
            &machine,
            RUNNER_ROLE,
        )
    }

    fn let_agent_finish(&self) -> Result<(), String> {
        let records = self.records.path();
        let runner_data = self.folders.data.path();
        let start = wait_for_start_under(records, AGENT_KEY, runner_data)?;
        finish_with_changed_file(records, AGENT_KEY, &start.folder)
    }
}

fn ask_to_push(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let mut runner = WorkingRunner::start()?;
    runner.pair_with_host(world, &captured(captures, 0)?)?;

    let title = captured(captures, 1)?;
    let task_id =
        world.save_described_task(&title, AGENT_KEY, ASKING_POLICY)?;
    let host = world.host()?;
    let start = json!({ "command": "start_task", "task_id": task_id });
    let run_id = read_text(&host.run(&start)?, "/id")?;
    runner.let_agent_finish()?;

    let approval_id = wait_for(CLAIM_LIMIT, "the approval request", || {
        let listed = host.run(&json!({ "command": "list_approvals" }))?;
        find_waiting_approval(&listed, &run_id)
    })?;
    world.waiting_agent = Some(WaitingAgent {
        runner,
        run_id,
        approval_id,
    });
    Ok(())
}

fn start_backup_meanwhile(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    world.start_backup_on(&captured(captures, 0)?)?;
    let agent = world.waiting_agent.as_mut().ok_or(NO_WAITING_AGENT)?;
    agent.runner.process.run(&json!({ "command": "status" }))?;
    Ok(())
}

fn allow_push_on(
    world: &mut BackupsWorld,
    captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let machine_name = captured(captures, 0)?;
    world.wait_for_standing(&machine_name, ACTIVE_STANDING)?;
    world.move_host_to(&machine_name)?;
    let agent = world.waiting_agent.as_ref().ok_or(NO_WAITING_AGENT)?;
    let host = world.host()?;
    decide_as_shown(
        |command| host.run(command),
        &agent.approval_id,
        APPROVED,
    )?;
    Ok(())
}

fn check_work_is_pushed(
    world: &mut BackupsWorld,
    _captures: &StepCaptures,
    _table: &DataTable,
) -> Result<(), String> {
    let agent = world.waiting_agent.as_ref().ok_or(NO_WAITING_AGENT)?;
    let host = world.host()?;
    let show = json!({ "command": "show_run", "run_id": agent.run_id });
    let run = wait_for(CLAIM_LIMIT, "the run to be done", || {
        let run = host.run(&show)?["run"].clone();
        Ok((run["status"] == "done").then_some(run))
    })?;

    let branch = read_text(&run, "/worktree_branch")?;
    let pushed_file = format!("{branch}:{CHANGED_FILE}");
    let origin_root = agent.runner.origin_root.path();
    let origin = origin_root.join(LOCAL_REPOSITORY_ADDRESS);
    run_git(&origin, &["cat-file", "-e", &pushed_file])?;
    Ok(())
}

pub const BACKUP_APPROVAL_STEPS: &[StepDefinition<BackupsWorld>] = &[
    StepDefinition {
        pattern: "an agent on {string} asks to push its work on {string}",
        handler: ask_to_push,
    },
    StepDefinition {
        pattern: "{string} became a backup since then",
        handler: start_backup_meanwhile,
    },
    StepDefinition {
        pattern: "the user allows the push on {string}",
        handler: allow_push_on,
    },
    StepDefinition {
        pattern: "the agent pushes its work",
        handler: check_work_is_pushed,
    },
];
