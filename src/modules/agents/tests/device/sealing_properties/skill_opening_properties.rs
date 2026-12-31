use agon_modules::agents::{
    Skill, SkillChange, SkillChangeOrigin, open_skill, seal_skill,
};
use agon_modules::workspaces::WorkspaceKeyring;
use agon_shared::ids::RunId;
use proptest::prelude::*;
use proptest::sample::Index;
use uuid::Uuid;

use crate::support::entity_strategies::{
    sample_keyring, sample_skill, sample_time,
};
use crate::support::property_failure::fail;
use crate::support::sealing_properties::sealing_samples::{
    SEALING_CASES, foreign_keyring, hostile_text_strategy,
    hostile_texts_strategy, is_hex_only_sealed_text, is_unreadable,
    tamper_sealed_text, workspace_number,
};

fn skill_with_history(instructions: &str, replaced_texts: &[String]) -> Skill {
    let mut skill = sample_skill(instructions);
    for (position, replaced_text) in replaced_texts.iter().enumerate() {
        let run_number = u128::try_from(position).unwrap_or_default();
        skill.history.push(SkillChange {
            origin: SkillChangeOrigin::ApprovedAgentRun {
                run_id: RunId(Uuid::from_u128(run_number + 1)),
            },
            saved_at: sample_time(),
            replaced_instructions: replaced_text.clone(),
            replaced_proof: None,
        });
    }
    skill
}

struct SealedSampleSkill {
    keyring: WorkspaceKeyring,
    skill: Skill,
    sealed_skill: Skill,
}

fn seal_sample_skill(
    instructions: &str,
    replaced_texts: &[String],
) -> Result<SealedSampleSkill, TestCaseError> {
    let (workspace_key, keyring) =
        sample_keyring(workspace_number(3)).map_err(fail)?;
    let skill = skill_with_history(instructions, replaced_texts);
    let sealed_skill = seal_skill(&[&workspace_key], &skill).map_err(fail)?;
    Ok(SealedSampleSkill {
        keyring,
        skill,
        sealed_skill,
    })
}

fn check_refuses_to_open(
    keyring: &WorkspaceKeyring,
    sealed_skill: &Skill,
) -> Result<(), TestCaseError> {
    let outcome = open_skill(keyring, sealed_skill);
    prop_assert!(is_unreadable(&outcome), "{:?}", outcome);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALING_CASES))]

    #[test]
    fn test_seal_skill_property_keeps_history_order_and_origins(
        instructions in hostile_text_strategy(),
        replaced_texts in hostile_texts_strategy(),
    ) {
        let sample = seal_sample_skill(&instructions, &replaced_texts)?;
        let skill = &sample.skill;
        let sealed_skill = &sample.sealed_skill;

        prop_assert_eq!(sealed_skill.history.len(), skill.history.len());
        for (sealed, plain) in sealed_skill.history.iter().zip(&skill.history)
        {
            prop_assert_eq!(&sealed.origin, &plain.origin);
            prop_assert_eq!(sealed.saved_at, plain.saved_at);
            prop_assert!(is_hex_only_sealed_text(
                &sealed.replaced_instructions
            ));
        }
        prop_assert!(is_hex_only_sealed_text(&sealed_skill.instructions));
        prop_assert_eq!(&sealed_skill.name, &skill.name);
        prop_assert_eq!(&sealed_skill.summary, &skill.summary);
    }

    #[test]
    fn test_open_skill_property_round_trips_hostile_history(
        instructions in hostile_text_strategy(),
        replaced_texts in hostile_texts_strategy(),
    ) {
        let sample = seal_sample_skill(&instructions, &replaced_texts)?;

        let opened_skill =
            open_skill(&sample.keyring, &sample.sealed_skill).map_err(fail)?;

        prop_assert_eq!(opened_skill, sample.skill);
    }

    #[test]
    fn test_open_skill_property_detects_a_tampered_history_entry(
        instructions in hostile_text_strategy(),
        replaced_texts in hostile_texts_strategy(),
        entry in any::<Index>(),
        position in any::<Index>(),
        shift in any::<u8>(),
    ) {
        let mut sample = seal_sample_skill(&instructions, &replaced_texts)?;
        let history = &mut sample.sealed_skill.history;
        let entry_position = entry.index(history.len());
        let tampered_change = &mut history[entry_position];
        tampered_change.replaced_instructions = tamper_sealed_text(
            &tampered_change.replaced_instructions,
            position,
            shift,
        );

        check_refuses_to_open(&sample.keyring, &sample.sealed_skill)?;
    }

    #[test]
    fn test_open_skill_property_another_workspace_key_cannot_open(
        instructions in hostile_text_strategy(),
        replaced_texts in hostile_texts_strategy(),
    ) {
        let sample = seal_sample_skill(&instructions, &replaced_texts)?;
        let other_keyring = foreign_keyring().map_err(fail)?;

        check_refuses_to_open(&other_keyring, &sample.sealed_skill)?;
    }

    #[test]
    fn test_open_skill_property_refuses_an_unsealed_history_entry(
        instructions in hostile_text_strategy(),
        replaced_texts in hostile_texts_strategy(),
        entry in any::<Index>(),
    ) {
        let mut sample = seal_sample_skill(&instructions, &replaced_texts)?;
        let entry_position = entry.index(sample.skill.history.len());
        let plain_change = &sample.skill.history[entry_position];
        sample.sealed_skill.history[entry_position]
            .replaced_instructions
            .clone_from(&plain_change.replaced_instructions);

        check_refuses_to_open(&sample.keyring, &sample.sealed_skill)?;
    }
}
