use proptest::test_runner::{Config, TestRunner};
use serde_json::json;

use crate::support::approver_pairing_properties::approver_desk::{
    open_desk_or_panic, read_request,
};

const OPENING_CASES: u32 = 2;
const UNREADABLE_CODE_PATTERN: &str = "[a-z]{1,4}";

#[test]
fn test_open_pairing_request_property_refuses_unreadable_codes_alike() {
    let desk = open_desk_or_panic();
    let mut runner = TestRunner::new(Config::with_cases(OPENING_CASES));

    let outcome = runner.run(&UNREADABLE_CODE_PATTERN, |unreadable_code| {
        let code = json!(unreadable_code);

        let read = read_request(&desk.approver, &code);
        let approved = desk.approve(&desk.approver, &code);

        let read_refusal = read.err();
        proptest::prop_assert!(read_refusal.is_some());
        proptest::prop_assert_eq!(read_refusal, approved.err());
        Ok(())
    });

    assert!(outcome.is_ok(), "{outcome:?}");
}
