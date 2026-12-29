use orchestration_api::work::{RepositoryPatch, RunEvent};
use orchestration_core::device::RunnerLink;
use orchestration_core::identifiers::DeviceId;
use orchestration_core::run::{RunFailure, StepStatus};
use orchestration_node::content_sealing::{
    open_chat_message, open_log_line, seal_run_event,
};
use proptest::prelude::*;

const SAVED_STEP_NAME: &str = "build";
const SAVED_REPOSITORY: &str = "github.com/acme/app";

use crate::sealing_properties::sealing_samples::{
    SEALING_CASES, hostile_text_strategy, is_hex_only_sealed_text,
    workspace_number,
};
use crate::support::entity_strategies::{
    sample_chat_message, sample_keyring, sample_log_line, secret_text_strategy,
};
use crate::support::test_device::fail;

fn content_free_events(text: &str) -> Vec<RunEvent> {
    vec![
        RunEvent::StepStatusChanged {
            step_name: text.to_owned(),
            status: StepStatus::Running,
        },
        RunEvent::SessionStarted {
            session: text.to_owned(),
            step_name: Some(text.to_owned()),
        },
        RunEvent::LinkChanged {
            link: RunnerLink::LocalNetwork,
        },
        RunEvent::Finished,
    ]
}

fn content_events(text: &str) -> Vec<RunEvent> {
    vec![
        RunEvent::LogAppended {
            line: sample_log_line(text),
        },
        RunEvent::ChatAppended {
            message: sample_chat_message(text),
        },
        RunEvent::StepResultRecorded {
            step_name: "build".to_owned(),
            result: text.to_owned(),
            outcome: Some("approved".to_owned()),
        },
        RunEvent::WorktreeCreated {
            branch: text.to_owned(),
        },
        RunEvent::Failed {
            failure: RunFailure {
                step_name: "build".to_owned(),
                runner: None,
                reason: text.to_owned(),
                retry_runs_on_same_runner: true,
            },
        },
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALING_CASES))]

    #[test]
    fn test_seal_run_event_property_content_free_events_pass_unchanged(
        text in hostile_text_strategy(),
    ) {
        let (workspace_key, _) =
            sample_keyring(workspace_number(9)).map_err(fail)?;

        for event in content_free_events(&text) {
            let sealed = seal_run_event(&workspace_key, &event).map_err(fail)?;
            prop_assert_eq!(sealed, event);
        }
    }

    #[test]
    fn test_seal_run_event_property_sealed_content_opens_back(
        text in hostile_text_strategy(),
    ) {
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(9)).map_err(fail)?;
        let log_event = RunEvent::LogAppended {
            line: sample_log_line(&text),
        };
        let chat_event = RunEvent::ChatAppended {
            message: sample_chat_message(&text),
        };

        let sealed_log =
            seal_run_event(&workspace_key, &log_event).map_err(fail)?;
        let sealed_chat =
            seal_run_event(&workspace_key, &chat_event).map_err(fail)?;

        let RunEvent::LogAppended { line } = sealed_log else {
            return Err(fail("the log event changed its kind"));
        };
        let RunEvent::ChatAppended { message } = sealed_chat else {
            return Err(fail("the chat event changed its kind"));
        };
        let opened_line = open_log_line(&keyring, &line).map_err(fail)?;
        let opened_message =
            open_chat_message(&keyring, &message).map_err(fail)?;
        prop_assert_eq!(opened_line, sample_log_line(&text));
        prop_assert_eq!(opened_message, sample_chat_message(&text));
    }

    #[test]
    fn test_seal_run_event_property_step_result_keeps_name_and_outcome(
        text in hostile_text_strategy(),
    ) {
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(9)).map_err(fail)?;
        let event = RunEvent::StepResultRecorded {
            step_name: "build".to_owned(),
            result: text.clone(),
            outcome: Some("approved".to_owned()),
        };

        let sealed = seal_run_event(&workspace_key, &event).map_err(fail)?;

        let RunEvent::StepResultRecorded { step_name, result, outcome } =
            sealed
        else {
            return Err(fail("the step result event changed its kind"));
        };
        prop_assert_eq!(step_name, "build");
        prop_assert_eq!(outcome.as_deref(), Some("approved"));
        prop_assert!(is_hex_only_sealed_text(&result));
        prop_assert_eq!(keyring.open_text(&result).map_err(fail)?, text);
    }

    #[test]
    fn test_seal_run_event_property_wire_json_never_carries_the_secret(
        secret in secret_text_strategy(),
    ) {
        let (workspace_key, _) =
            sample_keyring(workspace_number(9)).map_err(fail)?;

        for event in content_events(&secret) {
            let sealed = seal_run_event(&workspace_key, &event).map_err(fail)?;
            let wire_json = serde_json::to_string(&sealed).map_err(fail)?;
            prop_assert!(!wire_json.contains(&secret), "{}", wire_json);
        }
    }

    #[test]
    fn test_seal_run_event_property_unfinished_work_keeps_its_step(
        patch in hostile_text_strategy(),
        runner_id in "[a-z0-9]{1,12}",
    ) {
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(9)).map_err(fail)?;
        let saved_by = Some(DeviceId(runner_id));
        let event = RunEvent::UnfinishedWorkSaved {
            step_name: SAVED_STEP_NAME.to_owned(),
            changes: vec![RepositoryPatch {
                address: SAVED_REPOSITORY.to_owned(),
                patch: patch.clone(),
                saved_by: saved_by.clone(),
            }],
        };

        let sealed = seal_run_event(&workspace_key, &event).map_err(fail)?;

        let RunEvent::UnfinishedWorkSaved { step_name, changes } = sealed
        else {
            return Err(fail("the unfinished work event changed its kind"));
        };
        prop_assert_eq!(step_name, SAVED_STEP_NAME);
        prop_assert_eq!(changes.len(), 1);
        prop_assert!(is_hex_only_sealed_text(&changes[0].address));
        let address =
            keyring.open_address(&changes[0].address).map_err(fail)?;
        prop_assert_eq!(address, SAVED_REPOSITORY);
        prop_assert_eq!(&changes[0].saved_by, &saved_by);
        prop_assert!(is_hex_only_sealed_text(&changes[0].patch));
        let opened = keyring.open_text(&changes[0].patch).map_err(fail)?;
        prop_assert_eq!(opened, patch);
    }
}
