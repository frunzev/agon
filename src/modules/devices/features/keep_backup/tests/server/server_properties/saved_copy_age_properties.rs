use std::fs::{self, File};
use std::time::{Duration, SystemTime};

use agon_modules::devices::StateStorage;
use chrono::{DateTime, Utc};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::keep_backup::server::server_properties::replica_tests::{
    fetch_active_state, install_state,
};
use crate::support::server_properties::fixtures::create_project;
use crate::support::server_properties::server_group_fixtures::{
    GroupFixture, copy_to_backup, start_group,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const AGE_CASES: u32 = 6;
const STATE_FILE_NAME: &str = "state.json";
const LONGEST_AGE_SECONDS: u64 = 60 * 60 * 24 * 365;
const MOST_QUIET_STEPS: usize = 6;
const MOST_OTHER_FILES: usize = 4;

#[derive(Clone, Copy, Debug)]
enum QuietStep {
    Restart,
    StepDown,
    ReadState,
    DescribeGroup,
    TakeTheSameCopyAgain,
}

fn quiet_step() -> impl Strategy<Value = QuietStep> {
    prop::sample::select(vec![
        QuietStep::Restart,
        QuietStep::StepDown,
        QuietStep::ReadState,
        QuietStep::DescribeGroup,
        QuietStep::TakeTheSameCopyAgain,
    ])
}

fn start_copied_group() -> GroupFixture {
    let fixture = block_on(start_group());
    block_on(copy_to_backup(&fixture)).expect("the backup has a copy");
    fixture
}

fn storage_of(test: &TestServer) -> StateStorage {
    StateStorage::new(test.directory.path().to_path_buf())
}

fn read_saved_at(test: &TestServer) -> DateTime<Utc> {
    storage_of(test)
        .read_saved_at()
        .expect("the copy has an age")
}

fn age_copy(test: &TestServer, age_seconds: u64) -> DateTime<Utc> {
    let saved_at = SystemTime::now() - Duration::from_secs(age_seconds);
    let state_path = test.directory.path().join(STATE_FILE_NAME);
    let state_file = File::options()
        .write(true)
        .open(state_path)
        .expect("the copy exists");
    state_file
        .set_modified(saved_at)
        .expect("the copy can be aged");
    DateTime::from(saved_at)
}

fn take_quiet_step(fixture: GroupFixture, step: QuietStep) -> GroupFixture {
    let backup = &fixture.backup.server;
    match step {
        QuietStep::Restart => {
            return GroupFixture {
                backup: fixture.backup.restart(),
                ..fixture
            };
        }
        QuietStep::StepDown => backup.step_down().expect("it steps down"),
        QuietStep::ReadState => {
            backup.snapshot_state().expect("the state is readable");
        }
        QuietStep::DescribeGroup => {
            backup.describe_group().expect("the group is readable");
        }
        QuietStep::TakeTheSameCopyAgain => {
            let same_copy = fetch_active_state(&fixture);
            install_state(&fixture, &same_copy)
                .expect_err("a copy that is not newer is refused");
        }
    }
    fixture
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(AGE_CASES))]

    #[test]
    fn test_read_saved_at_property_the_age_of_the_copy_is_told(
        age_seconds in 0..LONGEST_AGE_SECONDS,
    ) {
        let fixture = start_copied_group();
        let aged_at = age_copy(&fixture.backup, age_seconds);

        let saved_at = read_saved_at(&fixture.backup);

        let difference = (saved_at - aged_at).abs();
        prop_assert!(difference.num_seconds() == 0, "{}", difference);
    }

    #[test]
    fn test_read_saved_at_property_only_new_data_makes_the_copy_younger(
        age_seconds in 60..LONGEST_AGE_SECONDS,
        steps in vec(quiet_step(), 1..MOST_QUIET_STEPS),
    ) {
        let mut fixture = start_copied_group();
        fixture.backup.server.step_down().expect("it steps down");
        age_copy(&fixture.backup, age_seconds);
        let aged_at = read_saved_at(&fixture.backup);

        for step in steps {
            fixture = take_quiet_step(fixture, step);
            prop_assert_eq!(read_saved_at(&fixture.backup), aged_at);
        }
    }

    #[test]
    fn test_read_saved_at_property_every_received_change_counts(
        age_seconds in 60..LONGEST_AGE_SECONDS,
    ) {
        let fixture = start_copied_group();
        age_copy(&fixture.backup, age_seconds);
        block_on(create_project(&fixture.active, &fixture.account));
        let before = Utc::now() - Duration::from_secs(1);

        block_on(copy_to_backup(&fixture)).expect("the change is copied");

        prop_assert!(read_saved_at(&fixture.backup) >= before);
    }

    #[test]
    fn test_read_saved_at_property_a_computer_without_a_copy_has_no_age(
        other_file_names in vec("[a-z]{1,8}", 0..MOST_OTHER_FILES),
    ) {
        let test = TestServer::start();
        for file_name in &other_file_names {
            let other_file = test.directory.path().join(file_name);
            fs::write(other_file, file_name)?;
        }

        prop_assert!(storage_of(&test).read_saved_at().is_err());
    }
}
