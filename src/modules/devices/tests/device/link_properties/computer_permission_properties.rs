use std::collections::BTreeMap;
use std::fs;

use agon_modules::devices::{ComputerPermission, DeviceFiles};
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::select;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::device::link_properties::own_computer_node::OwnComputerNode;
use crate::support::property_failure::fail;

const NODE_CASES: u32 = 4;
const MOST_CHOICES: usize = 6;
const PERMISSIONS: [&str; 2] = ["open_pages", "open_terminals"];
const PERMISSION_FILES: [(ComputerPermission, &str); 2] = [
    (ComputerPermission::OpenPages, "agents-open-pages.json"),
    (
        ComputerPermission::OpenTerminals,
        "others-open-terminals.json",
    ),
];

fn check_choices(
    node: &OwnComputerNode,
    expected: &BTreeMap<&str, bool>,
) -> Result<(), TestCaseError> {
    for (permission, allowed) in expected {
        let reading = json!({
            "command": "computer_permission",
            "permission": permission,
        });
        let read = node.run(&reading).map_err(fail)?;
        prop_assert_eq!(read, json!(allowed), "{}", permission);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(NODE_CASES))]

    #[test]
    fn test_choose_permission_property_each_starts_off_and_keeps_its_choice(
        choices in vec((select(&PERMISSIONS), any::<bool>()), 0..MOST_CHOICES),
    ) {
        let node = OwnComputerNode::start().map_err(fail)?;
        let mut expected: BTreeMap<&str, bool> =
            PERMISSIONS.map(|permission| (permission, false)).into();
        check_choices(&node, &expected)?;

        for (permission, allowed) in choices {
            let choosing = json!({
                "command": "choose_computer_permission",
                "permission": permission,
                "allowed": allowed,
            });
            prop_assert_eq!(node.run(&choosing).map_err(fail)?, Value::Null);
            expected.insert(permission, allowed);
            check_choices(&node, &expected)?;
        }

        check_choices(&node.restart().map_err(fail)?, &expected)?;
    }
}

proptest! {
    #[test]
    fn test_allows_property_a_damaged_choice_allows_nothing(
        damaged_choice in vec(any::<u8>(), 0..64),
        (permission, file_name) in select(&PERMISSION_FILES),
    ) {
        prop_assume!(damaged_choice.trim_ascii() != b"true");
        let directory = TempDir::new()?;
        fs::write(directory.path().join(file_name), &damaged_choice)?;

        let device_files = DeviceFiles::open(directory.path())?;

        let is_allowed = device_files.allows(permission);
        prop_assert!(!is_allowed.unwrap_or_default());
    }
}
