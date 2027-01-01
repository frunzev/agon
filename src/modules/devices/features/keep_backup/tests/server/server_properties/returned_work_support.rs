use std::collections::BTreeMap;

use agon_modules::agents::Rule;
use agon_modules::devices::{
    ReturnWorkRequest, SERVER_GROUP_RETURNED_WORK, SeparateWork, StoredState,
};
use agon_modules::workspaces::{
    AddWorkspaceDeviceRequest, ChangeWorkspaceKeyRequest, SealedWorkspaceKey,
};
use agon_shared::answering::ServerError;
use agon_shared::changes::{Change, ChangeTopic};
use agon_shared::ids::{RuleId, WorkspaceId};
use uuid::Uuid;

use crate::support::entity_strategies::sample_rule;
use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::fixtures::sealed_key_for;
use crate::support::server_properties::server_group_fixtures::{
    FOUNDING_TERM_NUMBER, GroupFixture, copy_to_backup, fetch_replica_bytes,
    term_for,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const TAKEOVER_TERM_NUMBER: u64 = FOUNDING_TERM_NUMBER + 1;
const WHOLE_STATE: u64 = 0;

pub fn rule_id_at(position: usize) -> RuleId {
    RuleId(Uuid::from_u128(position as u128 + 1))
}

pub fn write_rules(
    test: &TestServer,
    fixture: &GroupFixture,
    wanted: impl Iterator<Item = Option<u8>>,
) -> Result<(), ServerError> {
    let owner_id = fixture.account.owner.device_id();
    test.server.apply(&owner_id, |state, _now| {
        for (position, details) in wanted.enumerate() {
            let rule_id = rule_id_at(position);
            state.rules.remove(&rule_id);
            if let Some(details) = details {
                let rule = Rule {
                    id: rule_id,
                    ..sample_rule(&details.to_string())
                };
                state.rules.insert(rule_id, rule);
            }
        }
        Ok(Change::recorded(
            (),
            ChangeTopic::Rules,
            "Rules changed".to_owned(),
        ))
    })
}

pub fn read_rules(state: &StoredState) -> BTreeMap<RuleId, String> {
    let mut details = BTreeMap::new();
    for (rule_id, rule) in &state.rules {
        details.insert(*rule_id, rule.details.clone());
    }
    details
}

pub fn take_over(fixture: &GroupFixture) -> Result<(), ServerError> {
    block_on(copy_to_backup(fixture))?;
    fixture.backup.server.take_over(&term_for(
        &fixture.backup_device,
        &fixture.backup,
        TAKEOVER_TERM_NUMBER,
    ))
}

pub fn find_separate_work(
    fixture: &GroupFixture,
) -> Result<SeparateWork, ServerError> {
    let owner = &fixture.account.owner;
    let replica_bytes =
        block_on(fetch_replica_bytes(&fixture.backup, owner, WHOLE_STATE));
    fixture
        .active
        .server
        .find_separate_work(&replica_bytes)
        .map(Option::unwrap_or_default)
}

pub fn return_work(
    fixture: &GroupFixture,
    work: SeparateWork,
) -> TestResponse {
    let request = ReturnWorkRequest {
        left_term: work.left_term,
        entries: work.entries,
        left_behind: work.set_aside,
        is_last: true,
    };
    let owner = &fixture.account.owner;
    block_on(
        fixture
            .backup
            .post(owner, SERVER_GROUP_RETURNED_WORK, &request),
    )
}

pub fn change_key(
    test: &TestServer,
    fixture: &GroupFixture,
    key_fill: u8,
) -> TestResponse {
    let workspace_id = fixture.account.workspace_id;
    let owner = &fixture.account.owner;
    let mut new_keys = Vec::new();
    for device_id in [owner.device_id(), fixture.backup_device.device_id()] {
        new_keys.push(AddWorkspaceDeviceRequest {
            device_id,
            sealed_workspace_key: SealedWorkspaceKey {
                generation: 1,
                sealed_key: vec![key_fill; 8],
                ..sealed_key_for(workspace_id)
            },
        });
    }
    let request = ChangeWorkspaceKeyRequest {
        expected_generation: 0,
        new_keys,
        left_out: Vec::new(),
    };
    let path = format!("/workspaces/{}/key", workspace_id.0);
    block_on(test.put(owner, &path, &request))
}

pub fn read_owner_key(
    test: &TestServer,
    fixture: &GroupFixture,
    workspace_id: WorkspaceId,
) -> Option<SealedWorkspaceKey> {
    let owner_id = fixture.account.owner.device_id();
    read_state(test)
        .workspace_book
        .find_key(&owner_id, workspace_id)
        .cloned()
}
