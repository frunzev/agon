use agon_modules::devices::{
    AuditView, DeviceRole, EARLIER_NAMES, EarlierNames,
};
use agon_shared::encryption::{WorkspaceKey, open_name, split_hidden_part};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::support::server_properties::earlier_name_fixtures::{
    NamedItems, list_earlier, list_readable, mark_log_plain, named_items,
    save_named_items, seal_all, seal_everything, send_sealed,
};
use crate::support::server_properties::fixtures::{
    create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::outsider_access_properties::start_neighbours;
use crate::support::server_properties::saved_state::{
    read_state, restart_after_change,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const EARLIER_NAME_CASES: u32 = 6;
const RUNNER_SEED: u8 = 71;
const LONGEST_NAME: usize = 400_000;
const MOST_LONG_NAMES: usize = 6;
const FIRST_PROJECT: &str = "acme-app";
const OTHER_WORKSPACE: &str = "personal";
const SEALED_LOG: &str = "Encrypted the names in the earlier log";

#[derive(Clone, Copy, Debug)]
enum BadValue {
    PlainName,
    PlainAddress,
    AnotherFolderOwner,
}

fn any_bad_value() -> impl Strategy<Value = BadValue> {
    prop_oneof![
        Just(BadValue::PlainName),
        Just(BadValue::PlainAddress),
        Just(BadValue::AnotherFolderOwner),
    ]
}

fn start_with_items(
    items: &NamedItems,
) -> (
    TestServer,
    crate::support::server_properties::fixtures::Account,
) {
    let first = TestServer::start();
    let account = block_on(async {
        let account = create_account(&first).await;
        save_named_items(&first, &account, items).await;
        account
    });
    (restart_after_change(&first, mark_log_plain), account)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(EARLIER_NAME_CASES))]

    #[test]
    fn test_seal_earlier_names_property_no_name_stays_readable(
        items in named_items(),
    ) {
        let (test, account) = start_with_items(&items);
        let key = WorkspaceKey::generate()?;
        let before = read_state(&test);

        block_on(seal_everything(&test, &account, &key));

        let after = read_state(&test);
        prop_assert_eq!(list_readable(&test, &items), Vec::<String>::new());
        let left = block_on(list_earlier(&test, &account));
        prop_assert_eq!(left, EarlierNames::default());
        for task in after.tasks.values() {
            let title = open_name(&key, &task.title)?;
            prop_assert_eq!(&title, &before.tasks[&task.id].title);
        }
        for project in after.projects.values() {
            let old_address =
                &before.projects[&project.id].repositories[0].address;
            let (old_owner, folder) = split_hidden_part(old_address);
            let (owner, sealed) =
                split_hidden_part(&project.repositories[0].address);
            prop_assert_eq!(owner, old_owner);
            prop_assert_eq!(open_name(&key, sealed)?, folder);
        }
    }

    #[test]
    fn test_seal_earlier_names_property_the_log_stays_intact(
        items in named_items(),
    ) {
        let (test, account) = start_with_items(&items);
        let key = WorkspaceKey::generate()?;
        let before = read_state(&test).audit_log;

        block_on(async {
            seal_everything(&test, &account, &key).await;
            seal_everything(&test, &account, &key).await;
        });

        let view = block_on(test.get(&account.owner, "/audit"));
        let view: AuditView = view.json();
        prop_assert!(view.intact);
        prop_assert_eq!(view.entries.len(), before.len() + 1);
        prop_assert_eq!(&view.entries[before.len()].event, SEALED_LOG);
        for (entry, old) in view.entries.iter().zip(&before) {
            let old_event = format!(
                "{} {}",
                entry.device_id.0,
                open_name(&key, &entry.event)?,
            );
            prop_assert_eq!(&old_event, &old.event);
            prop_assert_eq!(entry.at, old.at);
        }
        prop_assert_eq!(read_state(&test.restart()).plain_log_entries, 0);
    }

    #[test]
    fn test_seal_earlier_names_property_long_names_take_several_rounds(
        lengths in vec(1_usize..LONGEST_NAME, 1..MOST_LONG_NAMES),
    ) {
        let first = TestServer::start();
        let account = block_on(create_account(&first));
        let titles = lengths.iter().map(|length| "x".repeat(*length));
        let items = NamedItems {
            project: FIRST_PROJECT.to_owned(),
            folder: FIRST_PROJECT.to_owned(),
            titles: vec![FIRST_PROJECT.to_owned(); lengths.len()],
        };
        block_on(save_named_items(&first, &account, &items));
        let test = restart_after_change(&first, |state| {
            for (task, title) in state.tasks.values_mut().zip(titles) {
                task.title = title;
            }
        });
        let key = WorkspaceKey::generate()?;

        for _round in 0..=lengths.len() {
            block_on(seal_everything(&test, &account, &key));
        }

        let left = block_on(list_earlier(&test, &account));
        prop_assert_eq!(left, EarlierNames::default());
        let mut sealed_lengths = Vec::new();
        for task in read_state(&test).tasks.values() {
            sealed_lengths.push(open_name(&key, &task.title)?.len());
        }
        sealed_lengths.sort_unstable();
        let mut expected_lengths = lengths;
        expected_lengths.sort_unstable();
        prop_assert_eq!(sealed_lengths, expected_lengths);
    }

    #[test]
    fn test_seal_earlier_names_property_only_encrypted_names_are_taken(
        items in named_items(),
        bad_value in any_bad_value(),
    ) {
        let (test, account) = start_with_items(&items);
        let key = WorkspaceKey::generate()?;
        let before = read_state(&test);
        let earlier = block_on(list_earlier(&test, &account));
        let mut request = seal_all(&earlier, &key);
        let names = request.of_workspaces.get_mut(&account.workspace_id);
        let names = names.expect("the workspace has names");
        let replaced = match bad_value {
            BadValue::PlainName => names.names.values_mut().next(),
            BadValue::PlainAddress | BadValue::AnotherFolderOwner => {
                names.addresses.values_mut().next()
            }
        };
        let replaced = replaced.expect("a name is replaced");
        *replaced = match bad_value {
            BadValue::PlainName | BadValue::PlainAddress => {
                items.project.clone()
            }
            BadValue::AnotherFolderOwner => {
                let stranger = identity_from_seed(RUNNER_SEED).device_id();
                let sealed = split_hidden_part(replaced).1;
                format!("local:{}:{sealed}", stranger.0)
            }
        };

        let sent = block_on(send_sealed(&test, &account, &request));

        prop_assert_eq!(sent.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(read_state(&test), before);
    }

    #[test]
    fn test_earlier_names_property_only_members_reach_them(
        items in named_items(),
    ) {
        let first = TestServer::start();
        let (neighbours, runner) = block_on(async {
            let neighbours = start_neighbours(&first, OTHER_WORKSPACE).await;
            save_named_items(&first, &neighbours.owner, &items).await;
            let runner = identity_from_seed(RUNNER_SEED);
            let owner = &neighbours.owner;
            let role = DeviceRole::Runner;
            pair_device(&first, owner, &runner, "gpu-box", role).await;
            (neighbours, runner)
        });
        let test = restart_after_change(&first, mark_log_plain);
        let key = WorkspaceKey::generate()?;
        let before = read_state(&test);

        let (all, seen, stolen, listed, sent) = block_on(async {
            let all = list_earlier(&test, &neighbours.owner).await;
            let outsider = &neighbours.outsider;
            let seen = test.get(&outsider.owner, EARLIER_NAMES).await;
            let request = seal_all(&all, &key);
            let stolen = send_sealed(&test, outsider, &request).await;
            let listed = test.get(&runner, EARLIER_NAMES).await;
            let sent = test.put(&runner, EARLIER_NAMES, &request).await;
            (all, seen, stolen, listed, sent)
        });

        let hidden_id = neighbours.owner.workspace_id;
        prop_assert!(all.of_workspaces.contains_key(&hidden_id));
        if neighbours.outsider.workspace_id != hidden_id {
            let seen: EarlierNames = seen.json();
            prop_assert!(!seen.of_workspaces.contains_key(&hidden_id));
        }
        prop_assert!(!stolen.status.is_success());
        prop_assert_eq!(listed.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(sent.status, StatusCode::FORBIDDEN);
        prop_assert_eq!(read_state(&test), before);
    }
}
