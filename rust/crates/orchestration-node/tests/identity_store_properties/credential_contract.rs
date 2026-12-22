use orchestration_node::identity_store::IdentityStore;
use proptest::prelude::*;

use crate::support::test_device::fail;

pub fn check_credential_loads_as(
    store: &dyn IdentityStore,
    expected_credential: &[u8],
) -> Result<(), TestCaseError> {
    let loaded = store.load_agent_credential().map_err(fail)?;

    let loaded_credential = loaded.map(|found| found.to_vec());
    prop_assert_eq!(loaded_credential, Some(expected_credential.to_vec()));
    Ok(())
}
