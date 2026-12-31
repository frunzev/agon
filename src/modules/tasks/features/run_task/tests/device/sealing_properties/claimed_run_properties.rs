use agon_modules::tasks::{ClaimedRuns, RunAssignment, TaskPlace};
use agon_shared::ids::{DeviceId, RunId, WorkspaceId};
use proptest::collection::vec;
use proptest::prelude::*;

use super::run_assignment_properties::plain_assignment;
use crate::support::sealing_properties::sealing_samples::workspace_number;

const WORKSPACE_COUNT: u128 = 3;
const STARTERS: [&str; 2] = ["owner-laptop", "guest-laptop"];
const STEP_NAMES: [&str; 2] = ["plan", "build"];
const MOST_OFFERS: usize = 6;

type Reader = (Option<WorkspaceId>, Option<DeviceId>);

#[derive(Clone, Debug)]
struct Offer {
    workspace: u128,
    is_chat: bool,
    starter: usize,
    step: usize,
}

fn any_offer() -> impl Strategy<Value = Offer> {
    let place = (1..=WORKSPACE_COUNT, any::<bool>());
    (place, 0..STARTERS.len(), 0..STEP_NAMES.len()).prop_map(
        |((workspace, is_chat), starter, step)| Offer {
            workspace,
            is_chat,
            starter,
            step,
        },
    )
}

fn assign(offer: &Offer) -> RunAssignment {
    let mut assignment = plain_assignment(&[]);
    assignment.workspace_id = workspace_number(offer.workspace);
    assignment.step_name = STEP_NAMES[offer.step].to_owned();
    assignment.run.started_by = DeviceId(STARTERS[offer.starter].to_owned());
    if offer.is_chat {
        assignment.task.place = TaskPlace::InWorkspace {
            workspace_id: assignment.workspace_id,
        };
    }
    assignment
}

fn describe_reader(assignment: &RunAssignment) -> Reader {
    let is_chat =
        matches!(assignment.task.place, TaskPlace::InWorkspace { .. });
    let starter = is_chat.then(|| assignment.run.started_by.clone());
    (Some(assignment.workspace_id), starter)
}

fn read_reader(claimed: &ClaimedRuns, run_id: RunId) -> Reader {
    let starter = claimed.find_chat_starter(run_id).cloned();
    (claimed.find_workspace(run_id), starter)
}

proptest! {
    #[test]
    fn test_remember_property_a_claimed_run_never_changes_its_readers(
        offers in vec(any_offer(), 1..MOST_OFFERS),
    ) {
        let mut claimed = ClaimedRuns::default();
        let first = assign(&offers[0]);
        let run_id = first.run.id;
        let readers = describe_reader(&first);

        for offer in &offers {
            let assignment = assign(offer);
            let taken = claimed.remember(&assignment, &assignment);

            let is_same = describe_reader(&assignment) == readers;
            prop_assert_eq!(taken.is_ok(), is_same, "{:?}", offer);
            prop_assert_eq!(read_reader(&claimed, run_id), readers.clone());
        }
    }
}
