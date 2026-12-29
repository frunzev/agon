use orchestration_node::identity_store::FileIdentityStore;
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;

use crate::support::test_device::fail;

pub const IDENTITY_FILE_NAME: &str = "device-identity.key";

pub fn temporary_store() -> Result<(TempDir, FileIdentityStore), TestCaseError>
{
    let directory = TempDir::new().map_err(fail)?;
    let store =
        FileIdentityStore::new(directory.path().join(IDENTITY_FILE_NAME));
    Ok((directory, store))
}
