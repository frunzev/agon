use std::slice::from_ref;

use agon_modules::workspaces::SealedWorkspaceKey;
use agon_shared::encryption::{DeviceIdentity, encode_canonical_message};
use agon_shared::ids::WorkspaceId;
use proptest::prelude::*;
use proptest::sample::Index;

use super::joined_device::Joined;
use crate::made_up_device::{chain_at, hand_chain, workspace_number};

const MOST_CHANGES: usize = 3;
const FIRST_GENERATION: u64 = 0;
const FIRST_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/1";
const LATER_KEY_DOMAIN: &str = "agents-orchestration/workspace-key-handover/2";

#[derive(Clone, Copy, Debug)]
enum Signed {
    Honestly,
    LikeAFirstKey,
    ForAnotherWorkspace(usize),
    ForAnotherGeneration(u64),
    ForAnotherRecipient,
    ForAnotherSealedKey,
    ByTheRecipient,
    ThenDamaged,
}

#[derive(Clone, Debug)]
struct SignedFacts {
    workspace_id: WorkspaceId,
    generation: u64,
    recipient_key: Vec<u8>,
    sealed_key: Vec<u8>,
}

impl SignedFacts {
    fn sign_by(&self, sender: &DeviceIdentity) -> Vec<u8> {
        if self.generation == FIRST_GENERATION {
            return self.sign_like_a_first_key(sender);
        }
        sender.sign(&encode_canonical_message(
            LATER_KEY_DOMAIN,
            &[
                self.workspace_id.0.as_bytes(),
                &self.generation.to_be_bytes(),
                &self.recipient_key,
                &self.sealed_key,
            ],
        ))
    }

    fn sign_like_a_first_key(&self, sender: &DeviceIdentity) -> Vec<u8> {
        sender.sign(&encode_canonical_message(
            FIRST_KEY_DOMAIN,
            &[
                self.workspace_id.0.as_bytes(),
                &self.recipient_key,
                &self.sealed_key,
            ],
        ))
    }
}

fn any_signed() -> impl Strategy<Value = Signed> {
    let any_generation = prop_oneof![Just(FIRST_GENERATION), any::<u64>()];
    prop_oneof![
        Just(Signed::Honestly),
        Just(Signed::LikeAFirstKey),
        (1..usize::MAX).prop_map(Signed::ForAnotherWorkspace),
        any_generation.prop_map(Signed::ForAnotherGeneration),
        Just(Signed::ForAnotherRecipient),
        Just(Signed::ForAnotherSealedKey),
        Just(Signed::ByTheRecipient),
        Just(Signed::ThenDamaged),
    ]
}

fn change_byte(bytes: &mut [u8], place: Index, flipped_bits: u8) {
    bytes[place.index(bytes.len())] ^= flipped_bits;
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn test_accept_workspaces_property_a_signature_fits_only_its_facts(
        signed in any_signed(),
        generation in 0..=MOST_CHANGES,
        place in any::<Index>(),
        flipped_bits in 1_u8..=u8::MAX,
    ) {
        let joined = Joined::join()?;
        let (own, founder) = (&joined.desk.identity, &joined.founder);
        let id = workspace_number(0);
        let honest = hand_chain(founder, own, id, &chain_at(generation)?)?;
        let mut facts = SignedFacts {
            workspace_id: id,
            generation: honest.generation,
            recipient_key: own.public_identity().sealing_public_key,
            sealed_key: honest.sealed_key.clone(),
        };
        let mut is_genuine = false;
        let signature = match signed {
            Signed::Honestly => {
                is_genuine = true;
                facts.sign_by(founder)
            }
            Signed::LikeAFirstKey => {
                is_genuine = facts.generation == FIRST_GENERATION;
                facts.sign_like_a_first_key(founder)
            }
            Signed::ForAnotherWorkspace(number) => {
                facts.workspace_id = workspace_number(number);
                facts.sign_by(founder)
            }
            Signed::ForAnotherGeneration(other_generation) => {
                prop_assume!(other_generation != facts.generation);
                facts.generation = other_generation;
                facts.sign_by(founder)
            }
            Signed::ForAnotherRecipient => {
                change_byte(&mut facts.recipient_key, place, flipped_bits);
                facts.sign_by(founder)
            }
            Signed::ForAnotherSealedKey => {
                change_byte(&mut facts.sealed_key, place, flipped_bits);
                facts.sign_by(founder)
            }
            Signed::ByTheRecipient => facts.sign_by(own),
            Signed::ThenDamaged => {
                let mut signature = facts.sign_by(founder);
                change_byte(&mut signature, place, flipped_bits);
                signature
            }
        };
        let offered = SealedWorkspaceKey {
            signature,
            ..honest
        };

        let accepted = joined.accept(&[], from_ref(&offered))?;

        let expected = if is_genuine { vec![offered] } else { Vec::new() };
        prop_assert_eq!(accepted.sealed_keys, expected);
    }
}
