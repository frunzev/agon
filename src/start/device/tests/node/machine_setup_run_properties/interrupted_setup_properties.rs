use std::thread::sleep;
use std::time::Duration;

use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::machine_setup_run_properties::setup_request::{
    DrawnMachine, machine_strategy, wait_for_words_on, write_setup_arguments,
};
use crate::machine_setup_run_properties::setup_run::{
    FinishedSetup, SetupRun,
};
use crate::support::approver_pairing_properties::approver_desk::start_pairing;
use crate::support::pairing_steps::approve_into_first_workspace;
use crate::support::property_failure::fail;
use crate::support::test_device::{TestDevice, describe, read_text};
use crate::support::test_server::TestServer;

const SETUP_CASES: u32 = 2;
const WORKSPACE_NAME: &str = "acme";
const YES: &str = "yes";
const TIME_TO_CONFIRM: Duration = Duration::from_secs(2);
const SHORT_OUTAGE: Duration = Duration::from_secs(3);

struct SetupPlace {
    server: TestServer,
    approver: TestDevice,
    account: Value,
    data_directory: TempDir,
    machine: DrawnMachine,
}

struct ShownCode {
    session: Value,
    arguments: Vec<String>,
}

impl SetupPlace {
    fn prepare(machine: DrawnMachine) -> Result<Self, String> {
        let server = TestServer::start()?;
        let approver = TestDevice::start()?;
        let account = approver.create_account(&server, WORKSPACE_NAME)?;
        Ok(Self {
            server,
            approver,
            account,
            data_directory: TempDir::new().map_err(describe)?,
            machine,
        })
    }

    fn show_code(&self) -> Result<ShownCode, String> {
        let session = start_pairing(&self.approver)?;
        let arguments = write_setup_arguments(
            &self.data_directory,
            &self.machine,
            &self.server.address,
            &read_text(&session, "/display_code")?,
        )?;
        Ok(ShownCode { session, arguments })
    }

    fn start_and_read_words(
        &self,
        shown: &ShownCode,
    ) -> Result<SetupRun, String> {
        let mut setup = SetupRun::start(&shown.arguments)?;
        let words = wait_for_words_on(&self.approver, &shown.session["code"])?;
        let words_line = setup.read_shown_line()?;
        if words_line.ends_with(&words) {
            return Ok(setup);
        }
        Err(format!("the terminal shows {words_line}, not {words}"))
    }

    fn approve(&self, shown: &ShownCode) -> Result<(), String> {
        approve_into_first_workspace(
            &self.approver,
            &shown.session,
            &self.account,
        )?;
        Ok(())
    }

    fn revoke_the_machine(&self) -> Result<(), String> {
        let listing = json!({ "command": "list_devices" });
        let devices = self.approver.run(&listing)?;
        for device in devices.as_array().into_iter().flatten() {
            if device["name"] == self.machine.device_name {
                self.approver.run(&json!({
                    "command": "revoke_device",
                    "device_id": device["id"],
                }))?;
            }
        }
        Ok(())
    }

    fn is_paired(&self, finished: &FinishedSetup) -> bool {
        let paired_line = format!(
            "{} is paired as {}.\n",
            self.machine.device_name, self.machine.role_word
        );
        finished.succeeded && finished.shown_text.ends_with(&paired_line)
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SETUP_CASES))]

    #[test]
    fn test_find_saved_join_property_the_same_code_goes_on(
        machine in machine_strategy(),
        is_confirmed in any::<bool>(),
    ) {
        let place = SetupPlace::prepare(machine).map_err(fail)?;
        let shown = place.show_code().map_err(fail)?;
        let mut interrupted =
            place.start_and_read_words(&shown).map_err(fail)?;
        if is_confirmed {
            interrupted.type_line(YES).map_err(fail)?;
            sleep(TIME_TO_CONFIRM);
        }
        drop(interrupted);
        place.approve(&shown).map_err(fail)?;

        let mut setup = SetupRun::start(&shown.arguments).map_err(fail)?;
        if !is_confirmed {
            setup.type_line(YES).map_err(fail)?;
        }
        let finished = setup.finish().map_err(fail)?;

        let shows_words = finished.shown_text.contains("Fingerprint words: ");
        prop_assert!(place.is_paired(&finished), "{:?}", finished);
        prop_assert_eq!(shows_words, !is_confirmed, "{:?}", finished);
    }

    #[test]
    fn test_leave_earlier_join_property_a_new_code_always_pairs(
        machine in machine_strategy(),
        is_approved in any::<bool>(),
        is_revoked in any::<bool>(),
    ) {
        let place = SetupPlace::prepare(machine).map_err(fail)?;
        let first = place.show_code().map_err(fail)?;
        let interrupted = place.start_and_read_words(&first).map_err(fail)?;
        drop(interrupted);
        if is_approved {
            place.approve(&first).map_err(fail)?;
        }
        if is_revoked {
            place.revoke_the_machine().map_err(fail)?;
        }

        let second = place.show_code().map_err(fail)?;
        let mut setup = place.start_and_read_words(&second).map_err(fail)?;
        setup.type_line(YES).map_err(fail)?;
        place.approve(&second).map_err(fail)?;
        let finished = setup.finish().map_err(fail)?;

        prop_assert!(place.is_paired(&finished), "{:?}", finished);
    }

    #[test]
    fn test_wait_for_status_property_a_short_outage_does_not_end_the_setup(
        machine in machine_strategy(),
        is_confirmed_before in any::<bool>(),
    ) {
        let place = SetupPlace::prepare(machine).map_err(fail)?;
        let shown = place.show_code().map_err(fail)?;
        let mut setup = place.start_and_read_words(&shown).map_err(fail)?;
        if is_confirmed_before {
            setup.type_line(YES).map_err(fail)?;
            sleep(TIME_TO_CONFIRM);
        }

        place.server.stop().map_err(fail)?;
        if !is_confirmed_before {
            setup.type_line(YES).map_err(fail)?;
        }
        sleep(SHORT_OUTAGE);
        place.server.start_again().map_err(fail)?;
        place.approve(&shown).map_err(fail)?;
        let finished = setup.finish().map_err(fail)?;

        prop_assert!(place.is_paired(&finished), "{:?}", finished);
    }
}
