use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use orchestration_p2p::endpoint_keys::EndpointKeys;
use orchestration_p2p::link_encryption::{
    configure_accepting, configure_dialing,
};
use orchestration_p2p::raw_key_identity::{
    CallerKeyVerifier, DialedKeyVerifier,
};
use proptest::prelude::*;
use quinn::crypto::rustls::HandshakeData;
use quinn::{ClientConfig, EndpointConfig, ServerConfig};

use crate::any_secret::any_secret;
use crate::link_encryption_properties::counting_verifiers::{
    CountedCallers, CountedHosts,
};
use crate::link_encryption_properties::device_setup::public_key_of;
use crate::link_encryption_properties::link_lab::{
    LAB_PROTOCOL, LAB_STREAMS, build_runtime, can_link, hears_probe, meet,
    meet_with_laptop,
};
use crate::link_encryption_properties::narrow_link_properties::configure_both;
use crate::link_encryption_properties::stranger_setup::{
    QUANTUM_SAFE, accept_with_verifier, dial_with_verifier, own_identity,
};

const PROOF_CASES: u32 = 12;
const FIRST_DRAFT: u32 = 0xff00_001d;
const LAST_DRAFT: u32 = 0xff00_0022;
const NO_LINK: &str = "the visit did not link";

async fn visit_repeatedly(
    dialing: &ClientConfig,
    accepting: &ServerConfig,
    visit_count: usize,
) -> io::Result<()> {
    for _ in 0..visit_count {
        let visit = meet(dialing.clone(), accepting.clone()).await?;
        let Some((from_laptop, from_home)) = &visit.link else {
            return Err(io::Error::other(NO_LINK));
        };
        if !hears_probe(from_laptop, from_home).await {
            return Err(io::Error::other(NO_LINK));
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(PROOF_CASES))]

    #[test]
    fn test_configure_dialing_property_the_caller_proves_itself_each_time(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        visit_count in 2_usize..4,
    ) {
        let laptop = EndpointKeys::from_secret(&laptop_secret);
        let home = EndpointKeys::from_secret(&home_secret);
        let home_key = home.address_at(Vec::new()).endpoint_public_key;
        let proof_count = Arc::new(AtomicUsize::new(0));
        let accepting = accept_with_verifier(
            own_identity(&home_secret)?,
            vec![QUANTUM_SAFE],
            Arc::new(CountedCallers {
                verifier: CallerKeyVerifier,
                proof_count: Arc::clone(&proof_count),
                accepted_older_proof_count: Arc::default(),
            }),
        )?;
        let dialing = configure_dialing(&laptop, home_key, LAB_PROTOCOL)?;

        build_runtime()?.block_on(visit_repeatedly(
            &dialing,
            &accepting,
            visit_count,
        ))?;

        prop_assert_eq!(proof_count.load(Ordering::Relaxed), visit_count);
    }

    #[test]
    fn test_configure_accepting_property_the_host_proves_itself_each_time(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        visit_count in 2_usize..4,
    ) {
        let home = EndpointKeys::from_secret(&home_secret);
        let dialed_key = home.address_at(Vec::new()).endpoint_public_key;
        let proof_count = Arc::new(AtomicUsize::new(0));
        let dialing = dial_with_verifier(
            Some(own_identity(&laptop_secret)?),
            vec![QUANTUM_SAFE],
            Arc::new(CountedHosts {
                verifier: DialedKeyVerifier { dialed_key },
                proof_count: Arc::clone(&proof_count),
                accepted_older_proof_count: Arc::default(),
            }),
        )?;
        let accepting = configure_accepting(
            &home,
            vec![LAB_PROTOCOL.to_vec()],
            LAB_STREAMS,
        )?;

        build_runtime()?.block_on(visit_repeatedly(
            &dialing,
            &accepting,
            visit_count,
        ))?;

        prop_assert_eq!(proof_count.load(Ordering::Relaxed), visit_count);
    }

    #[test]
    fn test_verify_tls12_signature_property_an_older_proof_is_refused(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let accepted_older_proof_count = Arc::new(AtomicUsize::new(0));
        let dialing = dial_with_verifier(
            Some(own_identity(&laptop_secret)?),
            vec![QUANTUM_SAFE],
            Arc::new(CountedHosts {
                verifier: DialedKeyVerifier {
                    dialed_key: public_key_of(&home_secret),
                },
                proof_count: Arc::default(),
                accepted_older_proof_count: Arc::clone(
                    &accepted_older_proof_count,
                ),
            }),
        )?;
        let accepting = accept_with_verifier(
            own_identity(&home_secret)?,
            vec![QUANTUM_SAFE],
            Arc::new(CountedCallers {
                verifier: CallerKeyVerifier,
                proof_count: Arc::default(),
                accepted_older_proof_count: Arc::clone(
                    &accepted_older_proof_count,
                ),
            }),
        )?;

        prop_assert!(can_link(dialing, accepting)?);
        prop_assert_eq!(accepted_older_proof_count.load(Ordering::Relaxed), 0);
    }

    #[test]
    fn test_configure_dialing_property_no_name_is_shown(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let (dialing, accepting) =
            configure_both(&laptop_secret, &home_secret, LAB_PROTOCOL)?;

        let visit = build_runtime()?.block_on(meet(dialing, accepting))?;

        let (_, from_home) =
            visit.link.ok_or_else(|| TestCaseError::fail(NO_LINK))?;
        let shown = from_home
            .handshake_data()
            .and_then(|shown| shown.downcast::<HandshakeData>().ok())
            .ok_or_else(|| TestCaseError::fail("nothing was shown"))?;
        prop_assert_eq!(shown.server_name, None);
    }

    #[test]
    fn test_configure_endpoint_property_unfinished_protocols_are_refused(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        draft in FIRST_DRAFT..=LAST_DRAFT,
    ) {
        let (mut dialing, accepting) =
            configure_both(&laptop_secret, &home_secret, LAB_PROTOCOL)?;
        dialing.version(draft);

        let visit = build_runtime()?.block_on(meet_with_laptop(
            EndpointConfig::default(),
            dialing,
            accepting,
        ))?;

        prop_assert!(visit.link.is_none());
    }
}
