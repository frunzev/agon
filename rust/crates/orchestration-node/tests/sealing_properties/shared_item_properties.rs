use orchestration_core::scope::WorkspaceScope;
use orchestration_core::scope_rules::workspace_scope_includes;
use orchestration_node::content_sealing::{
    open_rule, open_workflow, reseal_workflow, seal_rule, seal_workflow,
};
use proptest::option;
use proptest::prelude::*;
use proptest::sample::{Index, subsequence};

use crate::sealing_properties::sealing_samples::{
    SEALING_CASES, SampleKeys, build_keyring, generate_sample_keys,
    hostile_text_strategy, hostile_texts_strategy,
};
use crate::support::entity_strategies::{sample_rule, sample_workflow};
use crate::support::test_device::fail;

const MOST_WORKSPACES: usize = 4;

fn any_covered_positions() -> impl Strategy<Value = Option<Vec<usize>>> {
    let positions: Vec<usize> = (0..MOST_WORKSPACES).collect();
    option::of(subsequence(positions, 0..=MOST_WORKSPACES))
}

fn describe_scope(
    sample_keys: &SampleKeys,
    covered_positions: Option<Vec<usize>>,
) -> WorkspaceScope {
    let Some(covered_positions) = covered_positions else {
        return WorkspaceScope::AllWorkspaces;
    };
    let mut workspaces = Vec::new();
    for position in covered_positions {
        workspaces.extend(sample_keys.workspace_ids.get(position));
    }
    WorkspaceScope::OnlyWorkspaces { workspaces }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALING_CASES))]

    #[test]
    fn test_keys_for_scope_property_every_covered_workspace_reads_the_rule(
        details in hostile_text_strategy(),
        workspace_count in 1..=MOST_WORKSPACES,
        named_position in any::<Index>(),
        covered_positions in any_covered_positions(),
    ) {
        let sample_keys = generate_sample_keys(workspace_count).map_err(fail)?;
        let positions: Vec<usize> = (0..workspace_count).collect();
        let maker = build_keyring(&sample_keys, &positions).map_err(fail)?;
        let named_workspace =
            sample_keys.workspace_ids[named_position.index(workspace_count)];
        let scope = describe_scope(&sample_keys, covered_positions);
        let workspace_keys = maker
            .keys_for_scope(named_workspace, &scope)
            .map_err(fail)?;

        let sealed_rule = seal_rule(&workspace_keys, &sample_rule(&details))
            .map_err(fail)?;

        for position in positions {
            let workspace_id = sample_keys.workspace_ids[position];
            let member =
                build_keyring(&sample_keys, &[position]).map_err(fail)?;
            let is_covered = workspace_id == named_workspace
                || workspace_scope_includes(&scope, workspace_id);
            let opening = open_rule(&member, &sealed_rule);
            let read_details = opening.ok().map(|rule| rule.details);
            prop_assert_eq!(read_details, is_covered.then(|| details.clone()));
        }
    }

    #[test]
    fn test_reseal_workflow_property_saving_again_reaches_a_later_workspace(
        texts in hostile_texts_strategy(),
    ) {
        let sample_keys = generate_sample_keys(2).map_err(fail)?;
        let early_keyring = build_keyring(&sample_keys, &[0]).map_err(fail)?;
        let late_keyring = build_keyring(&sample_keys, &[1]).map_err(fail)?;
        let maker = build_keyring(&sample_keys, &[0, 1]).map_err(fail)?;
        let first_workspace = sample_keys.workspace_ids[0];
        let workflow = sample_workflow(&texts);
        let availability = &workflow.availability;
        let early_keys = early_keyring
            .keys_for_scope(first_workspace, availability)
            .map_err(fail)?;
        let every_chain = maker
            .chains_for_scope(first_workspace, availability)
            .map_err(fail)?;
        let stored = seal_workflow(&early_keys, &workflow).map_err(fail)?;

        let saved_again = reseal_workflow(&every_chain, &workflow, &stored)
            .map_err(fail)?;

        prop_assert!(open_workflow(&late_keyring, &stored).is_err());
        let opened = open_workflow(&late_keyring, &saved_again);
        prop_assert_eq!(opened, Ok(workflow));
    }
}
