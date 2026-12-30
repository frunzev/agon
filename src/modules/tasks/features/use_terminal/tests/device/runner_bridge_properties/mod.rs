#[cfg(any(target_os = "macos", target_os = "linux"))]
pub mod shell_guard_properties;
#[cfg(unix)]
pub mod shell_leaving_properties;
#[cfg(unix)]
pub mod shell_opening_properties;
#[cfg(unix)]
pub mod shell_place_properties;
#[cfg(unix)]
pub mod shell_typing;
#[cfg(unix)]
pub mod stand_in_engine;
pub mod terminal_access_properties;
pub mod terminal_answer_desk;
pub mod terminal_connect_properties;
#[cfg(unix)]
pub mod terminal_request_properties;
#[cfg(unix)]
pub mod terminal_switch_properties;
