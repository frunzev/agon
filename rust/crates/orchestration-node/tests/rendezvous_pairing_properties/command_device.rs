use orchestration_node::node_configuration::PeerRelayChoice;
use proptest::prop_oneof;
use proptest::strategy::{Just, Strategy};
use serde_json::Value;

pub use crate::support::bare_node::BareNode;
use crate::support::test_device::{TestDevice, read_success};

const LOCAL_RELAY_ADDRESS: &str = "http://127.0.0.1:9";

pub trait CommandDevice: Sync {
    fn run(&self, command: &Value) -> Result<Value, String>;
}

impl CommandDevice for BareNode {
    fn run(&self, command: &Value) -> Result<Value, String> {
        self.dispatch(command)
    }
}

impl CommandDevice for TestDevice {
    fn run(&self, command: &Value) -> Result<Value, String> {
        read_success(&self.send(command))
    }
}

pub fn crossing_relay_choices() -> impl Strategy<Value = PeerRelayChoice> {
    prop_oneof![
        Just(PeerRelayChoice::Default),
        Just(PeerRelayChoice::Custom(LOCAL_RELAY_ADDRESS.to_owned())),
    ]
}

pub fn every_relay_choice() -> impl Strategy<Value = PeerRelayChoice> {
    prop_oneof![Just(PeerRelayChoice::Disabled), crossing_relay_choices()]
}
