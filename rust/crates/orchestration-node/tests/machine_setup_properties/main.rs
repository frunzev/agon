use std::path::PathBuf;

use orchestration_core::device::DeviceRole;
use orchestration_node::machine_setup::setup_arguments::{
    SETUP_ROLES, SetupArgumentProblem, SetupArguments, describe_setup_role,
    parse_setup_arguments, parse_setup_role,
};
use proptest::prelude::*;

const ROLE_WORD_PATTERN: &str = "[A-Za-z]{1,10}";
const PATH_PATTERN: &str = "[a-z]{1,8}/[a-z]{1,8}\\.json";
const NAME_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";
const CODE_PATTERN: &str = "[A-Z0-9]{3}-[A-Z0-9]{3}";
const ADDRESS_PATTERN: &str = "http://[a-z]{3,8}:[0-9]{4}";
const ALLOWED_ROLE_WORDS: [&str; 3] = ["Client", "Runner", "Both"];
const REQUIRED_FLAGS: [&str; 4] =
    ["--configuration", "--role", "--name", "--code"];
const OPTION_POSITIONS: [usize; 5] = [0, 1, 2, 3, 4];

fn render_arguments(expected: &SetupArguments) -> Vec<(String, String)> {
    let mut options = vec![
        (
            "--configuration".to_owned(),
            expected.configuration_path.display().to_string(),
        ),
        (
            "--role".to_owned(),
            describe_setup_role(expected.role).to_owned(),
        ),
        ("--name".to_owned(), expected.device_name.clone()),
        ("--code".to_owned(), expected.code.clone()),
    ];
    if let Some(server_address) = &expected.server_address {
        options.push(("--server-address".to_owned(), server_address.clone()));
    }
    options
}

fn flatten(options: &[(String, String)]) -> Vec<String> {
    let mut arguments = Vec::new();
    for (flag, option_value) in options {
        arguments.push(flag.clone());
        arguments.push(option_value.clone());
    }
    arguments
}

fn setup_arguments() -> impl Strategy<Value = SetupArguments> {
    (
        PATH_PATTERN,
        prop::sample::select(SETUP_ROLES.to_vec()),
        NAME_PATTERN,
        CODE_PATTERN,
        prop::option::of(ADDRESS_PATTERN),
    )
        .prop_map(|(path, role, device_name, code, server_address)| {
            SetupArguments {
                configuration_path: PathBuf::from(path),
                role,
                device_name,
                code,
                server_address,
            }
        })
}

#[test]
fn every_role_word_names_its_role() {
    assert_eq!(parse_setup_role("Client"), Ok(DeviceRole::Client));
    assert_eq!(parse_setup_role("Runner"), Ok(DeviceRole::Runner));
    assert_eq!(parse_setup_role("Both"), Ok(DeviceRole::ClientAndRunner));
}

#[test]
fn an_unknown_role_names_the_allowed_ones() {
    let refusal = parse_setup_role("Server");
    let Err(problem) = refusal else {
        panic!("the role Server is refused: {refusal:?}");
    };
    assert_eq!(
        problem.to_string(),
        "the role Server is unknown: choose Client, Runner or Both"
    );
}

proptest! {
    #[test]
    fn test_describe_setup_role_property_round_trips_through_parsing(
        role in prop::sample::select(SETUP_ROLES.to_vec()),
    ) {
        prop_assert_eq!(parse_setup_role(describe_setup_role(role)), Ok(role));
    }

    #[test]
    fn test_parse_setup_role_property_refusal_names_every_allowed_role(
        role_word in ROLE_WORD_PATTERN.prop_filter("unknown", |word| {
            !ALLOWED_ROLE_WORDS.contains(&word.as_str())
        }),
    ) {
        let refusal = parse_setup_role(&role_word);
        prop_assert_eq!(
            &refusal,
            &Err(SetupArgumentProblem::UnknownRole(role_word.clone()))
        );
        let message = refusal.err().map(|problem| problem.to_string());
        let message = message.unwrap_or_default();
        prop_assert!(message.contains(&role_word));
        for allowed in ALLOWED_ROLE_WORDS {
            prop_assert!(message.contains(allowed));
        }
    }

    #[test]
    fn test_parse_setup_arguments_property_reads_options_in_any_order(
        expected in setup_arguments(),
        shuffled_order in Just(OPTION_POSITIONS.to_vec()).prop_shuffle(),
    ) {
        let options = render_arguments(&expected);
        let mut ordered = Vec::new();
        for position in shuffled_order {
            if let Some(option) = options.get(position) {
                ordered.push(option.clone());
            }
        }
        let parsed = parse_setup_arguments(&flatten(&ordered));
        prop_assert_eq!(parsed, Ok(expected));
    }

    #[test]
    fn test_parse_setup_arguments_property_refuses_a_missing_option(
        expected in setup_arguments(),
        left_out in 0..REQUIRED_FLAGS.len(),
    ) {
        let mut options = render_arguments(&expected);
        options.retain(|(flag, _)| flag != REQUIRED_FLAGS[left_out]);
        prop_assert_eq!(
            parse_setup_arguments(&flatten(&options)),
            Err(SetupArgumentProblem::MissingOption(REQUIRED_FLAGS[left_out]))
        );
    }

    #[test]
    fn test_parse_setup_arguments_property_refuses_a_repeated_option(
        expected in setup_arguments(),
        repeated in 0..REQUIRED_FLAGS.len(),
    ) {
        let mut options = render_arguments(&expected);
        let repeated_option = options[repeated].clone();
        options.push(repeated_option.clone());
        prop_assert_eq!(
            parse_setup_arguments(&flatten(&options)),
            Err(SetupArgumentProblem::RepeatedOption(repeated_option.0))
        );
    }

    #[test]
    fn test_parse_setup_arguments_property_refuses_an_unknown_option(
        expected in setup_arguments(),
        unknown_flag in "--[a-z]{3,8}".prop_filter("unknown", |flag| {
            !REQUIRED_FLAGS.contains(&flag.as_str())
                && flag != "--server-address"
        }),
    ) {
        let mut options = render_arguments(&expected);
        options.push((unknown_flag.clone(), "value".to_owned()));
        prop_assert_eq!(
            parse_setup_arguments(&flatten(&options)),
            Err(SetupArgumentProblem::UnknownOption(unknown_flag))
        );
    }

    #[test]
    fn test_parse_setup_arguments_property_refuses_a_flag_without_value(
        expected in setup_arguments(),
        last_flag in prop::sample::select(REQUIRED_FLAGS.to_vec()),
    ) {
        let mut arguments = flatten(&render_arguments(&expected));
        arguments.push(last_flag.to_owned());
        prop_assert_eq!(
            parse_setup_arguments(&arguments),
            Err(SetupArgumentProblem::MissingValue(last_flag.to_owned()))
        );
    }
}
