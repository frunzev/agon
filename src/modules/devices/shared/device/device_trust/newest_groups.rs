use super::proven_groups::keep_proven_group;
use crate::devices::shared::{
    ServerGroup, ServerGroupView, ServerStanding, ServerTerm, TrustRecord,
    may_follow_term,
};

#[must_use]
pub fn choose_newer_group(
    record: &TrustRecord,
    saved_term: Option<&ServerTerm>,
    answers: Vec<ServerGroupView>,
) -> Option<ServerGroup> {
    let saved_number = saved_term.map(|term| term.number);
    let proven_answers = answers.into_iter().filter_map(|view| {
        let group = keep_proven_group(record, view.group).ok()?;
        let is_possible = saved_number.is_none_or(|saved_number| {
            may_follow_term(saved_number, group.term_number())
        });
        is_possible.then_some((group, view.standing == ServerStanding::Active))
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
