use agon_modules::workspaces::{
    WorkspaceBook, open_first_workspace, sign_first_settings,
};
use agon_shared::names::validate_name;
use chrono::DateTime;
use proptest::prelude::*;

use crate::made_up_account::{
    SERVER_ADDRESS, any_people, key_number, place_people, workspace_number,
};

proptest! {
    #[test]
    fn test_open_first_workspace_property_only_a_client_opens_only_the_first(
        people in any_people(),
        name in prop_oneof![3 => "[a-z]{1,8}", 1 => "[A-Z ]{0,5}"],
        has_workspaces in proptest::bool::weighted(0.3),
        new_place in 0..9_usize,
    ) {
        let (mut account, identities) = place_people(&people);
        if !has_workspaces {
            account.book = WorkspaceBook::default();
        }
        let founder_id = identities[0].device_id();
        let workspace_id = workspace_number(new_place);
        let sealed_key = key_number(workspace_id, 0);
        let proofs = sign_first_settings(
            &identities[0],
            workspace_id,
            DateTime::UNIX_EPOCH,
        );
        let proofs = proofs.expect("the settings are signed");
        let before = account.clone();

        let opened = open_first_workspace(
            &mut account,
            &founder_id,
            &name,
            &sealed_key,
            &proofs,
            SERVER_ADDRESS,
        );

        let may_open = !has_workspaces
            && people[0].is_client
            && !people[0].is_revoked
            && validate_name(&name).is_ok();
        prop_assert_eq!(opened.is_ok(), may_open);
        if may_open {
            prop_assert_eq!(account.list_ids(), vec![workspace_id]);
            prop_assert!(account.opens(&founder_id, workspace_id));
            let stored = account.book.find_key(&founder_id, workspace_id);
            prop_assert_eq!(stored, Some(&sealed_key));
            let opened = account.book.find(workspace_id);
            prop_assert_eq!(
                opened.map(|workspace| &workspace.proofs),
                Some(&proofs)
            );
        } else {
            prop_assert_eq!(account, before);
        }
    }
}
