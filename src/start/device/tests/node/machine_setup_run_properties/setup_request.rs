use std::fs;
use std::time::Duration;

use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::support::approver_pairing_properties::approver_desk::{
    ApproverDesk, count_words, open_desk_or_panic, read_approver_words,
    start_pairing,
};
use crate::support::runtime_configuration::configure_runtime_node;
use crate::support::test_device::{TestDevice, describe, read_text};
use crate::support::waiting::wait_for;

pub const NAME_PATTERN: &str = "[a-z]{3,8}-[a-z]{2,4}";
pub const ROLE_WORDS: [&str; 3] = ["Client", "Runner", "Client and runner"];
const CONFIGURATION_FILE_NAME: &str = "node-configuration.json";
const WORDS_LIMIT: Duration = Duration::from_secs(60);

#[derive(Clone, Debug)]
pub struct DrawnMachine {
    pub role_word: &'static str,
    pub device_name: String,
}

pub fn machine_strategy() -> impl Strategy<Value = DrawnMachine> {
    (prop::sample::select(ROLE_WORDS.to_vec()), NAME_PATTERN).prop_map(
        |(role_word, device_name)| DrawnMachine {
            role_word,
            device_name,
        },
    )
}

pub fn write_setup_arguments(
    data_directory: &TempDir,
    machine: &DrawnMachine,
    server_address: &str,
    code: &str,
) -> Result<Vec<String>, String> {
    let data_folder = data_directory.path();
    let mut configuration = configure_runtime_node(data_folder);
    configuration["identity_store"] = json!("hardware_or_file");
    let configuration_path = data_folder.join(CONFIGURATION_FILE_NAME);
    fs::write(&configuration_path, configuration.to_string())
        .map_err(describe)?;
    let configuration_text = configuration_path.display().to_string();
    let options = [
        ("--configuration", configuration_text.as_str()),
        ("--role", machine.role_word),
        ("--name", &machine.device_name),
        ("--code", code),
        ("--server-address", server_address),
    ];

    let mut arguments = Vec::new();
    for (flag, option_value) in options {
        arguments.push(flag.to_owned());
        arguments.push(option_value.to_owned());
    }
    Ok(arguments)
}

pub struct RequestedSetup {
    pub desk: ApproverDesk,
    pub session: Value,
    pub arguments: Vec<String>,
    _data_directory: TempDir,
}

pub fn request_setup(
    machine: &DrawnMachine,
) -> Result<RequestedSetup, String> {
    let desk = open_desk_or_panic();
    let data_directory = TempDir::new().map_err(describe)?;
    let session = start_pairing(&desk.approver)?;
    let display_code = read_text(&session, "/display_code")?;
    let arguments = write_setup_arguments(
        &data_directory,
        machine,
        &desk.server.address,
        &display_code,
    )?;
    Ok(RequestedSetup {
        desk,
        session,
        arguments,
        _data_directory: data_directory,
    })
}

pub fn wait_for_approver_words(
    desk: &ApproverDesk,
    code: &Value,
) -> Result<String, String> {
    wait_for_words_on(&desk.approver, code)
}

pub fn wait_for_words_on(
    approver: &TestDevice,
    code: &Value,
) -> Result<String, String> {
    let words = wait_for(WORDS_LIMIT, "the fingerprint words", || {
        let shown_words = read_approver_words(approver, code)?;
        let has_words = count_words(&shown_words) > 0;
        Ok(has_words.then_some(shown_words))
    })?;
    let mut word_list = Vec::new();
    for word in words.as_array().into_iter().flatten() {
        word_list.push(word.as_str().unwrap_or_default());
    }
    Ok(word_list.join(" "))
}
