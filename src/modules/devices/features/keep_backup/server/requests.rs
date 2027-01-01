use axum::Router;
use axum::routing::{delete, get, post, put};

use super::server_group_routes::{
    fetch_replica, list_stored_files, register_server_member,
    remove_server_member, request_server_backup, return_work,
    show_server_group, show_stored_file, withdraw_server_backup,
};
use crate::devices::shared::SharedServer;
use crate::devices::shared::{
    SERVER_GROUP, SERVER_GROUP_BACKUP, SERVER_GROUP_FILE, SERVER_GROUP_FILES,
    SERVER_GROUP_MEMBER, SERVER_GROUP_MEMBERS, SERVER_GROUP_REPLICA,
    SERVER_GROUP_RETURNED_WORK,
};

pub fn answer_requests() -> Router<SharedServer> {
    Router::new()
        .route(SERVER_GROUP, get(show_server_group))
        .route(SERVER_GROUP_MEMBERS, put(register_server_member))
        .route(SERVER_GROUP_MEMBER, delete(remove_server_member))
        .route(
            SERVER_GROUP_BACKUP,
            put(request_server_backup).delete(withdraw_server_backup),
        )
        .route(SERVER_GROUP_REPLICA, get(fetch_replica))
        .route(SERVER_GROUP_RETURNED_WORK, post(return_work))
        .route(SERVER_GROUP_FILES, get(list_stored_files))
        .route(SERVER_GROUP_FILE, get(show_stored_file))
}
