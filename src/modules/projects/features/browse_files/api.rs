mod rules;

mod device;

#[cfg(feature = "device")]
pub use device::{
    FILE_COMMAND_NAMES, RepositoryHolder, find_repository_holders,
    find_runner_device, handle_file_command, order_file_sources,
};
#[cfg(feature = "runner")]
pub use device::{
    MAXIMUM_IMAGE_PREVIEW_BYTES, MAXIMUM_TEXT_PREVIEW_BYTES,
    RepositoryReadError, RepositoryReader, describe_file_preview,
    list_page_openings, open_in_browser,
};
#[cfg(all(feature = "device", feature = "runner"))]
pub use device::{
    RepositoryCopies, authorize_file_reader, check_file_reader,
    check_reader_access, is_trusted_client, read_repository_copy,
};

#[cfg(all(feature = "device", feature = "runner"))]
pub use device::HiddenFiles;
#[cfg(feature = "runner")]
pub use device::{
    CLONE_ADDRESS_FILE_NAME, TASK_BRANCH_PREFIX, cached_clone_folder,
    decode_clone_folder_name, encode_clone_folder_name, is_valid_branch_name,
    list_cached_repositories, record_clone_address,
};
pub use device::{
    FilePreview, RepositoryBranches, RepositoryEntry, RepositoryEntryKind,
    RepositoryFile, order_repository_entries,
};
pub use rules::{
    PATH_SEPARATOR, RepositoryPathProblem, normalize_file_path,
    normalize_folder_path, split_file_path,
};
