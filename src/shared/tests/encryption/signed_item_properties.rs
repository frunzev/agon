use agon_shared::encryption::{
    DeviceIdentity, ItemProof, SecurityError, SignedItem, prove_item,
    verify_item,
};
use chrono::{DateTime, TimeDelta, Utc};
use proptest::prelude::*;
use serde::Serialize;
use uuid::Uuid;

use super::secret_strategies::{
    distinct_secrets_strategy, flip_bit, secret_strategy,
};

const LONGEST_GAP_SECONDS: i64 = 80_000;
const MOST_DAYS_AHEAD: i64 = 90_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Note {
    words: String,
    is_urgent: bool,
}

#[derive(Clone, Debug)]
struct NoteItem {
    id: Uuid,
    note: Note,
    proof: Option<ItemProof>,
}

impl SignedItem for NoteItem {
    type Statement = Note;

    const DOMAIN: &'static str = "note-v1";

    fn id(&self) -> Uuid {
        self.id
    }

    fn statement(&self) -> Note {
        self.note.clone()
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.proof.as_ref()
    }
}

#[derive(Clone, Debug)]
struct SameNoteElsewhere(NoteItem);

impl SignedItem for SameNoteElsewhere {
    type Statement = Note;

    const DOMAIN: &'static str = "other-note-v1";

    fn id(&self) -> Uuid {
        self.0.id
    }

    fn statement(&self) -> Note {
        self.0.statement()
    }

    fn proof(&self) -> Option<&ItemProof> {
        self.0.proof()
    }
}

#[derive(Clone, Copy, Debug)]
enum Change {
    Id(u128),
    Words(char),
    Urgency,
    Moment(i64),
    Signature { position: usize, bit: u8 },
}

fn any_change() -> impl Strategy<Value = Change> {
    prop_oneof![
        (1..u128::MAX).prop_map(Change::Id),
        any::<char>().prop_map(Change::Words),
        Just(Change::Urgency),
        (1..LONGEST_GAP_SECONDS).prop_map(Change::Moment),
        (any::<usize>(), any::<u8>()).prop_map(|(position, bit)| {
            Change::Signature { position, bit }
        }),
    ]
}

fn any_note() -> impl Strategy<Value = NoteItem> {
    (any::<u128>(), any::<String>(), any::<bool>()).prop_map(
        |(id, words, is_urgent)| NoteItem {
            id: Uuid::from_u128(id),
            note: Note { words, is_urgent },
            proof: None,
        },
    )
}

fn any_moment() -> impl Strategy<Value = DateTime<Utc>> {
    (0..LONGEST_GAP_SECONDS).prop_map(|seconds| {
        DateTime::<Utc>::UNIX_EPOCH + TimeDelta::seconds(seconds)
    })
}

fn apply(change: Change, item: &mut NoteItem, proof: &mut ItemProof) {
    match change {
        Change::Id(difference) => {
            item.id = Uuid::from_u128(item.id.as_u128() ^ difference);
        }
        Change::Words(added) => item.note.words.push(added),
        Change::Urgency => item.note.is_urgent = !item.note.is_urgent,
        Change::Moment(seconds) => {
            proof.signed_at += TimeDelta::seconds(seconds);
        }
        Change::Signature { position, bit } => {
            proof.signature = flip_bit(&proof.signature, position, bit);
        }
    }
}

proptest! {
    #[test]
    fn test_verify_item_property_accepts_only_what_was_signed(
        secret in secret_strategy(),
        item in any_note(),
        now in any_moment(),
        change in any_change(),
    ) {
        let identity = DeviceIdentity::from_secret_bytes(&secret)?;
        let key = identity.public_identity().signing_public_key;
        let proof = prove_item(&identity, &item, now)?;
        prop_assert_eq!(verify_item(&item, &proof, &key), Ok(()));
        let (mut changed, mut changed_proof) = (item, proof);

        apply(change, &mut changed, &mut changed_proof);

        let verified = verify_item(&changed, &changed_proof, &key);
        prop_assert_eq!(verified, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_verify_item_property_binds_the_kind_and_the_signer(
        (secret, other_secret) in distinct_secrets_strategy(),
        item in any_note(),
        now in any_moment(),
        claims_the_other in any::<bool>(),
    ) {
        let identity = DeviceIdentity::from_secret_bytes(&secret)?;
        let other = DeviceIdentity::from_secret_bytes(&other_secret)?;
        let key = identity.public_identity().signing_public_key;
        let other_key = other.public_identity().signing_public_key;
        let proof = prove_item(&identity, &item, now)?;

        let elsewhere =
            verify_item(&SameNoteElsewhere(item.clone()), &proof, &key);
        let mut claimed = proof;
        if claims_the_other {
            claimed.signed_by = other.device_id();
        }
        let by_other = verify_item(&item, &claimed, &other_key);

        prop_assert_eq!(elsewhere, Err(SecurityError::InvalidSignature));
        let problem = if claims_the_other {
            SecurityError::InvalidSignature
        } else {
            SecurityError::SignerMismatch
        };
        prop_assert_eq!(by_other, Err(problem));
    }

    #[test]
    fn test_prove_item_property_a_later_proof_is_always_newer(
        secret in secret_strategy(),
        item in any_note(),
        first in any_moment(),
        second in any_moment(),
    ) {
        let identity = DeviceIdentity::from_secret_bytes(&secret)?;
        let key = identity.public_identity().signing_public_key;
        let earlier = prove_item(&identity, &item, first)?;
        let known = NoteItem { proof: Some(earlier.clone()), ..item };

        let later = prove_item(&identity, &known, second)?;

        prop_assert!(later.signed_at > earlier.signed_at);
        prop_assert!(later.signed_at >= second);
        prop_assert_eq!(verify_item(&known, &later, &key), Ok(()));
    }

    #[test]
    fn test_prove_item_property_a_far_future_date_is_never_taken_over(
        secret in secret_strategy(),
        item in any_note(),
        days in 2..MOST_DAYS_AHEAD,
    ) {
        let identity = DeviceIdentity::from_secret_bytes(&secret)?;
        let key = identity.public_identity().signing_public_key;
        let now = Utc::now();
        let ahead = prove_item(&identity, &item, now + TimeDelta::days(days))?;
        let refused = verify_item(&item, &ahead, &key);
        let known = NoteItem { proof: Some(ahead), ..item };

        let confirmed = prove_item(&identity, &known, now)?;

        prop_assert_eq!(refused, Err(SecurityError::SignedAhead));
        prop_assert_eq!(confirmed.signed_at, now);
        prop_assert_eq!(verify_item(&known, &confirmed, &key), Ok(()));
    }
}
