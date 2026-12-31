use std::fmt::Debug;
use std::fs;
use std::path::PathBuf;
use std::thread;

use agon_modules::devices::{
    Device, DeviceRole, NodeError, TrustRecord, TrustedDevices,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use proptest::prelude::*;
use proptest::sample::Index;
use tempfile::TempDir;

use crate::support::granted_devices::{
    any_role, begin_record, client_role, describe_device, describe_founder,
    granted_after, let_in,
};
use crate::support::property_failure::fail;

const STORE_CASES: u32 = 24;
const RECORD_NAME: &str = "trusted-devices.json";
const LONGEST_CHAIN: usize = 5;
const MOST_LISTS_AT_ONCE: usize = 6;

struct TrustFolder {
    _folder: TempDir,
    path: PathBuf,
    founder: DeviceIdentity,
}

impl TrustFolder {
    fn create() -> Result<Self, TestCaseError> {
        let folder = TempDir::new().map_err(fail)?;
        let path = folder.path().join(RECORD_NAME);
        let founder = DeviceIdentity::generate().map_err(fail)?;
        Ok(Self {
            _folder: folder,
            path,
            founder,
        })
    }

    fn begin(&self) -> Result<TrustedDevices, TestCaseError> {
        let trusted_devices = self.open();
        let record = begin_record(&self.founder)?;
        trusted_devices.save(&record).map_err(fail)?;
        Ok(trusted_devices)
    }

    fn begin_with_member(
        &self,
        role: DeviceRole,
    ) -> Result<(TrustedDevices, Device), TestCaseError> {
        let chain = build_chain(&self.founder, &[role])?;
        let member = chain[1].clone();
        let trusted_devices = self.begin()?;
        let own_id = self.founder.device_id();
        trusted_devices.keep_proven(&own_id, chain).map_err(fail)?;
        Ok((trusted_devices, member))
    }

    fn open(&self) -> TrustedDevices {
        TrustedDevices::kept_in(self.path.clone())
    }

    fn list_after_restart(
        &self,
        member: &Device,
    ) -> Result<(Vec<Device>, TrustRecord), TestCaseError> {
        let listed = vec![member.clone()];
        let own_id = self.founder.device_id();
        let kept = self.open().keep_proven(&own_id, listed);
        let later = kept.map_err(fail)?;
        let record = self.open().read().map_err(fail)?;
        Ok((later, record))
    }
}

fn build_chain(
    founder: &DeviceIdentity,
    roles: &[DeviceRole],
) -> Result<Vec<Device>, TestCaseError> {
    let mut chain = vec![describe_founder(founder)];
    let mut identities: Vec<DeviceIdentity> = Vec::new();
    for (position, role) in roles.iter().enumerate() {
        let identity = DeviceIdentity::generate().map_err(fail)?;
        let steps = i64::try_from(position).map_err(fail)?;
        let device = describe_device(&identity, *role);
        let approver = identities.last().unwrap_or(founder);
        chain.push(let_in(device, approver, granted_after(steps)));
        identities.push(identity);
    }
    Ok(chain)
}

fn list_identifiers(devices: &[Device]) -> Vec<DeviceId> {
    devices.iter().map(|device| device.id.clone()).collect()
}

fn asks_to_pair_again<Kept: Debug>(outcome: &Result<Kept, NodeError>) -> bool {
    matches!(outcome, Err(NodeError::NotLetIn))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(STORE_CASES))]

    #[test]
    fn test_keep_proven_property_learned_devices_survive_a_restart(
        roles in proptest::collection::vec(client_role(), 1..LONGEST_CHAIN),
    ) {
        let folder = TrustFolder::create()?;
        let chain = build_chain(&folder.founder, &roles)?;
        let last_device = chain[chain.len() - 1].clone();

        let own_id = folder.founder.device_id();
        let kept = folder.begin()?.keep_proven(&own_id, chain.clone());
        let kept = kept.map_err(fail)?;
        let kept_after_restart = folder
            .open()
            .keep_proven(&own_id, vec![last_device.clone()])
            .map_err(fail)?;

        prop_assert_eq!(kept, chain);
        prop_assert_eq!(kept_after_restart, vec![last_device]);
    }

    #[test]
    fn test_keep_proven_property_strangers_never_get_in(
        role in any_role(),
        approves_itself in any::<bool>(),
    ) {
        let folder = TrustFolder::create()?;
        let trusted_devices = folder.begin()?;
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let unproven = describe_device(&stranger, role);
        let listed = if approves_itself {
            let_in(unproven, &stranger, granted_after(1))
        } else {
            unproven
        };

        let founder_id = folder.founder.device_id();
        let listed = vec![describe_founder(&folder.founder), listed];
        let kept =
            trusted_devices.keep_proven(&founder_id, listed).map_err(fail)?;
        let record = folder.open().read().map_err(fail)?;

        prop_assert_eq!(list_identifiers(&kept), vec![founder_id.clone()]);
        prop_assert!(record.is_trusted_client(&founder_id));
        prop_assert!(!record.is_trusted_client(&stranger.device_id()));
    }

    #[test]
    fn test_keep_proven_property_a_removal_survives_a_restart(
        role in client_role(),
    ) {
        let folder = TrustFolder::create()?;
        let (trusted_devices, member) = folder.begin_with_member(role)?;
        let removed = Device { revoked: true, ..member.clone() };

        let own_id = folder.founder.device_id();
        trusted_devices.keep_proven(&own_id, vec![removed]).map_err(fail)?;
        let (later, record) = folder.list_after_restart(&member)?;

        prop_assert!(later.iter().all(|device| device.revoked));
        prop_assert!(!record.is_trusted_client(&member.id));
    }

    #[test]
    fn test_remove_property_holds_even_when_the_server_hides_it(
        role in client_role(),
    ) {
        let folder = TrustFolder::create()?;
        let (trusted_devices, member) = folder.begin_with_member(role)?;

        trusted_devices.remove(&member.id).map_err(fail)?;
        let (later, record) = folder.list_after_restart(&member)?;

        prop_assert!(later.iter().all(|device| device.revoked));
        prop_assert!(record.is_removed(&member.id));
    }

    #[test]
    fn test_change_property_only_a_finished_change_is_kept(
        role in client_role(),
        is_finished in any::<bool>(),
    ) {
        let folder = TrustFolder::create()?;
        let chain = build_chain(&folder.founder, &[role])?;
        let member_id = chain[1].id.clone();
        let trusted_devices = folder.begin()?;

        let changed = trusted_devices.change(|record| {
            record.keep_proven(chain);
            if is_finished { Ok(()) } else { Err(NodeError::NotLetIn) }
        });
        let record = folder.open().read().map_err(fail)?;

        prop_assert_eq!(changed.is_ok(), is_finished);
        prop_assert_eq!(record.is_trusted_client(&member_id), is_finished);
    }

    #[test]
    fn test_read_property_a_missing_record_asks_to_pair_again(
        roles in proptest::collection::vec(any_role(), 0..LONGEST_CHAIN),
    ) {
        let folder = TrustFolder::create()?;
        let chain = build_chain(&folder.founder, &roles)?;
        let trusted_devices = folder.open();

        prop_assert!(asks_to_pair_again(&trusted_devices.read()));
        let own_id = folder.founder.device_id();
        let kept = trusted_devices.keep_proven(&own_id, chain);
        prop_assert!(asks_to_pair_again(&kept));
        prop_assert!(!folder.path.exists());
    }

    #[test]
    fn test_read_property_a_damaged_record_trusts_nobody(
        cut in any::<Index>(),
    ) {
        let folder = TrustFolder::create()?;
        let trusted_devices = folder.begin()?;
        let whole = fs::read(&folder.path).map_err(fail)?;
        let half = whole[..cut.index(whole.len())].to_vec();
        fs::write(&folder.path, &half).map_err(fail)?;

        let listed = vec![describe_founder(&folder.founder)];
        let own_id = folder.founder.device_id();
        let kept = trusted_devices.keep_proven(&own_id, listed);

        let is_named_damage =
            matches!(kept, Err(NodeError::DamagedRecord(_)));
        prop_assert!(is_named_damage, "{:?}", kept);
        prop_assert!(trusted_devices.read().is_err());
        prop_assert_eq!(fs::read(&folder.path).map_err(fail)?, half);
    }

    #[test]
    fn test_keep_proven_property_lists_read_at_once_lose_nobody(
        list_count in 2..MOST_LISTS_AT_ONCE,
    ) {
        let folder = TrustFolder::create()?;
        let trusted_devices = folder.begin()?;
        let mut newcomers = Vec::new();
        for _ in 0..list_count {
            newcomers.extend(
                build_chain(&folder.founder, &[DeviceRole::Client])?
                    .into_iter()
                    .skip(1),
            );
        }

        let own_id = &folder.founder.device_id();
        thread::scope(|threads| {
            for newcomer in &newcomers {
                let trusted_devices = &trusted_devices;
                threads.spawn(move || {
                    trusted_devices.keep_proven(own_id, vec![newcomer.clone()])
                });
            }
        });

        let record = folder.open().read().map_err(fail)?;
        for newcomer in &newcomers {
            prop_assert!(record.is_trusted_client(&newcomer.id));
        }
    }
}
