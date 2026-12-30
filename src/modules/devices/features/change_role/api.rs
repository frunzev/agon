#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "device")]
pub use device::change_device_role as send_device_role;
#[cfg(feature = "server")]
pub use server::answer_requests;
