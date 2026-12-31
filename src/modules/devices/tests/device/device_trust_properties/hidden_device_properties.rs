use std::collections::BTreeSet;

use agon_modules::devices::{
    DeviceRole, SignedRevocation, TrustRecord, approve_revocation,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use proptest::collection::vec;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::support::granted_devices::{
    begin_record, describe_device, granted_after, let_in,
};
use crate::support::property_failure::fail;

const CASES: u32 = 32;
const MOST_LATER_DEVICES: usize = 7;
const REVOKED: usize = 1;
const ROLE: DeviceRole = DeviceRole::Client;

#[derive(Clone, Debug)]
struct LaterDevice {
    approver: Index,
    is_shown_to_the_revoker: bool,
}

#[derive(Clone, Copy, Debug)]
enum ListChange {
    Emptied,
    Named(u8),
    LeftOut,
}

#[derive(Debug)]
struct Family {
    devices: Vec<DeviceIdentity>,
    approvers: Vec<usize>,
    shown: Vec<bool>,
    record: TrustRecord,
}

fn later_device() -> impl Strategy<Value = LaterDevice> {
    (any::<Index>(), any::<bool>()).prop_map(
        |(approver, is_shown_to_the_revoker)| LaterDevice {
            approver,
            is_shown_to_the_revoker,
        },
    )
}

fn any_list_change() -> impl Strategy<Value = ListChange> {
    prop_oneof![
        Just(ListChange::Emptied),
        any::<u8>().prop_map(ListChange::Named),
        Just(ListChange::LeftOut),
    ]
}

fn found_family(later: &[LaterDevice]) -> Result<Family, TestCaseError> {
    let founder = DeviceIdentity::generate().map_err(fail)?;
    let record = begin_record(&founder)?;
    let mut family = Family {
        devices: vec![founder],
        approvers: vec![0],
        shown: vec![true],
        record,
    };
    family.let_in(0, true)?;
    for device in later {
        let approver = device.approver.index(family.devices.len());
        family.let_in(approver, device.is_shown_to_the_revoker)?;
    }
    Ok(family)
}

impl Family {
    fn let_in(
        &mut self,
        approver: usize,
        is_shown: bool,
    ) -> Result<(), TestCaseError> {
        let identity = DeviceIdentity::generate().map_err(fail)?;
        let joining = describe_device(&identity, ROLE);
        let approving = &self.devices[approver];
        let granted = let_in(joining, approving, granted_after(1));
        self.record.learn_grants(&[granted]);
        self.devices.push(identity);
        self.approvers.push(approver);
        self.shown.push(is_shown);
        Ok(())
    }

    fn revoker(&self) -> &DeviceIdentity {
        &self.devices[0]
    }

    fn id_of(&self, position: usize) -> DeviceId {
        self.devices[position].device_id()
    }

    fn revoke_with_list(&self) -> SignedRevocation {
        let mut kept_devices = BTreeSet::new();
        for position in 0..self.devices.len() {
            if self.shown[position] && position != REVOKED {
                kept_devices.insert(self.id_of(position));
            }
        }
        let revoked_id = self.id_of(REVOKED);
        let request =
            approve_revocation(self.revoker(), &revoked_id, kept_devices);
        SignedRevocation {
            device_id: revoked_id,
            revoked_by: self.revoker().device_id(),
            approval_signature: request.approval_signature,
            kept_devices: request.kept_devices,
        }
    }

    fn is_hidden(&self, position: usize, own: Option<usize>) -> bool {
        let approver = self.approvers[position];
        position > REVOKED
            && !self.shown[position]
            && own != Some(position)
            && (approver == REVOKED || self.is_hidden(approver, own))
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_accept_revocations_property_what_the_revoked_hid_goes_with_it(
        later in vec(later_device(), 0..MOST_LATER_DEVICES),
        own in any::<Index>(),
        is_own_among_them in any::<bool>(),
        times in 1..3_usize,
    ) {
        let mut family = found_family(&later)?;
        let own = own.index(family.devices.len());
        let own = (is_own_among_them && own != REVOKED).then_some(own);
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let own_id = match own {
            Some(position) => family.id_of(position),
            None => stranger.device_id(),
        };
        let revocation = family.revoke_with_list();

        for _ in 0..times {
            let shown = [revocation.clone()];
            family.record.accept_revocations(&own_id, &shown);
        }

        for position in 0..family.devices.len() {
            let is_trusted =
                family.record.is_trusted_client(&family.id_of(position));
            let has_left =
                position == REVOKED || family.is_hidden(position, own);
            prop_assert_eq!(is_trusted, !has_left, "device {}", position);
        }
    }

    #[test]
    fn test_accept_revocations_property_a_hidden_device_can_be_paired_again(
        later in vec(later_device(), 1..MOST_LATER_DEVICES),
    ) {
        let mut family = found_family(&later)?;
        let own_id = family.revoker().device_id();
        let revocations = [family.revoke_with_list()];
        family.record.accept_revocations(&own_id, &revocations);

        for position in REVOKED + 1..family.devices.len() {
            let joining = describe_device(&family.devices[position], ROLE);
            let paired_again =
                let_in(joining, family.revoker(), granted_after(2));
            family.record.learn_grants(&[paired_again]);
        }
        family.record.accept_revocations(&own_id, &revocations);

        for position in REVOKED + 1..family.devices.len() {
            let device_id = family.id_of(position);
            prop_assert!(family.record.is_trusted_client(&device_id));
        }
    }

    #[test]
    fn test_accept_revocations_property_nobody_changes_the_signed_list(
        later in vec(later_device(), 0..MOST_LATER_DEVICES),
        change in any_list_change(),
    ) {
        let mut family = found_family(&later)?;
        let mut revocation = family.revoke_with_list();
        let kept_devices = revocation.kept_devices.as_mut();
        match change {
            ListChange::Emptied => kept_devices.map(BTreeSet::clear),
            ListChange::Named(number) => kept_devices.map(|kept| {
                kept.insert(DeviceId(number.to_string()));
            }),
            ListChange::LeftOut => {
                revocation.kept_devices = None;
                None
            }
        };
        let own_id = family.revoker().device_id();
        let before = family.record.clone();

        family.record.accept_revocations(&own_id, &[revocation]);

        prop_assert_eq!(family.record, before);
    }

    #[test]
    fn test_list_kept_devices_property_names_every_other_trusted_device(
        later in vec(later_device(), 0..MOST_LATER_DEVICES),
        leaving in any::<Index>(),
        removed in any::<Index>(),
    ) {
        let mut family = found_family(&later)?;
        let count = family.devices.len();
        let leaving = leaving.index(count);
        let removed = removed.index(count);
        family.record.remove(&family.id_of(removed));

        let kept = family.record.list_kept_devices(&family.id_of(leaving));

        for position in 0..count {
            let stays = position != leaving && position != removed;
            let is_kept = kept.contains(&family.id_of(position));
            prop_assert_eq!(is_kept, stays);
        }
    }
}
