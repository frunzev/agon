mod device;
mod local_folders;
mod project;
mod project_requests;
mod protected_paths;
mod repository_address;
mod requirement_reviews;
mod routes;
#[cfg(feature = "server")]
mod server;
mod wildcard_matching;

#[cfg(feature = "device")]
pub use device::{
    find_project, find_stored_repository, open_project, open_projects,
    open_review, open_runner, seal_project, seal_repository,
    seal_review_choice,
};
pub use local_folders::{
    LocalFolder, LocalFolderProblem, find_folder_device, is_local_address,
    normalize_folder_path as normalize_local_folder_path, parse_local_address,
    render_local_address, validate_new_folder_name,
};
pub use project::{AgentAccess, Project, Repository};
pub use project_requests::{
    AddRepositoryRequest, RemoveRepositoryRequest, SaveProjectRequest,
    SetProtectedFilesRequest, SetRequirementReviewRequest,
};
pub use protected_paths::{
    ANY_FOLDERS_SEGMENT, HOME_MARKER, PatternPlace, ProtectedPattern,
    is_protected_path, read_protected_pattern,
};
pub use repository_address::{AddressProblem, parse_repository_address};
pub use requirement_reviews::{
    MAXIMUM_REQUIREMENT_NAME_LENGTH, RequirementImportance, RequirementReview,
    RequirementReviewChoice, RequirementReviewProblem,
    apply_requirement_review_choice, validate_requirement_review_choice,
};
pub use routes::{
    PROJECT, PROJECT_REPOSITORIES, PROJECT_REQUIREMENT_REVIEWS, PROJECTS,
    WORKSPACE_PROTECTED_FILES,
};
#[cfg(feature = "server")]
pub use server::list_project_places;

pub use protected_paths::{PARENT_FOLDER_SEGMENT, is_same_protected_pattern};
