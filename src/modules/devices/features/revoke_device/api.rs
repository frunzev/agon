#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "device")]
pub use device::revoke_device;
#[cfg(feature = "server")]
pub use server::answer_requests;
