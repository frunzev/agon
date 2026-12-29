use std::collections::{BTreeMap, BTreeSet};

use orchestration_core::identifiers::DeviceId;
use orchestration_core::peer_address::PeerAddress;
use orchestration_node::direct_answers::DirectAnswers;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::node_error::NodeError;
use orchestration_p2p::endpoint_secret::EndpointSecret;
use proptest::collection::vec;
use proptest::prelude::*;

use crate::link_properties::link_runtime::build_runtime;
use crate::support::link_points::{open_own_door, open_point};
use crate::support::peer_samples::any_secret;
use crate::support::property_failure::fail;

const ANSWERING_CASES: u32 = 6;
const MOST_DEVICES: usize = 4;
const MOST_NOTES: usize = 4;

struct OtherDevice {
    id: DeviceId,
    address: PeerAddress,
    is_searched: bool,
}

async fn search_devices(
    own_secret: &EndpointSecret,
    secrets: &[(EndpointSecret, bool)],
) -> Result<(LinkPoint, DirectAnswers, Vec<OtherDevice>), NodeError> {
    let front_door = open_own_door()?;
    let own_point = LinkPoint::open(&front_door, own_secret)?;
    let mut link_points = Vec::new();
    let mut searched_addresses = Vec::new();
    let mut devices = Vec::new();
    for (index, (secret, is_searched)) in secrets.iter().enumerate() {
        let link_point = open_point(secret)?;
        link_point.know_devices(vec![own_point.address()]);
        let address = link_point.address();
        link_points.push(link_point);
        if *is_searched {
            searched_addresses.push(address.clone());
        }
        devices.push(OtherDevice {
            id: DeviceId(format!("device-{index}")),
            address,
            is_searched: *is_searched,
        });
    }
    own_point.know_devices(searched_addresses);

    front_door.find_known_devices().await;
    Ok((own_point, DirectAnswers::new(front_door), devices))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(ANSWERING_CASES))]

    #[test]
    fn test_list_answering_devices_property_the_latest_note_names_who_answered(
        own_secret in any_secret(),
        secrets in vec((any_secret(), any::<bool>()), 0..=MOST_DEVICES),
        notes in vec(any::<[bool; MOST_DEVICES]>(), 1..=MOST_NOTES),
    ) {
        let searching = search_devices(&own_secret, &secrets);
        let (_own_point, direct_answers, devices) =
            build_runtime()?.block_on(searching).map_err(fail)?;

        for note in notes {
            let mut noted_addresses = BTreeMap::new();
            let mut expected_devices = BTreeSet::new();
            for (device, is_noted) in devices.iter().zip(note) {
                if !is_noted {
                    continue;
                }
                let address = device.address.clone();
                noted_addresses.insert(device.id.clone(), address);
                if device.is_searched {
                    expected_devices.insert(device.id.clone());
                }
            }

            direct_answers.note_devices(noted_addresses);

            let answering_devices = direct_answers.list_answering_devices();
            prop_assert_eq!(answering_devices, expected_devices);
        }
    }
}
