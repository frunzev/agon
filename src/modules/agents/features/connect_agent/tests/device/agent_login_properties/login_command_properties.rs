use proptest::prelude::*;
use serde_json::Value;

use crate::support::agent_login_properties::login_steps::{
    CLAUDE_LOGIN_FIELD, CONTAINER_PLACE, CREDENTIAL_KIND_FIELD,
    FINISHED_STATE, LOCAL_PLACE, LOGIN_CASES, any_login_code, any_place,
    finish_login, read_status_field, start_nodes,
};

const TOKEN_HEADING: &str = "Your OAuth token";
const LOGGED_IN_NAME: &str = "logged_in";
const NOT_LOGGED_IN_NAME: &str = "not_logged_in";
const WORD_SEPARATOR: char = ' ';

fn read_command(shown: &Value) -> String {
    shown["command"].as_str().unwrap_or_default().to_owned()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LOGIN_CASES))]

    #[test]
    fn test_choose_login_arguments_property_a_container_gets_a_token(
        code in any_login_code(),
    ) {
        let nodes = start_nodes()?;

        let ending = finish_login(&nodes, CONTAINER_PLACE, &code)?;

        prop_assert!(ending["lines"].to_string().contains(TOKEN_HEADING));
        let claude_login = read_status_field(&nodes, CLAUDE_LOGIN_FIELD)?;
        prop_assert_eq!(claude_login, NOT_LOGGED_IN_NAME);
    }

    #[test]
    fn test_choose_login_arguments_property_a_local_login_signs_in_here(
        code in any_login_code(),
    ) {
        let nodes = start_nodes()?;

        let ending = finish_login(&nodes, LOCAL_PLACE, &code)?;

        prop_assert!(!ending["lines"].to_string().contains(TOKEN_HEADING));
        let claude_login = read_status_field(&nodes, CLAUDE_LOGIN_FIELD)?;
        prop_assert_eq!(claude_login, LOGGED_IN_NAME);
        let credential = read_status_field(&nodes, CREDENTIAL_KIND_FIELD)?;
        prop_assert_eq!(credential, Value::Null);
    }

    #[test]
    fn test_describe_login_command_property_keeps_the_node_environment(
        place in any_place(),
        code in any_login_code(),
    ) {
        let nodes = start_nodes()?;

        let ending = finish_login(&nodes, place, &code)?;

        prop_assert_eq!(&ending["state"], FINISHED_STATE, "{}", ending);
    }

    #[test]
    fn test_describe_command_text_property_holds_no_typed_code(
        place in any_place(),
        code in any_login_code(),
    ) {
        let nodes = start_nodes()?;

        let ending = finish_login(&nodes, place, &code)?;

        let command = read_command(&ending);
        let words: Vec<&str> = command.split(WORD_SEPARATOR).collect();
        prop_assert!(!words.contains(&code.as_str()), "{command}");
    }
}
