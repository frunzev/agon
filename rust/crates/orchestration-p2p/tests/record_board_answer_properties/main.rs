#[path = "../link_support/endpoint_setup.rs"]
mod endpoint_setup;
mod stub_board;

use endpoint_setup::SecretKeyBytes;
use iroh::SecretKey;
use iroh_dns::pkarr::SignedPacket;
use orchestration_p2p::peer_error::PeerError;
use proptest::prelude::*;
use stub_board::{BoardAnswer, ask_answering_board, ask_missing_board};

const BOARD_CASES: u32 = 16;
const NOT_FOUND: u16 = 404;
const TOO_MANY_REQUESTS: u16 = 429;
const FOUND: u16 = 200;
const RECORD_NAME: &str = "_agents-orchestration";
const RECORD_SECONDS: u32 = 30;
const RECORD_SECRET: SecretKeyBytes = [37; 32];

fn permanent_refusal() -> impl Strategy<Value = u16> {
    (400_u16..500).prop_filter("a refusal worth no retry", |status| {
        *status != TOO_MANY_REQUESTS
    })
}

fn refusal_with(status: u16) -> BoardAnswer {
    BoardAnswer {
        status,
        body: Vec::new(),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(BOARD_CASES))]

    #[test]
    fn test_publish_property_a_refusal_names_the_status_of_the_board(
        record_secret in any::<SecretKeyBytes>(),
        status in permanent_refusal(),
        fields in proptest::collection::vec("[a-z]{1,8}", 0..3),
    ) {
        let published = ask_answering_board(
            &refusal_with(status),
            async |board| board.publish(&record_secret, &fields).await,
        );

        let is_refused = matches!(
            published,
            Err(PeerError::RecordRefused(refused)) if refused == status
        );
        prop_assert!(is_refused, "{published:?}");
    }

    #[test]
    fn test_read_property_only_a_missing_record_reads_as_empty(
        record_secret in any::<SecretKeyBytes>(),
        status in prop_oneof![Just(NOT_FOUND), permanent_refusal()],
    ) {
        let read = ask_answering_board(
            &refusal_with(status),
            async |board| board.read(&record_secret).await,
        );

        if status == NOT_FOUND {
            prop_assert!(matches!(&read, Ok(fields) if fields.is_empty()));
        } else {
            let is_refused = matches!(
                read,
                Err(PeerError::RecordRefused(refused)) if refused == status
            );
            prop_assert!(is_refused, "{read:?}");
        }
    }

    #[test]
    fn test_read_property_a_signed_record_gives_its_fields_back(
        record_secret in any::<SecretKeyBytes>(),
        fields in proptest::collection::vec("[a-z]{1,8}", 1..4),
    ) {
        let signed = SignedPacket::from_txt_strings(
            &SecretKey::from_bytes(&record_secret),
            RECORD_NAME,
            &fields,
            RECORD_SECONDS,
        );
        let packet = signed
            .map_err(|problem| TestCaseError::fail(problem.to_string()))?;
        let answer = BoardAnswer {
            status: FOUND,
            body: packet.to_relay_payload(),
        };

        let read = ask_answering_board(&answer, async |board| {
            board.publish(&record_secret, &fields).await?;
            board.read(&record_secret).await
        });

        prop_assert_eq!(read?, fields);
    }

    #[test]
    fn test_read_property_an_unsigned_record_is_never_trusted(
        record_secret in any::<SecretKeyBytes>(),
        body in proptest::collection::vec(any::<u8>(), 0..256),
    ) {
        let answer = BoardAnswer { status: FOUND, body };

        let read = ask_answering_board(&answer, async |board| {
            board.read(&record_secret).await
        });

        let is_distrusted = matches!(read, Err(PeerError::UnreadableRecord(_)));
        prop_assert!(is_distrusted, "{read:?}");
    }
}

#[test]
fn test_read_property_an_unreachable_board_names_the_underlying_cause() {
    let read =
        ask_missing_board(async |board| board.read(&RECORD_SECRET).await);

    let Err(PeerError::RecordBoardUnreachable(description)) = read else {
        panic!("a board that is not there cannot answer: {read:?}");
    };
    assert!(description.contains("refused"), "{description}");
}
