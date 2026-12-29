#![cfg(not(any(feature = "runner", feature = "app-server")))]

#[path = "../node/support/error_description.rs"]
mod error_description;
#[path = "../node/support/json_text.rs"]
mod json_text;
#[path = "../node/support/property_failure.rs"]
mod property_failure;
#[path = "../node/support/runtime_replies.rs"]
mod runtime_replies;
#[path = "../node/support/server_opening.rs"]
mod server_opening;
#[path = "../node/support/test_server.rs"]
mod test_server;
#[path = "../node/support/thread_serving.rs"]
mod thread_serving;
#[path = "../node/support/words_confirmation.rs"]
mod words_confirmation;

mod featureless_node;
mod hosting_refusal_properties;
mod own_copy_properties;
mod runner_refusal_properties;
mod test_device;

#[path = "../work_command_featureless_properties/mod.rs"]
mod work_command_featureless_properties;
