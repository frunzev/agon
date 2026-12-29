use agon_modules::workspaces::WorkspaceKeyring;
use agon_shared::encryption::WorkspaceKey;
use orchestration_core::workflow::Workflow;
use orchestration_node::content_sealing::{open_workflow, seal_workflow};
use proptest::prelude::*;
use proptest::sample::Index;

use crate::sealing_properties::sealing_samples::{
    SEALING_CASES, foreign_keyring, hostile_texts_strategy,
    is_hex_only_sealed_text, is_unreadable, tamper_sealed_text,
    workspace_number,
};
use crate::support::entity_strategies::{
    reseal_with_keys, sample_keyring, sample_workflow,
};
use crate::support::test_device::fail;

struct SealedSampleWorkflow {
    workspace_key: WorkspaceKey,
    keyring: WorkspaceKeyring,
    workflow: Workflow,
    sealed: Workflow,
}

fn seal_sample_workflow(
    agent_tasks: &[String],
) -> Result<SealedSampleWorkflow, TestCaseError> {
    let (workspace_key, keyring) =
        sample_keyring(workspace_number(4)).map_err(fail)?;
    let workflow = sample_workflow(agent_tasks);
    let sealed = seal_workflow(&[&workspace_key], &workflow).map_err(fail)?;
    Ok(SealedSampleWorkflow {
        workspace_key,
        keyring,
        workflow,
        sealed,
    })
}

fn check_refuses_to_open(
    keyring: &WorkspaceKeyring,
    sealed: &Workflow,
) -> Result<(), TestCaseError> {
    let outcome = open_workflow(keyring, sealed);
    prop_assert!(is_unreadable(&outcome), "{:?}", outcome);
    Ok(())
}

fn check_opens_to(
    keyring: &WorkspaceKeyring,
    sealed: &Workflow,
    expected: &Workflow,
) -> Result<(), TestCaseError> {
    let opened = open_workflow(keyring, sealed).map_err(fail)?;
    prop_assert_eq!(&opened, expected);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALING_CASES))]

    #[test]
    fn test_seal_workflow_property_seals_every_hostile_step_task(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let sample = seal_sample_workflow(&agent_tasks)?;
        let sealed = &sample.sealed;
        let workflow = &sample.workflow;

        prop_assert_eq!(sealed.agents.len(), workflow.agents.len());
        for (sealed_agent, agent) in sealed.agents.iter().zip(&workflow.agents)
        {
            prop_assert!(is_hex_only_sealed_text(&sealed_agent.task));
            prop_assert_eq!(sealed_agent.id, agent.id);
            prop_assert_eq!(&sealed_agent.name, &agent.name);
        }
    }

    #[test]
    fn test_open_workflow_property_round_trips_hostile_step_tasks(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let sample = seal_sample_workflow(&agent_tasks)?;

        check_opens_to(&sample.keyring, &sample.sealed, &sample.workflow)?;
    }

    #[test]
    fn test_open_workflow_property_detects_any_tampered_step(
        agent_tasks in hostile_texts_strategy(),
        step in any::<Index>(),
        position in any::<Index>(),
        shift in any::<u8>(),
    ) {
        let mut sample = seal_sample_workflow(&agent_tasks)?;
        let step_position = step.index(sample.sealed.agents.len());
        let tampered_agent = &mut sample.sealed.agents[step_position];
        tampered_agent.task =
            tamper_sealed_text(&tampered_agent.task, position, shift);

        check_refuses_to_open(&sample.keyring, &sample.sealed)?;
    }

    #[test]
    fn test_open_workflow_property_another_workspace_key_cannot_open(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let sample = seal_sample_workflow(&agent_tasks)?;
        let other_keyring = foreign_keyring().map_err(fail)?;

        check_refuses_to_open(&other_keyring, &sample.sealed)?;
    }

    #[test]
    fn test_reseal_workflow_property_round_trips_hostile_changes(
        stored_tasks in hostile_texts_strategy(),
        changed_tasks in hostile_texts_strategy(),
    ) {
        let stored = seal_sample_workflow(&stored_tasks)?;
        let changed_workflow = sample_workflow(&changed_tasks);

        let resealed =
            reseal_with_keys(
                &[&stored.workspace_key],
                &changed_workflow,
                &stored.sealed,
            )
            .map_err(fail)?;

        check_opens_to(&stored.keyring, &resealed, &changed_workflow)?;
    }

    #[test]
    fn test_reseal_step_task_property_matches_steps_by_id_not_position(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let sample = seal_sample_workflow(&agent_tasks)?;
        let stored_workflow = &sample.sealed;
        let mut reordered_workflow = sample.workflow.clone();
        reordered_workflow.agents.reverse();

        let resealed = reseal_with_keys(
            &[&sample.workspace_key],
            &reordered_workflow,
            stored_workflow,
        )
        .map_err(fail)?;

        for resealed_agent in &resealed.agents {
            let stored_agent = stored_workflow
                .agents
                .iter()
                .find(|stored_agent| stored_agent.id == resealed_agent.id);
            let stored_task = stored_agent.map(|agent| agent.task.as_str());
            prop_assert_eq!(Some(resealed_agent.task.as_str()), stored_task);
        }
    }

    #[test]
    fn test_reseal_step_task_property_new_steps_get_fresh_ciphertext(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let mut sample = seal_sample_workflow(&agent_tasks)?;
        sample.sealed.agents.clear();

        let resealed = reseal_with_keys(
            &[&sample.workspace_key],
            &sample.workflow,
            &sample.sealed,
        )
        .map_err(fail)?;

        for agent in &resealed.agents {
            prop_assert!(is_hex_only_sealed_text(&agent.task));
        }
        check_opens_to(&sample.keyring, &resealed, &sample.workflow)?;
    }

    #[test]
    fn test_reseal_step_task_property_a_step_under_another_key_is_resealed(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let stored = seal_sample_workflow(&agent_tasks)?;
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(5)).map_err(fail)?;

        let workspace_keys = [&workspace_key];
        let resealed =
            reseal_with_keys(&workspace_keys, &stored.workflow, &stored.sealed)
                .map_err(fail)?;

        check_opens_to(&keyring, &resealed, &stored.workflow)?;
    }

    #[test]
    fn test_seals_same_text_property_stored_plain_text_is_never_kept(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let sample = seal_sample_workflow(&agent_tasks)?;
        let workflow = &sample.workflow;

        let resealed =
            reseal_with_keys(&[&sample.workspace_key], workflow, workflow)
                .map_err(fail)?;

        let agent_pairs = resealed.agents.iter().zip(&workflow.agents);
        for (resealed_agent, agent) in agent_pairs {
            prop_assert!(is_hex_only_sealed_text(&resealed_agent.task));
            prop_assert_ne!(&resealed_agent.task, &agent.task);
        }
    }

    #[test]
    fn test_seals_same_text_property_a_tampered_stored_step_is_replaced(
        agent_tasks in hostile_texts_strategy(),
        position in any::<Index>(),
        shift in any::<u8>(),
    ) {
        let mut sample = seal_sample_workflow(&agent_tasks)?;
        let first_task = &sample.sealed.agents[0].task;
        let tampered_task = tamper_sealed_text(first_task, position, shift);
        sample.sealed.agents[0].task.clone_from(&tampered_task);

        let resealed = reseal_with_keys(
            &[&sample.workspace_key],
            &sample.workflow,
            &sample.sealed,
        )
        .map_err(fail)?;

        prop_assert_ne!(&resealed.agents[0].task, &tampered_task);
        check_opens_to(&sample.keyring, &resealed, &sample.workflow)?;
    }

    #[test]
    fn test_seals_same_text_property_a_changed_text_is_never_kept(
        agent_tasks in hostile_texts_strategy(),
        suffix in "[ a-z]{1,4}",
    ) {
        let sample = seal_sample_workflow(&agent_tasks)?;
        let stored_workflow = &sample.sealed;
        let mut changed_workflow = sample.workflow.clone();
        changed_workflow.agents[0].task.push_str(&suffix);

        let resealed = reseal_with_keys(
            &[&sample.workspace_key],
            &changed_workflow,
            stored_workflow,
        )
        .map_err(fail)?;

        prop_assert_ne!(
            &resealed.agents[0].task,
            &stored_workflow.agents[0].task
        );
    }
}
