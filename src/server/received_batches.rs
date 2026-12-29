use uuid::Uuid;

use crate::stored_state::RunRecord;

const REMEMBERED_BATCHES: usize = 64;

pub fn is_batch_received(record: &RunRecord, batch_id: Option<Uuid>) -> bool {
    batch_id.is_some_and(|known| record.received_batches.contains(&known))
}

pub fn remember_batch(record: &mut RunRecord, batch_id: Option<Uuid>) {
    record.received_batches.extend(batch_id);
    let batch_count = record.received_batches.len();
    let forgotten_count = batch_count.saturating_sub(REMEMBERED_BATCHES);
    record.received_batches.drain(..forgotten_count);
}
