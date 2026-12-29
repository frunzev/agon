use std::collections::BTreeSet;
use std::env;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::thread;
use std::time::Duration;

use crate::reaper_safe_program::run_program;

const BARE_SEARCH_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";
const SHELL_VARIABLE: &str = "SHELL";
const FALLBACK_SHELL: &str = "/bin/zsh";
const SEARCH_PATH_VARIABLE: &str = "PATH";
const LONGEST_SHELL_START: Duration = Duration::from_secs(5);
const ANSWER_MARK: &str = "agon-search-path-follows";
const ASKING_SCRIPT: &str =
    "echo; echo agon-search-path-follows; /usr/bin/printenv PATH";
const ROOT_FOLDER: &str = "/";

#[must_use]
pub fn find_fuller_search_path() -> Option<OsString> {
    let shell =
        env::var(SHELL_VARIABLE).unwrap_or_else(|_| FALLBACK_SHELL.to_owned());
    let current = env::var_os(SEARCH_PATH_VARIABLE).unwrap_or_default();
    complete_search_path(&shell, &current, LONGEST_SHELL_START)
}

#[must_use]
pub fn complete_search_path(
    shell: &str,
    current: &OsStr,
    longest_start: Duration,
) -> Option<OsString> {
    if current != BARE_SEARCH_PATH {
        return None;
    }
    let shell_path = ask_shell(shell.to_owned(), longest_start)?;

    let mut seen_folders = BTreeSet::<PathBuf>::new();
    let folders = env::split_paths(&shell_path)
        .chain(env::split_paths(current))
        .filter(|folder| folder.is_absolute())
        .filter(|folder| seen_folders.insert(folder.clone()));
    env::join_paths(folders).ok()
}

fn ask_shell(shell: String, longest_start: Duration) -> Option<String> {
    let (answers, answer) = channel();
    thread::spawn(move || {
        let arguments =
            ["-i", "-l", "-c", ASKING_SCRIPT].map(ToOwned::to_owned);
        let home = env::home_dir().filter(|home| home.is_dir());
        let folder = home.unwrap_or_else(|| PathBuf::from(ROOT_FOLDER));
        let outcome = run_program(&shell, &arguments, &[], &folder);
        let _is_awaited = answers.send(outcome);
    });
    let outcome = answer.recv_timeout(longest_start).ok()?.ok()?;
    read_marked_answer(&outcome.output)
}

fn read_marked_answer(output: &str) -> Option<String> {
    let mut lines = output.lines().rev();
    let mut latest_line = lines.next()?;
    for line in lines {
        if line == ANSWER_MARK {
            return Some(latest_line.to_owned());
        }
        latest_line = line;
    }
    None
}
