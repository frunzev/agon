use proptest::prelude::*;
use proptest::test_runner::{Config, TestCaseResult, TestRunner};
use serde_json::{Value, json};

use crate::browse_files::device::library_and_project_command_properties::repository_source_desk::{
    SourceDesk, open_source_desk,
};
use crate::support::git_origin::LOCAL_REPOSITORY_ADDRESS;
use crate::support::pairing_steps::pair_into_workspace;
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const SOURCE_CASES: u32 = 2;
const LAPTOP_NAME: &str = "air-laptop";
const OTHER_ADDRESS: &str = "local.test/acme/other";
const GIT_SETTINGS_FILE: &str = ".git/config";
const BROKEN_SETTINGS_PATTERN: &str = "\\[[a-z]{1,8}";
const UUID_TAIL_PATTERN: &str = "[0-9a-f]{8}";

fn uuid_strategy() -> impl Strategy<Value = String> {
    UUID_TAIL_PATTERN
        .prop_map(|tail| format!("00000000-0000-4000-8000-0000{tail}"))
}

fn check_source_cases<Cases: Strategy>(
    cases: &Cases,
    check_case: impl Fn(Cases::Value) -> TestCaseResult,
) {
    let mut runner = TestRunner::new(Config::with_cases(SOURCE_CASES));
    let outcome = runner.run(cases, check_case);
    assert!(outcome.is_ok(), "{outcome:?}");
}

fn open_or_panic() -> SourceDesk {
    match open_source_desk() {
        Ok(desk) => desk,
        Err(problem) => panic!("the source desk opens: {problem}"),
    }
}

fn open_desk_with_a_copy_of(address: &str) -> Result<SourceDesk, String> {
    let desk = open_source_desk()?;
    desk.cache_a_copy(address)?;
    Ok(desk)
}

fn list_local_branches(desk: &SourceDesk) -> Result<Value, String> {
    desk.list_branches(&desk.project_id, LOCAL_REPOSITORY_ADDRESS, None)
}

fn unavailable_without_holders() -> Value {
    json!({ "kind": "unavailable", "holders": [] })
}

fn check_local_source_is_unavailable(desk: &SourceDesk) -> TestCaseResult {
    let source = list_local_branches(desk).map_err(fail)?;
    prop_assert_eq!(source, unavailable_without_holders());
    Ok(())
}

#[test]
fn test_require_project_repository_property_an_unknown_project_is_named() {
    let desk = open_or_panic();

    check_source_cases(&uuid_strategy(), |project_id| {
        let refused =
            desk.list_branches(&project_id, LOCAL_REPOSITORY_ADDRESS, None);

        let expected = format!("project {project_id} was not found");
        prop_assert_eq!(refused, Err(expected));
        Ok(())
    });
}

#[test]
fn test_require_project_repository_property_outside_repositories_refused() {
    let desk = open_or_panic();

    check_source_cases(&"[a-z]{2,8}/[a-z]{2,8}", |path| {
        let address = format!("github.com/{path}");
        let refused = desk.list_branches(&desk.project_id, &address, None);

        let expected =
            format!("the repository {address} is not part of the project");
        prop_assert_eq!(refused, Err(expected));
        Ok(())
    });
}

#[test]
fn test_require_project_repository_property_a_listed_one_is_looked_up() {
    let desk = open_or_panic();

    check_source_cases(&(1_usize..4), |read_count| {
        for _ in 0..read_count {
            check_local_source_is_unavailable(&desk)?;
        }
        Ok(())
    });
}

#[test]
fn test_open_repository_source_property_a_preference_invents_no_source() {
    let desk = open_or_panic();

    check_source_cases(&uuid_strategy(), |preferred_runner_id| {
        let source = desk
            .list_branches(
                &desk.project_id,
                LOCAL_REPOSITORY_ADDRESS,
                Some(&preferred_runner_id),
            )
            .map_err(fail)?;

        prop_assert_eq!(source, unavailable_without_holders());
        Ok(())
    });
}

#[test]
fn test_open_repository_source_property_an_own_copy_lists_its_branches() {
    check_source_cases(&prop::option::of(uuid_strategy()), |preferred| {
        let desk = open_desk_with_a_copy_of(LOCAL_REPOSITORY_ADDRESS)
            .map_err(fail)?;
        let source = desk
            .list_branches(
                &desk.project_id,
                LOCAL_REPOSITORY_ADDRESS,
                preferred.as_deref(),
            )
            .map_err(fail)?;

        prop_assert_eq!(&source["kind"], &json!("available"));
        prop_assert_eq!(&source["branches"], &json!(["main"]));
        prop_assert_eq!(&source["task_branches"], &json!([]));
        Ok(())
    });
}

#[test]
fn test_open_repository_source_property_a_broken_copy_names_its_problem() {
    check_source_cases(&BROKEN_SETTINGS_PATTERN, |broken_settings| {
        let desk = open_or_panic();
        let clone =
            desk.cache_a_copy(LOCAL_REPOSITORY_ADDRESS).map_err(fail)?;
        std::fs::write(clone.join(GIT_SETTINGS_FILE), broken_settings)
            .map_err(fail)?;

        let refused = list_local_branches(&desk);

        let problem = refused.err().unwrap_or_default();
        prop_assert!(!problem.trim().is_empty());
        Ok(())
    });
}

#[test]
fn test_open_repository_source_property_a_forgotten_copy_is_unavailable() {
    check_source_cases(&(1_usize..3), |round_count| {
        let desk = open_or_panic();
        for _ in 0..round_count {
            desk.cache_a_copy(LOCAL_REPOSITORY_ADDRESS).map_err(fail)?;
            let cached = list_local_branches(&desk).map_err(fail)?;
            desk.forget_the_copy(LOCAL_REPOSITORY_ADDRESS)
                .map_err(fail)?;
            let forgotten = list_local_branches(&desk).map_err(fail)?;

            prop_assert_eq!(&cached["kind"], &json!("available"));
            prop_assert_eq!(forgotten, unavailable_without_holders());
        }
        Ok(())
    });
}

#[test]
fn test_find_own_copy_property_the_copy_names_this_device() {
    check_source_cases(&Just(()), |()| {
        let desk = open_desk_with_a_copy_of(LOCAL_REPOSITORY_ADDRESS)
            .map_err(fail)?;
        let source = list_local_branches(&desk).map_err(fail)?;
        let device_id = desk.read_device_id().map_err(fail)?;

        prop_assert_eq!(&source["runner"]["device_id"], &json!(device_id));
        prop_assert_eq!(&source["runner"]["name"], &json!(LAPTOP_NAME));
        Ok(())
    });
}

#[test]
fn test_find_own_copy_property_a_copy_of_another_address_does_not_count() {
    check_source_cases(&Just(()), |()| {
        let desk = open_desk_with_a_copy_of(OTHER_ADDRESS).map_err(fail)?;

        check_local_source_is_unavailable(&desk)
    });
}

#[test]
fn test_find_own_copy_property_a_folder_without_a_record_does_not_count() {
    check_source_cases(&"[a-z]{3,10}", |stray_name| {
        let desk = open_or_panic();
        let stray = desk.cached_clone(&stray_name);
        std::fs::create_dir_all(stray.join(".git")).map_err(fail)?;

        check_local_source_is_unavailable(&desk)
    });
}

#[test]
fn test_find_runner_device_property_an_unknown_runner_is_named() {
    let desk = open_or_panic();

    check_source_cases(&"[a-z0-9]{8,20}", |runner_id| {
        let refused = desk.list_files(&runner_id);

        prop_assert_eq!(
            refused,
            Err(format!("runner {runner_id} was not found"))
        );
        Ok(())
    });
}

#[test]
fn test_find_runner_device_property_this_device_is_found() {
    check_source_cases(&Just(()), |()| {
        let desk = open_desk_with_a_copy_of(LOCAL_REPOSITORY_ADDRESS)
            .map_err(fail)?;
        let device_id = desk.read_device_id().map_err(fail)?;
        let listed = desk.list_files(&device_id).map_err(fail)?;

        let entries = listed["entries"].to_string();
        prop_assert!(entries.contains("README.md"), "{}", entries);
        Ok(())
    });
}

#[test]
fn test_find_runner_device_property_a_revoked_device_is_not_a_runner() {
    check_source_cases(&Just(()), |()| {
        let desk = open_or_panic();
        let joining = TestDevice::start().map_err(fail)?;
        let joined_id =
            pair_into_workspace(&desk.prepared, &joining).map_err(fail)?;
        drop(joining);
        let before = desk.list_files(&joined_id);
        desk.prepared
            .device
            .run(
                &json!({ "command": "revoke_device", "device_id": joined_id }),
            )
            .map_err(fail)?;
        let after = desk.list_files(&joined_id);

        let not_found = format!("runner {joined_id} was not found");
        prop_assert_ne!(before, Err(not_found.clone()));
        prop_assert_eq!(after, Err(not_found));
        Ok(())
    });
}
