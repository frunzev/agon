use std::cell::RefCell;
use std::collections::VecDeque;

use agon_modules::workspaces::{
    DeviceProblem, WorkspaceKeyProblem, ask_with_current_keys,
};
use proptest::collection::vec;
use proptest::prelude::*;

use crate::made_up_device::{MadeUpDesk, wait_for};

const UNREAD_KEY: u16 = 428;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Reply {
    Answer,
    Outdated,
    Refused(u16),
}

impl Reply {
    fn give(self) -> Result<(), DeviceProblem> {
        match self {
            Self::Answer => Ok(()),
            Self::Outdated => Err(WorkspaceKeyProblem::Outdated.into()),
            Self::Refused(status) => Err(DeviceProblem::ServerRejected {
                status,
                message: String::new(),
            }),
        }
    }
}

fn any_reply() -> impl Strategy<Value = Reply> {
    prop_oneof![
        Just(Reply::Answer),
        Just(Reply::Outdated),
        Just(Reply::Refused(UNREAD_KEY)),
        (400_u16..600).prop_map(Reply::Refused),
    ]
}

proptest! {
    #[test]
    fn test_ask_with_current_keys_property_asks_once_more_with_new_keys(
        replies in vec(any_reply(), 2),
    ) {
        let desk = MadeUpDesk::holding(&[])?;
        let waiting = RefCell::new(VecDeque::from(replies.clone()));

        let outcome = wait_for(ask_with_current_keys(&desk, |_session| {
            let reply = waiting.borrow_mut().pop_front();
            async move { reply.map_or(Ok(()), Reply::give) }
        }))?;

        let needs_keys = [Reply::Outdated, Reply::Refused(UNREAD_KEY)]
            .contains(&replies[0]);
        let last = replies[usize::from(needs_keys)];
        prop_assert_eq!(desk.records().refreshes, usize::from(needs_keys));
        prop_assert_eq!(waiting.borrow().len(), usize::from(!needs_keys));
        prop_assert_eq!(
            outcome.map_err(|problem| problem.to_string()),
            last.give().map_err(|problem| problem.to_string())
        );
    }
}
