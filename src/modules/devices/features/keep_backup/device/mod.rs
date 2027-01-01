#[cfg(feature = "device")]
mod app_servers;
#[cfg(all(feature = "device", feature = "server"))]
mod attached_file_copying;
#[cfg(all(feature = "device", feature = "server"))]
mod backup_choice;
#[cfg(feature = "device")]
mod backup_request_commands;
mod copy_rhythm;
#[cfg(all(feature = "device", feature = "server"))]
mod copy_use;
#[cfg(all(feature = "device", feature = "server"))]
mod group_keeping;
#[cfg(feature = "device")]
mod group_routes;
#[cfg(all(feature = "device", feature = "server"))]
mod known_callers;
mod leader_watch;
#[cfg(all(feature = "device", feature = "server"))]
mod server_backup;
#[cfg(feature = "device")]
mod server_backup_commands;
mod server_keeping;
mod takeover_question;
mod visitor_stay;

#[cfg(feature = "device")]
pub use app_servers::{
    AppServersView, CopyView, ThisDeviceStanding, count_changes_behind,
    describe_app_servers, describe_fresh_app_servers,
};
#[cfg(all(feature = "device", feature = "server"))]
pub use attached_file_copying::{copy_missing_files, send_missing_files};
#[cfg(all(feature = "device", feature = "server"))]
pub use backup_choice::follow_backup_choice;
#[cfg(feature = "device")]
pub use backup_request_commands::{
    BACKUP_REQUEST_COMMAND_NAMES, handle_backup_request_command,
};
pub use copy_rhythm::{LONGEST_COPY_PAUSE, pause_after_copy};
#[cfg(all(feature = "device", feature = "server"))]
pub use group_keeping::{
    TakeoverAsking, keep_server_group, wait_for_own_turn,
};
#[cfg(all(feature = "device", feature = "server"))]
pub(crate) use group_routes::PROBE_LIMIT;
#[cfg(all(feature = "device", feature = "server"))]
pub use known_callers::keep_callers_known;
pub use leader_watch::{LONGEST_WATCH_GAP, LeaderWatch};
#[cfg(feature = "device")]
pub use server_backup_commands::{
    SERVER_BACKUP_COMMAND_NAMES, handle_server_backup_command,
};
pub use server_keeping::{
    KeeperAction, KeeperObservation, LeaderContact, ProbeAnswer,
    SHORTEST_TURN, decide_keeper_action, offer_takeover,
};
pub use takeover_question::TakeoverQuestion;
pub use visitor_stay::{VISITOR_FAREWELL, VisitorStay};
