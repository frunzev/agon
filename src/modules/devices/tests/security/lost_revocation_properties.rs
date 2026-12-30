use std::collections::BTreeSet;

use agon_modules::devices::TrustRecord;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::security::account_support::{SampleAccount, any_account};

const MOST_REVOCATIONS: usize = 4;
const REVOKED_HERE_FIELD: &str = "revoked_here";

fn any_places() -> impl Strategy<Value = Vec<Index>> {
    vec(any::<Index>(), 0..MOST_REVOCATIONS)
}

fn choose_places(
    account: &SampleAccount,
    choices: &[Index],
) -> BTreeSet<usize> {
    let member_count = account.members.len();
    choices
        .iter()
        .map(|choice| choice.index(member_count))
        .collect()
}

fn revoke_all_here(
    account: &SampleAccount,
    places: &BTreeSet<usize>,
) -> Result<TrustRecord, TestCaseError> {
    let mut record = account.record_of_founder()?;
    for place in places {
        record.revoke_here(&account.members[*place].device.id);
    }
    Ok(record)
}

proptest! {
    #[test]
    fn test_find_lost_revocations_property_exactly_the_own_ones_come_back(
        account in any_account(),
        revoked_here in any_places(),
        heard_of in any_places(),
        still_revoked in any_places(),
    ) {
        let revoked_here = choose_places(&account, &revoked_here);
        let still_revoked = choose_places(&account, &still_revoked);
        let mut record = revoke_all_here(&account, &revoked_here)?;
        for place in choose_places(&account, &heard_of) {
            record.remove(&account.members[place].device.id);
        }
        let mut listed = account.list_devices();
        for place in &still_revoked {
            listed[*place].revoked = true;
        }

        let lost: BTreeSet<_> =
            record.find_lost_revocations(&listed).into_iter().collect();

        let expected: BTreeSet<_> = revoked_here
            .difference(&still_revoked)
            .map(|place| account.members[*place].device.id.clone())
            .collect();
        prop_assert_eq!(lost, expected);
    }

    #[test]
    fn test_revoke_here_property_removes_like_every_other_removal(
        account in any_account(),
        revoked_here in any_places(),
    ) {
        let places = choose_places(&account, &revoked_here);
        let record = revoke_all_here(&account, &places)?;
        let mut removing = account.record_of_founder()?;
        for place in &places {
            removing.remove(&account.members[*place].device.id);
        }

        prop_assert_eq!(record.without_own_notes(), removing);
    }

    #[test]
    fn test_find_lost_revocations_property_an_earlier_record_has_none(
        account in any_account(),
        revoked_here in any_places(),
    ) {
        let places = choose_places(&account, &revoked_here);
        let record = revoke_all_here(&account, &places)?;
        let mut encoded = serde_json::to_value(&record)?;
        if let Some(fields) = encoded.as_object_mut() {
            fields.remove(REVOKED_HERE_FIELD);
        }

        let decoded: TrustRecord = serde_json::from_value(encoded)?;

        prop_assert!(
            decoded.find_lost_revocations(&account.list_devices()).is_empty()
        );
    }
}
