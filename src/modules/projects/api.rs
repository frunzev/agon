mod features;
mod shared;

#[cfg(feature = "server")]
use crate::devices::SharedServer;
#[cfg(feature = "server")]
use crate::workspaces::require_read_keys;
#[cfg(feature = "server")]
use axum::Router;

#[cfg(feature = "device")]
pub use crate::projects::features::add_project::{
    FolderProblem, PROJECT_COMMAND_NAMES, handle_project_command,
};
pub use crate::projects::features::add_project::{
    GIT_CEILING_VARIABLE, name_git_ceiling,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::projects::features::browse_files::HiddenFiles;
#[cfg(feature = "runner")]
pub use crate::projects::features::browse_files::{
    CLONE_ADDRESS_FILE_NAME, TASK_BRANCH_PREFIX, cached_clone_folder,
    decode_clone_folder_name, encode_clone_folder_name, is_valid_branch_name,
    list_cached_repositories, record_clone_address,
};
#[cfg(feature = "device")]
pub use crate::projects::features::browse_files::{
    FILE_COMMAND_NAMES, RepositoryHolder, find_repository_holders,
    find_runner_device, handle_file_command, order_file_sources,
};
pub use crate::projects::features::browse_files::{
    FilePreview, PATH_SEPARATOR, RepositoryBranches, RepositoryEntry,
    RepositoryEntryKind, RepositoryFile, RepositoryPathProblem,
    normalize_file_path,
    normalize_folder_path as normalize_repository_folder_path,
    order_repository_entries, split_file_path,
};
#[cfg(feature = "runner")]
pub use crate::projects::features::browse_files::{
    MAXIMUM_IMAGE_PREVIEW_BYTES, MAXIMUM_TEXT_PREVIEW_BYTES,
    RepositoryReadError, RepositoryReader, describe_file_preview,
    list_page_openings, open_in_browser,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use crate::projects::features::browse_files::{
    RepositoryCopies, authorize_file_reader, check_file_reader,
    check_reader_access, is_trusted_client, read_repository_copy,
};
#[cfg(feature = "server")]
pub use crate::projects::features::hide_files::find_workspace_protected_files;
pub use crate::projects::features::hide_files::{
    FORBIDDEN_PATTERN_CHARACTERS, MAXIMUM_PATTERN_COUNT,
    MAXIMUM_PATTERN_LENGTH, ProtectedPatternProblem, validate_protected_files,
    validate_protected_pattern,
};
#[cfg(feature = "device")]
pub use crate::projects::features::hide_files::{
    PROTECTED_FILES_COMMAND_NAMES, handle_protected_files_command,
};
#[cfg(feature = "runner")]
pub use crate::projects::features::push_changes::{
    BRANCH_FETCH_LIMIT, BranchFetchProblem, BranchPusher, GitBranchPusher,
    NewerCommits, NewerCommitsProblem, PUSH_LIMIT, Publishing, PushDecision,
    PushProblem, ServerBranches, choose_push_guard,
    compose_newer_commits_section, decide_push, describe_automatic_push,
    describe_denied_push, describe_left_commits, describe_missed_commits,
    describe_push, describe_step_start, fetch_task_branch, finish_push,
    guard_push, learn_server_branches, list_unpushed_commits,
    merge_pushed_commits, note_in_log, publish_commits, read_server_branches,
    shorten_reason, take_newer_commits,
};
#[cfg(feature = "device")]
pub use crate::projects::features::review_requirements::{
    REQUIREMENT_REVIEW_COMMAND_NAMES, handle_requirement_review_command,
};
#[cfg(feature = "server")]
pub use crate::projects::shared::list_project_places;
pub use crate::projects::shared::{
    ANY_FOLDERS_SEGMENT, AddRepositoryRequest, AddressProblem, AgentAccess,
    HOME_MARKER, LocalFolder, LocalFolderProblem,
    MAXIMUM_REQUIREMENT_NAME_LENGTH, PROJECT, PROJECT_REPOSITORIES,
    PROJECT_REQUIREMENT_REVIEWS, PROJECTS, PatternPlace, Project,
    ProtectedPattern, RemoveRepositoryRequest, Repository,
    RequirementImportance, RequirementReview, RequirementReviewChoice,
    RequirementReviewProblem, SaveProjectRequest, SetProtectedFilesRequest,
    SetRequirementReviewRequest, WORKSPACE_PROTECTED_FILES,
    apply_requirement_review_choice, find_folder_device, is_local_address,
    is_protected_path, normalize_local_folder_path, parse_local_address,
    parse_repository_address, read_protected_pattern, render_local_address,
    validate_new_folder_name, validate_requirement_review_choice,
};
#[cfg(feature = "device")]
pub use crate::projects::shared::{
    find_project, open_project, open_projects, open_runner,
};

#[cfg(feature = "server")]
pub fn answer_requests(server: &SharedServer) -> Router<SharedServer> {
    let requests = features::add_project::answer_requests()
        .merge(features::review_requirements::answer_requests());
    require_read_keys(server, requests)
        .merge(features::hide_files::answer_requests())
}
