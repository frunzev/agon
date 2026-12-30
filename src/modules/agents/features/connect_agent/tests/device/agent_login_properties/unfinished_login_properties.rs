use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use proptest::collection::btree_set;
use proptest::prelude::*;
use proptest::sample::select;

use crate::connect_agent::device::agent_login_properties::extra_login_steps::{
    CODEX, NUMBERS, ask_for_extra_login, finish_extra_login,
    list_extra_numbers, list_kept_names, locate_subscriptions,
    remove_extra_login, start_extra_login,
};
use crate::connect_agent::device::agent_login_properties::login_desk_properties::OPEN_LOGIN_PROBLEM;
use crate::support::agent_login_properties::login_steps::{
    ENTER_KEY, FAILED_STATE, FINISHED_STATE, LOCAL_PLACE, LOGIN_CASES,
    any_login_code, start_login, start_nodes, start_nodes_without_claude,
    stop_login, type_keys,
};
use crate::support::login_runner::LoginRunner;
use crate::support::property_failure::fail;

const AGENTS: [&str; 3] = ["claude_code", CODEX, "gemini_cli"];
const CODEX_LOGIN_RECORD: &str = "codex-logged-in";
const LOGIN_FILE: &str = "auth.json";
const REMOVAL_CASES: u32 = 1;

fn locate_folder(nodes: &LoginRunner, number: u32) -> PathBuf {
    locate_subscriptions(nodes).join(format!("{CODEX}-{number}"))
}

fn locate_login_record(nodes: &LoginRunner, number: u32) -> PathBuf {
    locate_folder(nodes, number).join(CODEX_LOGIN_RECORD)
}

fn two_numbers() -> impl Strategy<Value = Vec<u32>> {
    btree_set(NUMBERS, 2)
        .prop_map(|numbers: BTreeSet<u32>| numbers.into_iter().collect())
        .prop_shuffle()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOGIN_CASES))]

    #[test]
    fn test_close_property_a_cancelled_first_login_leaves_nothing_behind(
        number in NUMBERS,
        attempts in 1..3,
    ) {
        let nodes = start_nodes()?;

        for _ in 0..attempts {
            start_extra_login(&nodes, number)?;
            prop_assert!(list_extra_numbers(&nodes)?.is_empty());
            stop_login(&nodes).map_err(fail)?;

            prop_assert!(!locate_folder(&nodes, number).exists());
            prop_assert!(list_extra_numbers(&nodes)?.is_empty());
        }
    }

    #[test]
    fn test_follow_property_a_failed_first_login_leaves_nothing_behind(
        number in NUMBERS,
    ) {
        let nodes = start_nodes()?;

        let ending = finish_extra_login(&nodes, number, "")?;

        prop_assert_eq!(&ending["state"], FAILED_STATE);
        prop_assert!(!locate_folder(&nodes, number).exists());
        prop_assert!(list_extra_numbers(&nodes)?.is_empty());
    }

    #[test]
    fn test_settle_subscription_property_a_failed_logout_hides_no_reason(
        number in NUMBERS,
    ) {
        let nodes = start_nodes()?;
        let failed = finish_extra_login(&nodes, number, "")?;

        start_extra_login(&nodes, number)?;
        fs::write(locate_login_record(&nodes, number), "").map_err(fail)?;
        type_keys(&nodes, ENTER_KEY).map_err(fail)?;
        let failed_twice = nodes.wait_for_login_end().map_err(fail)?;

        prop_assert_eq!(&failed_twice["state"], FAILED_STATE);
        prop_assert_eq!(&failed_twice["problem"], &failed["problem"]);
        prop_assert_eq!(list_kept_names(&nodes)?, Vec::<String>::new());
    }

    #[test]
    fn test_close_property_a_finished_login_outlives_a_cancelled_one(
        number in NUMBERS,
        code in any_login_code(),
    ) {
        let nodes = start_nodes()?;
        let ending = finish_extra_login(&nodes, number, &code)?;
        prop_assert_eq!(&ending["state"], FINISHED_STATE);
        prop_assert_eq!(
            list_extra_numbers(&nodes)?,
            vec![u64::from(number)]
        );

        start_extra_login(&nodes, number)?;
        stop_login(&nodes).map_err(fail)?;

        prop_assert!(locate_folder(&nodes, number).is_dir());
        prop_assert_eq!(
            list_extra_numbers(&nodes)?,
            vec![u64::from(number)]
        );
    }

    #[test]
    fn test_close_property_the_next_login_can_start_at_once(
        number in NUMBERS,
        logins in 2..4,
    ) {
        let nodes = start_nodes()?;

        for _ in 0..logins {
            start_extra_login(&nodes, number)?;
            stop_login(&nodes).map_err(fail)?;
        }

        start_login(&nodes, LOCAL_PLACE).map_err(fail)?;
        stop_login(&nodes).map_err(fail)?;
    }

    #[test]
    fn test_open_property_a_refused_login_leaves_no_folder(
        numbers in two_numbers(),
    ) {
        let nodes = start_nodes()?;
        let [running, refused] = [numbers[0], numbers[1]];
        start_extra_login(&nodes, running)?;

        let answers = [refused, running]
            .map(|number| ask_for_extra_login(&nodes, CODEX, number));

        prop_assert!(answers.iter().all(Result::is_err), "{:?}", answers);
        prop_assert!(!locate_folder(&nodes, refused).exists());
        prop_assert!(locate_folder(&nodes, running).is_dir());
        stop_login(&nodes).map_err(fail)?;
        prop_assert_eq!(list_kept_names(&nodes)?, Vec::<String>::new());
    }

    #[test]
    fn test_open_property_a_missing_program_leaves_no_folder(
        agent in select(AGENTS.to_vec()),
        number in NUMBERS,
    ) {
        let nodes = start_nodes_without_claude()?;

        let answer = ask_for_extra_login(&nodes, agent, number);

        prop_assert!(answer.is_err(), "{:?}", answer);
        prop_assert_eq!(list_kept_names(&nodes)?, Vec::<String>::new());
    }

    #[test]
    fn test_close_property_a_failed_logout_still_leaves_nothing_behind(
        number in NUMBERS,
    ) {
        let nodes = start_nodes()?;
        start_extra_login(&nodes, number)?;
        fs::write(locate_login_record(&nodes, number), "").map_err(fail)?;

        stop_login(&nodes).map_err(fail)?;

        prop_assert!(list_extra_numbers(&nodes)?.is_empty());
        prop_assert_eq!(list_kept_names(&nodes)?, Vec::<String>::new());
    }

    #[test]
    fn test_start_property_only_an_interrupted_login_is_gone(
        numbers in two_numbers(),
        code in any_login_code(),
    ) {
        let nodes = start_nodes()?;
        let [finished, interrupted] = [numbers[0], numbers[1]];
        finish_extra_login(&nodes, finished, &code)?;
        start_extra_login(&nodes, interrupted)?;
        let login_file = locate_folder(&nodes, interrupted).join(LOGIN_FILE);
        fs::write(login_file, &code).map_err(fail)?;

        let nodes = nodes.restart().map_err(fail)?;

        prop_assert!(!locate_folder(&nodes, interrupted).exists());
        prop_assert!(locate_login_record(&nodes, finished).is_file());
        prop_assert_eq!(
            list_extra_numbers(&nodes)?,
            vec![u64::from(finished)]
        );
    }

    #[test]
    fn test_start_property_a_login_that_worked_before_a_crash_is_kept(
        number in NUMBERS,
        login in any_login_code(),
    ) {
        let nodes = start_nodes()?;
        start_extra_login(&nodes, number)?;
        let login_record = locate_login_record(&nodes, number);
        fs::write(&login_record, &login).map_err(fail)?;

        let nodes = nodes.restart_after_crash().map_err(fail)?;

        let kept_login = fs::read_to_string(login_record).map_err(fail)?;
        prop_assert_eq!(kept_login, login);
        prop_assert_eq!(list_extra_numbers(&nodes)?, vec![u64::from(number)]);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(REMOVAL_CASES))]

    #[test]
    fn test_remove_subscription_property_an_open_login_refuses_it(
        numbers in two_numbers(),
        code in any_login_code(),
    ) {
        let nodes = start_nodes()?;
        let [finished, running] = [numbers[0], numbers[1]];
        finish_extra_login(&nodes, finished, &code)?;
        start_extra_login(&nodes, running)?;

        for number in [finished, running] {
            let removal = remove_extra_login(&nodes, number);
            prop_assert_eq!(removal, Err(OPEN_LOGIN_PROBLEM.to_owned()));
        }

        prop_assert!(locate_folder(&nodes, running).is_dir());
        stop_login(&nodes).map_err(fail)?;
        prop_assert!(locate_login_record(&nodes, finished).is_file());
    }
}
