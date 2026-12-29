use std::env;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::time::Duration;

use orchestration_node::shell_search_path::complete_search_path;
use proptest::prelude::*;
use tempfile::{TempDir, tempdir};

const SHELL_CASES: u32 = 24;
const BARE_SEARCH_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";
const STAND_IN_SHELL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/shell_bin/stand_in_shell"
);
const LONGEST_START: Duration = Duration::from_secs(30);
const SHORT_WAIT: Duration = Duration::from_millis(200);

#[derive(Debug)]
struct StandInShell {
    folder: TempDir,
}

impl StandInShell {
    fn install(
        noise: &str,
        search_path: &str,
        farewell: &str,
    ) -> io::Result<Self> {
        let folder = tempdir()?;
        fs::write(folder.path().join("noise"), noise)?;
        fs::write(folder.path().join("search_path"), search_path)?;
        fs::write(folder.path().join("farewell"), farewell)?;
        symlink(STAND_IN_SHELL, folder.path().join("shell"))?;
        Ok(Self { folder })
    }

    fn complete(
        &self,
        current: &OsStr,
        longest_start: Duration,
    ) -> Option<OsString> {
        let shell = self.folder.path().join("shell");
        complete_search_path(shell.to_str()?, current, longest_start)
    }
}

fn any_folder() -> impl Strategy<Value = String> {
    prop_oneof![
        3 => "/[a-z]{1,8}(/[a-z .-]{1,8}){0,2}",
        1 => "(usr/|opt/|\\./)?[a-z.]{0,6}",
        1 => prop::sample::select(vec!["/usr/bin", "/bin", "/sbin"])
            .prop_map(str::to_owned),
    ]
}

fn any_noise() -> impl Strategy<Value = String> {
    "([a-zA-Z0-9/:=$ ]{0,20}\n){0,4}[a-zA-Z0-9/:=$ ]{0,20}"
}

fn keep_first_absolute(folders: &[String]) -> Vec<PathBuf> {
    let mut kept = Vec::new();
    let bare_folders = env::split_paths(BARE_SEARCH_PATH);
    for folder in folders.iter().map(PathBuf::from).chain(bare_folders) {
        if folder.is_absolute() && !kept.contains(&folder) {
            kept.push(folder);
        }
    }
    kept
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SHELL_CASES))]

    #[test]
    fn test_complete_search_path_property_the_folders_of_the_shell_come_first(
        folders in prop::collection::vec(any_folder(), 1..8),
        noise in any_noise(),
        farewell in any_noise(),
    ) {
        let search_path = folders.join(":");
        let shell = StandInShell::install(&noise, &search_path, &farewell)?;

        let completed =
            shell.complete(OsStr::new(BARE_SEARCH_PATH), LONGEST_START);

        let completed = completed.unwrap_or_default();
        let found = Vec::from_iter(env::split_paths(&completed));
        prop_assert_eq!(found, keep_first_absolute(&folders));
    }

    #[test]
    fn test_complete_search_path_property_a_chosen_path_stays(
        folders in prop::collection::vec(any_folder(), 0..8),
    ) {
        let current = folders.join(":");
        prop_assume!(current != BARE_SEARCH_PATH);
        let shell = StandInShell::install("", "/made/up", "")?;

        let completed = shell.complete(OsStr::new(&current), LONGEST_START);

        prop_assert_eq!(completed, None);
    }

    #[test]
    fn test_complete_search_path_property_a_missing_shell_changes_nothing(
        name in "[a-z]{1,12}",
    ) {
        let folder = tempdir()?;
        let shell = folder.path().join(name);
        let shell = shell.to_string_lossy();

        let completed = complete_search_path(
            &shell,
            OsStr::new(BARE_SEARCH_PATH),
            LONGEST_START,
        );

        prop_assert_eq!(completed, None);
    }
}

#[test]
fn test_complete_search_path_gives_up_on_a_shell_that_hangs() -> io::Result<()>
{
    let shell = StandInShell::install("", "/made/up", "")?;
    fs::write(shell.folder.path().join("hangs"), "")?;

    let completed = shell.complete(OsStr::new(BARE_SEARCH_PATH), SHORT_WAIT);

    assert_eq!(completed, None);
    Ok(())
}
