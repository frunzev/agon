use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

use thiserror::Error;

pub const AGENTS_FILE_NAME: &str = "AGENTS.md";

const LINE_BREAK: &str = "\n";
const BLANK_LINE: &str = "\n\n";
const NO_SEPARATOR: &str = "";

#[derive(Debug, Error)]
pub enum AgentsFileError {
    #[error("{0:?} is not a plain file, so the rules were not written")]
    NotPlainFile(PathBuf),
    #[error("could not read or write {path:?}: {source}")]
    Access {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
}

#[must_use]
pub fn merge_agents_markdown(
    project_markdown: &str,
    rules_markdown: &str,
) -> String {
    if project_markdown.ends_with(rules_markdown) {
        return project_markdown.to_string();
    }
    let separator = separator_after(project_markdown);
    format!("{project_markdown}{separator}{rules_markdown}")
}

pub fn write_agents_file(
    worktree: &Path,
    rules_markdown: &str,
) -> Result<(), AgentsFileError> {
    if rules_markdown.is_empty() {
        return Ok(());
    }

    let path = worktree.join(AGENTS_FILE_NAME);
    let mut agents_file = open_plain_file(&path)?;
    add_rules(&mut agents_file, rules_markdown)
        .map_err(|source| access_error(&path, source))
}

fn add_rules(agents_file: &mut File, rules_markdown: &str) -> io::Result<()> {
    let mut project_markdown = String::new();
    agents_file.read_to_string(&mut project_markdown)?;

    let merged = merge_agents_markdown(&project_markdown, rules_markdown);
    let added_markdown = &merged[project_markdown.len()..];
    agents_file.write_all(added_markdown.as_bytes())
}

fn separator_after(project_markdown: &str) -> &'static str {
    let has_blank_line_ending = project_markdown.ends_with(BLANK_LINE);
    if project_markdown.is_empty() || has_blank_line_ending {
        return NO_SEPARATOR;
    }
    if project_markdown.ends_with(LINE_BREAK) {
        return LINE_BREAK;
    }
    BLANK_LINE
}

fn open_plain_file(path: &Path) -> Result<File, AgentsFileError> {
    let seen = match fs::symlink_metadata(path) {
        Ok(seen) => seen,
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => {
            return File::create_new(path)
                .map_err(|source| access_error(path, source));
        }
        Err(problem) => return Err(access_error(path, problem)),
    };
    if !seen.is_file() {
        return Err(AgentsFileError::NotPlainFile(path.to_path_buf()));
    }

    let opened_file = File::options()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|source| access_error(path, source))?;
    let opened = opened_file
        .metadata()
        .map_err(|source| access_error(path, source))?;
    let is_seen_file =
        (seen.dev(), seen.ino()) == (opened.dev(), opened.ino());
    is_seen_file
        .then_some(opened_file)
        .ok_or_else(|| AgentsFileError::NotPlainFile(path.to_path_buf()))
}

fn access_error(path: &Path, source: io::Error) -> AgentsFileError {
    AgentsFileError::Access {
        path: path.to_path_buf(),
        source,
    }
}
