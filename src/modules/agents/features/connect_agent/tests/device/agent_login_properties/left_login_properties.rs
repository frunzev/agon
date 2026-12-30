use std::fs;

use agon_modules::agents::AgentLoginState;
use proptest::collection::btree_set;
use proptest::prelude::*;
use proptest::sample::select;

use crate::connect_agent::device::agent_login_properties::made_up_folders::{
    AGENTS, MadeUpFolders,
};
use crate::support::property_failure::fail;

const FOREIGN_MARK_NAME: &str = "codex-notes.login-unfinished";
const LOGIN_FILE: &str = "login.json";
const LOGIN_PATTERN: &str = "[a-z]{1,20}";
const LOGIN_STATES: [AgentLoginState; 4] = [
    AgentLoginState::LoggedIn,
    AgentLoginState::NotLoggedIn,
    AgentLoginState::NotInstalled,
    AgentLoginState::Unknown,
];

proptest! {
    #[test]
    fn test_list_unfinished_property_names_exactly_the_unfinished_ones(
        agent in select(AGENTS.to_vec()),
        finished in btree_set(2_u32..200, 0..6),
        unfinished in btree_set(200_u32..400, 0..6),
    ) {
        let made_up = MadeUpFolders::new()?;
        for number in finished {
            let subscription = made_up.finish_login(agent, number)?;
            made_up.start_login(agent, number)?;
            let folder = made_up.locate(subscription);
            let foreign_mark = folder.with_file_name(FOREIGN_MARK_NAME);
            fs::write(foreign_mark, "").map_err(fail)?;
        }
        let mut started = Vec::new();
        for number in unfinished {
            started.push(made_up.start_login(agent, number)?.label());
        }

        let mut listed = Vec::new();
        for left in made_up.folders.list_unfinished().map_err(fail)? {
            listed.push(left.label());
        }

        listed.sort_unstable();
        started.sort_unstable();
        prop_assert_eq!(listed, started);
    }

    #[test]
    fn test_list_unfinished_property_a_blocked_folder_is_reported(
        blocking_text in LOGIN_PATTERN,
    ) {
        let made_up = MadeUpFolders::new()?;
        made_up.block_with(&blocking_text)?;

        prop_assert!(made_up.folders.list_unfinished().is_err());
        prop_assert!(made_up.folders.list().is_err());
    }

    #[test]
    fn test_settle_left_login_property_a_mark_without_a_folder_goes(
        agent in select(AGENTS.to_vec()),
        number in 2_u32..200,
    ) {
        let made_up = MadeUpFolders::new()?;
        let left = made_up.start_login(agent, number)?;
        fs::remove_dir(made_up.locate(left)).map_err(fail)?;

        made_up
            .folders
            .settle_left_login(left, AgentLoginState::NotLoggedIn)
            .map_err(fail)?;

        let unfinished = made_up.folders.list_unfinished().map_err(fail)?;
        prop_assert!(unfinished.is_empty());
    }

    #[test]
    fn test_settle_left_login_property_only_a_clear_no_removes_it(
        agent in select(AGENTS.to_vec()),
        number in 2_u32..200,
        state in select(LOGIN_STATES.to_vec()),
        login in LOGIN_PATTERN,
    ) {
        let made_up = MadeUpFolders::new()?;
        let left = made_up.start_login(agent, number)?;
        let login_file = made_up.locate(left).join(LOGIN_FILE);
        fs::write(&login_file, &login).map_err(fail)?;

        made_up.folders.settle_left_login(left, state).map_err(fail)?;

        let is_listed = !made_up.list()?.is_empty();
        prop_assert_eq!(is_listed, state == AgentLoginState::LoggedIn);
        let is_removed = !made_up.locate(left).exists();
        prop_assert_eq!(is_removed, state == AgentLoginState::NotLoggedIn);
        if !is_removed {
            let kept_login = fs::read_to_string(login_file).map_err(fail)?;
            prop_assert_eq!(kept_login, login);
        }
    }

    #[test]
    fn test_settle_left_login_property_a_finished_login_is_never_touched(
        agent in select(AGENTS.to_vec()),
        number in 2_u32..200,
        state in select(LOGIN_STATES.to_vec()),
        login in LOGIN_PATTERN,
    ) {
        let made_up = MadeUpFolders::new()?;
        let finished = made_up.finish_login(agent, number)?;
        let login_file = made_up.locate(finished).join(LOGIN_FILE);
        fs::write(&login_file, &login).map_err(fail)?;

        made_up
            .folders
            .settle_left_login(finished, state)
            .map_err(fail)?;

        prop_assert_eq!(made_up.list()?, vec![finished]);
        let kept_login = fs::read_to_string(login_file).map_err(fail)?;
        prop_assert_eq!(kept_login, login);
    }
}
