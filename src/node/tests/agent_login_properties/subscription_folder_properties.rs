use std::fs;
use std::path::{Path, PathBuf};

use orchestration_core::runner_agents::AgentLoginState;
use orchestration_core::workflow::AgentKind;
use orchestration_node::agent_login::read_login_state;
use orchestration_node::node_error::NodeError;
use proptest::collection::btree_set;
use proptest::prelude::*;
use proptest::sample::{Index, select};

use crate::agent_login_properties::made_up_folders::{AGENTS, MadeUpFolders};
use crate::support::test_device::fail;

const FOREIGN_NAME: &str = "codex-notes";
const GEMINI_FOLDER: &str = ".gemini";
const LOGIN_FILE: &str = "oauth_creds.json";
#[cfg(unix)]
const READ_ONLY: u32 = 0o500;
#[cfg(unix)]
const WRITABLE: u32 = 0o700;

fn locate_gemini_login(folder: &Path) -> PathBuf {
    folder.join(GEMINI_FOLDER).join(LOGIN_FILE)
}

pub(super) fn write_gemini_login(folder: &Path) -> Result<(), TestCaseError> {
    fs::create_dir_all(folder.join(GEMINI_FOLDER)).map_err(fail)?;
    fs::write(locate_gemini_login(folder), "").map_err(fail)
}

proptest! {
    #[test]
    fn test_list_property_names_exactly_the_finished_ones(
        agent in select(AGENTS.to_vec()),
        numbers in btree_set(2_u32..200, 0..6),
    ) {
        let made_up = MadeUpFolders::new()?;
        prop_assert!(made_up.list()?.is_empty());

        for number in &numbers {
            let subscription = made_up.finish_login(agent, *number)?;
            made_up.start_login(agent, *number)?;
            let folder = made_up.locate(subscription);
            let foreign_folder = folder.with_file_name(FOREIGN_NAME);
            fs::create_dir_all(foreign_folder).map_err(fail)?;
        }

        let mut listed = Vec::new();
        for subscription in made_up.list()? {
            prop_assert_eq!(subscription.agent, agent);
            listed.push(u32::from(subscription.number));
        }
        listed.sort_unstable();
        let expected: Vec<u32> = numbers.into_iter().collect();
        prop_assert_eq!(listed, expected);
    }

    #[test]
    fn test_create_property_an_unfinished_login_is_not_listed(
        agent in select(AGENTS.to_vec()),
        numbers in btree_set(2_u32..200, 1..6),
        attempts in 1..4,
    ) {
        let made_up = MadeUpFolders::new()?;

        for number in numbers {
            for _ in 0..attempts {
                made_up.start_login(agent, number)?;
            }
        }

        prop_assert!(made_up.list()?.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn test_create_property_only_the_owner_may_open_the_folder(
        agent in select(AGENTS.to_vec()),
        number in 2_u32..200,
    ) {
        use std::os::unix::fs::PermissionsExt;

        let made_up = MadeUpFolders::new()?;

        let subscription = made_up.start_login(agent, number)?;

        let folder = made_up.locate(subscription);
        let metadata = fs::metadata(folder).map_err(fail)?;
        prop_assert_eq!(metadata.permissions().mode() & 0o077, 0);
    }

    #[test]
    fn test_remove_property_takes_one_folder_and_keeps_the_others(
        numbers in btree_set(2_u32..200, 1..6),
        position in any::<Index>(),
    ) {
        let made_up = MadeUpFolders::new()?;
        let mut added = Vec::new();
        for number in numbers {
            let subscription =
                made_up.finish_login(AgentKind::GeminiCli, number)?;
            write_gemini_login(&made_up.locate(subscription))?;
            added.push(subscription);
        }
        let removed = added.remove(position.index(added.len()));

        made_up.folders.remove(removed).map_err(fail)?;

        prop_assert!(!made_up.locate(removed).exists());
        for kept in added {
            let login = locate_gemini_login(&made_up.locate(kept));
            prop_assert!(login.is_file());
        }
        let again = made_up.folders.remove(removed);
        let is_not_found = matches!(again, Err(NodeError::NotFound { .. }));
        prop_assert!(is_not_found);
    }

    #[test]
    fn test_discard_unfinished_login_property_keeps_every_finished_one(
        finished in btree_set(2_u32..200, 0..6),
        unfinished in btree_set(200_u32..400, 0..6),
    ) {
        let made_up = MadeUpFolders::new()?;
        let mut kept = Vec::new();
        for number in finished {
            kept.push(made_up.finish_login(AgentKind::GeminiCli, number)?);
            made_up.start_login(AgentKind::GeminiCli, number)?;
        }
        let mut discarded = Vec::new();
        for number in unfinished {
            discarded.push(made_up.start_login(AgentKind::GeminiCli, number)?);
        }

        for subscription in kept.iter().chain(&discarded) {
            made_up
                .folders
                .discard_unfinished_login(*subscription)
                .map_err(fail)?;
        }

        for subscription in &kept {
            prop_assert!(made_up.locate(*subscription).is_dir());
        }
        for subscription in &discarded {
            prop_assert!(!made_up.locate(*subscription).exists());
        }
        prop_assert_eq!(made_up.list()?.len(), kept.len());
    }

    #[cfg(unix)]
    #[test]
    fn test_discard_unfinished_login_property_a_failed_removal_stays_hidden(
        number in 2_u32..200,
        locked_name in "[a-z]{1,8}",
    ) {
        use std::fs::Permissions;
        use std::os::unix::fs::PermissionsExt;

        let made_up = MadeUpFolders::new()?;
        let subscription = made_up.start_login(AgentKind::GeminiCli, number)?;
        let locked_folder = made_up.locate(subscription).join(locked_name);
        fs::create_dir(&locked_folder).map_err(fail)?;
        fs::write(locked_folder.join(LOGIN_FILE), "").map_err(fail)?;
        fs::set_permissions(&locked_folder, Permissions::from_mode(READ_ONLY))
            .map_err(fail)?;

        let discarded = made_up.folders.discard_unfinished_login(subscription);
        let listed_meanwhile = made_up.list()?;
        fs::set_permissions(&locked_folder, Permissions::from_mode(WRITABLE))
            .map_err(fail)?;
        made_up
            .folders
            .discard_unfinished_login(subscription)
            .map_err(fail)?;

        prop_assert!(discarded.is_err());
        prop_assert!(listed_meanwhile.is_empty());
        prop_assert!(!made_up.locate(subscription).exists());
    }

    #[test]
    fn test_read_login_state_property_reads_only_the_own_gemini_login(
        number in 2_u32..200,
        has_login in any::<bool>(),
    ) {
        let agent = AgentKind::GeminiCli;
        let made_up = MadeUpFolders::new()?;
        let subscription = made_up.start_login(agent, number)?;
        if has_login {
            write_gemini_login(&made_up.locate(subscription))?;
        }

        let environment = made_up.folders.build_environment(subscription);
        let state = read_login_state(agent, &environment);

        let expected = if has_login {
            AgentLoginState::LoggedIn
        } else {
            AgentLoginState::NotLoggedIn
        };
        let is_installed = state != AgentLoginState::NotInstalled;
        prop_assert!(!is_installed || state == expected);
    }
}
