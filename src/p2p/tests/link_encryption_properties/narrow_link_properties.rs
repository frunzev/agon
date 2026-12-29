use std::io;

use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use quinn::{ClientConfig, ServerConfig};
use tokio::time::timeout;

use crate::any_secret::any_secret;
use crate::link_encryption_properties::device_setup::{
    accept_as_device, dial_as_device,
};
use crate::link_encryption_properties::link_lab::{
    HANDSHAKE_CASES, LAB_PROTOCOL, Meeting, QUIET_TIME, SHOWN_NAME,
    build_runtime, can_link, hears_probe, meet, open_local_socket,
};

const SLOW_CASES: u32 = 6;
const NO_LINK: &str = "the first visit did not link";

pub fn configure_both(
    laptop_secret: &EndpointSecret,
    home_secret: &EndpointSecret,
    accepted_protocol: &[u8],
) -> Result<(ClientConfig, ServerConfig), PeerError> {
    let dialing = dial_as_device(laptop_secret, home_secret)?;
    let accepting = accept_as_device(home_secret, accepted_protocol)?;
    Ok((dialing, accepting))
}

async fn returns_with_early_data(
    dialing: ClientConfig,
    accepting: ServerConfig,
) -> io::Result<bool> {
    let first_visit = meet(dialing.clone(), accepting).await?;
    let Some((from_laptop, from_home)) = &first_visit.link else {
        return Err(io::Error::other(NO_LINK));
    };
    if !hears_probe(from_laptop, from_home).await {
        return Err(io::Error::other(NO_LINK));
    }

    let returning = first_visit
        .laptop
        .connect_with(dialing, first_visit.home.local_addr()?, SHOWN_NAME)
        .map_err(io::Error::other)?;
    Ok(returning.into_0rtt().is_ok())
}

async fn has_side_channel(meeting: Meeting) -> Option<bool> {
    let (from_laptop, from_home) = meeting.link?;
    let one_way = timeout(QUIET_TIME, from_laptop.open_uni()).await;
    let one_way_back = timeout(QUIET_TIME, from_home.open_uni()).await;
    let call_back = timeout(QUIET_TIME, from_home.open_bi()).await;
    let has_datagrams = from_laptop.max_datagram_size().is_some()
        || from_home.max_datagram_size().is_some();
    let has_stream =
        one_way.is_ok() || one_way_back.is_ok() || call_back.is_ok();
    Some(has_stream || has_datagrams)
}

async fn follows_to_another_address(
    meeting: Meeting,
) -> io::Result<Option<(bool, bool)>> {
    let Some((from_laptop, from_home)) = meeting.link else {
        return Ok(None);
    };
    let heard_before = hears_probe(&from_laptop, &from_home).await;
    meeting.laptop.rebind(open_local_socket()?)?;
    let heard_after = hears_probe(&from_laptop, &from_home).await;
    Ok(Some((heard_before, heard_after)))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(HANDSHAKE_CASES))]

    #[test]
    fn test_configure_accepting_property_an_unknown_protocol_is_refused(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
        accepted_protocol in prop::collection::vec(any::<u8>(), 1..32),
    ) {
        prop_assume!(accepted_protocol != LAB_PROTOCOL);
        let (dialing, accepting) = configure_both(
            &laptop_secret,
            &home_secret,
            &accepted_protocol,
        )?;

        prop_assert!(!can_link(dialing, accepting)?);
    }

    #[test]
    fn test_configure_dialing_property_every_visit_proves_all_again(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let (dialing, accepting) =
            configure_both(&laptop_secret, &home_secret, LAB_PROTOCOL)?;

        let has_early_data = build_runtime()?
            .block_on(returns_with_early_data(dialing, accepting))?;

        prop_assert!(!has_early_data);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SLOW_CASES))]

    #[test]
    fn test_configure_accepting_property_only_the_caller_opens_streams(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let (dialing, accepting) =
            configure_both(&laptop_secret, &home_secret, LAB_PROTOCOL)?;

        let side_channel = build_runtime()?.block_on(async {
            has_side_channel(meet(dialing, accepting).await?)
                .await
                .ok_or_else(|| io::Error::other(NO_LINK))
        })?;

        prop_assert!(!side_channel);
    }

    #[test]
    fn test_configure_accepting_property_the_address_of_a_link_is_fixed(
        laptop_secret in any_secret(),
        home_secret in any_secret(),
    ) {
        let (dialing, accepting) =
            configure_both(&laptop_secret, &home_secret, LAB_PROTOCOL)?;

        let heard = build_runtime()?.block_on(async {
            follows_to_another_address(meet(dialing, accepting).await?).await
        })?;

        prop_assert_eq!(heard, Some((true, false)));
    }
}
