#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(all(feature = "device", feature = "server"))]
pub use device::create_hosted_account;
#[cfg(feature = "device")]
pub use device::{
    ACCOUNT_COMMAND_NAMES, COMPUTER_PERMISSION_COMMAND_NAMES,
    ComputerPermission, DEVICE_COMMAND_NAMES, HOSTED_ACCOUNT_COMMAND_NAMES,
    NETWORK_REACH_COMMAND_NAMES, handle_account_command,
    handle_device_command, handle_network_reach_command,
    handle_permission_command,
};
#[cfg(feature = "server")]
pub use server::{OutageWatch, answer_requests, report_machine_outages};
