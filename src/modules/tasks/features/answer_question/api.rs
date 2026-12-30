#[cfg(feature = "device")]
mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(feature = "server")]
pub use server::answer_requests;
