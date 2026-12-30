use std::collections::BTreeSet;
use std::fs;

use agon_modules::devices::{
    DeviceRole, RunnerLink, StateStorage, StoredState,
};
use agon_modules::tasks::Runner;
use agon_shared::answering::ServerError;
use agon_shared::ids::TaskId;
use axum::http::StatusCode;
use proptest::prelude::*;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::support::server_properties::fixtures::{
    create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::pairing_fixtures::start_pairing;
use crate::support::server_properties::saved_state::read_state;
use crate::support::server_properties::server_group_fixtures::{
    ACTIVE_ENDPOINT_FILL, join_group, member_for, start_group,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const CASES: u32 = 8;
const FIRST_SEED: u8 = 20;
const STATE_FILE_NAME: &str = "state.json";
const SETUP_CODE_FILE_NAME: &str = "setup-code";
const EARLIER_CODE: &str = "[0-9A-HJKMNP-TV-Z]{6}";
const DAMAGED_CODE: &str = "[0-9A-HJKMNP-TV-Z]{1,5}|[0-9A-Z]{7,9}|[!-,]{6}";
const EARLIER_SETUP_CODE: &str =
    "[0-9A-HJKMNP-TV-Z]{4}(-[0-9A-HJKMNP-TV-Z]{4}){2}";
const EARLIER_LINKS: [(&str, RunnerLink); 2] = [
    ("relay", RunnerLink::OtherNetwork),
    ("direct", RunnerLink::LocalNetwork),
];

fn load_saved(
    test: &TestServer,
    saved: &Value,
) -> Result<StoredState, ServerError> {
    let directory = test.directory.path();
    fs::write(directory.join(STATE_FILE_NAME), saved.to_string())
        .expect("the saved state is replaced");
    StateStorage::new(directory.to_path_buf()).load_state()
}

fn write_state(state: &StoredState) -> Value {
    serde_json::to_value(state).expect("the state is writable")
}

fn start_with_paired_devices(device_count: u8) -> TestServer {
    let test = TestServer::start();
    block_on(async {
        let account = create_account(&test).await;
        for seed in FIRST_SEED..FIRST_SEED + device_count {
            let device = identity_from_seed(seed);
            let name = format!("device-{seed}");
            pair_device(&test, &account, &device, &name, DeviceRole::Client)
                .await;
        }
        start_pairing(&test, &account).await;
    });
    test
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_load_state_property_earlier_codes_lock_nobody_out(
        earlier_codes in prop::collection::vec(
            prop::option::of(EARLIER_CODE),
            1..4,
        ),
        has_earlier_session in any::<bool>(),
    ) {
        let device_count = u8::try_from(earlier_codes.len())?;
        let test = start_with_paired_devices(device_count);
        let state = read_state(&test);
        let mut saved = write_state(&state);
        for (join_id, earlier_code) in state.joins.keys().zip(&earlier_codes) {
            if let Some(code) = earlier_code {
                saved["joins"][join_id.to_string()]["session"]["code"] =
                    json!(code);
            }
        }
        if has_earlier_session {
            let session_count = state.pairing_sessions.len();
            for code in state.pairing_sessions.keys() {
                saved["pairing_sessions"][code]["session"]["code"] =
                    json!("4F7K2Q");
            }
            prop_assert_eq!(session_count, 1);
        }

        let loaded = load_saved(&test, &saved)?;

        let kept_count = earlier_codes.iter().flatten().count();
        prop_assert_eq!(&loaded.devices, &state.devices);
        prop_assert_eq!(&loaded.workspace_book, &state.workspace_book);
        prop_assert_eq!(&loaded.audit_log, &state.audit_log);
        prop_assert_eq!(
            loaded.joins.len(),
            state.joins.len() - kept_count,
        );
        prop_assert_eq!(
            loaded.pairing_sessions.is_empty(),
            has_earlier_session,
        );
    }

    #[test]
    fn test_load_state_property_a_damaged_code_is_still_named(
        damaged_code in DAMAGED_CODE,
    ) {
        let test = start_with_paired_devices(1);
        let state = read_state(&test);
        let mut saved = write_state(&state);
        for join_id in state.joins.keys() {
            saved["joins"][join_id.to_string()]["session"]["code"] =
                json!(damaged_code);
        }

        let loaded = load_saved(&test, &saved);

        let is_named =
            matches!(loaded, Err(ServerError::DamagedSavedData(_)));
        prop_assert!(is_named);
    }

    #[test]
    fn test_load_state_property_an_earlier_state_names_no_deletions(
        task_number in any::<u128>(),
        address in "[a-z]{1,9}",
    ) {
        let test = TestServer::start();
        let state = read_state(&test);
        let later_state = StoredState {
            deleted_tasks: BTreeSet::from([
                TaskId(Uuid::from_u128(task_number)),
            ]),
            deleted_repositories: BTreeSet::from([address]),
            ..state.clone()
        };
        let mut saved = write_state(&later_state);
        let fields = saved.as_object_mut().expect("the state has fields");
        fields.remove("deleted_tasks");
        fields.remove("deleted_repositories");

        prop_assert_eq!(load_saved(&test, &saved), Ok(state));
    }

    #[test]
    fn test_load_state_property_an_earlier_kind_of_link_is_still_read(
        (earlier_link, link) in prop::sample::select(&EARLIER_LINKS[..]),
        slots_total in 1_u32..9,
        online in any::<bool>(),
    ) {
        let test = TestServer::start();
        let device_id = identity_from_seed(FIRST_SEED).device_id();
        let runner = Runner {
            device_id: device_id.clone(),
            labels: Vec::new(),
            slots_total,
            slots_busy: 0,
            link,
            online,
            accepting_new_runs: true,
            offers: Vec::new(),
            agents: Vec::new(),
            allowed_hosts: Vec::new(),
            cached_repositories: Vec::new(),
        };
        let mut state = read_state(&test);
        state.runners.insert(device_id.clone(), runner);
        let mut saved = write_state(&state);
        saved["runners"][&device_id.0]["link"] = json!(earlier_link);

        prop_assert_eq!(load_saved(&test, &saved), Ok(state));
    }

    #[test]
    fn test_load_state_property_only_backups_without_a_door_are_dropped(
        is_active_earlier in any::<bool>(),
        is_backup_earlier in any::<bool>(),
    ) {
        let fixture = block_on(start_group());
        let state = read_state(&fixture.active);
        let mut saved = write_state(&state);
        let are_earlier = [is_active_earlier, is_backup_earlier];
        for (position, is_earlier) in are_earlier.into_iter().enumerate() {
            let member = &mut saved["server_group"]["members"][position];
            for part in ["membership", "address"] {
                let keys = member[part].as_object_mut().filter(|_| is_earlier);
                if let Some(keys) = keys {
                    keys.remove("door_public_key");
                }
            }
        }

        let loaded = load_saved(&fixture.active, &saved)?;

        let mut kept = Vec::new();
        for member in &loaded.server_group.members {
            kept.push(&member.membership.server_id);
        }
        let members = &state.server_group.members;
        let mut expected = vec![&members[0].membership.server_id];
        if !is_backup_earlier {
            expected.push(&members[1].membership.server_id);
        }
        prop_assert_eq!(kept, expected);
        prop_assert_eq!(&loaded.server_group.term, &state.server_group.term);
    }

    #[test]
    fn test_load_setup_code_property_an_earlier_code_is_replaced(
        earlier_code in EARLIER_SETUP_CODE,
    ) {
        let test = TestServer::start();
        let directory = test.directory.path().to_path_buf();
        fs::write(directory.join(SETUP_CODE_FILE_NAME), earlier_code)?;

        let loaded_code = StateStorage::new(directory).load_setup_code();
        prop_assert_eq!(loaded_code, Ok(None));
    }

    #[test]
    fn test_replace_member_property_the_active_server_can_renew_its_keys(
        renewed_fill in 20_u8..,
    ) {
        let fixture = block_on(start_group());
        let owner = &fixture.account.owner;
        let active = &fixture.active;
        let joined_at = active.now();
        let renewed = member_for(owner, active, renewed_fill, joined_at);

        let response = block_on(join_group(active, owner, renewed.clone()));

        let group = read_state(active).server_group;
        prop_assert_ne!(renewed_fill, ACTIVE_ENDPOINT_FILL);
        prop_assert_eq!(response.status, StatusCode::OK);
        prop_assert!(group.members.contains(&renewed));
        prop_assert_eq!(group.members.len(), 2);
    }
}
