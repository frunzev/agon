use orchestration_p2p::endpoint_secret::EndpointSecret;
use orchestration_p2p::peer_error::PeerError;
use orchestration_p2p::peer_link::PeerLink;
use proptest::prelude::*;

use crate::any_secret::any_secret;
use crate::frame_sequences::{FrameSequence, arbitrary_frame_sequence};
use crate::peer_link_properties::link_pair::{
    LinkedPeers, build_runtime, link_two_peers,
};

const SPLIT_CASES: u32 = 6;

async fn exchange_from_separate_tasks(
    dialing_secret: &EndpointSecret,
    answering_secret: &EndpointSecret,
    frames: FrameSequence,
) -> Result<FrameSequence, PeerError> {
    let LinkedPeers {
        dialing: _dialing,
        answering: _answering,
        dialed,
        answered,
        ..
    } = link_two_peers(dialing_secret, answering_secret).await?;
    let PeerLink { mut sender, .. } = dialed;
    let PeerLink {
        mut receiver,
        sender: _answered_sender,
    } = answered;
    let frame_count = frames.len();

    let sending = tokio::spawn(async move {
        for frame in &frames {
            sender.send_frame(frame).await?;
        }
        sender.close().await
    });
    let mut received_frames = Vec::new();
    while received_frames.len() < frame_count {
        let Some(frame) = receiver.receive_frame().await? else {
            break;
        };
        received_frames.push(frame);
    }
    sending.await.map_err(|_| PeerError::EndpointClosed)??;
    Ok(received_frames)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(SPLIT_CASES))]

    #[test]
    fn test_send_frame_property_halves_work_from_separate_tasks(
        dialing_secret in any_secret(),
        answering_secret in any_secret(),
        frames in arbitrary_frame_sequence(),
    ) {
        let received = build_runtime()?.block_on(
            exchange_from_separate_tasks(
                &dialing_secret,
                &answering_secret,
                frames.clone(),
            ),
        )?;

        prop_assert_eq!(received, frames);
    }
}
