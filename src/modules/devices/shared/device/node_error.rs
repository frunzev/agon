use agon_shared::encryption::SecurityError;
use agon_shared::names::NameProblem;
use thiserror::Error;
use uuid::Uuid;

use super::identity_store::IdentityStoreError;
use crate::agents::RuleTitleProblem;
use crate::devices::shared::{PeerError, SignedWorkProblem};
use crate::projects::{
    AddressProblem, LocalFolderProblem, ProtectedPatternProblem,
    RepositoryPathProblem, RequirementReviewProblem,
};
use crate::tasks::ScheduleProblem;
use crate::workflows::WorkflowProblem;
use crate::workspaces::{UnreadableSealedText, WorkspaceKeyProblem};

#[derive(Debug, Error)]
pub enum NodeError {
    #[error(transparent)]
    Security(#[from] SecurityError),
    #[error(transparent)]
    IdentityStore(#[from] IdentityStoreError),
    #[error(
        "this device has secure hardware, so it cannot pair with its key \
         in a plain file"
    )]
    PlainFileKeyRefused,
    #[error(
        "this data belongs to another device: this device has no key that \
         opens it"
    )]
    OtherDeviceData,
    #[error("could not use the data directory: {0}")]
    Storage(#[from] std::io::Error),
    #[error(
        "the app is already open on this computer, so use that one or close \
         it first"
    )]
    DataFolderInUse,
    #[error("could not encode or decode JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Name(#[from] NameProblem),
    #[error(transparent)]
    ProtectedPattern(#[from] ProtectedPatternProblem),
    #[error(transparent)]
    RequirementReview(#[from] RequirementReviewProblem),
    #[error(transparent)]
    RepositoryAddress(#[from] AddressProblem),
    #[error(transparent)]
    Schedule(#[from] ScheduleProblem),
    #[error(transparent)]
    RepositoryPath(#[from] RepositoryPathProblem),
    #[error(transparent)]
    RuleTitle(#[from] RuleTitleProblem),
    #[error(transparent)]
    LocalFolder(#[from] LocalFolderProblem),
    #[error("the folder {0} does not exist or this app cannot open it")]
    FolderMissing(String),
    #[error("the folder {0} cannot be sent, only files can")]
    AttachedFolder(String),
    #[error("the file {name} is larger than {limit} MB, so it cannot be sent")]
    AttachedFileTooLarge { name: String, limit: u64 },
    #[error("the folder {0} already exists, so choose another name or place")]
    FolderExists(String),
    #[error("the folder {0} is not a git repository")]
    NotGitRepository(String),
    #[error("the folder {0} has no branch checked out")]
    NoCheckedOutBranch(String),
    #[error("could not start git in the folder {folder}: {problem}")]
    GitNotStarted { folder: String, problem: String },
    #[error("the folder {0} is on another computer, so add it there")]
    FolderOnAnotherDevice(String),
    #[error("only a project draft takes chosen folders, not a {0}")]
    FoldersOutsideProject(&'static str),
    #[error(transparent)]
    Workflow(#[from] WorkflowProblem),
    #[error("the node could not start: {0}")]
    Startup(String),
    #[error("the node could not start: {0}")]
    RuntimeNotStarted(std::io::Error),
    #[error("a background task stopped early: {0}")]
    BackgroundTaskStopped(#[from] tokio::task::JoinError),
    #[error("the server address {0} is not an http, https or peer address")]
    InvalidServerAddress(String),
    #[error(
        "the server address {0} is not encrypted: use an https or peer \
         address, since http is only safe on this computer"
    )]
    UnencryptedServerAddress(String),
    #[error("could not reach the app server: {0}")]
    ServerUnreachable(String),
    #[error("this app server is on another network")]
    OutsideOwnNetwork,
    #[error("the app server answered {status}: {message}")]
    ServerRejected { status: u16, message: String },
    #[error("the app server sent an unexpected answer: {0}")]
    UnexpectedAnswer(String),
    #[error("the app server sent an unexpected answer: {0}")]
    UnreadableAnswer(serde_json::Error),
    #[error("the request to the app server could not be built: {0}")]
    UnsendableRequest(#[from] hyper::http::Error),
    #[error("{0:?} cannot be used inside a route")]
    InvalidRouteValue(String),
    #[error("the route {0} still has a placeholder without a value")]
    MissingRouteValue(String),
    #[error(
        "could not delete the device identity, nothing was forgotten: {0}"
    )]
    IdentityNotForgotten(IdentityStoreError),
    #[error("this device has no app server yet")]
    NoAppServer,
    #[error("this device has no account yet")]
    NoAccount,
    #[error(
        "this device cannot prove who let it in, so pair it with the \
         account again"
    )]
    NotLetIn,
    #[error("this device already has an account")]
    AccountExists,
    #[error("no pairing request from this device is waiting")]
    NoPendingJoin,
    #[error("nobody has entered the pairing code yet")]
    NoJoiningDevice,
    #[error("this device did not show the pairing code, start again")]
    PairingNotStartedHere,
    #[error("the joining device has not sent its pairing nonce yet")]
    PairingWordsNotReady,
    #[error("the app server changed the joining device after the words")]
    PairingTranscriptChanged,
    #[error("this device holds no key for workspace {0}")]
    MissingWorkspaceKey(Uuid),
    #[error(transparent)]
    UnreadableSealedText(#[from] UnreadableSealedText),
    #[error(transparent)]
    WorkspaceKey(#[from] WorkspaceKeyProblem),
    #[error(transparent)]
    Elsewhere(Box<dyn std::error::Error + Send + Sync>),
    #[error(
        "the {kind} \"{name}\" cannot be read in this workspace, so open it \
         in the app and save it again"
    )]
    UnreadableItem { kind: &'static str, name: String },
    #[error(transparent)]
    SignedWork(#[from] SignedWorkProblem),
    #[error("{kind} {identifier} was not found")]
    NotFound {
        kind: &'static str,
        identifier: String,
    },
    #[error("the project of this task is in another workspace")]
    ProjectOutsideWorkspace,
    #[error("the {field} cannot be empty")]
    EmptyText { field: &'static str },
    #[error("the answer names none of the choices: {}", .choices.join(", "))]
    UnmatchedAnswer { choices: Vec<String> },
    #[error("a command must be a JSON object with a command name: {0}")]
    InvalidCommand(String),
    #[error("unknown command: {0}")]
    UnknownCommand(String),
    #[error("invalid arguments for {command}: {problem}")]
    InvalidArguments { command: String, problem: String },
    #[error("the approval decision cannot be trusted: {0}")]
    UntrustedDecision(String),
    #[error(
        "this request changed after it was shown, so look at it again before \
         you decide"
    )]
    ChangedApproval,
    #[error("propose a skill improvement through its skill, not an approval")]
    SkillProposalAsApproval,
    #[error("this device cannot run tasks")]
    RunnerUnavailable,
    #[error("the sandbox of the agents could not be set up: {0}")]
    ImageNotBuilt(String),
    #[error("a runner offers at least one place for agents to run")]
    NoAgentOffers,
    #[error(
        "the sandbox stays on: without it agents can read, change and send \
         everything on this computer"
    )]
    SandboxStaysOn,
    #[error("the sandbox could not be reached: {0}")]
    SandboxUnreachable(String),
    #[error("the token or API key cannot have spaces or line breaks")]
    InvalidAgentSecret,
    #[error("{0} can log in only on this computer")]
    NoContainerLogin(&'static str),
    #[error("a login is already open")]
    AgentLoginOpen,
    #[error("no login is open")]
    NoAgentLogin,
    #[error("Claude Code could not report its login: {0}")]
    ClaudeStatusUnreadable(String),
    #[error("{0} could not log out")]
    SubscriptionNotLoggedOut(String),
    #[error("the login terminal failed: {0}")]
    LoginTerminal(String),
    #[error("this node has no peer endpoint")]
    NoPeerEndpoint,
    #[error("the networks of this computer could not be read: {0}")]
    NetworksUnreadable(std::io::Error),
    #[error("the peer link failed: {0}")]
    PeerLink(#[from] PeerError),
    #[error("device {0} has published no trusted peer address")]
    UntrustedPeerAddress(String),
    #[error("the peer is not a trusted client of this run's workspace")]
    UntrustedPeer,
    #[error("this runner could not check who asks, so try again in a moment")]
    PeerNotChecked,
    #[error("the peer closed the live link before asking for anything")]
    LinkClosedBeforeRequest,
    #[error("the peer asked for nothing on the live link in time")]
    LinkRequestTimedOut,
    #[error("no runner is working on this run right now")]
    NoActiveRunner,
    #[error("the runner refused the live link: {0}")]
    LinkRefused(String),
    #[error("the live link message could not be read: {0}")]
    MalformedLinkMessage(String),
    #[error("the runner did not answer the live link in time")]
    LinkTimedOut,
    #[error("the peer is not a trusted client of this project's workspace")]
    UntrustedFileReader,
    #[error("the repository {0} is not part of the project")]
    RepositoryOutsideProject(String),
    #[error("the project already has {0}")]
    RepositoryListed(String),
    #[error("the runner could not read the repository: {0}")]
    RepositoryRead(String),
    #[error("{0} is a hidden file, so it is not shown")]
    HiddenFile(String),
    #[error("this computer has no home folder")]
    NoHomeFolder,
    #[error("the runner refused to show the files: {0}")]
    FilesRefused(String),
    #[error(
        "the device is not a trusted client of every workspace of this runner"
    )]
    UntrustedTerminalClient,
    #[error("that computer's settings let no other device open a terminal")]
    TerminalNotAllowed,
    #[error("the runner opened no terminal: {0}")]
    TerminalRefused(String),
    #[error("this runner already has {0} open terminals, so close one first")]
    TooManyTerminals(usize),
    #[error("the folder of this task no longer exists on the runner")]
    TaskFolderGone,
    #[error("the sandbox does not answer, so try again in a moment")]
    SilentSandbox,
    #[error(
        "a task in the sandbox opens a terminal only while its agent runs"
    )]
    TaskSandboxGone,
    #[error("the shell did not start: {0}")]
    ShellNotStarted(String),
    #[error("a terminal has 1 to 1000 columns and rows")]
    InvalidTerminalSize,
    #[error("the typed text is too long for one step")]
    TypedTextTooLong,
    #[error("the terminal is closed")]
    NoOpenTerminal,
    #[error("this device cannot host the app server")]
    HostingUnavailable,
    #[error("the app server cannot listen on port {port}: {problem}")]
    AppServerPortUnavailable { port: u16, problem: String },
    #[error("the app server on this device failed: {0}")]
    HostedServerFailed(String),
    #[error("the app server on this device failed: {0}")]
    HostedServerDamaged(String),
    #[error("the app server on this device failed: {0}")]
    HostedListenerFailed(std::io::Error),
    #[error("the saved {0} record is damaged")]
    DamagedRecord(&'static str),
    #[error("the app server on this device already has an account")]
    HostedServerHasAccount,
    #[error("the local network service failed: {0}")]
    LocalNetwork(String),
    #[error("no app server accepted the code")]
    NoServerAcceptedCode,
    #[error("no app server found on this network, so paste the pairing link")]
    NoServerOnNetwork,
    #[error("the app server on this device could not be removed: {0}")]
    HostedServerNotRemoved(String),
    #[error("only a client device can keep a backup of the app server")]
    BackupNeedsClient,
    #[error("only a client device can host the app server")]
    HostingNeedsClient,
    #[error("only a client device can create the account")]
    AccountNeedsClient,
    #[error("this device already keeps the app server")]
    AlreadyKeepingServer,
    #[error("the app server keeps no backups")]
    ServerKeepsNoBackups,
    #[error("this device is the active app server")]
    ActiveServerCannotStop,
    #[error("this device keeps no app server")]
    NotKeepingServer,
    #[error("no old copy is waiting for an answer")]
    NoCopyWaiting,
    #[error("the active app server sent no copy of its state")]
    NoServerCopy,
    #[error("this device no longer keeps the app server")]
    RemovedFromServerGroup,
    #[error("the app server sent a malformed server group: {0}")]
    MalformedServerGroup(&'static str),
}
