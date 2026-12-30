use agon_shared::ids::DeviceId;

use super::stored_state::{JoinRecord, StoredState};

pub fn drop_open_pairings_of(state: &mut StoredState, starter: &DeviceId) {
    state
        .pairing_sessions
        .retain(|_, record| &record.started_by != starter);
    drop_joins(state, |join| {
        !join.is_approved() && &join.started_by == starter
    });
}

pub fn drop_joins(
    state: &mut StoredState,
    is_over: impl Fn(&JoinRecord) -> bool,
) {
    state.joins.retain(|_, join| !is_over(join));
    let kept_joins = &state.joins;
    state.pairing_sessions.retain(|_, record| {
        record
            .join_id
            .is_none_or(|join_id| kept_joins.contains_key(&join_id))
    });
}
