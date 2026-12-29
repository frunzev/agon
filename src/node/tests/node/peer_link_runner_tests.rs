use std::fs;

use serde_json::json;

use crate::support::hosted_runner::{
    HostedRunner, PLAN_DETAILS, WORKTREES_FOLDER_NAME, join_and_approve,
    run_a_task_to_done, start_host_pairing, start_runner_beside_host,
};
use crate::support::hosting_steps::{PEER_SCHEME_PREFIX, read_hosted_address};
use crate::support::test_device::read_text;

const PLAN_PROMPT_RECORD: &str = "plan-prompt.txt";

fn start_or_panic() -> HostedRunner {
    match start_runner_beside_host() {
        Ok(nodes) => nodes,
        Err(problem) => panic!("the host and the runner start: {problem}"),
    }
}

fn read_runner_server_address(nodes: &HostedRunner) -> Result<String, String> {
    let status = nodes.runner.run(&json!({ "command": "status" }))?;
    read_text(&status, "/server_address")
}

fn assert_task_ran_over_the_peer_link(nodes: HostedRunner) {
    let runner_address = read_runner_server_address(&nodes);
    let finished = run_a_task_to_done(&nodes);

    let Ok(runner_address) = runner_address else {
        panic!("the runner names its app server: {runner_address:?}");
    };
    assert!(
        runner_address.starts_with(PEER_SCHEME_PREFIX),
        "{runner_address}"
    );
    let Ok(finished) = finished else {
        panic!("the task runs to done: {finished:?}");
    };
    assert_eq!(finished["run"]["status"], "done");
    let prompt_path = nodes.records.path().join(PLAN_PROMPT_RECORD);
    let prompt = fs::read_to_string(prompt_path).unwrap_or_default();
    assert!(prompt.contains(PLAN_DETAILS), "{prompt}");
    let worktrees = nodes.runner_data.path().join(WORKTREES_FOLDER_NAME);
    assert!(worktrees.is_dir());
    let HostedRunner { runner, .. } = nodes;
    assert_eq!(runner.stop(), Ok(true));
}

#[test]
fn a_local_runner_pairs_with_the_code_and_works_over_the_peer_link() {
    let nodes = start_or_panic();
    let Ok(session) = start_host_pairing(&nodes) else {
        panic!("pairing starts");
    };

    let paired = join_and_approve(&nodes, &session, None);

    assert_eq!(paired, Ok(()));
    assert_task_ran_over_the_peer_link(nodes);
}

#[test]
fn a_runner_told_the_peer_address_works_over_the_peer_link() {
    let nodes = start_or_panic();
    let Ok(address) = read_hosted_address(&nodes.hosting.device) else {
        panic!("the host names its peer address");
    };
    let Ok(session) = start_host_pairing(&nodes) else {
        panic!("pairing starts");
    };

    let paired = join_and_approve(&nodes, &session, Some(address));

    assert_eq!(paired, Ok(()));
    assert_task_ran_over_the_peer_link(nodes);
}
