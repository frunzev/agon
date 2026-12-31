use agon_modules::agents::Skill;
use agon_modules::devices::{ACCOUNTS, AccountView, DeviceRole};
use agon_modules::workspaces::{
    AddWorkspaceDeviceRequest, CreateWorkspaceRequest, SealedWorkspaceKey,
    WORKSPACES, WorkspaceProofs,
};
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::{DeviceId, WorkspaceId};
use axum::http::StatusCode;
use proptest::collection::vec;
use proptest::prelude::*;
use uuid::Uuid;

use crate::support::server_properties::deletion_fixtures::{
    create_workspace, workspace_path,
};
use crate::support::server_properties::device_role_fixtures::read_state;
use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, block_on,
};

const CASES: u32 = 16;
const MEMBER_SEED: u8 = 83;
const LONGEST_PART: usize = 40;
const FOREIGN_KEY: &str = "the sealed key belongs to another workspace";

fn any_part() -> impl Strategy<Value = Vec<u8>> {
    vec(any::<u8>(), 0..LONGEST_PART)
}

fn any_sealed_key() -> impl Strategy<Value = SealedWorkspaceKey> {
    (
        any::<u128>(),
        any_part(),
        any_part(),
        any_part(),
        any_part(),
    )
        .prop_map(
            |(
                workspace_number,
                sealed_key,
                sender_signing_public_key,
                signature,
                membership_proof,
            )| SealedWorkspaceKey {
                workspace_id: WorkspaceId(Uuid::from_u128(workspace_number)),
                generation: 0,
                sealed_key,
                sender_signing_public_key,
                signature,
                membership_proof,
            },
        )
}

fn for_workspace(
    sealed: SealedWorkspaceKey,
    workspace_id: WorkspaceId,
) -> SealedWorkspaceKey {
    SealedWorkspaceKey {
        workspace_id,
        ..sealed
    }
}

async fn start_with_member(test: &TestServer) -> (Account, DeviceIdentity) {
    let account = create_account(test).await;
    let member = identity_from_seed(MEMBER_SEED);
    let role = DeviceRole::ClientAndRunner;
    pair_device(test, &account, &member, "member", role).await;
    (account, member)
}

async fn send_key(
    test: &TestServer,
    sender: &DeviceIdentity,
    workspace_id: WorkspaceId,
    device_id: DeviceId,
    sealed_workspace_key: SealedWorkspaceKey,
) -> TestResponse {
    let request = AddWorkspaceDeviceRequest {
        device_id,
        sealed_workspace_key,
    };
    let path = format!("{}/devices", workspace_path(workspace_id));
    test.post(sender, &path, &request).await
}

async fn read_keys(
    test: &TestServer,
    device: &DeviceIdentity,
) -> Vec<SealedWorkspaceKey> {
    let account: AccountView = test.get(device, ACCOUNTS).await.json();
    account.sealed_workspace_keys
}

fn proof_of(
    test: &TestServer,
    device_id: &DeviceId,
    workspace_id: WorkspaceId,
) -> Option<Vec<u8>> {
    let state = read_state(test);
    let device = state.devices.get(device_id)?;
    device.workspace_proofs.get(&workspace_id).cloned()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(CASES))]

    #[test]
    fn test_create_workspace_property_keeps_the_whole_signed_key(
        sealed in any_sealed_key(),
    ) {
        let test = TestServer::start();
        let workspace_id = sealed.workspace_id;
        let request = CreateWorkspaceRequest {
            name: "work".to_owned(),
            sealed_workspace_key: sealed.clone(),
            shared_skills: Vec::<Skill>::new(), proofs: WorkspaceProofs::default(), };
        let (status, keys, owner_id) = block_on(async {
            let account = create_account(&test).await;
            let owner = &account.owner;
            let created = test.post(owner, WORKSPACES, &request).await;
            let keys = read_keys(&test, owner).await;
            (created.status, keys, owner.device_id())
        });

        prop_assert_eq!(status, StatusCode::CREATED);
        prop_assert!(keys.contains(&sealed));
        let proof = proof_of(&test, &owner_id, workspace_id);
        prop_assert_eq!(proof, Some(sealed.membership_proof));
    }

    #[test]
    fn test_add_workspace_device_property_passes_on_the_whole_signed_key(
        sealed in any_sealed_key(),
    ) {
        let test = TestServer::start();
        let (sent, status, keys) = block_on(async {
            let (account, member) = start_with_member(&test).await;
            let workspace_id =
                create_workspace(&test, &account, "work").await;
            let sent = for_workspace(sealed, workspace_id);
            let added = send_key(
                &test,
                &account.owner,
                workspace_id,
                member.device_id(),
                sent.clone(),
            )
            .await;
            (sent, added.status, read_keys(&test, &member).await)
        });

        prop_assert_eq!(status, StatusCode::OK);
        prop_assert!(keys.contains(&sent));
        let member_id = identity_from_seed(MEMBER_SEED).device_id();
        let proof = proof_of(&test, &member_id, sent.workspace_id);
        prop_assert_eq!(proof, Some(sent.membership_proof));
    }

    #[test]
    fn test_add_workspace_device_property_a_key_of_another_one_is_refused(
        sealed in any_sealed_key(),
    ) {
        let test = TestServer::start();
        let (answer, before, after) = block_on(async {
            let (account, member) = start_with_member(&test).await;
            let workspace_id =
                create_workspace(&test, &account, "work").await;
            let before = read_state(&test);
            let answer = send_key(
                &test,
                &account.owner,
                workspace_id,
                member.device_id(),
                sealed,
            )
            .await;
            (answer, before, read_state(&test))
        });

        prop_assert_eq!(answer.status, StatusCode::UNPROCESSABLE_ENTITY);
        prop_assert_eq!(answer.error_message(), FOREIGN_KEY);
        prop_assert_eq!(after, before);
    }

    #[test]
    fn test_add_workspace_device_property_a_member_renews_only_its_own_key(
        sealed in any_sealed_key(),
        is_own_key in any::<bool>(),
    ) {
        let test = TestServer::start();
        let (sent, status, keys) = block_on(async {
            let (account, member) = start_with_member(&test).await;
            let sent = for_workspace(sealed, account.workspace_id);
            let sender = if is_own_key { &member } else { &account.owner };
            let renewed = send_key(
                &test,
                sender,
                account.workspace_id,
                member.device_id(),
                sent.clone(),
            )
            .await;
            (sent, renewed.status, read_keys(&test, &member).await)
        });

        let expected = if is_own_key {
            StatusCode::OK
        } else {
            StatusCode::CONFLICT
        };
        prop_assert_eq!(status, expected);
        prop_assert_eq!(keys.len(), 1);
        prop_assert_eq!(keys.contains(&sent), is_own_key);
    }

    #[test]
    fn test_withdraw_workspace_property_leaves_no_proof_behind(
        is_workspace_deleted in any::<bool>(),
        sealed in any_sealed_key(),
    ) {
        let test = TestServer::start();
        let member_id = identity_from_seed(MEMBER_SEED).device_id();
        let (workspace_id, status) = block_on(async {
            let (account, member) = start_with_member(&test).await;
            let owner = &account.owner;
            let workspace_id =
                create_workspace(&test, &account, "work").await;
            let sent = for_workspace(sealed, workspace_id);
            let added = send_key(
                &test,
                owner,
                workspace_id,
                member.device_id(),
                sent,
            )
            .await;
            assert_eq!(added.status, StatusCode::OK, "{added:?}");
            let workspace = workspace_path(workspace_id);
            let path = if is_workspace_deleted {
                workspace
            } else {
                format!("{workspace}/devices/{}", member_id.0)
            };
            (workspace_id, test.delete(owner, &path).await.status)
        });

        prop_assert_eq!(status, StatusCode::NO_CONTENT);
        prop_assert_eq!(proof_of(&test, &member_id, workspace_id), None);
    }
}
