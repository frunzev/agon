use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use orchestration_core::peer_address::PeerAddress;
use orchestration_node::link_point::LinkPoint;
use orchestration_node::live_link_messages::{
    ClientMessage, RunnerMessage, decode_link_message, encode_link_message,
};
use orchestration_p2p::peer_link::PeerLink;
use tokio::runtime::Runtime;

use crate::node_runtime_properties::listening_peer::{
    ListeningPeer, start_listening_peer,
};

type ReceivedMessages = Arc<Mutex<Vec<ClientMessage>>>;

#[derive(Clone, Debug)]
pub enum RunnerAnswer {
    Reply(RunnerMessage),
    CloseTheLink,
}

#[derive(Debug)]
pub struct FakeRunner {
    pub address: PeerAddress,
    received: ReceivedMessages,
    _answering_runtime: Runtime,
}

impl FakeRunner {
    pub fn start(
        answer: RunnerAnswer,
        client_address: PeerAddress,
    ) -> Result<Self, String> {
        let ListeningPeer {
            runtime,
            link_point,
        } = start_listening_peer(client_address)?;
        let address = link_point.address();
        let received = ReceivedMessages::default();
        runtime.spawn(answer_every_link(
            link_point,
            Arc::clone(&received),
            answer,
        ));
        Ok(Self {
            address,
            received,
            _answering_runtime: runtime,
        })
    }

    pub fn received(&self) -> Vec<ClientMessage> {
        lock_received(&self.received).clone()
    }
}

async fn answer_every_link(
    link_point: LinkPoint,
    received: ReceivedMessages,
    answer: RunnerAnswer,
) {
    let endpoint = link_point.endpoint();
    let mut held_links = Vec::new();
    while let Ok(link) = endpoint.accept().await {
        if let Some(kept_link) = answer_link(link, &received, &answer).await {
            held_links.push(kept_link);
        }
    }
}

async fn answer_link(
    mut link: PeerLink,
    received: &ReceivedMessages,
    answer: &RunnerAnswer,
) -> Option<PeerLink> {
    let Ok(Some(frame)) = link.receiver.receive_frame().await else {
        return None;
    };
    if let Ok(message) = decode_link_message::<ClientMessage>(&frame) {
        lock_received(received).push(message);
    }
    match answer {
        RunnerAnswer::Reply(message) => {
            let reply = encode_link_message(message).ok()?;
            link.sender.send_frame(&reply).await.ok()?;
            Some(link)
        }
        RunnerAnswer::CloseTheLink => {
            let _closed = link.sender.close().await;
            None
        }
    }
}

fn lock_received(
    received: &ReceivedMessages,
) -> MutexGuard<'_, Vec<ClientMessage>> {
    received.lock().unwrap_or_else(PoisonError::into_inner)
}
