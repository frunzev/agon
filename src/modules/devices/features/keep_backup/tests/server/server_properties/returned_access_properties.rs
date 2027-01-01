use agon_modules::devices::{ReturnWorkAnswer, ReturnedEntry, StoredRunToken};
use agon_modules::tasks::{RunStatus, RunnerTarget, StepStatus};
use axum::http::StatusCode;
use chrono::DateTime;
use proptest::prelude::*;

use crate::keep_backup::server::server_properties::returned_work_support::{
    change_key, find_separate_work, read_owner_key, return_work, take_over,
    write_rules,
};
use crate::support::server_properties::deletion_fixtures::{
    create_workspace, save_project_in, save_waiting_task, start_task,
};
use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::fixtures::one_agent_task;
use crate::support::server_properties::server_group_fixtures::start_group;
use crate::support::server_properties::test_client::block_on;

const KEY_CASES: u32 = 8;
const FORGED_TOKEN: &str = "a token the former server made up";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(KEY_CASES))]

    #[test]
    fn test_return_work_property_a_new_key_comes_along_unless_both_changed_it(
        changed_there in any::<bool>(),
        details in any::<u8>(),
    ) {
        let fixture = block_on(start_group());
        take_over(&fixture)?;
        let changed_here = change_key(&fixture.active, &fixture, 1);
        prop_assert_eq!(changed_here.status, StatusCode::NO_CONTENT);
        if changed_there {
            let changed = change_key(&fixture.backup, &fixture, 2);
            prop_assert_eq!(changed.status, StatusCode::NO_CONTENT);
        }
        let wanted = [Some(details)].into_iter();
        write_rules(&fixture.active, &fixture, wanted)?;
        fixture.active.server.step_down()?;
        let workspace_id = fixture.account.workspace_id;
        let own_key = read_owner_key(&fixture.active, &fixture, workspace_id);
        let other_key =
            read_owner_key(&fixture.backup, &fixture, workspace_id);

        let work = find_separate_work(&fixture)?;
        let set_aside = work.set_aside;
        let answer = return_work(&fixture, work);

        prop_assert_eq!(answer.status, StatusCode::OK);
        let held_key = read_owner_key(&fixture.backup, &fixture, workspace_id);
        let has_rule = !read_state(&fixture.backup).rules.is_empty();
        prop_assert_eq!(
            held_key,
            if changed_there { other_key } else { own_key },
        );
        prop_assert_eq!(has_rule, !changed_there);
        prop_assert_eq!(set_aside, usize::from(changed_there));
    }
}

#[test]
fn test_return_work_property_a_new_workspace_comes_with_its_work() {
    let fixture = block_on(start_group());
    take_over(&fixture).expect("the backup takes over");
    let (active, account) = (&fixture.active, &fixture.account);
    let workspace_id = block_on(create_workspace(active, account, "garden"));
    let project = block_on(save_project_in(active, account, workspace_id));
    let task = block_on(save_waiting_task(active, account, project.id));
    let own_key = read_owner_key(active, &fixture, workspace_id);
    active.server.step_down().expect("the former server waits");

    let work = find_separate_work(&fixture).expect("the work is compared");
    let answer: ReturnWorkAnswer = return_work(&fixture, work).json();

    let state = read_state(&fixture.backup);
    let owner = &state.devices[&account.owner.device_id()];
    let held_key = read_owner_key(&fixture.backup, &fixture, workspace_id);
    assert_eq!(answer.refused, 0, "{answer:?}");
    assert!(state.projects.contains_key(&project.id));
    assert!(state.tasks.contains_key(&task.id));
    assert!(owner.workspaces.contains(&workspace_id));
    assert!(own_key.is_some());
    assert_eq!(held_key, own_key);
}

#[test]
fn test_return_work_property_a_run_brings_no_key_to_the_repositories() {
    let fixture = block_on(start_group());
    take_over(&fixture).expect("the backup takes over");
    let (active, account) = (&fixture.active, &fixture.account);
    let project =
        block_on(save_project_in(active, account, account.workspace_id));
    let task = one_agent_task(project.id, RunnerTarget::AnyFreeRunner, None);
    let run = block_on(start_task(active, account, task));
    active.server.step_down().expect("the former server waits");
    let mut work = find_separate_work(&fixture).expect("work is compared");
    for entry in &mut work.entries {
        let ReturnedEntry::Run(record) = entry else {
            continue;
        };
        record.run.status = RunStatus::Running;
        for step in &mut record.run.steps {
            step.status = StepStatus::Running;
            step.runner = Some(fixture.backup_device.device_id());
            let forged = StoredRunToken {
                digest: FORGED_TOKEN.to_owned(),
                repositories: vec![project.repositories[0].address.clone()],
                claimed_at: DateTime::UNIX_EPOCH,
            };
            record.run_tokens.insert(step.name.clone(), forged);
        }
    }

    let answer: ReturnWorkAnswer = return_work(&fixture, work).json();

    let state = read_state(&fixture.backup);
    assert_eq!(answer.refused, 0, "{answer:?}");
    assert!(state.runs.contains_key(&run.id));
    assert!(state.runs[&run.id].run_tokens.is_empty());
}
