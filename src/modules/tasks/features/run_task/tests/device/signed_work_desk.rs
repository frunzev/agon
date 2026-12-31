use agon_modules::agents::SkillInstructions;
use agon_modules::devices::{Device, DeviceRole, SignedWorkProblem};
use agon_modules::projects::{AgentAccess, Repository};
use agon_modules::tasks::{
    RunAssignment, TaskDoer, TaskPlace, check_signed_work,
};
use agon_modules::workflows::sign_workflow;
use agon_modules::workspaces::{
    WorkspaceApprovals, WorkspaceProofs, WorkspaceProtection,
};
use agon_shared::encryption::{
    DeviceIdentity, ItemProof, SignedItem, prove_item,
};
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::entity_strategies::{
    sample_rule, sample_skill, sample_task, sample_time, sample_workflow,
};
use crate::support::granted_devices::describe_device;
use crate::support::property_failure::fail;
use crate::support::runner::assignments::assignment_for;

pub const PART_COUNT: usize = 8;

#[derive(Clone, Copy, Debug)]
pub enum FalseSigner {
    Runner,
    Revoked,
    OtherWorkspace,
    Unlisted,
}

pub fn describe_member(
    identity: &DeviceIdentity,
    role: DeviceRole,
    workspace_id: WorkspaceId,
) -> Device {
    Device {
        workspaces: vec![workspace_id],
        ..describe_device(identity, role)
    }
}

pub fn list_false_signer(
    signer: FalseSigner,
    identity: &DeviceIdentity,
    workspace_id: WorkspaceId,
) -> Vec<Device> {
    let client = describe_member(identity, DeviceRole::Client, workspace_id);
    match signer {
        FalseSigner::Runner => {
            vec![describe_member(identity, DeviceRole::Runner, workspace_id)]
        }
        FalseSigner::Revoked => vec![Device {
            revoked: true,
            ..client
        }],
        FalseSigner::OtherWorkspace => vec![Device {
            workspaces: vec![WorkspaceId(Uuid::from_u128(79))],
            ..client
        }],
        FalseSigner::Unlisted => Vec::new(),
    }
}

pub fn plain_work(text: &str) -> Result<RunAssignment, TestCaseError> {
    let workflow = sample_workflow(&[text.to_owned()]);
    let mut task = sample_task(text);
    task.doer = TaskDoer::Workflow {
        workflow_id: workflow.id,
    };
    let repository = Repository {
        address: "local.test/acme/app".to_owned(),
        default_branch: "main".to_owned(),
        agent_access: AgentAccess::ReadOnly,
    };
    let mut work = assignment_for(task, Some(workflow), vec![repository], 5)
        .map_err(fail)?;
    if let Some(project) = &mut work.project
        && let TaskPlace::InProject { project_id } = work.task.place
    {
        project.id = project_id;
    }
    work.workspace_approval_policy = ApprovalPolicy::AskBeforeRiskyActions;
    work.protected_files = ProtectedFiles::default();
    work.skills = vec![sample_skill(text)];
    work.rules = vec![sample_rule(text)];
    Ok(work)
}

pub fn prove<Item: SignedItem>(
    signer: &DeviceIdentity,
    item: &Item,
) -> Result<Option<ItemProof>, TestCaseError> {
    prove_item(signer, item, sample_time())
        .map(Some)
        .map_err(fail)
}

pub fn sign_part(
    work: &mut RunAssignment,
    part: usize,
    signer: &DeviceIdentity,
) -> Result<(), TestCaseError> {
    let workspace_id = work.workspace_id;
    match part {
        0 => work.task.proof = prove(signer, &work.task)?,
        1 => {
            if let Some(project) = &mut work.project {
                project.proof = prove(signer, project)?;
            }
        }
        2 => {
            if let Some(workflow) = &mut work.workflow {
                let signature = sign_workflow(signer, workflow, sample_time());
                workflow.signature = Some(signature.map_err(fail)?);
            }
        }
        3 => work.rules[0].proof = prove(signer, &work.rules[0])?,
        4 => work.skills[0].proof = prove(signer, &work.skills[0])?,
        5 => {
            let instructions = SkillInstructions::from(&work.skills[0]);
            work.skills[0].instructions_proof = prove(signer, &instructions)?;
        }
        6 => {
            let approvals = WorkspaceApprovals {
                workspace_id,
                approval_policy: work.workspace_approval_policy,
                proof: work.workspace_proofs.approval_policy.clone(),
            };
            work.workspace_proofs.approval_policy = prove(signer, &approvals)?;
        }
        _ => {
            let protection = WorkspaceProtection {
                workspace_id,
                protected_files: work.protected_files.clone(),
                proof: work.workspace_proofs.protected_files.clone(),
            };
            work.workspace_proofs.protected_files =
                prove(signer, &protection)?;
        }
    }
    Ok(())
}

pub fn sign_all(
    work: &mut RunAssignment,
    signer: &DeviceIdentity,
) -> Result<(), TestCaseError> {
    work.workspace_proofs = WorkspaceProofs::default();
    for part in 0..PART_COUNT {
        sign_part(work, part, signer)?;
    }
    Ok(())
}

pub fn is_refused(work: &RunAssignment, devices: &[Device]) -> bool {
    matches!(
        check_signed_work(work, devices),
        Err(SignedWorkProblem::Unconfirmed { .. } | SignedWorkProblem::MixedUp)
    )
}
