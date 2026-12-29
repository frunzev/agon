use agon_shared::encryption::{ENDPOINT_PUBLIC_KEY_LENGTH, RequestReceiver};

pub const SAMPLE_RECEIVER: RequestReceiver =
    RequestReceiver::PeerServer([7; ENDPOINT_PUBLIC_KEY_LENGTH]);
