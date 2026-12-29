use orchestration_core::device::DeviceRole;
use orchestration_node::device_trust::{
    read_introduction, write_introduction,
};
use orchestration_node::node_error::NodeError;
use orchestration_security::error::SecurityError;
use orchestration_security::identity::DeviceIdentity;
use orchestration_security::pairing::{
    PairingCode, PairingPublicKeys, PairingTranscript,
};
use orchestration_security::trust_record::TrustRecord;
use proptest::prelude::*;
use proptest::sample::Index;

use crate::sealing_properties::sealing_samples::workspace_number;
use crate::support::granted_devices::{
    any_role, begin_record, describe_device, granted_after, let_in,
};
use crate::support::test_device::fail;

const INTRODUCTION_CASES: u32 = 24;
const MOST_MEMBERS: usize = 4;
const NONCE_LENGTH: usize = 32;

#[derive(Debug)]
struct Approval {
    transcript: PairingTranscript,
    introduction: Vec<u8>,
    signature: Vec<u8>,
}

fn build_transcript(
    approver: &DeviceIdentity,
) -> Result<PairingTranscript, TestCaseError> {
    let joiner = DeviceIdentity::generate().map_err(fail)?;
    Ok(PairingTranscript {
        code: PairingCode::generate().map_err(fail)?,
        joiner: PairingPublicKeys::of_identity(&joiner),
        approver: PairingPublicKeys::of_identity(approver),
        joiner_nonce: vec![1; NONCE_LENGTH],
        approver_nonce: vec![2; NONCE_LENGTH],
    })
}

fn approve_with(
    approver: &DeviceIdentity,
    record: &TrustRecord,
) -> Result<Approval, TestCaseError> {
    let transcript = build_transcript(approver)?;
    let introduction = write_introduction(record).map_err(fail)?;
    let signature = transcript
        .sign_approval(approver, &introduction)
        .map_err(fail)?;
    Ok(Approval {
        transcript,
        introduction,
        signature,
    })
}

fn build_record(
    founder: &DeviceIdentity,
    member_roles: &[DeviceRole],
) -> Result<TrustRecord, TestCaseError> {
    let mut record = begin_record(founder)?;
    for role in member_roles {
        let identity = DeviceIdentity::generate().map_err(fail)?;
        let member = describe_device(&identity, *role);
        record.keep_proven(vec![let_in(member, founder, granted_after(1))]);
    }
    Ok(record)
}

fn is_unverified(outcome: &Result<TrustRecord, NodeError>) -> bool {
    matches!(
        outcome,
        Err(NodeError::Security(SecurityError::InvalidSignature))
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(INTRODUCTION_CASES))]

    #[test]
    fn test_read_introduction_property_every_device_but_no_key_is_told(
        member_roles in proptest::collection::vec(
            any_role(), 0..MOST_MEMBERS,
        ),
        key_generation in any::<u64>(),
    ) {
        let approver = DeviceIdentity::generate().map_err(fail)?;
        let record = build_record(&approver, &member_roles)?;
        let mut record_with_keys = record.clone();
        record_with_keys.remember_key(workspace_number(0), key_generation);
        let approval = approve_with(&approver, &record_with_keys)?;

        let read = read_introduction(
            &approval.transcript, &approval.introduction, &approval.signature,
        ).map_err(fail)?;

        prop_assert_eq!(read, record);
    }

    #[test]
    fn test_read_introduction_property_a_changed_byte_is_refused(
        position in any::<Index>(),
        flipped_bits in 1_u8..=u8::MAX,
        changes_signature in any::<bool>(),
    ) {
        let approver = DeviceIdentity::generate().map_err(fail)?;
        let mut approval = approve_with(&approver, &begin_record(&approver)?)?;
        let changed_part = if changes_signature {
            &mut approval.signature
        } else {
            &mut approval.introduction
        };
        let byte_position = position.index(changed_part.len());
        changed_part[byte_position] ^= flipped_bits;

        let outcome = read_introduction(
            &approval.transcript, &approval.introduction, &approval.signature,
        );

        prop_assert!(is_unverified(&outcome), "{:?}", outcome);
    }

    #[test]
    fn test_read_introduction_property_another_pairing_is_refused(
        is_same_approver in any::<bool>(),
    ) {
        let approver = DeviceIdentity::generate().map_err(fail)?;
        let stranger = DeviceIdentity::generate().map_err(fail)?;
        let approval = approve_with(&approver, &begin_record(&approver)?)?;
        let other_approver =
            if is_same_approver { &approver } else { &stranger };
        let other_transcript = build_transcript(other_approver)?;

        let outcome = read_introduction(
            &other_transcript, &approval.introduction, &approval.signature,
        );

        prop_assert!(is_unverified(&outcome), "{:?}", outcome);
    }

    #[test]
    fn test_read_introduction_property_an_untrusted_approver_is_refused(
        is_known_runner in any::<bool>(),
    ) {
        let founder = DeviceIdentity::generate().map_err(fail)?;
        let approver = DeviceIdentity::generate().map_err(fail)?;
        let mut record = begin_record(&founder)?;
        if is_known_runner {
            let runner = describe_device(&approver, DeviceRole::Runner);
            let listed = let_in(runner, &founder, granted_after(1));
            record.keep_proven(vec![listed]);
        }
        let approval = approve_with(&approver, &record)?;

        let outcome = read_introduction(
            &approval.transcript, &approval.introduction, &approval.signature,
        );

        let is_refused =
            matches!(outcome, Err(NodeError::UnexpectedAnswer(_)));
        prop_assert!(is_refused, "{:?}", outcome);
    }
}
