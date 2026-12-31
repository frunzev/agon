use std::collections::BTreeSet;

use agon_modules::devices::{
    DeviceRole, RevokeDeviceRequest, SERVER_GROUP, ServerGroupView,
    StoredState, approve_revocation,
};
use agon_shared::answering::ServerError;
use agon_shared::encryption::DeviceIdentity;
use agon_shared::ids::DeviceId;
use axum::http::StatusCode;
use proptest::prelude::*;

use crate::keep_backup::server::server_properties::replica_tests::fetch_active_state;
use crate::support::server_properties::fixtures::{
    identity_from_seed, pair_device,
};
use crate::support::server_properties::server_group_fixtures::{
    FOUNDING_TERM_NUMBER, GroupFixture, copy_to_backup, fetch_replica_bytes,
    join_group, member_for, start_group, term_for,
};
use crate::support::server_properties::test_client::{TestServer, block_on};

const LEADER_CASES: u32 = 6;
const WITNESS_SEED: u8 = 70;
const WITNESS_ENDPOINT_FILL: u8 = 9;
const MOST_CLAIMED_LEAD: u64 = 900;
const WHOLE_STATE_REVISION: u64 = 0;
const OLDER_TERM: &str =
    "the copy was refused: the copy is from an older term";

struct ReplacedLeader {
    fixture: GroupFixture,
    witness: TestServer,
    witness_device: DeviceIdentity,
}

impl ReplacedLeader {
    fn removed_id(&self) -> DeviceId {
        self.fixture.account.owner.device_id()
    }

    fn copy_successor_to_witness(
        &self,
        knows_the_removal: bool,
    ) -> Result<(), ServerError> {
        let successor = &self.fixture.backup;
        let copy = block_on(fetch_replica_bytes(
            successor,
            &self.witness_device,
            WHOLE_STATE_REVISION,
        ));
        let known: StoredState = read_state(&self.witness)?;
        let mut trust = self.fixture.trust.clone();
        trust.learn_grants(
            &known.devices.values().cloned().collect::<Vec<_>>(),
        );
        if knows_the_removal {
            trust.remove(&self.removed_id());
        }
        self.witness
            .server
            .install_replica(&copy, &successor.server.device_id(), &trust)
            .map(|_learned| ())
    }
}

fn read_state(test: &TestServer) -> Result<StoredState, ServerError> {
    test.server.snapshot_state()
}

fn install_claim(
    fixture: &GroupFixture,
    witness: &TestServer,
    claimed_number: u64,
) -> Result<(), ServerError> {
    let mut claimed = fetch_active_state(fixture);
    claimed.server_group.term = Some(term_for(
        &fixture.account.owner,
        &fixture.active,
        claimed_number,
    ));
    let copy = serde_json::to_vec(&claimed).map_err(|problem| {
        ServerError::Invalid(format!("the claim is unreadable: {problem}"))
    })?;
    witness
        .server
        .install_replica(
            &copy,
            &fixture.active.server.device_id(),
            &fixture.trust,
        )
        .map(|_learned| ())
}

fn replace_leader(claimed_lead: u64) -> Result<ReplacedLeader, TestCaseError> {
    let fixture = block_on(start_group());
    let witness_device = identity_from_seed(WITNESS_SEED);
    block_on(pair_device(
        &fixture.active,
        &fixture.account,
        &witness_device,
        "witness",
        DeviceRole::Client,
    ));
    let witness = TestServer::start();
    witness.server.step_down()?;
    let member = member_for(
        &witness_device,
        &witness,
        WITNESS_ENDPOINT_FILL,
        fixture.active.now(),
    );
    let joined =
        block_on(join_group(&fixture.active, &witness_device, member));
    prop_assert_eq!(joined.status, StatusCode::OK);
    block_on(copy_to_backup(&fixture))?;

    let next_number = FOUNDING_TERM_NUMBER + 1;
    install_claim(&fixture, &witness, next_number + claimed_lead)?;
    let successor_term =
        term_for(&fixture.backup_device, &fixture.backup, next_number);
    fixture.backup.server.take_over(&successor_term)?;
    let removed_id = fixture.account.owner.device_id();
    let request: RevokeDeviceRequest = approve_revocation(
        &fixture.backup_device,
        &removed_id,
        BTreeSet::new(),
    );
    let path = format!("/devices/{}/revoke", removed_id.0);
    let revoked =
        block_on(fixture.backup.post(&fixture.backup_device, &path, &request));
    prop_assert_eq!(revoked.status, StatusCode::OK);
    Ok(ReplacedLeader {
        fixture,
        witness,
        witness_device,
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(LEADER_CASES))]

    #[test]
    fn test_verify_replica_property_a_revoked_claim_blocks_no_copy(
        claimed_lead in 1..=MOST_CLAIMED_LEAD,
        knows_the_removal in any::<bool>(),
    ) {
        let replaced = replace_leader(claimed_lead)?;
        let before = read_state(&replaced.witness)?;

        let copied = replaced.copy_successor_to_witness(knows_the_removal);

        let after = read_state(&replaced.witness)?;
        if knows_the_removal {
            prop_assert_eq!(copied, Ok(()));
            prop_assert_eq!(after, read_state(&replaced.fixture.backup)?);
        } else {
            let refusal = ServerError::Conflict(OLDER_TERM.to_owned());
            prop_assert_eq!(copied, Err(refusal));
            prop_assert_eq!(after, before);
        }
    }

    #[test]
    fn test_describe_group_property_shows_who_signed_each_revocation(
        claimed_lead in 1..=MOST_CLAIMED_LEAD,
    ) {
        let replaced = replace_leader(claimed_lead)?;
        replaced.copy_successor_to_witness(true)?;
        let revoker = &replaced.fixture.backup_device;
        let revoker_key = revoker.public_identity().signing_public_key;

        let shown: ServerGroupView = block_on(
            replaced.fixture.backup.get(revoker, SERVER_GROUP),
        )
        .json();
        let copied = replaced.witness.server.describe_group()?;

        prop_assert_eq!(&shown.revocations, &copied.revocations);
        prop_assert_eq!(shown.revocations.len(), 1);
        for revocation in shown.revocations {
            prop_assert_eq!(&revocation.device_id, &replaced.removed_id());
            prop_assert_eq!(&revocation.revoked_by, &revoker.device_id());
            prop_assert!(revocation.is_signed_with(&revoker_key));
        }
    }
}
