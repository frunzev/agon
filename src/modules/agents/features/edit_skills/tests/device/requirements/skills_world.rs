use agon_shared::ids::{ProjectId, WorkspaceId};
use agon_shared::scope::{Scope, applies_to};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::support::error_description::describe;
use crate::support::json_text::read_text;
use crate::support::requirements::agon_edits::plan_edit;
use crate::support::requirements::agon_items::{
    SKILL_KIND, create_command, find_item,
};
use crate::support::requirements::agon_talk::AgonTalk;
use crate::support::requirements::approvals_world::list_approval_views;
use crate::support::requirements::fleet::Fleet;
use crate::support::requirements::fleet_work::CLAIM_LIMIT;
use crate::support::requirements::task_agents::{ASKING_POLICY, TaskAgents};
use crate::support::waiting::wait_for;

const OLD_INSTRUCTIONS: &str = "Build the app and upload it.";
pub const NEW_INSTRUCTIONS: &str = "Test the app, build it and upload it.";
const USER_INSTRUCTIONS: &str = "Ask me, then build the app.";
const TASK_TITLE: &str = "Release the app";
const IMPROVEMENT_ACTION: &str = "improve_skill";

#[derive(Clone, Debug)]
pub struct KnownProject {
    pub name: String,
    pub id: String,
    pub workspace_id: String,
}

#[derive(Debug, Default)]
pub struct SkillsWorld {
    pub agents: TaskAgents,
    pub talk: AgonTalk,
    pub last_skill: Option<String>,
    pub known_workspaces: Vec<(String, String)>,
    pub known_projects: Vec<KnownProject>,
}

fn parse_field<Field: DeserializeOwned>(
    field: &Value,
) -> Result<Field, String> {
    serde_json::from_value(field.clone()).map_err(describe)
}

fn compose_improvement(skill_name: &str, instructions: &str) -> String {
    format!(
        "SKILL IMPROVEMENT: {skill_name}\n{instructions}\n\
         END SKILL IMPROVEMENT"
    )
}

impl SkillsWorld {
    pub fn fleet(&mut self) -> Result<&mut Fleet, String> {
        self.agents.fleet()
    }

    pub fn last_skill(&self) -> Result<String, String> {
        self.last_skill
            .clone()
            .ok_or_else(|| "no skill was created".to_owned())
    }

    pub fn create_skill(
        &mut self,
        name: &str,
        improvement: &str,
        scope: Option<Value>,
    ) -> Result<(), String> {
        let fleet = self.fleet()?;
        let mut create = create_command(fleet, SKILL_KIND, name)?;
        create["instructions"] = json!(OLD_INSTRUCTIONS);
        create["improvement"] = json!(improvement);
        if let Some(scope) = scope {
            create["scope"] = scope;
        }
        fleet.run(&create)?;
        self.last_skill = Some(name.to_owned());
        Ok(())
    }

    pub fn find_skill_in(
        &mut self,
        workspace_id: &str,
        name: &str,
    ) -> Result<Value, String> {
        let listing = self.fleet()?.run(&json!({
            "command": "list_skills",
            "workspace_id": workspace_id,
        }))?;
        find_item(SKILL_KIND, &listing, name)
    }

    pub fn find_skill(&mut self, name: &str) -> Result<Value, String> {
        let workspace_id = self.fleet()?.workspace_id.clone();
        self.find_skill_in(&workspace_id, name)
    }

    pub fn check_old_instructions(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        let skill = self.find_skill(name)?;
        if skill["instructions"] != OLD_INSTRUCTIONS {
            return Err(format!("the skill is saved as {skill}"));
        }
        Ok(())
    }

    pub fn change_instructions(&mut self, name: &str) -> Result<(), String> {
        let skill = self.find_skill(name)?;
        let fleet = self.fleet()?;
        let mut update = plan_edit(fleet, SKILL_KIND, &skill)?.command;
        update["instructions"] = json!(USER_INSTRUCTIONS);
        fleet.run(&update)?;
        Ok(())
    }

    pub fn check_user_instructions(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        let skill = self.find_skill(name)?;
        if skill["instructions"] != USER_INSTRUCTIONS {
            return Err(format!("the skill is saved as {skill}"));
        }
        Ok(())
    }

    pub fn wait_for_new_instructions(
        &mut self,
        name: &str,
    ) -> Result<(), String> {
        wait_for(CLAIM_LIMIT, "the new instructions", || {
            let skill = self.find_skill(name)?;
            let is_saved = skill["instructions"] == NEW_INSTRUCTIONS;
            Ok(is_saved.then_some(()))
        })
    }

    pub fn create_named_project(
        &mut self,
        name: &str,
        workspace_id: &str,
    ) -> Result<(), String> {
        let project = self.fleet()?.run(&json!({
            "command": "create_project",
            "workspace_id": workspace_id,
            "name": name,
            "repositories": [],
        }))?;
        self.known_projects.push(KnownProject {
            name: name.to_owned(),
            id: read_text(&project, "/id")?,
            workspace_id: workspace_id.to_owned(),
        });
        Ok(())
    }

    pub fn find_project(&self, name: &str) -> Result<KnownProject, String> {
        let mut projects = self.known_projects.iter();
        let project = projects.find(|project| project.name == name);
        project
            .cloned()
            .ok_or_else(|| format!("no project is named {name}"))
    }

    pub fn applies_to_project(
        &mut self,
        project: &KnownProject,
    ) -> Result<bool, String> {
        let name = self.last_skill()?;
        let skill = self.find_skill_in(&project.workspace_id, &name)?;
        let scope: Scope = parse_field(&skill["scope"])?;
        let workspace_id: WorkspaceId =
            parse_field(&json!(project.workspace_id))?;
        let project_id: ProjectId = parse_field(&json!(project.id))?;
        Ok(applies_to(&scope, workspace_id, project_id))
    }

    pub fn start_agent(&mut self) -> Result<(), String> {
        self.agents.save_task(TASK_TITLE, &json!(ASKING_POLICY))?;
        self.agents.start_agent(TASK_TITLE)
    }

    pub fn read_agent_key(&self) -> Result<String, String> {
        Ok(self.agents.agent(TASK_TITLE)?.key)
    }

    pub fn propose_new_instructions(
        &mut self,
        skill_name: &str,
    ) -> Result<(), String> {
        self.propose(skill_name, NEW_INSTRUCTIONS)
    }

    pub fn propose(
        &mut self,
        skill_name: &str,
        instructions: &str,
    ) -> Result<(), String> {
        self.start_agent()?;
        self.propose_while_working(skill_name, instructions)
    }

    pub fn propose_while_working(
        &mut self,
        skill_name: &str,
        instructions: &str,
    ) -> Result<(), String> {
        let text = compose_improvement(skill_name, instructions);
        let say = json!({ "order": "say", "text": text });
        self.agents.order(TASK_TITLE, &say)?;
        self.agents
            .order(TASK_TITLE, &json!({ "order": "finish" }))?;
        self.agents.wait_for_run_status(TASK_TITLE, "done")?;
        Ok(())
    }

    pub fn read_runner_name(&self) -> Result<String, String> {
        Ok(self.agents.agent(TASK_TITLE)?.runner_name)
    }

    pub fn revoke_runner(&mut self) -> Result<(), String> {
        let runner_name = self.read_runner_name()?;
        let fleet = self.fleet()?;
        let show_status = json!({ "command": "status" });
        let status = fleet.run_on_machine(&runner_name, &show_status)?;
        fleet.run(&json!({
            "command": "revoke_device",
            "device_id": read_text(&status, "/device_id")?,
        }))?;
        Ok(())
    }

    pub fn find_waiting_change(&mut self) -> Result<Option<String>, String> {
        for view in list_approval_views(self.fleet()?)? {
            let approval = &view["approval"];
            let is_waiting_change = view["is_waiting"] == true
                && approval["action"]["kind"] == IMPROVEMENT_ACTION;
            if is_waiting_change {
                return read_text(approval, "/id").map(Some);
            }
        }
        Ok(None)
    }

    pub fn wait_for_waiting_change(&mut self) -> Result<String, String> {
        wait_for(CLAIM_LIMIT, "the change to wait for approval", || {
            self.find_waiting_change()
        })
    }
}
