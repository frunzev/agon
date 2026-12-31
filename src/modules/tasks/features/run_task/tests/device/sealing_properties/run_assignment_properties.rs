use std::collections::BTreeMap;

use agon_modules::agents::{seal_rule, seal_skill};
use agon_modules::devices::NodeError;
use agon_modules::tasks::{
    FollowUp, RepositoryPatch, RunAssignment, open_run_assignment, seal_task,
};
use agon_modules::workflows::seal_workflow;
use agon_modules::workspaces::{WorkspaceKeyring, WorkspaceProofs};
use agon_shared::encryption::{WorkspaceKey, seal_text};
use agon_shared::ids::{DeviceId, WorkspaceId};
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use proptest::prelude::*;
use proptest::sample::Index;

use crate::run_task::device::sealing_properties::run_sealing_samples::{
    plain_run_with_steps, seal_whole_run,
};
use crate::support::entity_strategies::{
    sample_keyring, sample_rule, sample_skill, sample_task, sample_workflow,
};
use crate::support::error_description::describe;
use crate::support::property_failure::fail;
use crate::support::sealing_properties::sealing_samples::{
    SEALING_CASES, copy_workspace_key, foreign_keyring,
    hostile_texts_strategy, is_unreadable, tamper_sealed_text,
    workspace_number,
};

const TAMPERED_PART_COUNT: usize = 6;
const OWN_PART_COUNT: usize = 5;
const PATCHED_REPOSITORY: &str = "local.test/acme/app";
const SAVING_RUNNER: &str = "home-pc";

pub fn plain_assignment(texts: &[String]) -> RunAssignment {
    let first_text = texts.first().cloned().unwrap_or_default();
    RunAssignment {
        step_name: "step-0".to_owned(),
        run: plain_run_with_steps(texts, texts),
        task: sample_task(&first_text),
        workspace_id: workspace_number(10),
        workspace_approval_policy: ApprovalPolicy::NeverAsk,
        project: None,
        workflow: Some(sample_workflow(texts)),
        skills: vec![sample_skill(&first_text)],
        rules: vec![sample_rule(&first_text)],
        follow_up: Some(FollowUp {
            answered_user_messages: texts.len(),
        }),
        protected_files: ProtectedFiles::default(),
        unfinished_work: vec![RepositoryPatch {
            address: PATCHED_REPOSITORY.to_owned(),
            patch: first_text,
            saved_by: Some(DeviceId(SAVING_RUNNER.to_owned())),
        }],
        run_token: None,
        workspace_proofs: WorkspaceProofs::default(),
    }
}

fn seal_assignment(
    workspace_key: &WorkspaceKey,
    assignment: &RunAssignment,
) -> Result<RunAssignment, String> {
    let mut sealed = assignment.clone();
    sealed.run = seal_whole_run(workspace_key, &assignment.run)?;
    sealed.task =
        seal_task(workspace_key, &assignment.task).map_err(describe)?;
    if let Some(workflow) = &assignment.workflow {
        let sealed_workflow =
            seal_workflow(&[workspace_key], workflow).map_err(describe)?;
        sealed.workflow = Some(sealed_workflow);
    }
    sealed.skills.clear();
    for skill in &assignment.skills {
        let sealed_skill =
            seal_skill(&[workspace_key], skill).map_err(describe)?;
        sealed.skills.push(sealed_skill);
    }
    sealed.rules.clear();
    for rule in &assignment.rules {
        let sealed_rule =
            seal_rule(&[workspace_key], rule).map_err(describe)?;
        sealed.rules.push(sealed_rule);
    }
    sealed.unfinished_work.clear();
    for change in &assignment.unfinished_work {
        let sealed_patch =
            seal_text(workspace_key, &change.patch).map_err(describe)?;
        sealed.unfinished_work.push(RepositoryPatch {
            patch: sealed_patch,
            ..change.clone()
        });
    }
    Ok(sealed)
}

fn take_own_part(into: &mut RunAssignment, from: &RunAssignment, part: usize) {
    match part {
        0 => into.task = from.task.clone(),
        1 => into.run.log.clone_from(&from.run.log),
        2 => into.run.chat.clone_from(&from.run.chat),
        3 => into.run.steps.clone_from(&from.run.steps),
        _ => into.unfinished_work.clone_from(&from.unfinished_work),
    }
}

fn hold_both(
    keys: [&WorkspaceKey; 2],
    workspace_ids: [WorkspaceId; 2],
) -> Result<WorkspaceKeyring, String> {
    let mut held = BTreeMap::new();
    for (key, workspace_id) in keys.into_iter().zip(workspace_ids) {
        held.insert(workspace_id, copy_workspace_key(key)?);
    }
    Ok(WorkspaceKeyring::from_keys(held))
}

fn tamper_one_part(
    sealed: &mut RunAssignment,
    part: usize,
    position: Index,
    shift: u8,
) {
    let tampered_text = match part {
        0 => &mut sealed.task.details,
        1 => &mut sealed.rules[0].details,
        2 => &mut sealed.skills[0].instructions,
        3 => &mut sealed.run.log[0].text,
        4 => &mut sealed.unfinished_work[0].patch,
        _ => match &mut sealed.workflow {
            Some(workflow) => &mut workflow.agents[0].task,
            None => return,
        },
    };
    *tampered_text = tamper_sealed_text(tampered_text, position, shift);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALING_CASES))]

    #[test]
    fn test_open_run_assignment_property_round_trips_every_sealed_part(
        texts in hostile_texts_strategy(),
    ) {
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(10)).map_err(fail)?;
        let assignment = plain_assignment(&texts);

        let sealed = seal_assignment(&workspace_key, &assignment)
            .map_err(fail)?;
        let opened = open_run_assignment(&keyring, &sealed).map_err(fail)?;

        prop_assert_eq!(opened, assignment);
    }

    #[test]
    fn test_open_run_assignment_property_detects_tampering_in_any_part(
        texts in hostile_texts_strategy(),
        part in 0..TAMPERED_PART_COUNT,
        position in any::<Index>(),
        shift in any::<u8>(),
    ) {
        let (workspace_key, keyring) =
            sample_keyring(workspace_number(10)).map_err(fail)?;
        let assignment = plain_assignment(&texts);
        let mut sealed = seal_assignment(&workspace_key, &assignment)
            .map_err(fail)?;
        tamper_one_part(&mut sealed, part, position, shift);

        let outcome = open_run_assignment(&keyring, &sealed);

        prop_assert!(is_unreadable(&outcome), "{:?}", outcome);
    }

    #[test]
    fn test_open_run_assignment_property_refuses_work_of_another_workspace(
        texts in hostile_texts_strategy(),
        foreign_part in 0..OWN_PART_COUNT,
    ) {
        let own_key = WorkspaceKey::generate().map_err(fail)?;
        let other_key = WorkspaceKey::generate().map_err(fail)?;
        let workspace_ids = [workspace_number(10), workspace_number(11)];
        let keyring =
            hold_both([&own_key, &other_key], workspace_ids).map_err(fail)?;
        let assignment = plain_assignment(&texts);
        let own = seal_assignment(&own_key, &assignment).map_err(fail)?;
        let foreign = seal_assignment(&other_key, &assignment).map_err(fail)?;
        let mut mixed = own.clone();
        take_own_part(&mut mixed, &foreign, foreign_part);

        let opened = open_run_assignment(&keyring, &own).map_err(fail)?;
        let outcome = open_run_assignment(&keyring, &mixed);

        prop_assert_eq!(opened, assignment);
        prop_assert!(is_unreadable(&outcome), "{:?}", outcome);
    }

    #[test]
    fn test_open_run_assignment_property_takes_shared_items_of_any_workspace(
        texts in hostile_texts_strategy(),
    ) {
        let own_key = WorkspaceKey::generate().map_err(fail)?;
        let other_key = WorkspaceKey::generate().map_err(fail)?;
        let workspace_ids = [workspace_number(10), workspace_number(11)];
        let keyring =
            hold_both([&own_key, &other_key], workspace_ids).map_err(fail)?;
        let assignment = plain_assignment(&texts);
        let foreign = seal_assignment(&other_key, &assignment).map_err(fail)?;
        let mixed = RunAssignment {
            workflow: foreign.workflow,
            skills: foreign.skills,
            rules: foreign.rules,
            ..seal_assignment(&own_key, &assignment).map_err(fail)?
        };

        let opened = open_run_assignment(&keyring, &mixed).map_err(fail)?;

        prop_assert_eq!(opened, assignment);
    }

    #[test]
    fn test_open_run_assignment_property_needs_the_workspace_key(
        texts in hostile_texts_strategy(),
    ) {
        let mut assignment = plain_assignment(&texts);
        assignment.workflow = None;
        let workspace_id = assignment.workspace_id;
        let (workspace_key, _) =
            sample_keyring(workspace_id).map_err(fail)?;
        let (_, wrong_keyring) = sample_keyring(workspace_id).map_err(fail)?;
        let other_keyring = foreign_keyring().map_err(fail)?;

        let sealed = seal_assignment(&workspace_key, &assignment)
            .map_err(fail)?;
        let with_wrong_key = open_run_assignment(&wrong_keyring, &sealed);
        let without_key = open_run_assignment(&other_keyring, &sealed);

        prop_assert!(is_unreadable(&with_wrong_key), "{:?}", with_wrong_key);
        prop_assert!(
            matches!(
                without_key,
                Err(NodeError::MissingWorkspaceKey(missing))
                    if missing == workspace_id.0
            ),
            "{:?}",
            without_key,
        );
    }
}
