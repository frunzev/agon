use std::thread::sleep;
use std::time::Duration;

use agon_modules::devices::{PairingCode, VISITOR_FAREWELL};
use proptest::prelude::*;

use crate::device::link_properties::own_computer_node::OwnComputerNode;
use crate::device::link_properties::pairing_steps::{
    ask_to_join, count_devices, finish_pairing, open_pairing, start_host,
};
use crate::support::hosting_steps::NO_SERVER_ACCEPTED_CODE;
use crate::support::property_failure::fail;

const VISITING_CASES: u32 = 2;
const NOTICING_TIME: Duration = Duration::from_secs(3);

fn any_code() -> impl Strategy<Value = PairingCode> {
    "[0-9A-HJKMNP-TV-Z]{10}"
        .prop_filter_map("a code", |symbols| PairingCode::parse(&symbols).ok())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(VISITING_CASES))]

    #[test]
    fn test_visit_server_property_only_the_shown_code_opens_the_door(
        guessed_code in any_code(),
    ) {
        let host = start_host().map_err(fail)?;
        let joiner = OwnComputerNode::start().map_err(fail)?;
        let pairing = open_pairing(&host).map_err(fail)?;
        prop_assume!(guessed_code.display() != pairing.code);

        let guessed = ask_to_join(&joiner, &pairing, &guessed_code.display());
        let typed = ask_to_join(&joiner, &pairing, &pairing.code);
        let finished = finish_pairing(&host, &joiner, &pairing);

        prop_assert_eq!(guessed, Err(NO_SERVER_ACCEPTED_CODE.to_owned()));
        prop_assert!(typed.is_ok(), "{:?}", typed);
        prop_assert_eq!(finished, Ok(()));
        prop_assert_eq!(count_devices(&joiner), Ok(2));
    }

    #[test]
    fn test_visit_server_property_a_used_code_lets_in_nobody_else(
        finishes_first in any::<bool>(),
    ) {
        let host = start_host().map_err(fail)?;
        let joiner = OwnComputerNode::start().map_err(fail)?;
        let latecomer = OwnComputerNode::start().map_err(fail)?;
        let pairing = open_pairing(&host).map_err(fail)?;
        ask_to_join(&joiner, &pairing, &pairing.code).map_err(fail)?;
        if finishes_first {
            finish_pairing(&host, &joiner, &pairing).map_err(fail)?;
        }
        sleep(VISITOR_FAREWELL + NOTICING_TIME);

        let late = ask_to_join(&latecomer, &pairing, &pairing.code);

        prop_assert_eq!(late, Err(NO_SERVER_ACCEPTED_CODE.to_owned()));
    }
}
