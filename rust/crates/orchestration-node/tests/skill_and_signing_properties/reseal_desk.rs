use orchestration_core::workflow::Workflow;
use orchestration_core::workflow_document::render_workflow_document;
use orchestration_node::content_sealing::{WorkspaceKeyring, seal_workflow};
use orchestration_security::documents::sign_document;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::sealing::WorkspaceKey;
use proptest::sample::Index;
use proptest::test_runner::TestCaseError;

use crate::sealing_properties::sealing_samples::workspace_number;
use crate::support::entity_strategies::{
    reseal_with_keys, sample_keyring, sample_workflow,
};
use crate::support::test_device::fail;

const CHANGED_SUFFIX: &str = " (changed)";

#[derive(Debug)]
pub struct SealedSample {
    pub workspace_key: WorkspaceKey,
    pub keyring: WorkspaceKeyring,
    pub plain: Workflow,
    pub stored: Workflow,
}

#[derive(Debug)]
pub struct SignedSample {
    pub workspace_key: WorkspaceKey,
    pub keyring: WorkspaceKeyring,
    pub identity: DeviceIdentity,
    pub plain: Workflow,
    pub signed: Workflow,
}

#[derive(Debug)]
pub struct ChangedSample {
    pub changed: Workflow,
    pub after_change: Workflow,
}

pub fn seal_sample(
    key_number: u128,
    agent_tasks: &[String],
) -> Result<SealedSample, TestCaseError> {
    let (workspace_key, keyring) =
        sample_keyring(workspace_number(key_number)).map_err(fail)?;
    let plain = sample_workflow(agent_tasks);
    let stored = seal_workflow(&[&workspace_key], &plain).map_err(fail)?;
    Ok(SealedSample {
        workspace_key,
        keyring,
        plain,
        stored,
    })
}

pub fn sign_sample(
    key_number: u128,
    plain: Workflow,
) -> Result<SignedSample, TestCaseError> {
    let (workspace_key, keyring) =
        sample_keyring(workspace_number(key_number)).map_err(fail)?;
    let identity = DeviceIdentity::generate().map_err(fail)?;
    let sealed = seal_workflow(&[&workspace_key], &plain).map_err(fail)?;
    let document = render_workflow_document(&sealed);
    let signed = Workflow {
        signature: Some(sign_document(&identity, &document)),
        ..sealed
    };
    Ok(SignedSample {
        workspace_key,
        keyring,
        identity,
        plain,
        signed,
    })
}

pub fn save_as_the_server_does(
    workspace_key: &WorkspaceKey,
    plain_workflow: &Workflow,
    stored_workflow: &Workflow,
) -> Result<Workflow, TestCaseError> {
    let resealed =
        reseal_with_keys(&[workspace_key], plain_workflow, stored_workflow)
            .map_err(fail)?;
    Ok(Workflow {
        signature: stored_workflow.signature.clone(),
        ..resealed
    })
}

pub fn save_one_change(
    sample: &SignedSample,
    step: Index,
) -> Result<ChangedSample, TestCaseError> {
    let mut changed = sample.plain.clone();
    let position = step.index(changed.agents.len());
    changed.agents[position].task.push_str(CHANGED_SUFFIX);
    let after_change = save_as_the_server_does(
        &sample.workspace_key,
        &changed,
        &sample.signed,
    )?;
    Ok(ChangedSample {
        changed,
        after_change,
    })
}

pub fn save_change_and_revert(
    sample: &SignedSample,
    step: Index,
) -> Result<Workflow, TestCaseError> {
    let change = save_one_change(sample, step)?;
    save_as_the_server_does(
        &sample.workspace_key,
        &sample.plain,
        &change.after_change,
    )
}

pub fn drift_from_signature(
    sample: &SignedSample,
    plain: &Workflow,
) -> Result<Workflow, TestCaseError> {
    let fresh_copy =
        seal_workflow(&[&sample.workspace_key], plain).map_err(fail)?;
    Ok(Workflow {
        signature: sample.signed.signature.clone(),
        ..fresh_copy
    })
}

pub fn signed_document_of(stored: &Workflow) -> String {
    stored
        .signature
        .as_ref()
        .map(|signature| signature.signed_document.clone())
        .unwrap_or_default()
}
