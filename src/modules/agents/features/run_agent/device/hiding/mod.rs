mod disguised_git_folders;
mod git_configuration_disguise;
mod protected_file_covers;
mod protected_file_expressions;
mod protected_files_hook;
mod protected_files_settings;
mod protected_path_expressions;

pub use disguised_git_folders::{disguise_git_folders, forget_disguises};
pub use git_configuration_disguise::disguise_configuration;
#[cfg(target_os = "linux")]
pub use protected_file_covers::find_covers_in_place;
pub use protected_file_covers::{
    PLACEHOLDER_FOLDER_NAME, container_home_directory, cover_protected_files,
};
pub use protected_files_hook::{REFUSAL_REASON, write_protected_files_hook};
pub use protected_files_settings::{
    HOOKED_TOOLS_MATCHER, SETTINGS_OPTION, add_protected_files_settings,
};
pub use protected_path_expressions::{
    describe_protected_paths, seatbelt_hides_all,
};
