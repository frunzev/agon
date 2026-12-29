use std::collections::BTreeMap;

use orchestration_core::identifiers::WorkspaceId;
use orchestration_security::trust_record::TrustRecord;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::account_support::any_account;

const NEWEST_KEYS_FIELD: &str = "newest_key_generations";
const MOST_WORKSPACES: u128 = 3;
const MOST_GENERATIONS: u64 = 6;
const MOST_KEYS: usize = 8;

fn seen_keys() -> impl Strategy<Value = Vec<(WorkspaceId, u64)>> {
    let seen_key = (0..MOST_WORKSPACES, 0..MOST_GENERATIONS).prop_map(
        |(number, seen)| (WorkspaceId(Uuid::from_u128(number)), seen),
    );
    vec(seen_key, 0..MOST_KEYS)
}

proptest! {
    #[test]
    fn test_remember_key_property_only_the_newest_seen_key_counts(
        account in any_account(),
        keys in seen_keys(),
    ) {
        let mut record = account.record_of_founder()?;
        let untouched = record.clone();
        let mut newest = BTreeMap::new();
        for (workspace_id, seen) in keys {
            record.remember_key(workspace_id, seen);
            let known = newest.entry(workspace_id).or_insert(seen);
            *known = seen.max(*known);
        }

        for number in 0..MOST_WORKSPACES {
            let workspace_id = WorkspaceId(Uuid::from_u128(number));
            for generation in 0..MOST_GENERATIONS {
                let is_older = newest
                    .get(&workspace_id)
                    .is_some_and(|seen| generation < *seen);
                let is_outdated =
                    record.is_outdated_key(workspace_id, generation);
                prop_assert_eq!(is_outdated, is_older);
            }
        }
        prop_assert_eq!(record.without_own_keys(), untouched);
    }

    #[test]
    fn test_trust_record_serde_property_an_earlier_record_still_opens(
        account in any_account(),
    ) {
        let record = account.record_of_founder()?;
        let mut encoded = serde_json::to_value(&record)?;
        if let Some(fields) = encoded.as_object_mut() {
            fields.remove(NEWEST_KEYS_FIELD);
        }

        let decoded: TrustRecord = serde_json::from_value(encoded)?;

        prop_assert_eq!(decoded, record);
    }
}
