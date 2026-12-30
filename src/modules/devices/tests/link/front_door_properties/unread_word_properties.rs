use std::time::Duration;

use agon_modules::devices::PeerError;
use proptest::prelude::*;
use tokio::io::AsyncReadExt;
use tokio::time::{sleep, timeout};

use crate::link::any_secret::any_secret;
use crate::link::front_door_properties::town::{
    Machine, any_own_ip, build_runtime,
};
use crate::link::front_door_properties::visit::{DELIVERY_TIME, Visit};

const WORD_CASES: u32 = 8;
const PATIENCE: Duration = Duration::from_secs(3);

proptest! {
    #![proptest_config(ProptestConfig::with_cases(WORD_CASES))]

    #[test]
    fn test_accept_stream_property_requests_of_a_removed_device_are_dropped(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
        words in any::<[u8; 16]>(),
        request_count in 1_usize..5,
        hangs_up_first in any::<bool>(),
        returns_later in any::<bool>(),
    ) {
        let accepted = build_runtime()?.block_on(async {
            let visit = Visit::begin(&secrets, ip).await?;
            let guest = visit.take_guest().await?;
            let mut requests = Vec::new();
            for _ in 0..request_count {
                requests.push(visit.ask(&words).await?);
            }
            if hangs_up_first {
                visit.link.cut_off();
                sleep(DELIVERY_TIME).await;
            }
            visit.remove_laptop()?;
            if returns_later {
                visit.take_laptop_back()?;
            }
            Ok::<_, PeerError>(timeout(PATIENCE, guest.accept_stream()).await)
        })?;

        prop_assert!(matches!(accepted, Ok(Err(_))), "{:?}", accepted);
    }

    #[test]
    fn test_accept_stream_property_unread_words_of_a_removed_device_vanish(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
        words in any::<[u8; 16]>(),
        hangs_up_first in any::<bool>(),
        returns_later in any::<bool>(),
    ) {
        let (is_read, heard) = build_runtime()?.block_on(async {
            let visit = Visit::begin(&secrets, ip).await?;
            let mut delivery = visit.deliver(&words).await?;
            if hangs_up_first {
                visit.link.cut_off();
                sleep(DELIVERY_TIME).await;
            }
            visit.remove_laptop()?;
            if returns_later {
                visit.take_laptop_back()?;
            }
            let mut heard = Vec::new();
            let reading = delivery.arrived.read_to_end(&mut heard);
            let read = timeout(PATIENCE, reading).await;
            let is_read = matches!(read, Ok(Ok(_)));
            Ok::<_, PeerError>((is_read, heard))
        })?;

        prop_assert!(!is_read);
        prop_assert_eq!(heard, Vec::<u8>::new());
    }

    #[test]
    fn test_accept_property_a_returning_device_must_call_again(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
    ) {
        let (is_old_call_waiting, is_new_call_open) =
            build_runtime()?.block_on(async {
                let visit = Visit::begin(&secrets, ip).await?;
                sleep(DELIVERY_TIME).await;
                visit.remove_laptop()?;
                visit.take_laptop_back()?;
                let old_call =
                    timeout(DELIVERY_TIME, visit.home.endpoint.accept()).await;
                let _new_link = visit.laptop.dial(&visit.home.address).await?;
                let new_call = visit.take_guest().await?;
                Ok::<_, PeerError>((old_call.is_ok(), !new_call.is_closed()))
            })?;

        prop_assert!(!is_old_call_waiting);
        prop_assert!(is_new_call_open);
    }

    #[test]
    fn test_accept_stream_property_a_finished_call_is_still_heard(
        secrets in [any_secret(), any_secret()],
        ip in any_own_ip(),
        words in any::<[u8; 16]>(),
    ) {
        let heard = build_runtime()?.block_on(async {
            let visit = Visit::begin(&secrets, ip).await?;
            let mut delivery = visit.deliver(&words).await?;
            visit.link.cut_off();
            sleep(DELIVERY_TIME).await;
            let mut heard = [0; 16];
            let reading = delivery.arrived.read_exact(&mut heard).await;
            reading.map_err(PeerError::Stream)?;
            Ok::<_, PeerError>(heard)
        })?;

        prop_assert_eq!(heard, words);
    }

    #[test]
    fn test_know_only_property_a_bad_entry_saves_no_removed_device(
        secrets in [any_secret(), any_secret()],
        stranger_secret in any_secret(),
        ip in any_own_ip(),
    ) {
        let (outcome, is_closed) = build_runtime()?.block_on(async {
            let visit = Visit::begin(&secrets, ip).await?;
            let guest = visit.take_guest().await?;
            let stranger = Machine::open(&stranger_secret, ip)?;
            let mut bad_entry = stranger.address.clone();
            bad_entry.door_public_key = [0; 32];
            let outcome = visit.home.endpoint.know_only(&[bad_entry]);
            Ok::<_, PeerError>((outcome, guest.is_closed()))
        })?;

        prop_assert!(outcome.is_err());
        prop_assert!(is_closed);
    }
}
