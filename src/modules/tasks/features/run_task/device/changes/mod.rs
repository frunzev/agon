mod change_staging;
mod checkout_settling;
mod file_change_recording;
mod file_opening;
mod file_versions;
mod patch_text;
mod saved_work_joining;
mod task_files;
mod uncommitted_changes;
mod unfinished_work;
mod unfinished_work_saving;
mod unfinished_work_taking;

pub(crate) use change_staging::copy_with_its_time;
pub use change_staging::{
    FileNames, list_nested_repositories, name_everything_except,
};
pub use checkout_settling::settle_new_checkouts;
pub use file_change_recording::{FilesOfCalls, attach_file_diffs};
pub use file_opening::{
    OPEN_FILE_TOOL, OPEN_PAGE_TOOL, OpenRequest, compose_open_request,
    open_requested_files, split_open_requests,
};
pub use patch_text::{read_patch_text, write_patch_text};
pub use saved_work_joining::join_saved_patch;
pub use task_files::TaskFiles;
pub use uncommitted_changes::{
    COMMITTER_EMAIL, COMMITTER_NAME, combine_change_commit_subjects,
    commit_uncommitted_changes, compose_change_commit_subject,
    describe_uncommitted_file, run_git_as_committer,
};
pub use unfinished_work::{
    UnfinishedWorkError, apply_repository_patch, name_file_beside_clone,
    read_repository_patch,
};
pub use unfinished_work_saving::keep_saving_unfinished_work;
pub use unfinished_work_taking::{
    KeptPatch, compose_saved_work_section, describe_kept_patch,
    find_assigned_runner, take_unfinished_work,
};
