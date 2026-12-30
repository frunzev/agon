use serde_json::Value;

pub use crate::support::bare_node::BareNode;
use crate::support::reply_success::read_success;
use crate::support::test_device::TestDevice;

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
