use std::time::Duration;

use orchestration_core::server_group::{ServerStanding, ServerTerm};
use orchestration_core::server_keeping::{KeeperAction, ProbeAnswer};
use proptest::prelude::*;

use crate::schedule_scope_task_properties::keeper_situation_support::{
    Situation, backup_situation, decide, is_member, offer, remembered_leader,
    silenced, situation, with_silence,
};
use crate::schedule_scope_task_properties::server_group_support::server;

fn unreached(situation: &Situation) -> Situation {
    Situation {
        last_contact: None,
        ..silenced(situation)
    }
}

fn list_known_terms(situation: &Situation) -> Vec<ServerTerm> {
    let mut known_terms = Vec::new();
    known_terms.extend(situation.group.term.clone());
    known_terms.extend(situation.known_term.clone());
    for probe in &situation.probes {
        known_terms.extend(probe.term.clone());
    }
    known_terms
}

proptest! {
    #[test]
    fn test_offer_takeover_property_asks_only_where_nothing_else_happens(
        situation in situation(),
    ) {
        if offer(&situation).is_some() {
            let action = decide(&situation);
            prop_assert!(matches!(action, KeeperAction::Follow(_)));
        }
    }

    #[test]
    fn test_offer_takeover_property_the_new_term_is_above_every_known_one(
        situation in situation(),
    ) {
        if let Some(offered_number) = offer(&situation) {
            for known in list_known_terms(&situation) {
                prop_assert!(known.number < offered_number);
            }
        }
    }

    #[test]
    fn test_offer_takeover_property_an_answering_leader_is_never_replaced(
        situation in situation(),
    ) {
        let KeeperAction::Follow(leader) = decide(&situation) else {
            return Ok(());
        };
        let mut answered = situation;
        answered.probes.push(ProbeAnswer {
            server_id: leader,
            term: None,
            standing: ServerStanding::Active,
        });

        prop_assert_eq!(offer(&answered), None);
    }

    #[test]
    fn test_offer_takeover_property_every_unreached_backup_may_ask(
        situation in backup_situation(),
    ) {
        let quiet = unreached(&situation);

        let offered = offer(&quiet);

        let own_id = server(quiet.own_name);
        let has_other_leader = remembered_leader(&quiet)
            .is_some_and(|leader| leader.server_id != own_id);
        let may_ask = has_other_leader && is_member(&quiet);
        prop_assert_eq!(offered.is_some(), may_ask);
    }

    #[test]
    fn test_offer_takeover_property_a_reached_leader_needs_no_question(
        situation in backup_situation(),
        silence in 0_u64..1_000_000,
    ) {
        let silent = Situation {
            probes: Vec::new(),
            ..situation
        };
        let reached = with_silence(&silent, Duration::from_secs(silence));

        prop_assert_eq!(offer(&reached), None);
    }

    #[test]
    fn test_offer_takeover_property_an_active_server_never_asks(
        situation in situation(),
    ) {
        let active = Situation {
            standing: ServerStanding::Active,
            ..unreached(&situation)
        };

        prop_assert_eq!(offer(&active), None);
    }
}
