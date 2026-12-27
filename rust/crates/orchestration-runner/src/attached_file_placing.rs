use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use orchestration_core::attached_files::{
    ATTACHED_FILES_FOLDER, AttachedFile, describe_placed_file,
    read_attached_file,
};
use orchestration_hub::workspace_mounts::locate_task_folder_seen_by_agent;
use thiserror::Error;

use crate::run_context::RunContext;
use crate::runner_server::{RunnerServer, ServerError};
use crate::user_message_watch::NewUserMessages;

const LINE_BREAK: char = '\n';
const READING_PERMISSION: &str = "\nThe person sent you these files for this \
    message, so you may read them even though they lie outside the project.";

#[derive(Debug, Error)]
enum PlacingProblem {
    #[error(transparent)]
    Server(#[from] ServerError),
    #[error("it could not be saved: {0}")]
    Storage(#[from] io::Error),
    #[error("its folder leads out of the task")]
    FolderOutsideTask,
}

pub(crate) async fn place_files_of_messages<S: RunnerServer, P: Sync>(
    context: &RunContext<S, P>,
    messages: NewUserMessages,
) -> NewUserMessages {
    NewUserMessages {
        prompt: place_attached_files(context, &messages.prompt).await,
        ..messages
    }
}

pub(crate) async fn place_attached_files<S: RunnerServer, P: Sync>(
    context: &RunContext<S, P>,
    text: &str,
) -> String {
    let mut lines = Vec::new();
    let mut has_files = false;
    for line in text.split(LINE_BREAK) {
        let Some(file) = read_attached_file(line) else {
            lines.push(line.to_owned());
            continue;
        };
        has_files = true;
        let place = match place_file(context, &file).await {
            Ok(place) => place.display().to_string(),
            Err(problem) => format!("not available: {problem}"),
        };
        lines.push(describe_placed_file(&file.name, &place));
    }
    if has_files {
        lines.push(READING_PERMISSION.to_owned());
    }
    lines.join(&LINE_BREAK.to_string())
}

async fn place_file<S: RunnerServer, P: Sync>(
    context: &RunContext<S, P>,
    file: &AttachedFile,
) -> Result<PathBuf, PlacingProblem> {
    let mounts = &context.workspace.mounts;
    let folder = Path::new(ATTACHED_FILES_FOLDER).join(file.id.0.to_string());
    let stored_file = mounts.task_folder.join(&folder).join(&file.name);
    if stored_file.symlink_metadata().is_err() {
        let server = context.server.as_ref();
        let contents =
            server.read_attached_file(context.run_id, file.id).await?;
        store_file(&mounts.task_folder, &stored_file, &contents)?;
    }

    let seen_folder =
        locate_task_folder_seen_by_agent(context.sandbox.kind, mounts);
    Ok(seen_folder.join(folder).join(&file.name))
}

fn store_file(
    task_folder: &Path,
    stored_file: &Path,
    contents: &[u8],
) -> Result<(), PlacingProblem> {
    let folder = stored_file.parent().unwrap_or(task_folder);
    fs::create_dir_all(folder)?;
    let real_task_folder = task_folder.canonicalize()?;
    if !folder.canonicalize()?.starts_with(real_task_folder) {
        return Err(PlacingProblem::FolderOutsideTask);
    }
    File::create_new(stored_file)?.write_all(contents)?;
    Ok(())
}
