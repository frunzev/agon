mod features;
mod shared;

#[cfg(feature = "server")]
use crate::workspaces::require_read_keys;
#[cfg(feature = "server")]
use axum::Router;

#[cfg(feature = "device")]
pub use crate::devices::features::change_role::send_device_role;
#[cfg(all(feature = "device", feature = "server"))]
pub use crate::devices::features::connect_devices::create_hosted_account;
#[cfg(feature = "device")]
pub use crate::devices::features::connect_devices::{
    ACCOUNT_COMMAND_NAMES, COMPUTER_PERMISSION_COMMAND_NAMES,
    ComputerPermission, DEVICE_COMMAND_NAMES, HOSTED_ACCOUNT_COMMAND_NAMES,
    NETWORK_REACH_COMMAND_NAMES, handle_account_command,
    handle_device_command, handle_network_reach_command,
    handle_permission_command,
};
#[cfg(feature = "server")]
pub use crate::devices::features::connect_devices::{
    OutageWatch, report_machine_outages,
};
#[cfg(feature = "device")]
pub use crate::devices::features::keep_backup::{
    AppServersView, BACKUP_REQUEST_COMMAND_NAMES, CopyView,
    SERVER_BACKUP_COMMAND_NAMES, ThisDeviceStanding, count_changes_behind,
    describe_app_servers, describe_fresh_app_servers,
    handle_backup_request_command, handle_server_backup_command,
};
pub use crate::devices::features::keep_backup::{
    KeeperAction, KeeperObservation, LONGEST_COPY_PAUSE, LONGEST_WATCH_GAP,
    LeaderContact, LeaderWatch, ProbeAnswer, SHORTEST_TURN, TakeoverQuestion,
    VISITOR_FAREWELL, VisitorStay, decide_keeper_action, offer_takeover,
    pause_after_copy,
};
#[cfg(feature = "server")]
pub use crate::devices::features::keep_backup::{
    ReplicaCopyLedger, ReturnWorkAnswer, ReturnWorkRequest, ReturnedEntry,
    SeparateWork, accept_copy, accept_returned_work, collect_separate_work,
    list_returning_devices, refuse_on_backup, remember_revocations,
};
#[cfg(all(feature = "device", feature = "server"))]
pub use crate::devices::features::keep_backup::{
    TakeoverAsking, copy_missing_files, follow_backup_choice,
    keep_callers_known, keep_server_group, wait_for_own_turn,
};
#[cfg(feature = "device")]
pub use crate::devices::features::pair_device::{
    PAIRING_COMMAND_NAMES, forget_this_device, handle_pairing_command,
    read_introduction, register_this_device, require_asked_device,
    write_introduction,
};
pub use crate::devices::features::pair_device::{
    PAIRING_COMMITMENT_LENGTH, PAIRING_NONCE_LENGTH, commit_to_approver_nonce,
    generate_pairing_nonce, verify_approver_commitment,
};
#[cfg(feature = "server")]
pub use crate::devices::features::pair_device::{
    SetupCode, describe_setup_code,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::devices::shared::can_decide_approvals;
#[cfg(feature = "server")]
pub use crate::devices::shared::{
    ABANDONED_STEP_TIMEOUT, EVENTS_LONG_POLL_TIMEOUT, FIRST_IMPOSSIBLE_NUMBER,
    KnownCallers, MOST_ADDED_BYTES_A_DAY, MOST_COUNTED_REQUESTS,
    MOST_TAKEOVER_POINTS, Presence, RUNNER_PRESENCE_TIMEOUT, RunRecord,
    SCHEDULER_INTERVAL, STANDARD_SERVER_TIMINGS, SavedGrowth, Server,
    ServerSettings, ServerTimings, SharedServer, StateStorage, StepSession,
    StoredRunToken, StoredState, TakeoverPoint, WorkflowRecord,
    append_notification, build_router, choose_term_after, list_known_callers,
    name_device, restart_impossible_number, serve_app_server, serve_stream,
    signing_key_of,
};
pub use crate::devices::shared::{
    ACCOUNTS, AUDIT, AccountView, ApprovePairingRequest, AuditEntry,
    AuditSigners, AuditView, COURIER_PUBLIC_KEY_LENGTH,
    ChangeDeviceRoleRequest, ChangeNotification, CreateAccountRequest,
    DEVICE_PEER_ADDRESS, DEVICE_ROLE, DEVICES, DIRECT_ADDRESS_LIMIT,
    DOOR_PUBLIC_KEY_LENGTH, Device, DeviceGrant, DeviceKind,
    DeviceRegistration, DeviceRole, EARLIER_NAMES, EVENTS, EarlierNames,
    EventsQuery, EventsResponse, FINGERPRINT_WORD_COUNT,
    FINGERPRINT_WORD_LIST, GENESIS_HASH, GrantedDevice, HEALTH,
    HardwareKeyKind, JoinAccepted, JoinRequest, JoinServerGroupRequest,
    JoinStatus, JoiningDevice, MOST_MISSED_TERMS, NO_COURIER,
    PAIR_AGAIN_REFUSAL, PAIRING_CODE_GROUP_LENGTH, PAIRING_CODE_LENGTH,
    PAIRING_JOIN, PAIRING_JOIN_STATUS, PAIRING_JOINER_NONCE, PAIRING_SESSION,
    PAIRING_SESSION_LIFETIME, PAIRING_SESSIONS, PairingCode,
    PairingCommitment, PairingNonce, PairingPublicKeys, PairingRequestView,
    PairingSession, PairingSessionCreated, PairingTranscript, PeerAddress,
    PeerSecret, PlainNames, PublishPeerAddressRequest, ReplicaCopy,
    ReplicaQuery, RevokeDeviceRequest, RunnerLink, SERVER_GROUP,
    SERVER_GROUP_BACKUP, SERVER_GROUP_FILE, SERVER_GROUP_FILES,
    SERVER_GROUP_MEMBER, SERVER_GROUP_MEMBERS, SERVER_GROUP_REPLICA,
    SERVER_GROUP_RETURNED_WORK, SealEarlierNamesRequest, SealedNames,
    ServerGroup, ServerGroupView, ServerKeys, ServerMember, ServerMembership,
    ServerStanding, ServerTerm, SignedPeerAddress, SignedRevocation,
    SignerKeys, StoredFile, TrustRecord, append_entry, check_peer_address,
    fingerprint_machine, generate_peer_secret, generate_server_tag,
    is_machine_fingerprint, is_server_tag_of, revocation_statement,
    sign_device_grant, sign_peer_address, sign_server_membership,
    sign_server_term, verify_chain, verify_chain_suffix, verify_device_grant,
    verify_peer_address, verify_server_membership, verify_server_term,
};
#[cfg(feature = "device")]
pub use crate::devices::shared::{
    APP_SERVER_PROTOCOL_NAME, APPLICATION_PROTOCOL_NAME, AppServerRecord,
    Arrival, CallerKeyVerifier, DEFAULT_APP_SERVER_PORT,
    DEFAULT_RUNNER_CLAIM_SECONDS, DEFAULT_TAKEOVER_SECONDS, DeviceFiles,
    DeviceSession, DialedKeyVerifier, DirectAnswers, DoorKey, Doorkeeper,
    EncryptedFileIdentityStore, EndpointKeys, EndpointSecret, Exchange,
    FRAME_LENGTH_PREFIX_SIZE, FileIdentityStore, FrameError, FrameReader,
    FrontDoor, HostedServerRecord, IdentityStore, IdentityStoreChoice,
    IdentityStoreError, KeychainIdentityStore, LastingSocket, Letter,
    LinkNetworkChoice, LinkPoint, MAXIMUM_FRAME_SIZE, MOST_FORMER_SERVERS,
    MachineIdentityChoice, Network, NetworkReach, Node, NodeConfiguration,
    NodeError, OtherDeviceDataChoice, OutgoingRequest, OwnServerRoute,
    PEER_SCHEME_PREFIX, PEER_SECRET_LENGTH, PeerConnection, PeerDialer,
    PeerEndpoint, PeerError, PeerLink, PeerLinkReceiver, PeerLinkSender,
    PeerSide, PeerStream, PendingJoin, REPOSITORY_CACHE_DIRECTORY_NAME, Route,
    SEAL_LENGTH, SERVER_UNREACHABLE_KIND, SecureHardware, SendTime,
    ServerAddress, ServerClient, ServiceEndpoint, SignedServerClient,
    SignedWork, SignedWorkProblem, Silence, SocketBinder, Surroundings,
    SystemBinder, SystemSocket, TrustedDevices, WORKTREES_DIRECTORY_NAME,
    accept_account, approve_revocation, build_certified_key, can_run_tasks,
    check_server_group, choose_newer_group, choose_waiting_ip,
    configure_accepting, configure_dialing, configure_endpoint,
    courier_place_of, decode_answer, decode_frame_length,
    derive_visitor_secret, describe_account, describe_networks,
    detect_secure_hardware, drop_removed_servers, encode_frame_length,
    encode_path_segment, encode_reply, fill_identifier_route, fill_route,
    find_client_proof, find_devices_with_peer_key, find_member_proof,
    find_runner_link, finds_room, inner_address_of, is_courier_place,
    keep_comparing_server_groups, keep_devices_known, keep_proven_group,
    keep_watching_networks, note_former_servers, open_checked_link,
    open_datagram, open_front_door, order_server_addresses,
    put_workspaces_into, read_announced_address, read_certificate_key,
    read_clock, read_known_server, read_remote_key, read_send_time,
    render_error_reply, render_node_error_reply, render_reply,
    render_success_reply, renew_founder_grant, reopen_front_door,
    seal_datagram, settle_network_reach, sign_newer_grant, start_announcer,
    trusted_peer_address, wait_for_answer, watch_networks, write_frame,
    write_plainly,
};
#[cfg(all(feature = "device", feature = "server"))]
pub use crate::devices::shared::{
    ServerAnnouncement, describe_failure, restart_recorded_app_server,
    stop_hosted_app_server,
};
#[cfg(feature = "device")]
pub use features::revoke_device::revoke_device as send_device_revocation;

#[cfg(feature = "server")]
pub fn answer_requests(server: &SharedServer) -> Router<SharedServer> {
    let earlier_names =
        require_read_keys(server, shared::answer_earlier_name_requests());
    features::connect_devices::answer_requests()
        .merge(features::pair_device::answer_requests())
        .merge(features::revoke_device::answer_requests())
        .merge(features::change_role::answer_requests())
        .merge(features::keep_backup::answer_requests())
        .merge(shared::answer_device_requests())
        .merge(earlier_names)
}
