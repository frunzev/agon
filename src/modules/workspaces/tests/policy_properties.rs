use agon_modules::workspaces::{
    Workspace, WorkspaceProofs, change_approval_policy,
    change_protected_files, sign_first_settings,
};
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use chrono::DateTime;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::made_up_account::{
    WORKSPACE_COUNT, any_people, place_people, workspace_number,
};

fn any_policy() -> impl Strategy<Value = ApprovalPolicy> {
    prop_oneof![
        Just(ApprovalPolicy::NeverAsk),
        Just(ApprovalPolicy::AskBeforeRiskyActions),
    ]
}

proptest! {
    #[test]
    fn test_change_policies_property_only_a_member_changes_only_the_policy(
        people in any_people(),
        place in 0..WORKSPACE_COUNT + 1,
        approval_policy in any_policy(),
        patterns in vec("[a-z.]{1,8}", 0..4),
    ) {
        let (mut account, identities) = place_people(&people);
        let caller_id = identities[0].device_id();
        let workspace_id = workspace_number(place);
        let protected_files = ProtectedFiles { patterns };
        let proofs = sign_first_settings(
            &identities[0],
            workspace_id,
            DateTime::UNIX_EPOCH,
        );
        let proofs = proofs.expect("the settings are signed");
        let before = account.clone();

        let asked = change_approval_policy(
            &mut account,
            &caller_id,
            workspace_id,
            approval_policy,
            proofs.approval_policy.clone(),
        );
        let hidden = change_protected_files(
            &mut account,
            &caller_id,
            workspace_id,
            &protected_files,
            proofs.protected_files.clone(),
        );

        let Some(earlier) = before
            .book
            .find(workspace_id)
            .filter(|_| before.is_in(&caller_id, workspace_id))
        else {
            prop_assert!(asked.is_err() && hidden.is_err());
            prop_assert_eq!(account, before);
            return Ok(());
        };
        let asked = asked.expect("a member may change it");
        let hidden = hidden.expect("a member may change it");
        let expected = Workspace {
            approval_policy,
            proofs: WorkspaceProofs {
                approval_policy: proofs.approval_policy.clone(),
                ..earlier.proofs.clone()
            },
            ..earlier.clone()
        };
        prop_assert_eq!(&asked, &expected);
        let expected = Workspace {
            protected_files,
            proofs,
            ..expected
        };
        prop_assert_eq!(&hidden, &expected);
        for workspace in before.book.list() {
            let stored = account.book.find(workspace.id);
            let is_changed = workspace.id == workspace_id;
            let kept = if is_changed { &expected } else { workspace };
            prop_assert_eq!(stored, Some(kept));
        }
    }
}
