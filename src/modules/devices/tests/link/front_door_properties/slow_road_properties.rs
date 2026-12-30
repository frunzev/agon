use std::ops::Range;
use std::slice::from_ref;

use agon_modules::devices::{PeerAddress, PeerError};
use proptest::prelude::*;

use crate::link::front_door_properties::courier_properties::any_two_secrets;
use crate::link::front_door_properties::roads::build_slow_road;
use crate::link::front_door_properties::town::build_runtime;
use crate::link::own_machine::open_peer;

const SLOW_CASES: u32 = 1;
const KILOBYTE: usize = 1024;
const BYTES_PER_SECOND: u32 = 20 * 1024;
const LONG_ANSWER: Range<usize> = 250 * KILOBYTE..300 * KILOBYTE;
const QUESTION: &[u8] = b"show me the picture";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SLOW_CASES))]

    #[test]
    fn test_close_property_a_slow_road_still_brings_the_whole_last_answer(
        secrets in any_two_secrets(),
        answer_length in LONG_ANSWER,
        filling in any::<u8>(),
    ) {
        let answer = vec![filling; answer_length];
        let (closed, heard) = build_runtime()?.block_on(async {
            let (laptop, laptop_address) = open_peer(&secrets[0])?;
            let (home, home_address) = open_peer(&secrets[1])?;
            let home_place = home_address.direct_addresses[0];
            let entrance = build_slow_road(home_place, BYTES_PER_SECOND)
                .await
                .map_err(PeerError::Socket)?;
            let far_home = PeerAddress {
                direct_addresses: vec![entrance],
                ..home_address
            };
            let placeless_laptop = PeerAddress {
                direct_addresses: Vec::new(),
                ..laptop_address
            };
            laptop.know_only(from_ref(&far_home))?;
            home.know_only(from_ref(&placeless_laptop))?;
            let (mut asking, mut answering) =
                tokio::try_join!(laptop.connect(&far_home), home.accept())?;

            asking.sender.send_frame(QUESTION).await?;
            answering.receiver.receive_frame().await?;
            let answering = async {
                answering.sender.send_frame(&answer).await?;
                answering.sender.close().await
            };
            let (closed, heard) =
                tokio::join!(answering, asking.receiver.receive_frame());
            Ok::<_, PeerError>((closed, heard))
        })?;

        prop_assert!(matches!(heard, Ok(Some(_))), "{:?}", heard.err());
        prop_assert!(heard?.is_some_and(|heard| heard == answer));
        prop_assert!(closed.is_ok(), "{:?}", closed);
    }
}
