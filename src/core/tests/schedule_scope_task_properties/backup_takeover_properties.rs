use std::time::Duration;

use orchestration_core::server_group::ServerStanding;
use orchestration_core::server_keeping::{
    KeeperAction, LeaderContact, ProbeAnswer, SHORTEST_TURN,
};
use proptest::prelude::*;

use crate::schedule_scope_task_properties::keeper_situation_support::{
    MOST_SILENCE_SECONDS, Situation, backup_situation, contact, decide,
    is_member, remembered_leader, seconds, server_name, silenced,
    with_silence,
};
use crate::schedule_scope_task_properties::server_group_support::{
    join_key, server,
};

const LONGEST_KEEPER_ROUND: Duration = Duration::from_secs(30);
const TURN_CASES: u32 = 4096;

fn takes_over(situation: &Situation) -> bool {
    matches!(decide(situation), KeeperAction::TakeOver { .. })
}

fn is_ahead_in_line(situation: &Situation, other_name: &str) -> bool {
    let other_id = server(other_name);
    let is_leader = remembered_leader(situation)
        .is_some_and(|leader| leader.server_id == other_id);
    let own = situation.group.find_member(&server(situation.own_name));
    let other = situation.group.find_member(&other_id);
    let (Some(own), Some(other)) = (own, other) else {
        return false;
    };
    !is_leader && join_key(other) < join_key(own)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(TURN_CASES))]

    #[test]
    fn test_has_waited_for_its_turn_property_a_turn_outlasts_a_keeper_round(
        situation in backup_situation(),
        ahead_name in server_name(),
        silence in seconds(MOST_SILENCE_SECONDS),
    ) {
        let behind = with_silence(&silenced(&situation), silence);
        let silence_before = silence.saturating_sub(LONGEST_KEEPER_ROUND);
        let ahead = Situation {
            own_name: ahead_name,
            ..with_silence(&behind, silence_before)
        };

        if is_ahead_in_line(&behind, ahead_name) && takes_over(&behind) {
            prop_assert!(takes_over(&ahead));
        }
    }
}

proptest! {
    #[test]
    fn test_decide_backup_action_property_an_active_leader_is_followed(
        situation in backup_situation(),
    ) {
        let KeeperAction::Follow(leader) = decide(&situation) else {
            return Ok(());
        };
        let leader_answer = ProbeAnswer {
            server_id: leader.clone(),
            term: None,
            standing: ServerStanding::Active,
        };
        let last_contact = LeaderContact {
            server_id: leader.clone(),
            silence: Duration::MAX,
        };
        let mut answered = Situation {
            last_contact: Some(last_contact),
            ..situation.clone()
        };
        answered.probes.push(leader_answer);

        prop_assert_eq!(decide(&answered), KeeperAction::Follow(leader));
    }

    #[test]
    fn test_decide_backup_action_property_takes_over_one_term_above(
        situation in backup_situation(),
    ) {
        let silent = silenced(&situation);

        let action = decide(&silent);

        let expected = match remembered_leader(&silent) {
            None => KeeperAction::KeepGoing,
            Some(leader) if leader.server_id == server(silent.own_name) => {
                KeeperAction::Resume
            }
            Some(leader) if !is_member(&silent) => {
                KeeperAction::Follow(leader.server_id)
            }
            Some(leader) => KeeperAction::TakeOver {
                number: leader.number + 1,
            },
        };
        prop_assert_eq!(action, expected);
    }

    #[test]
    fn test_decide_backup_action_property_a_stepped_down_leader_is_replaced(
        situation in backup_situation(),
    ) {
        let silent = silenced(&situation);
        let Some(leader) = remembered_leader(&silent) else {
            return Ok(());
        };
        let mut answered_as_backup = silent.clone();
        answered_as_backup.probes.push(ProbeAnswer {
            server_id: leader.server_id,
            term: None,
            standing: ServerStanding::Backup,
        });

        prop_assert_eq!(decide(&answered_as_backup), decide(&silent));
    }

    #[test]
    fn test_has_waited_for_its_turn_property_waits_a_turn_per_backup_ahead(
        situation in backup_situation(),
        silence in seconds(MOST_SILENCE_SECONDS),
    ) {
        let unanswered = Situation {
            probes: Vec::new(),
            ..situation
        };
        let quiet = with_silence(&unanswered, silence);
        let Some(leader) = remembered_leader(&quiet) else {
            return Ok(());
        };
        let own_id = server(quiet.own_name);
        let Some(own) = quiet.group.find_member(&own_id) else {
            return Ok(());
        };
        if leader.server_id == own_id {
            return Ok(());
        }
        let mut backups_ahead: u32 = 0;
        for member in &quiet.group.members {
            let is_leader = member.membership.server_id == leader.server_id;
            let joined_first = join_key(member) < join_key(own);
            if !is_leader && joined_first {
                backups_ahead += 1;
            }
        }

        let turn = quiet.takeover_after.max(SHORTEST_TURN);
        let own_moment = quiet.takeover_after + turn * backups_ahead;

        let action = decide(&quiet);

        if silence >= own_moment {
            let number = leader.number + 1;
            prop_assert_eq!(action, KeeperAction::TakeOver { number });
        } else {
            prop_assert_eq!(action, KeeperAction::Follow(leader.server_id));
        }
    }

    #[test]
    fn test_has_waited_for_its_turn_property_more_silence_keeps_takeover(
        situation in backup_situation(),
        extra in seconds(MOST_SILENCE_SECONDS),
    ) {
        let mut longer = situation.clone();
        if let Some(contact) = &mut longer.last_contact {
            contact.silence += extra;
        }

        if matches!(decide(&situation), KeeperAction::TakeOver { .. }) {
            prop_assert_eq!(decide(&longer), decide(&situation));
        }
    }

    #[test]
    fn test_has_waited_for_its_turn_property_an_unreached_leader_stays(
        situation in backup_situation(),
        other_contact in contact(),
    ) {
        let silent = silenced(&situation);
        let Some(leader) = remembered_leader(&silent) else {
            return Ok(());
        };
        let mut contacts = vec![None];
        if other_contact.server_id != leader.server_id {
            contacts.push(Some(LeaderContact {
                silence: Duration::MAX,
                ..other_contact
            }));
        }

        for last_contact in contacts {
            let unreached = Situation {
                last_contact,
                ..silent.clone()
            };
            let action = decide(&unreached);
            let is_takeover = matches!(action, KeeperAction::TakeOver { .. });
            prop_assert!(!is_takeover);
        }
    }

    #[test]
    fn test_has_waited_for_its_turn_property_a_non_member_never_takes_over(
        situation in backup_situation(),
    ) {
        let mut outsider = silenced(&situation);
        let own_id = server(situation.own_name);
        outsider
            .group
            .members
            .retain(|member| member.membership.server_id != own_id);

        let action = decide(&outsider);

        let is_takeover = matches!(action, KeeperAction::TakeOver { .. });
        prop_assert!(!is_takeover);
    }
}
