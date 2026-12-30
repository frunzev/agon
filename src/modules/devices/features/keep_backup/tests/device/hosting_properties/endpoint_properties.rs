use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use proptest::prelude::*;

use crate::support::hosting_properties::hosting_desk::{
    heavy_cases, read_hosted_peer_address, shared_hosting,
};
use crate::support::hosting_steps::{
    HostingDevice, hosted_server_files, start_hosting_device,
};
use crate::support::property_failure::fail;
use crate::support::test_device::TestDevice;

const PEER_SECRET_FILE_NAME: &str = "peer-secret.key";
const PEER_SECRET_LENGTH: usize = 32;
const OWNER_ONLY_MODE: u32 = 0o600;
const PERMISSION_BITS: u32 = 0o777;

fn find_peer_secret(device: &TestDevice) -> PathBuf {
    let [server_directory, _record] = hosted_server_files(device);
    server_directory.join(PEER_SECRET_FILE_NAME)
}

fn restart(device: TestDevice) -> Result<TestDevice, TestCaseError> {
    device.stop_and_start_again().map_err(fail)
}

proptest! {
    #![proptest_config(heavy_cases(2))]

    #[test]
    fn test_hosted_endpoint_open_property_names_places_on_this_computer_only(
        _round in 0_u8..2,
    ) {
        let hosting = shared_hosting().map_err(fail)?;

        let peer_address =
            read_hosted_peer_address(&hosting.device).map_err(fail)?;

        prop_assert!(!peer_address.direct_addresses.is_empty());
        for direct_address in &peer_address.direct_addresses {
            prop_assert!(direct_address.ip().is_loopback());
            prop_assert_ne!(direct_address.port(), 0);
        }
    }

    #[test]
    fn test_hosted_endpoint_open_property_restarts_keep_the_peer_key(
        restart_count in 1_usize..3,
    ) {
        let hosting = start_hosting_device().map_err(fail)?;
        let HostingDevice { mut device, .. } = hosting;
        let first = read_hosted_peer_address(&device).map_err(fail)?;

        for _ in 0..restart_count {
            device = restart(device)?;
            let again = read_hosted_peer_address(&device).map_err(fail)?;
            prop_assert_eq!(
                again.endpoint_public_key,
                first.endpoint_public_key
            );
        }
    }

    #[test]
    fn test_find_or_create_server_secret_property_writes_an_owner_only_secret(
        _round in 0_u8..2,
    ) {
        let hosting = shared_hosting().map_err(fail)?;
        let secret_path = find_peer_secret(&hosting.device);

        let secret_bytes = fs::read(&secret_path).map_err(fail)?;
        let metadata = fs::metadata(&secret_path).map_err(fail)?;

        prop_assert_eq!(secret_bytes.len(), PEER_SECRET_LENGTH);
        let mode = metadata.permissions().mode() & PERMISSION_BITS;
        prop_assert_eq!(mode, OWNER_ONLY_MODE);
    }

    #[test]
    fn test_find_or_create_server_secret_property_restarts_keep_the_secret(
        restart_count in 1_usize..3,
    ) {
        let hosting = start_hosting_device().map_err(fail)?;
        let HostingDevice { mut device, .. } = hosting;
        let first_secret = fs::read(find_peer_secret(&device)).map_err(fail)?;

        for _ in 0..restart_count {
            device = restart(device)?;
            let secret = fs::read(find_peer_secret(&device)).map_err(fail)?;
            prop_assert_eq!(&secret, &first_secret);
        }
    }
}
