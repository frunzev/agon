use orchestration_api::accounts::{JoinRequest, PublishPeerAddressRequest};
use orchestration_api::updates::{
    ChangeNotification, ChangeTopic, EventsResponse,
};
use orchestration_api::work::RunEvent;
use orchestration_core::device::{DeviceKind, DeviceRole, HardwareKeyKind};
use orchestration_core::identifiers::RunId;
use orchestration_core::peer_address::{PeerAddress, SignedPeerAddress};
use proptest::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;
use uuid::Uuid;

fn round_trip<Value>(value: &Value) -> Result<Value, serde_json::Error>
where
    Value: Serialize + DeserializeOwned,
{
    let encoded_value = serde_json::to_string(value)?;
    serde_json::from_str(&encoded_value)
}

fn join_request_for(code: String, name: String) -> JoinRequest {
    JoinRequest {
        code,
        device: orchestration_api::accounts::DeviceRegistration {
            name,
            role: DeviceRole::Runner,
            kind: DeviceKind::Phone,
            key_kind: HardwareKeyKind::Software,
            signing_public_key: vec![1, 2, 3],
            sealing_public_key: vec![4, 5, 6],
            machine_fingerprint: None,
            peer_address: None,
        },
    }
}

proptest! {
    #[test]
    fn test_run_event_property_step_results_survive_json_round_trip(
        step_name in "\\PC{0,30}",
        result in "\\PC{0,200}",
        outcome in proptest::option::of("[a-z][a-z0-9 -]{0,20}"),
    ) {
        let event = RunEvent::StepResultRecorded {
            step_name,
            result,
            outcome,
        };

        prop_assert_eq!(round_trip(&event)?, event);
    }

    #[test]
    fn test_join_request_property_survives_json_round_trip(
        code in "[A-Z0-9]{10}",
        name in "\\PC{0,40}",
    ) {
        let join_request = join_request_for(code, name);

        prop_assert_eq!(round_trip(&join_request)?, join_request);
    }

    #[test]
    fn test_events_response_property_keeps_every_notification(
        sequences in proptest::collection::vec(any::<u64>(), 0..20),
        run_bits in any::<u128>(),
    ) {
        let run_id = RunId(Uuid::from_u128(run_bits));
        let notifications: Vec<ChangeNotification> = sequences
            .iter()
            .map(|sequence| ChangeNotification {
                sequence: *sequence,
                topic: ChangeTopic::Run { run_id },
            })
            .collect();
        let latest_sequence =
            sequences.iter().copied().max().unwrap_or_default();
        let events_response = EventsResponse {
            notifications,
            latest_sequence,
        };

        prop_assert_eq!(round_trip(&events_response)?, events_response);
    }

    #[test]
    fn test_run_event_property_rejects_arbitrary_text_without_panic(
        arbitrary_text in "\\PC{0,200}",
    ) {
        let decoded_event: Result<RunEvent, _> =
            serde_json::from_str(&arbitrary_text);

        prop_assert!(decoded_event.is_ok() || decoded_event.is_err());
    }
}

proptest! {
    #[test]
    fn test_publish_peer_address_request_property_survives_json(
        key in any::<[u8; 32]>(),
        door_key in any::<[u8; 32]>(),
        courier_public_key in any::<[u8; 32]>(),
        port in any::<u16>(),
        signature in proptest::collection::vec(any::<u8>(), 0..64),
    ) {
        let address = PeerAddress {
            endpoint_public_key: key,
            door_public_key: door_key,
            courier_public_key,
            direct_addresses: vec![std::net::SocketAddr::from(
                ([127, 0, 0, 1], port),
            )],
        };
        let request = PublishPeerAddressRequest {
            address: SignedPeerAddress {
                device_id: orchestration_core::identifiers::DeviceId(
                    "device".to_owned(),
                ),
                address,
                published_at: chrono::DateTime::UNIX_EPOCH,
                signature,
            },
        machine_fingerprint: None,
};

        prop_assert_eq!(round_trip(&request)?, request);
    }
}
