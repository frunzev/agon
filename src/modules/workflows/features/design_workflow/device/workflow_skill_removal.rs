use agon_shared::ids::SkillId;

use crate::workflows::features::design_workflow::SaveWorkflowRequest;
use crate::workflows::send_workflow_signature;
use crate::workflows::shared::{
    SignatureState, Workflow, WorkflowAgent, read_shown_signature_state,
};

use crate::devices::{DeviceSession, NodeError, SignedServerClient};

pub async fn remove_skill_from_workflows(
    session: &DeviceSession,
    client: &SignedServerClient<'_>,
    skill_id: SkillId,
) -> Result<(), NodeError> {
    let devices = session.list_devices().await?;
    for listing in client.list_workflows().await? {
        let stored_workflow = &listing.workflow;
        if !uses_skill(stored_workflow, skill_id) {
            continue;
        }

        let state = read_shown_signature_state(stored_workflow, &devices);
        let was_signed = state == SignatureState::Signed;
        let request = SaveWorkflowRequest {
            workflow: without_skill(stored_workflow, skill_id),
        };
        client.update_workflow(stored_workflow.id, &request).await?;

        if was_signed {
            send_workflow_signature(session, client, &request.workflow)
                .await?;
        }
    }
    Ok(())
}

fn uses_skill(workflow: &Workflow, skill_id: SkillId) -> bool {
    workflow
        .agents
        .iter()
        .any(|agent| agent.skills.contains(&skill_id))
}

fn without_skill(workflow: &Workflow, skill_id: SkillId) -> Workflow {
    let mut agents = Vec::new();
    for agent in &workflow.agents {
        let mut skills = agent.skills.clone();
        skills.retain(|kept_skill| *kept_skill != skill_id);
        agents.push(WorkflowAgent {
            skills,
            ..agent.clone()
        });
    }
    Workflow {
        agents,
        ..workflow.clone()
    }
}
