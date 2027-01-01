mod device;
#[cfg(feature = "server")]
mod server;

#[cfg(all(feature = "device", feature = "server"))]
pub(crate) use device::PROBE_LIMIT;
#[cfg(all(feature = "device", feature = "server"))]
pub(crate) use device::send_missing_files;
#[cfg(feature = "device")]
pub use device::{
    AppServersView, BACKUP_REQUEST_COMMAND_NAMES, CopyView,
    SERVER_BACKUP_COMMAND_NAMES, ThisDeviceStanding, count_changes_behind,
    describe_app_servers, describe_fresh_app_servers,
    handle_backup_request_command, handle_server_backup_command,
};
pub use device::{
    KeeperAction, KeeperObservation, LONGEST_COPY_PAUSE, LONGEST_WATCH_GAP,
    LeaderContact, LeaderWatch, ProbeAnswer, SHORTEST_TURN, TakeoverQuestion,
    VISITOR_FAREWELL, VisitorStay, decide_keeper_action, offer_takeover,
    pause_after_copy,
};
#[cfg(all(feature = "device", feature = "server"))]
pub use device::{
    TakeoverAsking, copy_missing_files, follow_backup_choice,
    keep_callers_known, keep_server_group, wait_for_own_turn,
};
#[cfg(all(feature = "device", feature = "server"))]
pub use server::{REPLICA_WAIT, split_into_batches};
#[cfg(feature = "server")]
pub use server::{
    ReplicaCopyLedger, ReturnWorkAnswer, ReturnWorkRequest, ReturnedEntry,
    SeparateWork, accept_copy, accept_returned_work, answer_requests,
    collect_separate_work, list_returning_devices, refuse_on_backup,
    remember_revocations,
};
