use agon_shared::encryption::SignedItem;
use agon_shared::ids::{RunId, WorkspaceId};
use agon_shared::scope::applies_to;

use crate::agents::{Rule, Skill, SkillImprovement, SkillInstructions};
use crate::devices::{
    Device, SignedWork, SignedWorkProblem, find_client_proof,
    find_member_proof,
};
use crate::tasks::shared::{RunAssignment, TaskPlace};
use crate::workflows::WorkflowDocument;
use crate::workspaces::{WorkspaceApprovals, WorkspaceProtection};

const TASK_KIND: &str = "task";
const PROJECT_KIND: &str = "project";
const WORKFLOW_KIND: &str = "workflow";
const RULE_KIND: &str = "rule";
const SKILL_KIND: &str = "skill";
const INSTRUCTIONS_KIND: &str = "instructions of the skill";
const SETTINGS_KIND: &str = "settings of the workspace";
const APPROVALS_NAME: &str = "Commands and pushes";
const PROTECTION_NAME: &str = "Files agents can't read";

struct WorkCheck<'devices> {
    devices: &'devices [Device],
    workspace_id: WorkspaceId,
    signed_work: Vec<SignedWork>,
}

pub fn check_signed_work(
    assignment: &RunAssignment,
    devices: &[Device],
) -> Result<Vec<SignedWork>, SignedWorkProblem> {
    require_own_parts(assignment)?;
    let workspace_id = assignment.workspace_id;
    let mut check = WorkCheck {
        devices,
        workspace_id,
        signed_work: Vec::new(),
    };
    check.require(&assignment.task, TASK_KIND, &assignment.task.title)?;
    if let Some(project) = &assignment.project {
        check.require(project, PROJECT_KIND, &project.name)?;
    }
    if let Some(workflow) = &assignment.workflow {
        let run_id = Some(assignment.run.id);
        let name = &workflow.name;
        let document = WorkflowDocument::from(workflow);
        check.require_kept(&document, WORKFLOW_KIND, name, run_id)?;
    }
    for rule in &assignment.rules {
        check.require(rule, RULE_KIND, &rule.title)?;
    }
    for skill in &assignment.skills {
        check.require(skill, SKILL_KIND, &skill.name)?;
        check.require_instructions(skill)?;
    }

    let approvals = WorkspaceApprovals {
        workspace_id,
        approval_policy: assignment.workspace_approval_policy,
        proof: assignment.workspace_proofs.approval_policy.clone(),
    };
    check.require(&approvals, SETTINGS_KIND, APPROVALS_NAME)?;
    let protection = WorkspaceProtection {
        workspace_id,
        protected_files: assignment.protected_files.clone(),
        proof: assignment.workspace_proofs.protected_files.clone(),
    };
    check.require(&protection, SETTINGS_KIND, PROTECTION_NAME)?;
    Ok(check.signed_work)
}

impl WorkCheck<'_> {
    fn require<Item: SignedItem>(
        &mut self,
        item: &Item,
        kind: &'static str,
        name: &str,
    ) -> Result<(), SignedWorkProblem> {
        self.require_kept(item, kind, name, None)
    }

    fn require_kept<Item: SignedItem>(
        &mut self,
        item: &Item,
        kind: &'static str,
        name: &str,
        kept_by_run: Option<RunId>,
    ) -> Result<(), SignedWorkProblem> {
        let signed_at =
            find_client_proof(item, self.devices, self.workspace_id);
        self.signed_work.push(SignedWork {
            domain: Item::DOMAIN,
            kind,
            name: name.to_owned(),
            id: item.id(),
            signed_at: signed_at.ok_or_else(|| refuse(kind, name))?,
            kept_by_run,
        });
        Ok(())
    }

    fn require_instructions(
        &mut self,
        skill: &Skill,
    ) -> Result<(), SignedWorkProblem> {
        let instructions = SkillInstructions::from(skill);
        let may_agents_sign = skill.improvement == SkillImprovement::Auto;
        let (devices, workspace_id) = (self.devices, self.workspace_id);
        let signed_at = if may_agents_sign {
            find_member_proof(&instructions, devices, workspace_id)
        } else {
            find_client_proof(&instructions, devices, workspace_id)
        };
        let name = &skill.name;
        self.signed_work.push(SignedWork {
            domain: SkillInstructions::DOMAIN,
            kind: INSTRUCTIONS_KIND,
            name: name.clone(),
            id: skill.id.0,
            signed_at: signed_at
                .ok_or_else(|| refuse(INSTRUCTIONS_KIND, name))?,
            kept_by_run: None,
        });
        Ok(())
    }
}

fn refuse(kind: &'static str, name: &str) -> SignedWorkProblem {
    SignedWorkProblem::Unconfirmed {
        kind,
        name: name.to_owned(),
    }
}

fn require_own_parts(
    assignment: &RunAssignment,
) -> Result<(), SignedWorkProblem> {
    let workspace_id = assignment.workspace_id;
    let task = &assignment.task;
    let is_in_place = match (task.place, &assignment.project) {
        (TaskPlace::InProject { project_id }, Some(project)) => {
            project.id == project_id && project.workspace_id == workspace_id
        }
        (
            TaskPlace::InWorkspace {
                workspace_id: own_id,
            },
            None,
        ) => own_id == workspace_id,
        _ => false,
    };
    let is_own_run = assignment.run.task_id == task.id;
    if is_in_place && is_own_run && has_own_library(assignment) {
        return Ok(());
    }
    Err(SignedWorkProblem::MixedUp)
}

fn has_own_library(assignment: &RunAssignment) -> bool {
    let (rules, skills) = (&assignment.rules, &assignment.skills);
    let Some(project) = &assignment.project else {
        return rules.is_empty() && skills.is_empty();
    };
    let workspace_id = assignment.workspace_id;
    let is_own_rule =
        |rule: &Rule| applies_to(&rule.scope, workspace_id, project.id);
    let is_own_skill =
        |skill: &Skill| applies_to(&skill.scope, workspace_id, project.id);
    rules.iter().all(is_own_rule) && skills.iter().all(is_own_skill)
}
