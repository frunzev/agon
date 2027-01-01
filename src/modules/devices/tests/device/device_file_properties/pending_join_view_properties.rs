use proptest::prelude::*;

use crate::device::device_file_properties::record_strategies::pending_join_strategy;
use crate::support::property_failure::fail;

const SHOWN_FIELDS: [&str; 3] = ["display_code", "join_id", "role"];

proptest! {
    #[test]
    fn test_pending_join_view_property_keeps_the_join_and_its_code(
        pending_join in pending_join_strategy(),
    ) {
        let view = pending_join.view();

        prop_assert_eq!(view.join_id, pending_join.join_id);
        prop_assert_eq!(view.display_code, pending_join.display_code);
        prop_assert_eq!(
            view.role,
            pending_join.asked_device.map(|asked| asked.role)
        );
    }

    #[test]
    fn test_pending_join_view_property_never_shows_the_pairing_secrets(
        pending_join in pending_join_strategy(),
    ) {
        let shown = serde_json::to_value(pending_join.view()).map_err(fail)?;

        let mut shown_fields: Vec<String> = Vec::new();
        if let Some(shown_object) = shown.as_object() {
            shown_fields.extend(shown_object.keys().cloned());
        }
        shown_fields.sort();
        prop_assert_eq!(shown_fields, SHOWN_FIELDS.to_vec());
    }
}
