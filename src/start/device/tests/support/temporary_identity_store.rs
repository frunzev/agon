use agon_modules::devices::FileIdentityStore;
use proptest::test_runner::TestCaseError;
use tempfile::TempDir;

use crate::support::property_failure::fail;

pub const IDENTITY_FILE_NAME: &str = "device-identity.key";

pub fn temporary_store() -> Result<(TempDir, FileIdentityStore), TestCaseError>
{
    let directory = TempDir::new().map_err(fail)?;
    let store =
        FileIdentityStore::new(directory.path().join(IDENTITY_FILE_NAME));
    Ok((directory, store))
}
