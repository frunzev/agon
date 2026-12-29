use orchestration_core::device::DeviceRole;
use orchestration_node::device_files::DeviceFiles;
use proptest::collection::vec;
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::command_handler_properties::handler_desk::{
    HANDLER_CASES, read_own_device_id,
};
use crate::support::command_builders::prepare_workspace;
use crate::support::test_device::fail;

const CLIENT_ROLES: [DeviceRole; 2] =
    [DeviceRole::Client, DeviceRole::ClientAndRunner];
const MOST_CHANGES: usize = 4;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HANDLER_CASES))]

    #[test]
    fn test_handle_device_command_property_an_own_role_change_is_saved(
        roles in vec(
            prop::sample::select(CLIENT_ROLES.to_vec()),
            1..=MOST_CHANGES,
        ),
    ) {
        let prepared = prepare_workspace().map_err(fail)?;
        let device = &prepared.device;
        let own_device_id = read_own_device_id(device).map_err(fail)?;
        let files =
            DeviceFiles::open(device.data_directory.path()).map_err(fail)?;

        for role in roles {
            let changed = device.run(&json!({
                "command": "change_device_role",
                "device_id": own_device_id,
                "role": role,
            }));
            let saved_account = files.load_account().map_err(fail)?;

            prop_assert_eq!(changed, Ok(Value::Null));
            let saved_role = saved_account.map(|saved| saved.device.role);
            prop_assert_eq!(saved_role, Some(role));
        }
    }
}
