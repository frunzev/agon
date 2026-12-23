mod crashed_login_properties;
#[cfg(unix)]
#[path = "../program_outcome_properties/foreign_reaper.rs"]
mod foreign_reaper;
mod login_debug_properties;
mod login_records;
#[cfg(unix)]
mod reaped_login_properties;
mod signal_exit_properties;
mod status_answer_properties;
#[cfg(unix)]
mod unkept_login_properties;
mod unreadable_status_properties;
