use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::json_text::read_text;
use crate::support::requirements::fleet::{CLIENT_DEVICE_NAME, Fleet};
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::task_agents::{
    TaskAgents, describe_project,
};
use crate::support::requirements::watched_runs::find_listed_device;
use crate::support::waiting::wait_for;

pub const MAIN_BRANCH: &str = "main";
const OWNER_ROLE: &str = "client_and_runner";
const HOME_PREFIX: &str = "~/";

#[derive(Clone, Debug)]
pub struct FolderProject {
    pub owner: String,
    pub root: PathBuf,
    pub project_id: String,
    address: String,
}

#[derive(Clone, Copy, Debug)]
pub enum OpenedPlace<'place> {
    Folder(&'place str),
    File(&'place str),
}

impl OpenedPlace<'_> {
    fn describe(self) -> (&'static str, &'static str, String) {
        match self {
            Self::Folder(folder) => {
                ("list_repository_files", "folder", folder.to_owned())
            }
            Self::File(path) => {
                ("read_repository_file", "path", path.to_owned())
            }
        }
    }
}

#[derive(Debug, Default)]
pub struct ProjectFilesWorld {
    pub agents: TaskAgents,
    pub task_title: Option<String>,
    projects: BTreeMap<String, FolderProject>,
    last_project: Option<String>,
    pub last_file: Option<String>,
    pub answer: Option<Result<Value, String>>,
}

impl ProjectFilesWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        self.agents.fleet()
    }

    pub fn place_home_path(
        &mut self,
        owner: &str,
        home_path: &str,
    ) -> Result<PathBuf, String> {
        let fleet = self.fleet()?;
        fleet.pair_machine(owner, OWNER_ROLE)?;
        wait_until_reachable(fleet, owner)?;
        let inside_home = home_path
            .strip_prefix(HOME_PREFIX)
            .ok_or_else(|| format!("{home_path} is not in the home folder"))?;
        Ok(fleet.runner(owner)?.home.path().join(inside_home))
    }

    pub fn add_folder_project(
        &mut self,
        name: &str,
        owner: &str,
        root: &Path,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        let checked = fleet.run_on_machine(
            owner,
            &json!({ "command": "check_local_folder", "path": root }),
        )?;
        let create = json!({
            "command": "create_project",
            "workspace_id": fleet.workspace_id,
            "name": name,
            "repositories": [{
                "address": checked["address"],
                "default_branch": checked["default_branch"],
                "agent_access": "read_only",
            }],
        });
        let project = fleet.run_on_machine(owner, &create)?;
        let folder_project = FolderProject {
            owner: owner.to_owned(),
            root: root.to_path_buf(),
            project_id: read_text(&project, "/id")?,
            address: read_text(&checked, "/address")?,
        };
        self.remember_project(name, folder_project);
        Ok(())
    }

    pub fn add_repository_project(
        &mut self,
        name: &str,
        root: &Path,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        let mut create = describe_project(fleet, LOCAL_REPOSITORY_ADDRESS);
        create["name"] = json!(name);
        let project = fleet.run(&create)?;
        let repository_project = FolderProject {
            owner: CLIENT_DEVICE_NAME.to_owned(),
            root: root.to_path_buf(),
            project_id: read_text(&project, "/id")?,
            address: LOCAL_REPOSITORY_ADDRESS.to_owned(),
        };
        self.remember_project(name, repository_project);
        Ok(())
    }

    fn remember_project(&mut self, name: &str, project: FolderProject) {
        self.projects.insert(name.to_owned(), project);
        self.last_project = Some(name.to_owned());
    }

    pub fn has_project(&self, name: &str) -> bool {
        self.projects.contains_key(name)
    }

    pub fn project(&self, name: &str) -> Result<FolderProject, String> {
        let project = self.projects.get(name).cloned();
        project.ok_or_else(|| format!("no project is named {name}"))
    }

    pub fn last_project_name(&self) -> Result<String, String> {
        self.last_project.clone().ok_or_else(|| "no project".into())
    }

    pub fn open_as_user(
        &mut self,
        project_name: &str,
        branch: &str,
        place: OpenedPlace<'_>,
    ) -> Result<(), String> {
        self.open_as(CLIENT_DEVICE_NAME, project_name, branch, place)
    }

    pub fn open_as(
        &mut self,
        reader: &str,
        project_name: &str,
        branch: &str,
        place: OpenedPlace<'_>,
    ) -> Result<(), String> {
        let project = self.project(project_name)?;
        let fleet = self.fleet()?;
        let answer = ask_for_place(fleet, reader, &project, branch, place);
        self.answer = Some(answer);
        Ok(())
    }

    pub fn read_answer(&self) -> Result<Value, String> {
        self.answer.clone().ok_or("nothing was opened")?
    }

    pub fn read_listed_names(&self) -> Result<Vec<String>, String> {
        let listing = self.read_answer()?;
        let entries = listing["entries"].as_array();
        let entries = entries.ok_or("the answer lists nothing")?;
        let mut names = Vec::new();
        for entry in entries {
            names.push(read_text(entry, "/name")?);
        }
        Ok(names)
    }
}

pub fn run_as(
    fleet: &mut Fleet,
    reader: &str,
    command: &Value,
) -> Result<Value, String> {
    if reader == CLIENT_DEVICE_NAME {
        return fleet.run(command);
    }
    fleet.run_on_machine(reader, command)
}

pub fn wait_until_reachable(fleet: &Fleet, name: &str) -> Result<(), String> {
    wait_for(CLAIM_LIMIT, "the computer to publish its address", || {
        let device = find_listed_device(fleet, "name", name)?;
        let is_reachable =
            device.is_some_and(|device| !device["peer_address"].is_null());
        Ok(is_reachable.then_some(()))
    })
}

fn wait_for_source(
    fleet: &mut Fleet,
    reader: &str,
    project: &FolderProject,
) -> Result<String, String> {
    let question = json!({
        "command": "list_repository_branches",
        "project_id": project.project_id,
        "repository_address": project.address,
    });
    wait_for(CLAIM_LIMIT, "a computer that offers the files", || {
        let source = run_as(fleet, reader, &question)?;
        if source["kind"] != "available" {
            return Ok(None);
        }
        read_text(&source, "/runner/device_id").map(Some)
    })
}

fn ask_for_place(
    fleet: &mut Fleet,
    reader: &str,
    project: &FolderProject,
    branch: &str,
    place: OpenedPlace<'_>,
) -> Result<Value, String> {
    let runner_id = wait_for_source(fleet, reader, project)?;
    let (command, place_field, place_text) = place.describe();
    let mut question = json!({
        "command": command,
        "project_id": project.project_id,
        "repository_address": project.address,
        "runner_id": runner_id,
        "branch": branch,
    });
    question[place_field] = json!(place_text);
    run_as(fleet, reader, &question)
}
