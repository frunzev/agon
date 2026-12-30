#[cfg(feature = "device")]
mod project_lookup;
#[cfg(feature = "device")]
mod project_routes;
#[cfg(feature = "device")]
mod sealed_projects;

#[cfg(feature = "device")]
pub use project_lookup::find_project;
#[cfg(feature = "device")]
pub use sealed_projects::{
    find_stored_repository, open_project, open_projects, open_review,
    open_runner, seal_project, seal_repository, seal_review_choice,
};
