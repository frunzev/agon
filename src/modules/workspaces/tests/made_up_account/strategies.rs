use agon_modules::workspaces::{
    SealedWorkspaceKey, Workspace, WorkspaceProofs,
};
use agon_shared::encryption::{
    DeviceIdentity, IDENTITY_SECRET_LENGTH, device_id_for,
};
use agon_shared::ids::WorkspaceId;
use agon_shared::policies::{ApprovalPolicy, ProtectedFiles};
use proptest::collection::vec;
use proptest::prelude::{Strategy, any};
use uuid::Uuid;

use super::account::{Account, MadeUpDevice};
use super::saved_book::rewrite_book;
use super::server::SERVER_ADDRESS;

pub const WORKSPACE_COUNT: usize = 3;
const FEWEST_PEOPLE: usize = 2;
const MOST_PEOPLE: usize = 4;

#[derive(Clone, Debug)]
pub struct Person {
    pub is_client: bool,
    pub is_revoked: bool,
    pub places: [bool; WORKSPACE_COUNT],
}

pub fn any_people() -> impl Strategy<Value = Vec<Person>> {
    let person = (any::<bool>(), any::<bool>(), any::<[bool; 3]>());
    let person = person.prop_map(|(is_client, is_revoked, places)| Person {
        is_client,
        is_revoked,
        places,
    });
    vec(person, FEWEST_PEOPLE..=MOST_PEOPLE)
}

pub fn workspace_number(place: usize) -> WorkspaceId {
    WorkspaceId(Uuid::from_u128(place as u128 + 1))
}

pub fn identity_number(number: usize) -> DeviceIdentity {
    let seed = u8::try_from(number + 1).expect("few people");
    let secret = [seed; IDENTITY_SECRET_LENGTH];
    DeviceIdentity::from_secret_bytes(&secret).expect("the length is right")
}

pub fn key_number(
    workspace_id: WorkspaceId,
    generation: u64,
) -> SealedWorkspaceKey {
    SealedWorkspaceKey {
        workspace_id,
        generation,
        sealed_key: vec![1, 2, 3],
        sender_signing_public_key: Vec::new(),
        signature: Vec::new(),
        membership_proof: Vec::new(),
    }
}

pub fn place_people(people: &[Person]) -> (Account, Vec<DeviceIdentity>) {
    let mut account = Account::default();
    for place in 0..WORKSPACE_COUNT {
        let workspace = Workspace {
            id: workspace_number(place),
            name: format!("workspace-{place}"),
            app_server_address: SERVER_ADDRESS.to_owned(),
            approval_policy: ApprovalPolicy::default(),
            protected_files: ProtectedFiles::default(),
            proofs: WorkspaceProofs::default(),
        };
        rewrite_book(&mut account.book, |saved| {
            saved.workspaces.insert(workspace.id, workspace);
        });
    }
    let mut identities = Vec::new();
    for (number, person) in people.iter().enumerate() {
        let identity = identity_number(number);
        let public = identity.public_identity();
        let workspaces: Vec<WorkspaceId> = (0..WORKSPACE_COUNT)
            .filter(|place| person.places[*place])
            .map(workspace_number)
            .collect();
        let id = device_id_for(&public.signing_public_key);
        rewrite_book(&mut account.book, |saved| {
            for workspace_id in &workspaces {
                saved.replace_key(&id, key_number(*workspace_id, 0));
            }
        });
        let device = MadeUpDevice {
            id: id.clone(),
            name: format!("device-{number}"),
            signing_public_key: public.signing_public_key,
            is_client: person.is_client,
            is_runner: !person.is_client,
            is_revoked: person.is_revoked,
            let_in_by: None,
            workspaces,
        };
        account.devices.insert(id, device);
        identities.push(identity);
    }
    (account, identities)
}
