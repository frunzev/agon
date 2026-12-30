use agon_modules::devices::{KeeperAction, ServerStanding};
use proptest::prelude::*;

use crate::keep_backup::schedule_scope_task_properties::keeper_situation_support::{
    Situation, backup_situation, decide, is_member, offer, remembered_leader,
    situation,
};
use crate::schedule_scope_task_properties::server_group_support::{
    server, term,
};

fn refused(situation: &Situation) -> Situation {
    Situation {
        is_refused: true,
        ..situation.clone()
    }
}

fn led_by_itself(situation: Situation) -> Situation {
    let own_number = remembered_leader(&situation)
        .map_or(1, |leader| leader.number.saturating_add(1));
    let mut own_group = situation.group.clone();
    own_group.term = Some(term(own_number, situation.own_name));
    Situation {
        group: own_group,
        probes: Vec::new(),
        ..situation
    }
}

proptest! {
    #[test]
    fn test_decide_keeper_action_property_a_refused_server_never_resumes(
        situation in situation(),
    ) {
        let action = decide(&refused(&situation));

        prop_assert_ne!(action, KeeperAction::Resume);
    }

    #[test]
    fn test_decide_keeper_action_property_a_refusal_changes_nothing_else(
        situation in situation(),
    ) {
        let action = decide(&situation);

        if action != KeeperAction::Resume {
            prop_assert_eq!(decide(&refused(&situation)), action);
        }
    }

    #[test]
    fn test_decide_keeper_action_property_no_refusal_stops_a_running_server(
        situation in situation(),
    ) {
        let running = Situation {
            standing: ServerStanding::Active,
            ..led_by_itself(situation)
        };

        prop_assert_eq!(decide(&refused(&running)), KeeperAction::KeepGoing);
    }

    #[test]
    fn test_offer_takeover_property_a_refused_server_goes_on_only_when_told(
        situation in backup_situation(),
    ) {
        let own = led_by_itself(situation);
        let own_number = own.group.term_number();

        prop_assert_eq!(decide(&own), KeeperAction::Resume);
        prop_assert_eq!(offer(&own), None);
        let offered = offer(&refused(&own));
        prop_assert_eq!(offered.is_some(), is_member(&own));
        prop_assert!(offered.is_none_or(|number| number > own_number));
        prop_assert!(own.group.active_server_id() == Some(&server(own.own_name)));
    }
}
