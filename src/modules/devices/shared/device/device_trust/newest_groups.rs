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
    let newer_answers = answers.into_iter().filter_map(|view| {
        let shows_removal = saved_term
            .is_some_and(|saved| shows_removed_leader(record, saved, &view));
        let is_from_active_server = view.standing == ServerStanding::Active;
        let group = keep_proven_group(record, view.group).ok()?;
        let offered = group.term.as_ref()?;
        let is_newer = shows_removal || is_later_term(saved_term, offered);
        is_newer.then_some((group, is_from_active_server))
    });
    let newest_answer =
        newer_answers.max_by_key(|(group, is_from_active_server)| {
            (rank_term(group.term.as_ref()), *is_from_active_server)
        });
    newest_answer.map(|(newest_group, _)| newest_group)
}

fn shows_removed_leader(
    record: &TrustRecord,
    saved_term: &ServerTerm,
    view: &ServerGroupView,
) -> bool {
    let leader = &saved_term.claimed_by;
    record.is_removed(leader)
        && view
            .revocations
            .iter()
            .any(|revocation| &revocation.device_id == leader)
}

fn is_later_term(
    saved_term: Option<&ServerTerm>,
    offered: &ServerTerm,
) -> bool {
    saved_term.is_none_or(|saved| {
        offered.outranks(saved)
            && may_follow_term(saved.number, offered.number)
    })
}

fn rank_term(term: Option<&ServerTerm>) -> Option<(u64, String)> {
    term.map(|term| (term.number, term.server_id.0.clone()))
}
