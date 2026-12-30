use agon_shared::answering::ServerError;
use agon_shared::encryption::WorkspaceKey;
use proptest::prelude::*;

use crate::keep_backup::server::server_properties::replica_tests::{
    fetch_active_state, install_state,
};
use crate::support::server_properties::earlier_name_fixtures::{
    NamedItems, any_log_rewrite, list_readable, mark_log_plain, named_items,
    rewrite_log, save_named_items, seal_everything,
};
use crate::support::server_properties::saved_state::{
    read_state, restart_after_change,
};
use crate::support::server_properties::server_group_fixtures::{
    GroupFixture, copy_to_backup, start_group,
};
use crate::support::server_properties::test_client::block_on;

const SEALED_COPY_CASES: u32 = 6;
const REWRITTEN_LOG: &str =
    "the copy was refused: the copy rewrites the audit log";
const REOPENED_LOG: &str =
    "the copy was refused: the copy reopens the audit log";

fn reopen_with_items(
    fixture: &mut GroupFixture,
    items: &NamedItems,
) -> Result<(), ServerError> {
    block_on(save_named_items(&fixture.active, &fixture.account, items));
    fixture.active = restart_after_change(&fixture.active, mark_log_plain);
    fixture.active.server.resume_as_active()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SEALED_COPY_CASES))]

    #[test]
    fn test_install_replica_property_a_log_is_rewritten_only_to_seal_it(
        items in named_items(),
        rewrite in any_log_rewrite(),
        is_sealed_before in any::<bool>(),
    ) {
        let mut fixture = block_on(start_group());
        reopen_with_items(&mut fixture, &items)?;
        let key = WorkspaceKey::generate()?;
        block_on(copy_to_backup(&fixture))?;
        let old = read_state(&fixture.backup);
        if is_sealed_before {
            block_on(seal_everything(
                &fixture.active, &fixture.account, &key,
            ));
        }
        let mut rewritten = fetch_active_state(&fixture);
        rewritten.revision += 1;
        rewrite_log(&mut rewritten, rewrite);

        let refused = install_state(&fixture, &rewritten);
        let unchanged = read_state(&fixture.backup);
        if !is_sealed_before {
            block_on(seal_everything(
                &fixture.active, &fixture.account, &key,
            ));
        }
        let accepted = block_on(copy_to_backup(&fixture));

        let conflict = ServerError::Conflict(REWRITTEN_LOG.to_owned());
        prop_assert_eq!(refused, Err(conflict));
        prop_assert_eq!(unchanged, old);
        prop_assert_eq!(accepted, Ok(()));
        prop_assert_eq!(
            read_state(&fixture.backup).audit_log,
            read_state(&fixture.active).audit_log
        );
        prop_assert_eq!(
            list_readable(&fixture.backup, &items),
            Vec::<String>::new()
        );
    }

    #[test]
    fn test_install_replica_property_a_sealed_log_stays_closed(
        items in named_items(),
        reopened in 1_usize..,
    ) {
        let mut fixture = block_on(start_group());
        reopen_with_items(&mut fixture, &items)?;
        let key = WorkspaceKey::generate()?;
        block_on(seal_everything(&fixture.active, &fixture.account, &key));
        block_on(copy_to_backup(&fixture))?;
        let mut offered = fetch_active_state(&fixture);
        offered.revision += 1;
        offered.plain_log_entries = reopened;

        let refused = install_state(&fixture, &offered);

        let conflict = ServerError::Conflict(REOPENED_LOG.to_owned());
        prop_assert_eq!(refused, Err(conflict));
    }
}
