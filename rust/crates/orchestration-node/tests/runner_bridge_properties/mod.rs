pub(crate) mod approval_desk;
pub(crate) mod approval_forging_server;
mod approval_waiting_properties;
mod chat_watcher_properties;
mod configuration_building_properties;
mod credential_passing_properties;
mod damaged_device_record_properties;
pub(crate) mod damaged_device_records;
pub(crate) mod file_host_fixture;
mod file_host_properties;
pub(crate) mod file_host_steps;
mod file_requests;
mod guest_reading_properties;
mod link_change_properties;
mod peer_publishing_properties;
mod peer_side_properties;
mod peer_side_steps;
mod place_offer_properties;
mod placed_devices;
mod repository_copy_properties;
mod repository_reading_properties;
pub(crate) mod runner_settings_samples;
mod sandbox_description_properties;
mod scripted_desk;
mod scripted_runner;
#[cfg(unix)]
pub(crate) mod shell_desk;
#[cfg(any(target_os = "macos", target_os = "linux"))]
mod shell_guard_properties;
#[cfg(unix)]
mod shell_leaving_properties;
#[cfg(unix)]
mod shell_opening_properties;
#[cfg(unix)]
mod shell_place_properties;
#[cfg(unix)]
mod shell_typing;
#[cfg(unix)]
mod stand_in_engine;
mod terminal_access_properties;
mod terminal_answer_desk;
mod terminal_connect_properties;
#[cfg(unix)]
mod terminal_request_properties;
#[cfg(unix)]
mod terminal_switch_properties;
mod watch_lifecycle_properties;
mod watch_link_properties;
mod watch_message_properties;
mod watch_reader_properties;
mod watch_survival_properties;
mod watch_view_properties;
mod watched_event_properties;
