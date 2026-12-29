#[path = "../../../shared/tests/encryption/secret_strategies.rs"]
mod secret_strategies;

use agon_shared::ids::{ApprovalId, DeviceId, RunId, WorkflowId};
use orchestration_core::approval::{
    ApprovalAction, ApprovalDecision, ApprovalRequest,
};
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

pub use secret_strategies::{
    distinct_secrets_strategy, flip_bit, message_strategy, moment_strategy,
    non_empty_message_strategy, secret_strategy, short_text_strategy,
};

const LONGEST_FUZZ_INPUT: usize = 256;
const MAXIMUM_LIST_LENGTH: usize = 4;

pub fn fuzz_bytes_strategy() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 0..LONGEST_FUZZ_INPUT)
}

pub fn decision_strategy() -> impl Strategy<Value = ApprovalDecision> {
    prop_oneof![
        Just(ApprovalDecision::Approved),
        Just(ApprovalDecision::Denied)
    ]
}

fn action_strategy() -> impl Strategy<Value = ApprovalAction> {
    prop_oneof![
        (
            short_text_strategy(),
            short_text_strategy(),
            vec(short_text_strategy(), 0..MAXIMUM_LIST_LENGTH)
        )
            .prop_map(|(repository, branch, commits)| {
                ApprovalAction::PushCommits {
                    repository,
                    branch,
                    commits,
                }
            }),
        short_text_strategy()
            .prop_map(|target| ApprovalAction::Deploy { target }),
        (short_text_strategy(), short_text_strategy()).prop_map(
            |(repository, what)| ApprovalAction::DeleteBranchOrFiles {
                repository,
                what,
            }
        ),
        any::<u128>().prop_map(|number| ApprovalAction::SignWorkflow {
            workflow_id: WorkflowId(Uuid::from_u128(number)),
        }),
        (
            short_text_strategy(),
            short_text_strategy(),
            short_text_strategy()
        )
            .prop_map(|(tool, summary, command)| {
                ApprovalAction::RunCommand {
                    tool,
                    summary,
                    command,
                }
            }),
    ]
}

pub fn approval_request_strategy() -> impl Strategy<Value = ApprovalRequest> {
    (
        any::<u128>(),
        proptest::option::of(any::<u128>()),
        action_strategy(),
        short_text_strategy(),
        moment_strategy(),
    )
        .prop_map(
            |(request_number, run_number, action, requester, moment)| {
                ApprovalRequest {
                    id: ApprovalId(Uuid::from_u128(request_number)),
                    run_id: run_number
                        .map(|number| RunId(Uuid::from_u128(number))),
                    action,
                    requested_by: DeviceId(requester),
                    requested_at: moment,
                    decision: None,
                    is_withdrawn: false,
                }
            },
        )
}
