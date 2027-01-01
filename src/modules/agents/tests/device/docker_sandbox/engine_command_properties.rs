use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use agon_modules::agents::{
    AgentInput, PRIVATE_PLACES, SandboxEngine, describe_exports,
    is_builder_sandbox, is_run_sandbox, list_sites, locate_engine_folder,
    name_builder_sandbox, name_run_sandbox, works_in_folder,
};
use agon_shared::processes::{CommandSpecification, run_to_its_end};
use proptest::collection::{btree_map, vec};
use proptest::prelude::*;
use tokio::runtime::Runtime;

use crate::support::property_failure::fail;

const SHELL_CASES: u32 = 12;
const CLEAN_START: [&str; 2] = ["/usr/bin/env", "-i"];
const PROGRAM: &str = "sbx";
const OWN_VARIABLES: [&str; 8] = [
    "HOME",
    "PATH",
    "TERM",
    "TZ",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_RUNTIME_DIR",
    "XDG_STATE_HOME",
];
const LONGEST_STATE_FOLDER: usize = 59;
const STATE_FOLDER_NAME: &str = "state";
const MACHINE: &str = "run.0.1";
const IMAGE: &str = "agents:1";

fn any_folder() -> impl Strategy<Value = PathBuf> {
    "(/[a-zA-Z0-9 ._-]{1,12}){1,8}".prop_map(PathBuf::from)
}

fn any_words() -> impl Strategy<Value = Vec<String>> {
    vec(any::<String>(), 1..6)
}

fn engine_in(folder: &Path) -> SandboxEngine {
    SandboxEngine {
        folder: folder.to_path_buf(),
        search_path: Some("/programs".to_owned()),
        image: IMAGE.to_owned(),
        login: None,
    }
}

fn split_variables(
    command: &CommandSpecification,
) -> (Vec<&String>, Vec<&String>) {
    let mut words = command.arguments.iter().skip(1);
    let variables = words
        .by_ref()
        .take_while(|word| word.as_str() != PROGRAM)
        .collect();
    (variables, words.collect())
}

proptest! {
    #[test]
    fn test_describe_command_property_only_own_variables_reach_the_program(
        folder in any_folder(),
        words in any_words(),
    ) {
        let command = engine_in(&folder).describe_command(&words);

        prop_assert_eq!(&command.program, CLEAN_START[0]);
        prop_assert_eq!(&command.arguments[0], CLEAN_START[1]);
        prop_assert!(command.environment.is_empty());
        let (variables, program_words) = split_variables(&command);
        let names: Vec<&str> = variables
            .iter()
            .filter_map(|variable| variable.split_once('='))
            .map(|(name, _value)| name)
            .collect();
        prop_assert_eq!(names, OWN_VARIABLES);
        prop_assert_eq!(program_words[0], "--no-input");
        prop_assert!(program_words[1..].iter().copied().eq(&words));
        prop_assert_eq!(command.working_directory, Some(folder));
    }

    #[test]
    fn test_locate_engine_folder_property_the_socket_path_always_fits(
        runner_data in any_folder(),
        home in "/Users/[a-z]{1,12}",
    ) {
        let home = PathBuf::from(home);

        let folder = locate_engine_folder(&runner_data, Some(&home));

        let state_folder = folder.join(STATE_FOLDER_NAME);
        let length = state_folder.as_os_str().len();
        prop_assert!(length <= LONGEST_STATE_FOLDER, "{}", length);
        let is_own = folder.starts_with(&runner_data);
        prop_assert!(is_own || folder.starts_with(&home));
        let again = locate_engine_folder(&runner_data, Some(&home));
        prop_assert_eq!(folder, again);
    }

    #[test]
    fn test_locate_engine_folder_property_two_runners_never_share_one(
        one in any_folder(),
        other in any_folder(),
    ) {
        prop_assume!(one != other);
        let home = Path::new("/Users/anna");

        let folder = locate_engine_folder(&one, Some(home));

        prop_assert_ne!(folder, locate_engine_folder(&other, Some(home)));
    }

    #[test]
    fn test_describe_creation_property_nothing_of_the_computer_is_given(
        folder in any_folder(),
    ) {
        let creation = engine_in(&folder).describe_creation(MACHINE);

        let (_variables, words) = split_variables(&creation);
        for word in &words {
            prop_assert!(!Path::new(word).is_absolute(), "{}", word);
        }
        for place in PRIVATE_PLACES {
            let is_denied = words
                .windows(2)
                .any(|pair| pair[0] == "--deny-network" && pair[1] == place);
            prop_assert!(is_denied, "{}", place);
        }
    }

    #[test]
    fn test_describe_opening_property_opens_only_encrypted_sites(
        hosts in vec("[a-z]{1,8}\\.(com|org)", 1..6),
    ) {
        let engine = engine_in(Path::new("/engine"));

        let opening = engine.describe_opening(MACHINE, &hosts);

        let sites = list_sites(&hosts);
        prop_assert_eq!(opening.arguments.last(), Some(&sites.join(",")));
        for (index, site) in sites.iter().enumerate() {
            let host = site.strip_suffix(":443").unwrap_or_default();
            prop_assert!(hosts.iter().any(|known| known == host));
            prop_assert!(!sites[..index].contains(site));
        }
        for host in &hosts {
            let site = format!("{host}:443");
            prop_assert!(sites.contains(&site));
        }
    }

    #[test]
    fn test_describe_agent_start_property_the_words_arrive_unchanged(
        words in any_words(),
        is_open in any::<bool>(),
        secret in "[A-Za-z0-9]{12,20}",
    ) {
        let input = if is_open { AgentInput::Open } else { AgentInput::Closed };
        let agent = CommandSpecification {
            program: "claude".to_owned(),
            arguments: words.clone(),
            environment: BTreeMap::from([("KEY".to_owned(), secret.clone())]),
            working_directory: Some(PathBuf::from("/home/anna/project")),
        };

        let start = engine_in(Path::new("/engine"))
            .describe_agent_start(MACHINE, input, &agent);

        let agent_words_start = start.arguments.len() - words.len();
        prop_assert_eq!(&start.arguments[agent_words_start..], &words);
        let own_words = &start.arguments[..agent_words_start];
        for word in own_words {
            prop_assert!(!word.contains(&secret));
            prop_assert!(!word.contains("/home/anna"));
        }
    }

    #[test]
    fn test_name_run_sandbox_property_only_its_own_task_finds_it(
        task in "[a-z0-9-]{1,20}",
        other_task in "[a-z0-9-]{1,20}",
        folder in any_folder(),
    ) {
        let task_folder = folder.join(&task);

        let name = name_run_sandbox(&task_folder);

        prop_assert!(is_run_sandbox(&name));
        prop_assert!(!is_builder_sandbox(&name));
        prop_assert!(works_in_folder(&name, &task_folder));
        let other_folder = folder.join(&other_task);
        let is_same_task = task == other_task;
        prop_assert_eq!(works_in_folder(&name, &other_folder), is_same_task);
        prop_assert_ne!(&name, &name_run_sandbox(&task_folder));
    }

    #[test]
    fn test_name_run_sandbox_property_the_name_never_tells_where_it_works(
        task in "[a-z0-9-]{1,20}",
        one_place in any_folder(),
        other_place in any_folder(),
    ) {
        let name = name_run_sandbox(&one_place.join(&task));

        prop_assert!(works_in_folder(&name, &other_place.join(&task)));
    }

    #[test]
    fn test_describe_exports_property_refuses_names_that_are_no_names(
        name in "\\PC{0,12}",
    ) {
        let environment = BTreeMap::from([(name.clone(), String::new())]);

        let exports = describe_exports(&environment);

        let is_name = name.chars().all(|letter| {
            letter == '_' || letter.is_ascii_alphanumeric()
        });
        let starts_well =
            name.chars().next().is_some_and(|first| !first.is_ascii_digit());
        prop_assert_eq!(exports.is_ok(), is_name && starts_well);
    }
}

#[test]
fn test_name_builder_sandbox_property_builders_are_never_runs() {
    let name = name_builder_sandbox();

    assert!(is_builder_sandbox(&name));
    assert!(!is_run_sandbox(&name));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SHELL_CASES))]

    #[test]
    fn test_describe_exports_property_a_shell_reads_the_same_values(
        environment in btree_map("AGON_[A-Z0-9_]{1,8}", "\\PC{0,24}", 1..4),
    ) {
        let exports = describe_exports(&environment).map_err(fail)?;
        let mut script = exports.to_string();
        for name in environment.keys() {
            script += "printf '%s\\n' \"$";
            script += name;
            script += "\"\n";
        }
        let shell = CommandSpecification {
            program: "/bin/sh".to_owned(),
            arguments: vec!["-c".to_owned(), script],
            environment: BTreeMap::new(),
            working_directory: None,
        };

        let runtime = Runtime::new().map_err(fail)?;
        let run = runtime.block_on(run_to_its_end(&shell)).map_err(fail)?;

        let values: Vec<String> = environment.into_values().collect();
        prop_assert_eq!(run.output, values.join("\n"));
    }
}
