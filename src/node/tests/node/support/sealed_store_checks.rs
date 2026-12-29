use orchestration_node::identity_store::IdentityStore;
use orchestration_security::identity::DeviceIdentity;
use proptest::prelude::*;

use crate::support::test_device::fail;

pub const STORE_KEY_LENGTH: usize = 32;

pub type StoreKey = [u8; STORE_KEY_LENGTH];

pub fn distinct_keys_strategy() -> impl Strategy<Value = (StoreKey, StoreKey)>
{
    (any::<StoreKey>(), any::<StoreKey>())
        .prop_filter("the keys differ", |(first, second)| first != second)
}

pub fn check_loads_identity(
    store: &impl IdentityStore,
    identity: &DeviceIdentity,
) -> Result<(), TestCaseError> {
    let loaded = store.load_identity().map_err(fail)?;
    let loaded_public = loaded.map(|loaded| loaded.public_identity());
    prop_assert_eq!(loaded_public, Some(identity.public_identity()));
    Ok(())
}
