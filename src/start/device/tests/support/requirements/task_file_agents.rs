use serde_json::json;

use crate::support::requirements::conversing_agent::install_conversing_agent;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::project_files_world::ProjectFilesWorld;
use crate::support::requirements::project_folder_steps::{
    COPY_OWNER_NAME, add_copy_on, commit_files,
};
use crate::support::requirements::task_agents::{
    ASKING_POLICY, find_repository_folder,
};
use crate::support::waiting::wait_for;

const COMMITTED_TEXT: &str = "fn log_in() {}";

pub fn task_title(world: &ProjectFilesWorld) -> Result<String, String> {
    let title = world.task_title.clone();
    title.ok_or_else(|| "no task was started".to_owned())
}

pub fn start_agent_of(
    world: &mut ProjectFilesWorld,
    title: &str,
) -> Result<(), String> {
    let project = world.project(&world.last_project_name()?)?;
    let fleet = world.fleet()?;
    install_conversing_agent(fleet.runner(&project.owner)?.home.path())?;
    let agents = &mut world.agents;
    agents.adopt_project(&json!({ "id": project.project_id }))?;
    agents.save_task(title, &json!(ASKING_POLICY))?;
    agents.start_agent_on(title, &project.owner)?;
    world.task_title = Some(title.to_owned());
    Ok(())
}

pub fn commit_login_file(
    world: &mut ProjectFilesWorld,
    project_name: &str,
    path: &str,
) -> Result<(), String> {
    add_copy_on(world, project_name, COPY_OWNER_NAME)?;
    let root = world.project(project_name)?.root;
    commit_files(&root, &[(path, COMMITTED_TEXT)])
}

pub fn place_in_repository(
    world: &ProjectFilesWorld,
    path: &str,
) -> Result<String, String> {
    let folder = world.agents.agent(&task_title(world)?)?.folder;
    Ok(format!("{}/{path}", find_repository_folder(&folder)?))
}

pub fn read_task_branch(
    world: &mut ProjectFilesWorld,
) -> Result<String, String> {
    let title = task_title(world)?;
    wait_for(CLAIM_LIMIT, "the branch of the task", || {
        let run = world.agents.read_run(&title)?;
        Ok(run["worktree_branch"].as_str().map(str::to_owned))
    })
}
