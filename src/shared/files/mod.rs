#[cfg(feature = "device")]
mod file_removal;
#[cfg(feature = "device")]
mod file_replacement;
#[cfg(feature = "runner")]
mod folder_removal;
#[cfg(feature = "server")]
mod private_files;
#[cfg(feature = "runner")]
mod safe_paths;

#[cfg(feature = "device")]
pub use file_removal::remove_file_if_present;
#[cfg(feature = "device")]
pub use file_replacement::{new_file_options, replace_file_atomically};
#[cfg(feature = "runner")]
pub use folder_removal::{
    is_real_folder, remove_empty_folder, remove_file, remove_folder,
};
#[cfg(feature = "server")]
pub use private_files::{replace_private_file, storage_error};
#[cfg(feature = "runner")]
pub use safe_paths::is_plain_absolute_path;
