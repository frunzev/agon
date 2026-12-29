use std::path::PathBuf;

use orchestration_node::node_configuration::{
    IdentityStoreChoice, LinkNetworkChoice, MachineIdentityChoice,
    NodeConfiguration, OtherDeviceDataChoice,
};
use orchestration_node::runner_settings::{RunnerChoice, RunnerOff};
use proptest::prelude::*;
use serde_json::{Map, Value, json};

use crate::support::runtime_configuration::THIS_COMPUTER;

pub const INVALID_CONFIGURATION_START: &str =
    "the node could not start: invalid configuration: ";
pub const OTHER_DEVICE_FIELD: &str = "other_device_data";
pub const KNOWN_FIELDS: [&str; 9] = [
    "data_directory",
    "identity_store",
    "runner",
    "link_network",
    "app_server_port",
    "server_takeover_seconds",
    "runner_claim_seconds",
    "machine_identity",
    OTHER_DEVICE_FIELD,
];
pub const REQUIRED_FIELDS: [&str; 2] = ["data_directory", "identity_store"];
const FOLDER_PATTERN: &str = "[a-z]{1,8}(/[a-z0-9 ._-]{1,8}){0,3}";
const KEY_PATTERN: &str = "\\PC{0,24}";

pub fn identity_store_strategy() -> impl Strategy<Value = IdentityStoreChoice>
{
    prop_oneof![
        Just(IdentityStoreChoice::Keychain),
        Just(IdentityStoreChoice::File),
        Just(IdentityStoreChoice::HardwareOrFile),
        KEY_PATTERN.prop_map(|key| IdentityStoreChoice::EncryptedFile { key }),
    ]
}

pub fn link_network_strategy() -> impl Strategy<Value = LinkNetworkChoice> {
    prop_oneof![
        Just(LinkNetworkChoice::EveryNetwork),
        Just(LinkNetworkChoice::ThisComputer),
    ]
}

fn machine_identity_strategy() -> impl Strategy<Value = MachineIdentityChoice>
{
    prop_oneof![
        Just(MachineIdentityChoice::ThisMachine),
        KEY_PATTERN.prop_map(MachineIdentityChoice::Named),
    ]
}

fn other_device_data_strategy() -> impl Strategy<Value = OtherDeviceDataChoice>
{
    prop_oneof![
        Just(OtherDeviceDataChoice::Refuse),
        Just(OtherDeviceDataChoice::SetAside),
    ]
}

type ConfigurationParts = (
    String,
    IdentityStoreChoice,
    bool,
    LinkNetworkChoice,
    u16,
    u64,
    u64,
    MachineIdentityChoice,
    OtherDeviceDataChoice,
);

fn build_configuration(parts: ConfigurationParts) -> NodeConfiguration {
    let (
        folder,
        identity_store,
        is_runner_off,
        link_network,
        port,
        takeover_seconds,
        claim_seconds,
        machine_identity,
        other_device_data,
    ) = parts;
    let runner = is_runner_off.then_some(RunnerChoice::Off(RunnerOff::Off));
    NodeConfiguration {
        data_directory: PathBuf::from(folder),
        identity_store,
        runner,
        link_network,
        app_server_port: port,
        server_takeover_seconds: takeover_seconds,
        runner_claim_seconds: claim_seconds,
        machine_identity,
        other_device_data,
    }
}

pub fn configuration_strategy() -> impl Strategy<Value = NodeConfiguration> {
    (
        FOLDER_PATTERN,
        identity_store_strategy(),
        any::<bool>(),
        link_network_strategy(),
        any::<u16>(),
        any::<u64>(),
        any::<u64>(),
        machine_identity_strategy(),
        other_device_data_strategy(),
    )
        .prop_map(build_configuration)
}

fn write_identity_store(identity_store: &IdentityStoreChoice) -> Value {
    match identity_store {
        IdentityStoreChoice::Keychain => json!("keychain"),
        IdentityStoreChoice::File => json!("file"),
        IdentityStoreChoice::HardwareOrFile => json!("hardware_or_file"),
        IdentityStoreChoice::EncryptedFile { key } => {
            json!({ "encrypted_file": { "key": key } })
        }
    }
}

fn write_machine_identity(identity: &MachineIdentityChoice) -> Value {
    match identity {
        MachineIdentityChoice::ThisMachine => json!("this_machine"),
        MachineIdentityChoice::Named(name) => json!({ "named": name }),
    }
}

fn write_link_network(link_network: LinkNetworkChoice) -> Value {
    match link_network {
        LinkNetworkChoice::EveryNetwork => json!("every_network"),
        LinkNetworkChoice::ThisComputer => json!(THIS_COMPUTER),
    }
}

fn write_other_device_data(choice: OtherDeviceDataChoice) -> Value {
    match choice {
        OtherDeviceDataChoice::Refuse => json!("refuse"),
        OtherDeviceDataChoice::SetAside => json!("set_aside"),
    }
}

pub fn write_configuration(
    configuration: &NodeConfiguration,
) -> Map<String, Value> {
    let mut fields = Map::new();
    fields.insert(
        "data_directory".to_owned(),
        json!(configuration.data_directory),
    );
    fields.insert(
        "identity_store".to_owned(),
        write_identity_store(&configuration.identity_store),
    );
    if configuration.runner.is_some() {
        fields.insert("runner".to_owned(), json!("off"));
    }
    fields.insert(
        "link_network".to_owned(),
        write_link_network(configuration.link_network),
    );
    fields.insert(
        "app_server_port".to_owned(),
        json!(configuration.app_server_port),
    );
    fields.insert(
        "server_takeover_seconds".to_owned(),
        json!(configuration.server_takeover_seconds),
    );
    fields.insert(
        "runner_claim_seconds".to_owned(),
        json!(configuration.runner_claim_seconds),
    );
    fields.insert(
        "machine_identity".to_owned(),
        write_machine_identity(&configuration.machine_identity),
    );
    fields.insert(
        OTHER_DEVICE_FIELD.to_owned(),
        write_other_device_data(configuration.other_device_data),
    );
    fields
}

pub fn parse_fields(
    fields: Map<String, Value>,
) -> Result<NodeConfiguration, String> {
    let configuration_json = Value::Object(fields).to_string();
    NodeConfiguration::from_json(&configuration_json)
        .map_err(|problem| problem.to_string())
}
