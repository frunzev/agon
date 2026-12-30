#[cfg(feature = "runner")]
mod branch_names;
#[cfg(feature = "runner")]
mod cached_clones;
#[cfg(all(feature = "device", feature = "runner"))]
mod hidden_files;
mod repository_files;

#[cfg(feature = "runner")]
mod browser_pages;
#[cfg(feature = "device")]
mod file_commands;
#[cfg(feature = "device")]
mod file_connect;
#[cfg(feature = "device")]
mod file_holders;
#[cfg(all(feature = "device", feature = "runner"))]
mod file_host;
#[cfg(feature = "runner")]
mod file_previews;
#[cfg(all(feature = "device", feature = "runner"))]
mod file_readers;
#[cfg(all(feature = "device", feature = "runner"))]
mod own_copy_reading;
#[cfg(all(feature = "device", feature = "runner"))]
mod repository_copies;
#[cfg(feature = "device")]
mod repository_holders;
#[cfg(feature = "runner")]
mod repository_read_error;
#[cfg(feature = "runner")]
mod repository_reading;
#[cfg(feature = "device")]
mod repository_sources;
#[cfg(feature = "runner")]
mod task_worktree_files;
#[cfg(feature = "runner")]
mod tree_records;

#[cfg(feature = "runner")]
pub use browser_pages::{list_page_openings, open_in_browser};
#[cfg(feature = "device")]
pub use file_commands::{FILE_COMMAND_NAMES, handle_file_command};
#[cfg(all(feature = "device", feature = "runner"))]
pub use file_host::{authorize_file_reader, read_repository_copy};
#[cfg(feature = "runner")]
pub use file_previews::{
    MAXIMUM_IMAGE_PREVIEW_BYTES, MAXIMUM_TEXT_PREVIEW_BYTES,
    describe_file_preview,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use file_readers::{
    check_file_reader, check_reader_access, is_trusted_client,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use repository_copies::RepositoryCopies;
#[cfg(feature = "device")]
pub use repository_holders::{
    RepositoryHolder, find_repository_holders, order_file_sources,
};
#[cfg(feature = "runner")]
pub use repository_read_error::RepositoryReadError;
#[cfg(feature = "runner")]
pub use repository_reading::RepositoryReader;
#[cfg(feature = "device")]
pub use repository_sources::find_runner_device;

#[cfg(feature = "runner")]
pub use branch_names::{TASK_BRANCH_PREFIX, is_valid_branch_name};
#[cfg(feature = "runner")]
pub use cached_clones::{
    CLONE_ADDRESS_FILE_NAME, cached_clone_folder, decode_clone_folder_name,
    encode_clone_folder_name, list_cached_repositories, record_clone_address,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use hidden_files::HiddenFiles;
pub use repository_files::{
    FilePreview, RepositoryBranches, RepositoryEntry, RepositoryEntryKind,
    RepositoryFile, order_repository_entries,
};
