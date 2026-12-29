use proptest::prelude::*;

const PAYLOAD_SIZE_LIMIT: usize = 4096;
const FRAME_COUNT_LIMIT: usize = 24;

pub type FrameSequence = Vec<Vec<u8>>;

pub fn arbitrary_frame_sequence() -> impl Strategy<Value = FrameSequence> {
    let payload = prop::collection::vec(any::<u8>(), 0..PAYLOAD_SIZE_LIMIT);
    prop::collection::vec(payload, 0..FRAME_COUNT_LIMIT)
}
