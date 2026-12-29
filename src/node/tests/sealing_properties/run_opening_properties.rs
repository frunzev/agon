use agon_modules::workspaces::WorkspaceKeyring;
use orchestration_core::run::Run;
use orchestration_node::content_sealing::open_run;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::sealing_properties::run_sealing_samples::{
    plain_run_with_steps, seal_whole_run,
};
use crate::sealing_properties::sealing_samples::{
    SEALING_CASES, foreign_keyring, hostile_texts_strategy, is_unreadable,
    tamper_sealed_text, workspace_number,
};
use crate::support::entity_strategies::sample_keyring;
use crate::support::test_device::fail;

struct SealedSampleRun {
    keyring: WorkspaceKeyring,
    run: Run,
    sealed_run: Run,
}

fn seal_sample_run(
    texts: &[String],
    results: &[String],
) -> Result<SealedSampleRun, TestCaseError> {
    let (workspace_key, keyring) =
        sample_keyring(workspace_number(8)).map_err(fail)?;
    let run = plain_run_with_steps(texts, results);
    let sealed_run = seal_whole_run(&workspace_key, &run).map_err(fail)?;
    Ok(SealedSampleRun {
        keyring,
        run,
        sealed_run,
    })
}

fn open_sample_run(
    texts: &[String],
    results: &[String],
) -> Result<(Run, Run), TestCaseError> {
    let sample = seal_sample_run(texts, results)?;
    let opened_run =
        open_run(&sample.keyring, &sample.sealed_run).map_err(fail)?;
    Ok((sample.run, opened_run))
}

#[derive(Clone, Copy)]
enum TamperedResult {
    Latest,
    EarlierRound,
}

#[derive(Debug)]
struct ResultTampering {
    results: Vec<String>,
    step: Index,
    position: Index,
    shift: u8,
}

fn result_tampering_strategy() -> impl Strategy<Value = ResultTampering> {
    let parts = (
        hostile_texts_strategy(),
        any::<Index>(),
        any::<Index>(),
        any::<u8>(),
    );
    parts.prop_map(|(results, step, position, shift)| ResultTampering {
        results,
        step,
        position,
        shift,
    })
}

fn check_tampered_result_is_refused(
    tampered: TamperedResult,
    tampering: &ResultTampering,
) -> Result<(), TestCaseError> {
    let results = &tampering.results;
    let mut sample = seal_sample_run(&[], results)?;
    let step_position = tampering.step.index(results.len());
    let tampered_step = &mut sample.sealed_run.steps[step_position];

    let sealed_result = match tampered {
        TamperedResult::Latest => &mut tampered_step.result,
        TamperedResult::EarlierRound => {
            &mut tampered_step.earlier_rounds[0].result
        }
    };
    let original_result = sealed_result.clone().unwrap_or_default();
    let tampered_text = tamper_sealed_text(
        &original_result,
        tampering.position,
        tampering.shift,
    );
    *sealed_result = Some(tampered_text);

    check_refuses_to_open(&sample.keyring, &sample.sealed_run)
}

fn check_refuses_to_open(
    keyring: &WorkspaceKeyring,
    sealed_run: &Run,
) -> Result<(), TestCaseError> {
    let outcome = open_run(keyring, sealed_run);
    prop_assert!(is_unreadable(&outcome), "{:?}", outcome);
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALING_CASES))]

    #[test]
    fn test_open_run_property_round_trips_a_whole_hostile_run(
        texts in hostile_texts_strategy(),
        results in hostile_texts_strategy(),
    ) {
        let (run, opened_run) = open_sample_run(&texts, &results)?;

        prop_assert_eq!(opened_run, run);
    }

    #[test]
    fn test_open_run_property_another_workspace_key_cannot_open(
        texts in hostile_texts_strategy(),
        results in hostile_texts_strategy(),
    ) {
        let sample = seal_sample_run(&texts, &results)?;
        let other_keyring = foreign_keyring().map_err(fail)?;

        check_refuses_to_open(&other_keyring, &sample.sealed_run)?;
    }

    #[test]
    fn test_open_run_property_detects_a_tampered_chat_message(
        texts in hostile_texts_strategy(),
        message in any::<Index>(),
        position in any::<Index>(),
        shift in any::<u8>(),
    ) {
        let mut sample = seal_sample_run(&texts, &[])?;
        let message_position = message.index(sample.sealed_run.chat.len());
        let tampered_message = &mut sample.sealed_run.chat[message_position];
        tampered_message.text =
            tamper_sealed_text(&tampered_message.text, position, shift);

        check_refuses_to_open(&sample.keyring, &sample.sealed_run)?;
    }

    #[test]
    fn test_open_step_result_property_detects_a_tampered_earlier_round(
        tampering in result_tampering_strategy(),
    ) {
        check_tampered_result_is_refused(
            TamperedResult::EarlierRound,
            &tampering,
        )?;
    }

    #[test]
    fn test_open_step_result_property_keeps_every_step_field(
        results in hostile_texts_strategy(),
    ) {
        let (run, opened_run) = open_sample_run(&[], &results)?;

        prop_assert_eq!(opened_run.steps.len(), run.steps.len());
        for (opened_step, step) in opened_run.steps.iter().zip(&run.steps) {
            prop_assert_eq!(&opened_step.name, &step.name);
            prop_assert_eq!(opened_step.status, step.status);
            prop_assert_eq!(
                opened_step.earlier_rounds.len(),
                step.earlier_rounds.len()
            );
        }
    }

    #[test]
    fn test_open_step_result_property_refuses_an_unsealed_step_result(
        results in hostile_texts_strategy(),
        step in any::<Index>(),
    ) {
        let mut sample = seal_sample_run(&[], &results)?;
        let step_position = step.index(results.len());
        let plain_result = &sample.run.steps[step_position].result;
        sample.sealed_run.steps[step_position]
            .result
            .clone_from(plain_result);

        check_refuses_to_open(&sample.keyring, &sample.sealed_run)?;
    }

    #[test]
    fn test_open_optional_text_property_missing_results_stay_missing(
        results in hostile_texts_strategy(),
    ) {
        let (_run, opened_run) = open_sample_run(&[], &results)?;

        let waiting_step = opened_run.steps.last().map(|step| &step.result);
        prop_assert_eq!(waiting_step, Some(&None));
        for opened_step in &opened_run.steps[..results.len()] {
            prop_assert_eq!(&opened_step.earlier_rounds[1].result, &None);
        }
    }

    #[test]
    fn test_open_optional_text_property_present_results_open_exactly(
        results in hostile_texts_strategy(),
    ) {
        let (_run, opened_run) = open_sample_run(&[], &results)?;

        for (opened_step, result) in opened_run.steps.iter().zip(&results) {
            prop_assert_eq!(opened_step.result.as_ref(), Some(result));
            let round_result = opened_step.earlier_rounds[0].result.as_ref();
            prop_assert_eq!(round_result, Some(result));
        }
    }

    #[test]
    fn test_open_optional_text_property_a_tampered_result_is_refused(
        tampering in result_tampering_strategy(),
    ) {
        check_tampered_result_is_refused(TamperedResult::Latest, &tampering)?;
    }
}
