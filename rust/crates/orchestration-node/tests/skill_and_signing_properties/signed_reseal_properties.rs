use orchestration_core::workflow::{SignatureState, Workflow};
use orchestration_core::workflow_document::render_workflow_document;
use orchestration_node::content_sealing::open_workflow;
use orchestration_security::documents::signature_state;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::sealing_properties::sealing_samples::{
    hostile_text_strategy, hostile_texts_strategy, is_hex_only_sealed_text,
    workspace_number,
};
use crate::skill_and_signing_properties::reseal_desk::{
    drift_from_signature, save_as_the_server_does, save_change_and_revert,
    save_one_change, seal_sample, sign_sample, signed_document_of,
};
use crate::support::entity_strategies::{sample_keyring, sample_workflow};
use crate::support::test_device::fail;

const RESEAL_CASES: u32 = 24;
const KEY_NUMBER: u128 = 7;
const OTHER_KEY_NUMBER: u128 = 8;

fn read_state(identity: &DeviceIdentity, stored: &Workflow) -> SignatureState {
    let signer_key = identity.public_identity().signing_public_key;
    let document = render_workflow_document(stored);
    signature_state(stored.signature.as_ref(), &document, Some(&signer_key))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(RESEAL_CASES))]

    #[test]
    fn test_reseal_workflow_property_a_revert_renders_the_signed_document(
        agent_tasks in hostile_texts_strategy(),
        step in any::<Index>(),
    ) {
        let sample = sign_sample(KEY_NUMBER, sample_workflow(&agent_tasks))?;

        let after_revert = save_change_and_revert(&sample, step)?;

        prop_assert_eq!(
            render_workflow_document(&after_revert),
            signed_document_of(&sample.signed)
        );
        prop_assert_eq!(
            read_state(&sample.identity, &after_revert),
            SignatureState::Signed
        );
        let opened =
            open_workflow(&sample.keyring, &after_revert).map_err(fail)?;
        prop_assert_eq!(opened.agents, sample.plain.agents);
    }

    #[test]
    fn test_reseal_workflow_property_a_kept_change_still_reads_changed(
        agent_tasks in hostile_texts_strategy(),
        step in any::<Index>(),
    ) {
        let sample = sign_sample(KEY_NUMBER, sample_workflow(&agent_tasks))?;

        let change = save_one_change(&sample, step)?;
        let saved_again = save_as_the_server_does(
            &sample.workspace_key,
            &change.changed,
            &change.after_change,
        )?;

        prop_assert_eq!(
            read_state(&sample.identity, &saved_again),
            SignatureState::ChangedNotSigned
        );
        prop_assert_eq!(&saved_again.agents, &change.after_change.agents);
        let opened =
            open_workflow(&sample.keyring, &saved_again).map_err(fail)?;
        prop_assert_eq!(opened.agents, change.changed.agents);
    }

    #[test]
    fn test_reseal_step_task_property_a_fresh_copy_of_signed_text_heals(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let sample = sign_sample(KEY_NUMBER, sample_workflow(&agent_tasks))?;
        let drifted = drift_from_signature(&sample, &sample.plain)?;

        let healed = save_as_the_server_does(
            &sample.workspace_key,
            &sample.plain,
            &drifted,
        )?;

        prop_assert_eq!(
            read_state(&sample.identity, &drifted),
            SignatureState::ChangedNotSigned
        );
        let healed_state = read_state(&sample.identity, &healed);
        prop_assert_eq!(healed_state, SignatureState::Signed);
    }

    #[test]
    fn test_read_step_sealed_texts_property_never_borrows_a_foreign_seal(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let sample = sign_sample(KEY_NUMBER, sample_workflow(&agent_tasks))?;
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(OTHER_KEY_NUMBER))
                .map_err(fail)?;

        let resealed = save_as_the_server_does(
            &workspace_key,
            &sample.plain,
            &sample.signed,
        )?;

        let pairs = resealed.agents.iter().zip(&sample.signed.agents);
        for (resealed_agent, signed_agent) in pairs {
            prop_assert_ne!(&resealed_agent.task, &signed_agent.task);
            prop_assert!(is_hex_only_sealed_text(&resealed_agent.task));
        }
        let opened = open_workflow(&keyring, &resealed).map_err(fail)?;
        prop_assert_eq!(opened.agents, sample.plain.agents);
    }

    #[test]
    fn test_read_step_sealed_texts_property_unsigned_keeps_stored_seals(
        agent_tasks in hostile_texts_strategy(),
    ) {
        let sample = seal_sample(KEY_NUMBER, &agent_tasks)?;

        let resealed = save_as_the_server_does(
            &sample.workspace_key,
            &sample.plain,
            &sample.stored,
        )?;

        prop_assert_eq!(resealed.agents, sample.stored.agents);
    }

    #[test]
    fn test_read_step_sealed_texts_property_a_damaged_document_is_harmless(
        agent_tasks in hostile_texts_strategy(),
        damaged_document in hostile_text_strategy(),
        step in any::<Index>(),
    ) {
        let mut sample =
            sign_sample(KEY_NUMBER, sample_workflow(&agent_tasks))?;
        if let Some(signature) = sample.signed.signature.as_mut() {
            signature.signed_document = damaged_document;
        }

        let change = save_one_change(&sample, step)?;

        let opened = open_workflow(&sample.keyring, &change.after_change)
            .map_err(fail)?;
        prop_assert_eq!(opened.agents, change.changed.agents);
    }
}
