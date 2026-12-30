use super::proven_groups::keep_proven_group;
use crate::devices::shared::{
    ServerGroup, ServerGroupView, ServerStanding, ServerTerm, TrustRecord,
};

#[must_use]
pub fn choose_newer_group(
    record: &TrustRecord,
    saved_term: Option<&ServerTerm>,
    answers: Vec<ServerGroupView>,
) -> Option<ServerGroup> {
    let proven_answers = answers.into_iter().filter_map(|view| {
        let group = keep_proven_group(record, view.group).ok()?;
        Some((group, view.standing == ServerStanding::Active))
    });
    let newest_answer =
        proven_answers.max_by_key(|(group, is_from_active_server)| {
            (rank_term(group.term.as_ref()), *is_from_active_server)
        });
    let (newest_group, _) = newest_answer?;
    let is_newer =
        rank_term(newest_group.term.as_ref()) > rank_term(saved_term);
    is_newer.then_some(newest_group)
}

fn rank_term(term: Option<&ServerTerm>) -> Option<(u64, String)> {
    term.map(|term| (term.number, term.server_id.0.clone()))
}
