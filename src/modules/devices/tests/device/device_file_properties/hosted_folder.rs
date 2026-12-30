use agon_modules::devices::HostedServerRecord;
use proptest::test_runner::TestCaseError;

use crate::device::device_file_properties::device_folder::{
    DeviceFolder, create_device_folder, open_device_files,
};
use crate::support::property_failure::fail;

pub fn create_hosted_record_folder(
    port: u16,
) -> Result<DeviceFolder, TestCaseError> {
    let folder = create_device_folder()?;
    let files = open_device_files(&folder)?;
    let record = HostedServerRecord { port };
    files.save_hosted_server(&record).map_err(fail)?;
    Ok(folder)
}
