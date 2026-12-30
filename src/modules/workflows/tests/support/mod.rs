#[path = "../../../../start/device/tests/support/answer_changing_server.rs"]
pub mod answer_changing_server;
#[path = "../../../../start/device/tests/support/bare_node.rs"]
pub mod bare_node;
#[path = "../../../../start/device/tests/support/changing_group.rs"]
pub mod changing_group;
#[path = "../../../../start/device/tests/support/client_pairing.rs"]
pub mod client_pairing;
#[path = "../../../../start/device/tests/support/command_builders.rs"]
pub mod command_builders;
#[path = "../../../../start/device/tests/support/entity_strategies.rs"]
pub mod entity_strategies;
#[path = "../../../../start/device/tests/support/error_description.rs"]
pub mod error_description;
#[path = "../../../../start/device/tests/support/folder_contents.rs"]
pub mod folder_contents;
#[path = "../../../../start/device/tests/support/free_port.rs"]
pub mod free_port;
#[path = "../../../../start/device/tests/support/git_origin.rs"]
pub mod git_origin;
#[path = "../../../../start/device/tests/support/host_process.rs"]
pub mod host_process;
#[path = "../../../../start/device/tests/support/join_finishing.rs"]
pub mod join_finishing;
#[path = "../../../../start/device/tests/support/json_text.rs"]
pub mod json_text;
#[path = "../../../../start/device/tests/support/kept_keys.rs"]
pub mod kept_keys;
#[path = "../../../../start/device/tests/support/link_points.rs"]
pub mod link_points;
#[path = "../../../../start/device/tests/support/live_link_exchange.rs"]
pub mod live_link_exchange;
#[path = "../../../../start/device/tests/support/local_app_server.rs"]
pub mod local_app_server;
#[path = "../../../../start/device/tests/support/pairing_steps.rs"]
pub mod pairing_steps;
#[path = "../../../../start/device/tests/support/property_failure.rs"]
pub mod property_failure;
#[path = "../../../../start/device/tests/support/reply_success.rs"]
pub mod reply_success;
#[path = "../../../../start/device/tests/support/response_rewriting.rs"]
pub mod response_rewriting;
#[path = "../../../../start/device/tests/support/runtime_configuration.rs"]
pub mod runtime_configuration;
#[path = "../../../../start/device/tests/support/runtime_replies.rs"]
pub mod runtime_replies;
#[path = "../../../../start/device/tests/support/saved_peer_secret.rs"]
pub mod saved_peer_secret;
#[path = "../../../../start/device/tests/support/server_opening.rs"]
pub mod server_opening;
#[path = "../../../../start/device/tests/support/shown_approvals.rs"]
pub mod shown_approvals;
#[path = "../../../../start/device/tests/support/shown_workflows.rs"]
pub mod shown_workflows;
#[path = "../../../../start/device/tests/support/tampering_server.rs"]
pub mod tampering_server;
#[path = "../../../../start/device/tests/support/test_device.rs"]
pub mod test_device;
#[path = "../../../../start/device/tests/support/test_server.rs"]
pub mod test_server;
#[path = "../../../../start/device/tests/support/thread_serving.rs"]
pub mod thread_serving;
#[path = "../../../../start/device/tests/support/unsigned_keys.rs"]
pub mod unsigned_keys;
#[path = "../../../../start/device/tests/support/waiting.rs"]
pub mod waiting;
#[path = "../../../../start/device/tests/support/words_confirmation.rs"]
pub mod words_confirmation;
#[path = "../../../../start/device/tests/support/workflow_step_builder.rs"]
pub mod workflow_step_builder;
#[path = "../../../../shared/tests/encryption"]
pub mod encryption {
    pub mod secret_strategies;
    pub mod signer_support;
}
#[path = "../../../../shared/tests/scope"]
pub mod scope {
    pub mod scope_strategies;
}
#[path = "../../../../start/device/tests/support/approver_pairing_properties"]
pub mod approver_pairing_properties {
    pub mod command_device;
}
#[path = "../../../../start/device/tests/support/business_rules"]
pub mod business_rules {
    pub mod branching_strategies;
    pub mod entity_strategies;
    pub mod routing_fixtures;
    pub mod run_fixtures;
    pub mod workflow_strategies;
}
#[path = "../../../../start/device/tests/support/command_handler_properties"]
pub mod command_handler_properties {
    pub mod handler_desk;
}
#[path = "../../../../start/device/tests/support/core_rules_properties"]
pub mod core_rules_properties {
    pub mod agent_choice_strategies;
}
#[path = "../../../../start/device/tests/support/node"]
pub mod node {
    pub mod content_sealing_properties;
}
#[path = "../../../../start/device/tests/support/process_survival/mod.rs"]
pub mod process_survival;
pub mod requirements;
#[path = "../../../../start/device/tests/support/sealing_properties"]
pub mod sealing_properties {
    pub mod sealing_samples;
}
#[path = "../../../../start/device/tests/support/server_properties"]
pub mod server_properties {
    pub mod branching_fixtures;
    pub mod claim_fixtures;
    pub mod deletion_fixtures;
    pub mod fixtures;
    pub mod follow_up_fixtures;
    pub mod helper_device;
    pub mod library_access_fixtures;
    pub mod library_attempts;
    pub mod library_fixtures;
    pub mod manual_clock;
    pub mod outsider_access_properties;
    pub mod pairing_fixtures;
    pub mod run_fixtures;
    pub mod run_requests;
    pub mod saved_state;
    pub mod signature_check_fixtures;
    pub mod test_client;
    pub mod test_requests;
    pub mod workflow_fixtures;
}
#[path = "../../../../start/device/tests/support/simulated_engine/mod.rs"]
pub mod simulated_engine;
#[path = "../../../../start/device/tests/support/tampered_answer_properties"]
pub mod tampered_answer_properties {
    pub mod tampered_desk;
}
#[path = "../../../../start/device/tests/support/work_command_properties"]
pub mod work_command_properties {
    pub mod work_desk;
    pub mod workflow_desk;
}
