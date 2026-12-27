use orchestration_core::device::Device;
use orchestration_core::device_grant::{DeviceGrant, GrantedDevice};
use orchestration_security::device_grants::{
    sign_device_grant, verify_device_grant,
};
use orchestration_security::error::SecurityError;
use proptest::prelude::*;

use crate::account_support::{
    SampleDevice, any_draft, any_key_kind, any_kind, any_role, open_draft,
};
use crate::support::{
    flip_bit, fuzz_bytes_strategy, moment_strategy, short_text_strategy,
};

const DEFINED_ERRORS: [SecurityError; 2] =
    [SecurityError::InvalidKey, SecurityError::InvalidSignature];

#[derive(Debug)]
struct Approval {
    approver: SampleDevice,
    subject: Device,
    grant: DeviceGrant,
}

fn any_approval() -> impl Strategy<Value = Approval> {
    (any_draft(), any_draft(), moment_strategy()).prop_filter_map(
        "every secret makes an identity",
        |(approver_draft, subject_draft, granted_at)| {
            let approver = open_draft(&approver_draft).ok()?;
            let subject = open_draft(&subject_draft).ok()?.device;
            let grant = sign_device_grant(
                &approver.identity,
                &GrantedDevice::from(&subject),
                granted_at,
            );
            Some(Approval {
                approver,
                subject,
                grant,
            })
        },
    )
}

#[derive(Clone, Copy, Debug)]
enum GrantPart {
    ApproverKey,
    GrantedAt,
    Signature,
}

fn any_grant_part() -> impl Strategy<Value = GrantPart> {
    prop_oneof![
        Just(GrantPart::ApproverKey),
        Just(GrantPart::GrantedAt),
        Just(GrantPart::Signature),
    ]
}

proptest! {
    #[test]
    fn test_sign_device_grant_property_the_grant_fits_its_device(
        approval in any_approval(),
    ) {
        let approver_key = &approval.approver.device.signing_public_key;

        let verified = verify_device_grant(
            &approval.grant,
            &GrantedDevice::from(&approval.subject),
        );

        prop_assert_eq!(verified, Ok(()));
        prop_assert_eq!(
            &approval.grant.approver_signing_public_key,
            approver_key,
        );
    }

    #[test]
    fn test_verify_device_grant_property_any_other_fact_is_refused(
        approval in any_approval(),
        name in short_text_strategy(),
        role in any_role(),
        kind in any_kind(),
        key_kind in any_key_kind(),
    ) {
        let claimed = Device {
            name,
            role,
            kind,
            key_kind,
            ..approval.subject.clone()
        };

        let verified = verify_device_grant(
            &approval.grant,
            &GrantedDevice::from(&claimed),
        );

        prop_assert_eq!(verified.is_ok(), claimed == approval.subject);
    }

    #[test]
    fn test_verify_device_grant_property_any_other_key_is_refused(
        approval in any_approval(),
        changes_sealing_key in any::<bool>(),
        position in any::<usize>(),
        bit in any::<u8>(),
    ) {
        let mut claimed = approval.subject.clone();
        let changed_key = if changes_sealing_key {
            &mut claimed.sealing_public_key
        } else {
            &mut claimed.signing_public_key
        };
        *changed_key = flip_bit(changed_key, position, bit);

        let verified = verify_device_grant(
            &approval.grant,
            &GrantedDevice::from(&claimed),
        );

        prop_assert_eq!(verified, Err(SecurityError::InvalidSignature));
    }

    #[test]
    fn test_verify_device_grant_property_a_changed_grant_is_refused(
        approval in any_approval(),
        part in any_grant_part(),
        other_moment in moment_strategy(),
        position in any::<usize>(),
        bit in any::<u8>(),
    ) {
        let mut changed = approval.grant.clone();
        match part {
            GrantPart::ApproverKey => {
                changed.approver_signing_public_key = flip_bit(
                    &changed.approver_signing_public_key,
                    position,
                    bit,
                );
            }
            GrantPart::GrantedAt => changed.granted_at = other_moment,
            GrantPart::Signature => {
                changed.signature =
                    flip_bit(&changed.signature, position, bit);
            }
        }
        prop_assume!(changed != approval.grant);

        let verified = verify_device_grant(
            &changed,
            &GrantedDevice::from(&approval.subject),
        );

        prop_assert!(verified.is_err());
    }

    #[test]
    fn test_verify_device_grant_property_fuzz_gives_defined_errors(
        approval in any_approval(),
        approver_signing_public_key in fuzz_bytes_strategy(),
        signature in fuzz_bytes_strategy(),
    ) {
        let fuzzed = DeviceGrant {
            approver_signing_public_key,
            granted_at: approval.grant.granted_at,
            signature,
        };

        let verified = verify_device_grant(
            &fuzzed,
            &GrantedDevice::from(&approval.subject),
        );

        let Err(problem) = verified else {
            return Err(TestCaseError::fail("a fuzzed grant verified"));
        };
        prop_assert!(DEFINED_ERRORS.contains(&problem));
    }
}
