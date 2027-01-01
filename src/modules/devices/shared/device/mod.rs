#[cfg(feature = "server")]
mod app_server_hosting;

mod account_summary;
mod approver_pairings;
mod command_reply;
mod data_folder_claim;
mod device_files;
mod device_roles;
mod device_trust;
mod device_views;
mod earlier_name_routes;
mod former_servers;
#[cfg(feature = "server")]
mod hosting_logging;
mod hosting_problem;
mod identity_store;
mod link;
mod machine_identity;
mod network;
mod node;
mod node_configuration;
mod node_error;
mod other_device_data;
mod server_address;
mod server_connection;
mod server_group_check;
mod server_order;
mod server_rejection;
mod session;
mod signed_work_problem;
mod visitor_key;

pub use account_summary::{AccountSummary, summarize_account};
pub use approver_pairings::ShownJoin;
pub use command_reply::{
    SERVER_UNREACHABLE_KIND, encode_reply, render_error_reply,
    render_node_error_reply, render_reply, render_success_reply,
};
pub use device_files::{
    AppServerRecord, DeviceFiles, HostedServerRecord, PendingJoin,
    PendingJoinView, REPOSITORY_CACHE_DIRECTORY_NAME, SignedWork,
    WORKTREES_DIRECTORY_NAME, read_device_record, read_json_file,
    write_json_file,
};
#[cfg(feature = "runner")]
pub use device_roles::can_decide_approvals;
pub use device_roles::can_run_tasks;
pub use device_trust::{
    TrustedDevices, accept_account, approve_revocation, choose_newer_group,
    find_client_proof, find_member_proof, keep_proven_group,
    renew_founder_grant, sign_newer_grant,
};
pub use device_views::{build_device_views, find_device};
pub use former_servers::{MOST_FORMER_SERVERS, note_former_servers};
#[cfg(feature = "server")]
pub use hosting_logging::{
    BACKUP_CHOICE_FAILURE, BACKUP_CLEANUP_FAILURE, CALLERS_NOT_KNOWN_FAILURE,
    FILES_NOT_COPIED_FAILURE, NOT_ANNOUNCED_FAILURE, WRITE_STOPPING_FAILURE,
    describe_failure, log_failure, log_keeper_problem,
};
pub use hosting_problem::{
    HostingProblem, HostingProblemKind, describe_failed_start,
};
pub use identity_store::{
    EncryptedFileIdentityStore, FileIdentityStore, IdentityStore,
    IdentityStoreError, KeyProtection, KeychainIdentityStore,
    PEER_SECRET_LENGTH, SecureHardware, detect_secure_hardware,
    open_identity_store,
};
pub use link::{
    APP_SERVER_PROTOCOL_NAME, APPLICATION_PROTOCOL_NAME, Arrival,
    CallerKeyVerifier, CourierArrival, DialedKeyVerifier, Door, DoorKey,
    DoorKeys, Doorkeeper, EndpointKeys, EndpointSecret, Exchange,
    FRAME_LENGTH_PREFIX_SIZE, FrameError, FrameReader, FrontDoor, InnerPacket,
    LARGEST_ARRIVAL, LARGEST_DATAGRAM, LARGEST_PACKET, LastingSocket, Letter,
    MAXIMUM_FRAME_SIZE, Network, NetworkReach, OpenConnection, OuterArrival,
    OuterSocket, PeerConnection, PeerEndpoint, PeerError, PeerLink,
    PeerLinkReceiver, PeerLinkSender, PeerStream, Route, SEAL_LENGTH, SECOND,
    SendTime, ServiceEndpoint, Silence, SocketBinder, Surroundings,
    SystemBinder, SystemSocket, build_certified_key, call_customer,
    configure_accepting, configure_dialing, configure_endpoint,
    courier_place_of, decode_frame_length, derive_visitor_secret,
    describe_networks, encode_frame_length, finds_room, inner_address_of,
    is_courier_place, keep_a_way_open, open_courier_endpoint, open_datagram,
    public_relays, read_certificate_key, read_clock, read_remote_key,
    read_send_time, ride, seal_datagram, watch_networks, write_frame,
    write_plainly,
};
#[cfg(feature = "server")]
pub use network::ServerAnnouncement;
pub use network::{
    AnnouncementState, DEVICES_NOT_READ, DirectAnswers, KEY_NOT_CHANGED,
    LinkPoint, LocalNetworkSearch, NAMES_NOT_SEALED, PeerSide,
    REVOCATION_NOT_REPEATED, RUNNER_NOT_REACHED, SERVERS_NOT_COMPARED,
    choose_waiting_ip, find_devices_with_peer_key, find_runner_link,
    keep_devices_known, keep_watching_networks, log_link_failure,
    open_checked_link, open_front_door, read_announced_address,
    read_known_server, reopen_front_door, settle_network_reach,
    start_announcer, trusted_peer_address, wait_for_answer,
};
pub use node::{CachedIdentity, Node};
pub use node_configuration::{
    DEFAULT_APP_SERVER_PORT, DEFAULT_RUNNER_CLAIM_SECONDS,
    DEFAULT_TAKEOVER_SECONDS, IdentityStoreChoice, LinkNetworkChoice,
    MachineIdentityChoice, NodeConfiguration, OtherDeviceDataChoice,
};
pub use node_error::NodeError;
pub use server_address::{
    PEER_SCHEME_PREFIX, ServerAddress, is_this_computer,
};
pub use server_connection::{
    OutgoingRequest, PeerDialer, ServerClient, SignedServerClient,
    decode_answer, encode_path_segment, fill_identifier_route, fill_route,
};
pub use server_group_check::check_server_group;
pub use server_order::{
    OwnServerRoute, drop_removed_servers, order_server_addresses,
};
pub use session::{
    DeviceSession, connect_recorded_server, describe_account, describe_device,
    keep_comparing_server_groups, put_workspaces_into,
};
pub use signed_work_problem::SignedWorkProblem;
pub use visitor_key::find_visitor_secret;

#[cfg(feature = "server")]
pub use app_server_hosting::{
    HostedAppServer, HostedEndpoint, bind_hosted_listener,
    forget_hosted_app_server, host_app_server, restart_recorded_app_server,
    stop_hosted_app_server,
};
