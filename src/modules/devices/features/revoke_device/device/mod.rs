mod device_departures;
#[cfg(feature = "server")]
mod server_replacing;

pub use device_departures::revoke_device;
